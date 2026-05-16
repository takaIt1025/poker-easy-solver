# Discounted CFR (DCFR) 実装と Leduc での収束性能の乖離

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 Stage 4 (最適化・新アルゴリズム)
- **変更ファイル**:
  - `crates/solver-core/src/trainer_dcfr.rs` (新規)
  - `crates/solver-core/src/lib.rs` (`pub mod trainer_dcfr` 等を追加)
  - `crates/game-kuhn/tests/dcfr_integration.rs` (新規)
  - `crates/game-leduc/tests/dcfr_integration.rs` (新規)
  - `crates/game-leduc/examples/compare_dcfr.rs` (新規 — 3 アルゴリズム比較)

## 背景 / 動機

Phase 3 Stage 3 (NLHE フロップ単一スポット) はほぼ完成したので、Stage 4 として
**Discounted CFR (Brown & Sandholm 2019)** を追加し、Vanilla CFR / CFR+ と
exploitability ベースで収束速度を比較したかった。

論文では DCFR(α=1.5, β=0, γ=2) が CFR+ より高速に収束すると主張されている。

## 変更内容

### DCFRTrainer の実装方針

`CFRPlusTrainer` をテンプレートに新規ファイルを作成。差分:

1. **後悔の discount**: 各反復 t で、更新前の累積後悔の符号に応じて係数を切り替え:
   - 正なら `t^α / (t^α + 1)` を掛ける
   - 負なら `t^β / (t^β + 1)` を掛ける
   - その後 今回の counterfactual regret `δ` を加算 (CFR+ のようにクリップしない)
2. **平均戦略の重み**: 既存の `strategy_sum` に `((t-1)/t)^γ` を掛けてから今回の寄与を加算
   (論文 Algorithm 1 の "古い寄与を徐々に減衰" 解釈)
3. **交互更新**: CFR+ と同じ `training_player` 切替を使った (両プレイヤー同時更新と
   交互更新どちらが論文標準か不明だが、CFR+ パターンを踏襲)

### API

`CFRPlusTrainer` と同型:
- `DCFRTrainer::new(game)` で標準パラメタ (1.5, 0, 2)
- `DCFRTrainer::with_params(game, alpha, beta, gamma)` でカスタム
- `train(iterations)`, `expected_value()`, `pub game`, `pub nodes`

## 検証結果 (期待 vs 実際)

### Kuhn / Leduc の EV テスト → 期待通り

- Kuhn (1000 反復): P0 EV = -0.05582 (target -1/18 ≈ -0.05556、誤差 0.0003) ✅
- Leduc (1000 反復): P0 EV = -0.08843 (target -0.086、誤差 0.0024) ✅

### Leduc での exploitability 比較 (2000 反復) → **想定外**

`crates/game-leduc/examples/compare_dcfr.rs` で 3 アルゴリズム比較:

| アルゴリズム | 最終 exploitability | wall-clock |
|---|---|---|
| Vanilla CFR | **0.02387** | 0.6s |
| CFR+        | **0.03243** | 0.9s |
| DCFR        | **0.15757** | 0.9s |

論文の主張と逆に、**DCFR は Vanilla CFR の 6.6 倍も exploitability が高い**。

### 平均戦略式を ((t-1)/t)^γ ベースに修正したが改善は限定的

最初は新規寄与に `(t/(t+1))^γ` を掛ける実装にしていたが、論文 Algorithm 1 を再読し
「既存累積に `((t-1)/t)^γ` を掛けてから新規寄与を加算」する形に修正。

- 修正前: DCFR exploitability = 0.22288
- 修正後: DCFR exploitability = 0.15757

改善はしたが依然 CFR+ / Vanilla CFR より大幅に悪い。

## 学び / 論文との対応

### なぜ DCFR が論文主張ほど良くならないか (仮説)

3 つの候補:

1. **β=0 の素直な実装は CFR+ と等価ではない**
   - β=0 のとき係数 `t^β / (t^β + 1) = 1 / 2`
   - つまり「負後悔を毎回半減」する挙動 (CFR+ の「即座に 0」とは異なる)
   - 負後悔が滞留して RM の挙動を歪める可能性

2. **交互更新の借用が論文の同時更新と非整合**
   - 論文 Algorithm 1 は両プレイヤーを 1 反復内で更新
   - 本実装は CFR+ パターンを踏襲し交互更新
   - DCFR の discount は反復 t に依存するので、交互更新で 1 反復に 2 回更新する
     と discount が二重に効く

3. **Leduc 規模では DCFR の利点が出にくい**
   - 論文の主実験は HUNL (極大規模) で行われている
   - 288 infoset しかない Leduc では Vanilla CFR が既に十分良く、
     DCFR の差別化要因 (悪い行動の discount) が活きない

### この発見の意味

**EV テストだけでは戦略品質を検証できない** という Phase 3 Stage 3 でも見えていた
教訓の追加証拠。Kuhn では EV -0.0558 と理論値にぴたりだが、exploitability で
測ると CFR+ より明らかに悪い。`expected_value` は平均戦略下のチャンス込み P0 利得を
返すだけで、その平均戦略がナッシュ均衡から「どれだけ exploitable か」は別物。

### 実戦への示唆

DCFR の論文を読むときは、収束速度の主張を鵜呑みにせず「どのゲーム規模で、どの
パラメタ設定で、どの BR 指標で」を確認する必要がある。研究論文の数字は実装と
チューニング込みなので、移植では再現できないことが普通にある。

## 次のステップ

DCFR チューニング (Phase 3 Stage 4 の継続課題):

- [ ] β=0 を「即座に 0」にする実装と論文式の比較
- [ ] 同時更新版 DCFR を実装し交互更新版と比較
- [ ] α, β, γ をグリッド探索 (Kuhn / Leduc 両方で)
- [ ] CFR+ 推奨パラメタ (1, 0, 2) や DCFR (1.5, 0, 2) 以外の組合せも試す
- [ ] HUNL 規模に近い NLHE フロップ単一スポットでも比較

ただし、これは「アルゴリズム研究」の領域に踏み込むので、学習プロジェクトとしては
**現状の発見 (論文と乖離) を記録するだけで十分**。Stage 4 の優先度を再考した方が
良いかもしれない (シリアライズ層への移行が現実的)。

## 補足: 実装過程で気づいた共通教訓

EV と exploitability の両方を見ないと、アルゴリズム実装の品質は判定できない。
今後 CFR 系を実装するときの統合テストには **必ず exploitability の検証** を含めるべき。
本実装の DCFR 統合テストは EV 検証だけだったため、平均戦略が均衡から遠い問題を
取り逃がしていた。
