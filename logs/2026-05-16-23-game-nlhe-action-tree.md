# game-nlhe クレート: アクション抽象化とゲーム木構築

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 Stage 3 (NLHE フロップ単一スポット)
- **変更ファイル**:
  - `crates/game-nlhe/Cargo.toml` (新規)
  - `crates/game-nlhe/src/lib.rs` (新規)

## 背景 / 動機

`eval` クレート完成後、NLHE ポストフロップ CFR の本体となるゲーム木を実装する段階。
`docs/phase3-detailed-design.md` セクション 1 (アクション抽象化) の仕様に沿って
`game-nlhe` クレートを新設し、ゲーム木の骨格を完成させる。

## 変更内容

### `BetSize` enum

ポット比ベットサイズを 3 種類定義:

| バリアント | ポット比 | 対象 |
|---|---|---|
| `Pot33` | 33% | IP / OOP |
| `Pot75` | 75% | IP / OOP |
| `Pot150` | 150% | IP のみ |

`to_amount(pot)` で四捨五入した絶対額を返す。

### `Action` enum

```rust
pub enum Action { Fold, Check, Call, Bet(BetSize), Raise, AllIn }
```

- `Raise`: 直前ベット額の 2.5 倍を合計コミット額として設定 (amounts ではなく比率で定義し、ヒストリをキャッシュキーとして使いやすくした)
- `AllIn`: 残スタック全額。ベット / レイズ / コールを兼ねる (effective_stack ≤ 相手コミット額ならターミナル)

### `GameConfig`

```rust
pub struct GameConfig {
    pub starting_pot: i32,
    pub effective_stack: i32,
    pub raise_cap: u32,          // Raise の上限 (デフォルト 1)
    pub ip_bet_sizes: Vec<BetSize>,
    pub oop_bet_sizes: Vec<BetSize>,
}
```

デフォルト: starting_pot=10, effective_stack=95, raise_cap=1。
IP は Pot33/Pot75/Pot150、OOP は Pot33/Pot75 (木の深さ抑制のため)。

### `PostflopGame::compute_state`

ヒストリを 1 アクションずつ処理してゲーム状態を計算するピュア関数:

- `committed[0/1]`: 当ストリートの累計投入額
- ターミナル判定: Fold / Call / Check-Check / AllIn-as-call
- `num_raises`: Raise (および AllIn をレイズとして使う場合) のカウント → `raise_cap` と比較

`Raise` アクションの実装詳細:
- `new_total = (last_bet_amount * 2.5).round()`
- `committed[player] = new_total` (絶対値で設定、コール分を含む)

### `PostflopGame::legal_actions`

| 状況 | 提供するアクション |
|---|---|
| ベットなし | Check, Bet*(プレイヤー別), AllIn |
| ベットあり (コール可) | Fold, Call, Raise+AllIn (上限未満), AllIn のみ (上限到達) |
| ベットあり (コール=全額) | Fold, AllIn (コール相当) |

### `payoff_oop`

```
fold_player=OOP  → -committed[0]
fold_player=IP   → pot - committed[0]  (= starting_pot + committed[1])
showdown         → equity * pot - committed[0]
```

### テスト (26 件)

| カテゴリ | 件数 |
|---|---|
| ターミナル判定 | 6 |
| ポット計算 | 5 |
| 合法アクション | 7 |
| 利得計算 | 5 |
| AllIn シナリオ | 2 |
| raise_cap > 1 | 1 |

## 学び / 論文との対応

### `Raise` を額ではなくアクション種で表現

設計書案では `Raise(i32)` (額込み) だったが、fixed config なら
「ヒストリ → 状態計算 → 額決定」ができるため、アクションをシンプルな enum にした。
CFR の infoset キーは `history` 文字列になるため、額が変動しないこの設計は
キー衝突を避けるうえでも適切。

### AllIn の二重役割

`AllIn` は「ベット」「レイズ」「コール (スタック不足時)」の 3 役を担う。
ターミナル判定は `effective_stack <= committed[opp]` で自然に処理される。
postflop-solver の `add_allin_threshold` に相当するシンプルな実装。

### ポットオッズとレイズサイズ

`last_bet_amount × 2.5` は設計書の選択値。例:
- OOP が 33% ベット (3 chips)
- IP レイズ: 3 × 2.5 = 7.5 → 8 chips (IP 合計コミット)
- OOP がコールで済む残額: 5 chips、ポット = 26

IP レイズ後ポットオッズ = 5:21 ≈ 1:4.2 → コールには 19% のエクイティが必要。
実際の NLHE (Btn vs BB SRP) では妥当な値。

## 次のステップ

Phase 3 Stage 3 残り作業:

1. **レンジベース CFR の実装** (`solver-core` の拡張)
   - `NLHECFRNode`: `regret_sum[action × combo]` の 2D 配列
   - `game-nlhe` + `eval` を組み合わせた CFR ループ
2. **SRP フロップ c-bet スポットを解く**
   - BTN open vs BB call、フロップ `Td9d6h` を例に
   - OOP c-bet レンジ / IP 戦略を収束させる
3. **既存ソルバーとの比較** (PioSolver / GTO Wizard)
