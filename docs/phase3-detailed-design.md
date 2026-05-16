# Phase 3 詳細設計書: アクション抽象化・レンジパーサ・Equity API・CFR 統合

> Sonnet 4.6 subagent による調査・設計成果。`docs/phase3-design.md` の高レベル設計を補完する Stage 3 (NLHE フロップ単一スポット) 着手用の詳細仕様。

## セクション 1: アクション抽象化

### 1.1 ベットサイズの離散化 — 具体的数値と理由

| ラベル | ポット比 | 用途 | 採用理由 |
|---|---|---|---|
| `Bet33` | 33% | IP/OOP ベット | c-bet の標準サイズ。ブラフ→バリューのポラライズ前 |
| `Bet75` | 75% | IP/OOP ベット | バランスの取れたバリューベット。最頻出サイズ |
| `Bet150` | 150% | IP のみ | オーバーベット。ナッツ寄りレンジで使用 |
| `Raise` | 直前ベットの 2.5× | 両者 | 標準的なポットオッズ (2:1 以下) を保つ最小倍率 |
| `AllIn` | スタック全額 | 両者 | SPR ≤ 0.5 時または残額がベット額の 110% 以内 |
| `Check` | 0 | 両者 | ベット権利あり・最初の行動 |
| `Call` | 0 (コール) | 両者 | — |
| `Fold` | 0 | 両者 | — |

**IP ベットサイズ:** `[Bet33, Bet75, Bet150, AllIn]`
**OOP ベットサイズ:** `[Bet33, Bet75, AllIn]` (木の深さ抑制のため 2 種+オールイン)
**レイズサイズ:** 直前ベットの 2.5× 固定 (ポットオッズ計算を単純化)

`postflop-solver` の `BetSizeOptions` は `"33%,75%,150%,a"` の文字列で表現するが、本実装では事前に離散化した定数として保持する。

### 1.2 各アクションが合法となる条件

```
Check  : history に当ストリートのベット/レイズが存在しない かつ 自分のターン
Call   : 直前アクションが Bet または Raise
Fold   : 直前アクションが Bet または Raise
Bet*   : 当ストリートのベット回数 == 0 かつ Check 以外が来ていない
Raise  : 直前アクションが Bet* かつ num_bets <= raise_cap (デフォルト 1)
AllIn  : 常に合法 (SPR ≤ 0.5 の場合は強制候補として先頭に追加)
```

**レイズキャップ:** フロップ 1 ストリートは `raise_cap = 1` (ベット→レイズ→コール/フォールドまで)。`postflop-solver` の `Additive(amount, raise_cap)` と同じ概念。

### 1.3 アクション木の構築アルゴリズム (擬似コード)

```text
fn build_tree(node, config, history, num_bets, spr):
    if is_terminal(history):
        node.mark_terminal()
        return

    player = current_player(history)
    actions = []

    if no_bet_in_street(history):
        actions += [Check]
        for size in bet_sizes[player]:
            amount = calc_bet(size, pot)
            if amount >= stack:
                actions += [AllIn(stack)]
            else:
                actions += [Bet(size, amount)]
    else:
        actions += [Fold, Call]
        if num_bets < raise_cap:
            raise_amount = 2.5 * last_bet_amount
            if raise_amount >= stack * 0.9:
                actions += [AllIn(stack)]
            else:
                actions += [Raise(raise_amount)]
        if spr_after_call <= 0.5:
            actions += [AllIn(stack)]

    for action in deduplicate(actions):
        child = new_node()
        node.add_child(action, child)
        build_tree(child, config, history + [action], ..., new_spr)
```

### 1.4 オールイン検出ロジック

```rust
// SPR ベース検出
let spr_after_call = (stack - call_amount) / (pot + call_amount * 2);
let is_near_allin = spr_after_call <= 0.5;

// 固定閾値検出 (postflop-solver の add_allin_threshold 相当)
let allin_threshold = 0.1;  // ベットサイズがポットの 10% 以内に残額が収まる場合
let force_allin = (bet_amount as f64 / stack as f64) >= (1.0 - allin_threshold);
```

### 1.5 Rust の `enum Action` 定義案

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Fold,
    Check,
    Call,
    Bet(BetSize),
    Raise(i32),
    AllIn(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BetSize {
    Bet33, Bet75, Bet150,
}

impl BetSize {
    pub fn to_amount(self, pot: i32) -> i32 {
        match self {
            BetSize::Bet33  => (pot as f64 * 0.33).round() as i32,
            BetSize::Bet75  => (pot as f64 * 0.75).round() as i32,
            BetSize::Bet150 => (pot as f64 * 1.50).round() as i32,
        }
    }
}
```

## セクション 2: レンジパーサ

### 2.1 入力フォーマット

equilab 互換の文字列。例: `"AKs,QQ-77,T9s+,A5s-A2s,AJo+"`

| パターン | 意味 | 例 |
|---|---|---|
| `AA` | ペア (両スート) | 6 combos |
| `AKs` | スーテッド | 4 combos |
| `AKo` | オフスーツ | 12 combos |
| `AK` | スーテッド+オフスーツ | 16 combos |
| `QQ+` | QQ 以上のペア | 18 combos |
| `QQ-77` | 77 から QQ の範囲 | 24 combos |
| `T9s+` | T9s 以上のスーテッド | |
| `A5s-A2s` | A5s から A2s 範囲 | 16 combos |

### 2.2 内部表現

```rust
pub struct Range {
    /// combos[i]: i 番目の hand combo がレンジに含まれるか
    /// index = higher_card * (higher_card - 1) / 2 + lower_card  (higher > lower)
    pub combos: [bool; 1326],
    pub weights: [f32; 1326],
}

fn combo_index(c1: u8, c2: u8) -> usize {
    let (h, l) = if c1 > c2 { (c1, c2) } else { (c2, c1) };
    (h as usize) * (h as usize - 1) / 2 + (l as usize)
}
```

### 2.3 パース手順

```text
fn parse_range(input):
    tokens = input.split(',').map(str::trim)
    range = Range::empty()
    for token in tokens:
        combos = expand_token(token)?
        for combo in combos: range.set(combo_index(combo))
    return range

fn expand_token(token):
    if is_pair_token(token):  // "AA", "QQ+", "QQ-77"
        return expand_pair(token)
    if token.ends_with('s'): return expand_suited(token[..-1])
    if token.ends_with('o'): return expand_offsuit(token[..-1])
    return expand_suited(token) + expand_offsuit(token)
```

### 2.4 エッジケース

| ケース | 処理 |
|---|---|
| `"22+"` | 22..AA の全ペア |
| `"A5s-A2s"` | A5s,A4s,A3s,A2s を kicker 降順 |
| `"T9s+"` | T9s,JTs,QJs,KQs まで |
| 重複 combo | `combos[idx] = true` の上書きで無害 |
| ボード被り | `Range::remove_blockers(&board)` で事後フィルタ |
| 大文字小文字 | `to_uppercase()` で正規化 |

### 2.5 Rust 実装スケッチ

```rust
#[derive(Debug, Clone)]
pub struct Range {
    pub combos:  [bool; 1326],
    pub weights: [f32; 1326],
}

impl Range {
    pub fn empty() -> Self {
        Self { combos: [false; 1326], weights: [0.0; 1326] }
    }
    pub fn parse(s: &str) -> Result<Self, RangeParseError> { /* ... */ }
    pub fn remove_blockers(&mut self, board: &[Card]) { /* ... */ }
    pub fn active_combos(&self) -> impl Iterator<Item = (usize, (Card, Card))> + '_ { /* ... */ }
}

#[derive(Debug, thiserror::Error)]
pub enum RangeParseError {
    #[error("Invalid token: {0}")]
    InvalidToken(String),
    #[error("Invalid rank character: {0}")]
    InvalidRank(char),
}
```

## セクション 3: Equity API

### 3.1 `rust_poker` ラップ方針

`rust_poker::approx_equity()` はレンジ平均しか返さないため、per-hand equity を計算する 2 段階ラッパーを `eval` クレートで提供する。

### 3.2 API 設計

```rust
pub struct EquityResult {
    pub equity_a: [f64; 1326],  // range_a の combo ごと equity
    pub equity_b: [f64; 1326],
}

pub struct EquityCalc { n_threads: u8 }

impl EquityCalc {
    pub fn new(n_threads: u8) -> Self { /* ... */ }

    /// 完全列挙 (フロップ固定 → ターン+リバー全展開)
    pub fn exact(&self, a: &Range, b: &Range, board: &[Card]) -> EquityResult;

    /// モンテカルロ近似
    pub fn approx(&self, a: &Range, b: &Range, board: &[Card], stdev: f64) -> EquityResult;

    /// プリフロップ
    pub fn preflop(&self, a: &Range, b: &Range) -> EquityResult;
}
```

### 3.3 per-hand 計算の内部

```text
fn exact_per_hand(range_a, range_b, board):
    remaining_deck = deck - board_cards - range_blockers

    range_a.active_combos().par_iter().for_each(|(idx_a, combo_a)|:
        for (idx_b, combo_b) in range_b.active_combos():
            if combo_a conflicts combo_b: continue
            for runout in enumerate_runouts(remaining_deck, board.len()):
                full_board = board + runout
                score_a = evaluate(combo_a + full_board)
                score_b = evaluate(combo_b + full_board)
                update_equity(score_a, score_b, idx_a, idx_b)
    )
    normalize()
```

`rust_poker` の `evaluate()` はスレッドセーフなテーブル参照式のため `par_iter()` と相性◎。

### 3.4 パフォーマンス設計

| 手法 | 適用 | 計算量目安 |
|---|---|---|
| 完全列挙 | フロップ固定 | 1081 ランアウト × combo ペア |
| モンテカルロ | 近似が許容される時 | `stdev_target` で収束制御 |
| rayon 並列 | combo_a 外側ループ | 8 コア → 約 8 倍速 |

### 3.5 ボード有無の使い分け

```rust
// フロップ固定
let eq = EquityCalc::new(8).exact(&range_ip, &range_oop, &[Td, 9d, 6h]);
// ターン固定
let eq = EquityCalc::new(8).exact(&range_ip, &range_oop, &[Td, 9d, 6h, 2c]);
// プリフロップ (テスト用)
let eq = EquityCalc::new(8).preflop(&range_ip, &range_oop);
// 高速近似
let eq = EquityCalc::new(8).approx(&range_ip, &range_oop, &[Td, 9d, 6h], 0.005);
```

## セクション 4: CFR との統合

### 4.1 equity → payoff

```text
payoff(combo_a, history) =
    case Fold(OOP):   +pot
    case Fold(IP):    -pot
    case Showdown:    (2 * equity_a[combo_a] - 1) * pot
```

equity は CFR 開始前に 1 回だけ事前計算してキャッシュ。CFR 反復中は配列参照のみ。

### 4.2 レンジベース CFR のメモリレイアウト

```rust
pub struct NLHECFRNode {
    pub num_actions: usize,
    pub num_combos: usize,
    /// regret_sum[action_idx * num_combos + combo_idx]
    pub regret_sum: Vec<f32>,
    pub strategy_sum: Vec<f32>,
}
```

**行優先 vs 列優先**: アクション次元を外側 (`action_idx * num_combos + combo_idx`) にすることで、各アクションの全 combo regret を連続メモリで走査でき、CFR 内側ループのキャッシュヒット率が上がる。

### 4.3 ハンド戦略の保持

厳密には 169 hand class ではなく **1326 combo** を全保持 (スート別に戦略が異なる)。ブロッカー除去後のアクティブ combo 数 `M` は通常 400-900。

```rust
impl NLHECFRNode {
    /// combo_idx のアクション確率
    pub fn strategy(&self, combo_idx: usize) -> Vec<f32> {
        let n = self.num_actions; let m = self.num_combos;
        let raw: Vec<f32> = (0..n).map(|a| self.regret_sum[a * m + combo_idx].max(0.0)).collect();
        let total: f32 = raw.iter().sum();
        if total > 0.0 { raw.iter().map(|r| r / total).collect() }
        else { vec![1.0 / n as f32; n] }
    }

    /// CFR+ の regret 更新
    pub fn update_regret(&mut self, combo_idx: usize, regrets: &[f32]) {
        let m = self.num_combos;
        for (a, &r) in regrets.iter().enumerate() {
            let slot = a * m + combo_idx;
            self.regret_sum[slot] = (self.regret_sum[slot] + r).max(0.0); // CFR+
        }
    }
}
```

### 4.4 Python `CFRNode` からの拡張

| 次元 | Kuhn/Leduc 版 | NLHE 版 |
|---|---|---|
| regret_sum | `[f64; num_actions]` | `[f32; num_actions × num_combos]` |
| strategy_sum | 同上 | 同上 |
| 更新単位 | 1 infoset ずつ | 1 infoset 内の全 combo を SIMD/rayon で一括 |
| メモリ | ~数 KB / ノード | ~数十 KB / ノード |

**拡張手順**:

1. `Game` トレイトの `payoff()` を combo ごとに返す変種を NLHE 用に用意
2. `CFRTrainer::cfr()` を「combo 内側ベクトル処理」に変更
3. `infoset_key` = `(action_history, player)` のみ。ハンドはキーに含めず combo_idx で区別

```rust
pub trait NLHEGame: Send + Sync {
    fn payoffs_at_terminal(&self, history: &[Action], equity: &EquityResult, pot: i32) -> Vec<f64>;
    fn legal_actions(&self, history: &[Action]) -> Vec<Action>;
    fn current_player(&self, history: &[Action]) -> usize;
    fn is_terminal(&self, history: &[Action]) -> bool;
}
```

---

*設計書バージョン: 2026-05-16 / Phase 3 Stage 3 向け初版*
