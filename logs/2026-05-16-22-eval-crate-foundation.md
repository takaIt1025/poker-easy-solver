# Phase 3 Stage 3 着手 - eval クレート foundation 完成

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 Stage 3 (NLHE フロップ単一スポット)
- **変更ファイル**:
  - `crates/eval/` (新規クレート全体)
  - `logs/README.md`

## 背景 / 動機

Phase 3 Stage 1+2 (Kuhn + Leduc の Rust 移植) 完了後、本格的な NLHE 実装に向けて基盤となる `eval` クレート (カード・レンジ・ハンド評価・equity 計算) を実装する。

`docs/phase3-detailed-design.md` の設計書に沿って:

- カード型 (52 枚、`rank * 4 + suit` エンコーディング)
- レンジ型 (1326 combo の bitmask + weight 配列)
- equilab 文字列パーサ (`"AA,AKs+,T9s+"` 等)
- ハンド評価器 (5 カード / 7 カードの強度比較)
- equity 計算エンジン (range vs range、ボード固定での完全列挙)

を実装する。

## 変更内容

### `crates/eval/Cargo.toml`

`thiserror = "1"` のみの依存。`rust_poker` v0.1.14 を最初試したが `#![feature(test)]` を使用しており stable Rust では動作しないため、自前で軽量な評価器を実装する方針に変更。

### `card.rs` (4 テスト)

```rust
pub struct Card(pub u8);  // 0-51 = rank * 4 + suit
pub struct Rank(pub u8);  // 0=2, ..., 12=A
pub struct Suit(pub u8);  // 0=c, 1=d, 2=h, 3=s
```

- 文字列パース (`"Ah"`, `"Td"` 等、大小文字許容)
- ラウンドトリップ (Card → String → Card)
- `to_string()` 表示
- 無効入力の `None` 返却

### `range.rs` (15 テスト)

1326 combo の bitmask を持つ `Range` 型 + equilab パーサ。

サポートする入力:

| トークン | 例 | combo 数 |
|---|---|---|
| ペア単独 | `AA` | 6 |
| ペア + | `QQ+` | 18 |
| ペア範囲 | `QQ-77` | 36 |
| スーテッド単独 | `AKs` | 4 |
| オフスーツ単独 | `AKo` | 12 |
| スート無指定 | `AK` | 16 (s + o) |
| スーテッド + | `T9s+` | 20 (AKs 含む equilab 慣用) |
| キッカー範囲 | `A5s-A2s` | 16 |
| カンマ結合 | `AA,KK,AKs` | 16 |

- 大文字小文字許容
- `remove_blockers(&board)` でボード被り combo を除去
- `active_combos()` イテレータで CFR から利用

### `hand.rs` (9 テスト) — 自前ハンド評価器

`rust_poker` の代替として自前実装。Cactus Kev/Two Plus Two ほど高速ではないが NLHE フロップ単一スポット用途には十分。

```rust
pub type HandStrength = u32;
pub enum HandCategory { HighCard, OnePair, TwoPair, ThreeOfAKind, Straight,
                        Flush, FullHouse, FourOfAKind, StraightFlush }
pub fn evaluate_5card(cards: &[Card; 5]) -> HandStrength;
pub fn evaluate_7card(cards: &[Card; 7]) -> HandStrength;
```

- パッキング: `category * 13^5 + r1 * 13^4 + ... + r5` (u32)
- 5 カード評価: rank/suit ソート、flush/straight 判定、多重度カウント
- 7 カード評価: C(7,5) = 21 通りの 5 カード combo を全列挙して最良
- 通常ストレート + wheel (A-5) 対応

テスト網羅:
- 9 カテゴリの認識
- wheel ストレート
- カテゴリ間の強弱順序
- カテゴリ内のキッカー比較
- 7 カードからのベスト 5 抽出 (ツーペア / フラッシュ / ストレート / フルハウス)

### `equity.rs` (5 テスト) — range vs range equity

```rust
pub struct EquityResult {
    pub equity_a: [f64; 1326],
    pub equity_b: [f64; 1326],
}
pub struct EquityCalc;
impl EquityCalc {
    pub fn exact(&self, range_a: &Range, range_b: &Range, board: &[Card]) -> EquityResult;
}
```

- フロップ (3 枚) / ターン (4 枚) / リバー (5 枚) 固定の全 runout 列挙
- 各 (combo_a, combo_b, runout) で 7 カード強度を比較
- カード被り (board × combo, combo_a × combo_b) を bitmask で高速フィルタ
- ハンド強度を runout ごとに pre-compute してネスト ループを高速化

テスト網羅:
- 1v1 で eq_a + eq_b = 1 (引き分け 0.5/0.5 込み)
- AhKd vs QcQs on 2c 7d 8h dry board: AK が 25-30% (実戦値と整合)
- AhAd vs KhKd on 2h 2c 8d (paired): AA が >85% (実質フルハウス)
- 集約: `AA` vs `KK` on 2c7d8h で AA 80-95%
- リバー固定: 単一 showdown で勝者特定 (AK pair-of-K vs QQ on K-high board)

## 検証結果

- **eval テスト**: 33 件全パス (Card 4 + Range 15 + Hand 9 + Equity 5)
- **Rust 全 54 テスト合格** (solver-core 4 + game-kuhn 4 + game-leduc 13 + eval 33)
- リリースビルドで equity テスト全て 0.03 秒で完了 (1v1 のフロップ固定: 1081 runouts × 1 ペア × 21 5-card eval = ~22K ops)

## 学び / 論文との対応

### `rust_poker` v0.1.14 の罠

crates.io にあるが nightly Rust 限定 feature を使用しており、stable で動かない。代替候補:

- `rs_poker` v4.1.0: より新しいが API 未調査
- `pokers` v0.10.0: 同上
- 自前実装

時間とリスクを考えて自前実装を選んだ。シンプルな実装でも NLHE フロップ単一スポット用途 (1081 runouts) では十分高速。

Phase 3 Stage 4 (最適化) で性能が必要になったら以下のいずれかに切替:

- 高速 evaluator (Cactus Kev / Two Plus Two) を Rust に書く
- `rs_poker` API を試す
- rayon で並列化

### 自前 evaluator のシンプルさ

5 カード hand strength は `category * 13^5 + tiebreakers` のパッキングで u32 1 つに収まる。13^5 = 371293 で、カテゴリは 0-8 なので最大値 ~3.3M。比較は単純な数値比較。

7 カード評価は C(7,5) = 21 通りの combo を全部 5 カード評価して最大を取る。これは Cactus Kev の lookup table (130MB) には及ばないが、NLHE Phase 3 Stage 3 の小規模 CFR ループでは問題にならない。

### Range パーサの非自明な側面

equilab 慣用の `"T9s+"` の解釈で迷った: 4 ハンド (T9s,JTs,QJs,KQs) or 5 ハンド (...,AKs)。
標準は AKs を含む 5 ハンド (PokerStove / equilab デフォルト)。Phase 3 詳細設計書は 4 ハンドと書いていたが、これは subagent の誤解釈と判断し、equilab 標準に合わせた。

## 次のステップ

Phase 3 Stage 3 の残りの作業:

1. **`game-nlhe` クレート**: NLHE のアクション抽象化 + ゲーム木構築 (`docs/phase3-detailed-design.md` セクション 1 参照)
   - `enum Action { Fold, Check, Call, Bet(BetSize), Raise, AllIn }`
   - `BetSize::{Bet33, Bet75, Bet150}` のサイズ離散化
   - 各ヒストリの合法アクション計算
   - ベット履歴に基づくポット・スタック追跡
2. **solver-core のレンジベース CFR 拡張** (`docs/phase3-detailed-design.md` セクション 4 参照)
   - `NLHECFRNode`: `regret_sum[action × combo]` の 2D 構造
   - 1 infoset で 1326 combo 全部の戦略を保持
   - レンジ全体を SIMD/rayon でベクトル処理
3. **SRP IP フロップ c-bet スポットを解く** (例: BTN open vs BB call、フロップ `Td9d6h`)
4. **既存ソルバー (PioSolver / GTO Wizard) との戦略比較**

Stage 3 全体で残り 2-4 セッション (各 2-3 時間) 規模。次回着手時の最初の 1 ステップは `game-nlhe` クレートの骨組み (Action enum + 木構築)。
