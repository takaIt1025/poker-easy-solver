# NLHE フロップで DCFR と CFR+ の収束を比較

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 Stage 4 (最適化・新アルゴリズム)
- **変更ファイル**:
  - `crates/nlhe-solver/src/range_dcfr.rs` (新規)
  - `crates/nlhe-solver/examples/compare_cfr_dcfr_nlhe.rs` (新規)
  - `crates/nlhe-solver/tests/dcfr_nlhe_integration.rs` (新規)
  - `artifacts/compare_nlhe_dcfr.csv` (新規)

## 背景 / 動機

log 35 で Leduc 上の DCFR(α=1.5, β=1, γ=2) が exploitability 0.019 と CFR+
(0.029)・Vanilla CFR (0.024) を上回ったため、NLHE フロップでも同様の改善が
得られるかを確認したい。`NLHERangeCFRTrainer` (CFR+) を破壊せずに比較できる
よう、並行する DCFR 版トレーナーを新規追加する方針。

## 変更内容

### 1. `range_dcfr.rs` を新規追加

`NLHERangeDCFRTrainer` は構造体フィールド・アクション伝搬・reach 計算は
`NLHERangeCFRTrainer` と同一で、差分は以下のみ:

- `regret_sum` 更新: CFR+ の `max(0, R + regret)` を、論文 DCFR の
  「既存値の符号で `t^α/(t^α+1)` または `t^β/(t^β+1)` を掛けてから +regret」に
  置換 (クリップなし)。
- `strategy_sum` 更新: CFR+ の `S += reach * sigma` を、
  `S = S * ((t-1)/t)^γ + reach * sigma` に置換。
- 累積反復カウンタ `iteration: usize` を構造体に持たせ、`train(n)` 呼び出しの
  たびに `iteration += 1` しながら走査。log 35 で見つかった「chunk 呼び出しで
  t がリセットされる」バグを構造上回避。
- 既存ファイルを触らない制約のため、ノード型 `NLHEDCFRNode` と
  `exploitability()` 関数 (BR DP) は本モジュール内に再定義した。

### 2. `examples/compare_cfr_dcfr_nlhe.rs` 新規

ボード Td9d6h, raise_cap=1, BB vs BTN の標準的なレンジで CFR+ / DCFR(1.5, 1, 2)
を各 1000 反復まで学習、チェックポイント [100, 200, 500, 1000] で
exploitability を計測して CSV/標準出力に出力。

### 3. `tests/dcfr_nlhe_integration.rs` 新規

- DCFR トレーナーが train(500) でパニックしない
- 500 反復後の exploitability が一様ランダムより小さい (20.86 → 0.50)
- chunk (train(100) ×5) と 単発 (train(500)) で exploitability が一致
  (両者 0.4960 と完全一致 → iteration カウンタが正しく累積される)

## 結果サマリー

```
=== CFR+ vs DCFR 比較 — ボード Td9d6h, raise_cap=1 ===
  iter            CFR+   DCFR(1.5,1,2)  ratio
   100         3.56363         3.33666   0.936
   200         3.11502         3.03523   0.974
   500         2.76302         2.75945   0.999
  1000         2.59942         2.98875   1.150
```

## 学び / 論文との対応

- **早期は DCFR がわずかに勝つ** (100 iter で 6% 改善)。Leduc と同様、序盤の
  正後悔 discount が学習スピードに効く。
- **500 iter 付近で交差**: CFR+ と DCFR がほぼ同等 (差 0.13%)。
- **1000 iter で DCFR が悪化** (CFR+ より 15% 高い exploitability)。Leduc では
  2000 反復まで DCFR の優位が続いたが、NLHE では 500 iter 以降に DCFR の
  exploitability が **増加** している。β=1 のソフト discount が NLHE 規模
  (1326 combo × 多数の infoset) では `strategy_sum` の `((t-1)/t)^γ` 重みが
  古い良い平均を捨てすぎ、平均戦略が振動している可能性が高い。
- **Leduc との違い**: Leduc は infoset 数が 12 程度で全部に確実に hit するが、
  NLHE は infoset 数が桁違いに多く、訪問頻度がばらつく → 平均戦略の discount
  が低頻度ノードで悪さをする、という説明と整合する。

## 既知の制限 / 次のアクション

- NLHE では DCFR(1.5, 1, 2) は **1000 iter 規模では CFR+ より悪い**。
  そのまま「メインで CFR+ を置き換える」のは推奨しない。
- 試す価値のあるパラメタ:
  - γ=1 にして平均戦略の discount を緩める (低頻度 infoset 保護)
  - β=0 + beta_clip_at_zero で負後悔を即時クリップ (CFR+ 寄せ)
  - α を小さく (1.0 など) して正後悔の discount も緩める
- もしくは「最初の N iter は DCFR で warm start → 以降は CFR+」のハイブリッド。

## メインで lib.rs に追加すべき行

`crates/nlhe-solver/src/lib.rs` の `pub mod range_cfr;` の直下に:

```rust
pub mod range_dcfr;
```

を 1 行追加すれば example / test が外部から参照可能になる。本コミットでは
タスク方針に従い lib.rs は元の状態に戻してある (チューニング完了後に
本格採用するか判断する段で改めて統合する想定)。

## 次のステップ

1. β / γ を NLHE 上で再探索 (上記候補パラメタを compare_cfr_dcfr_nlhe.rs に
   追加して CSV で比較)
2. 反復数 2000〜5000 で DCFR の exploitability が再度下がるか確認 (発散か
   一時的振動かの切り分け)
3. lib.rs 統合の判断は β/γ 探索後
