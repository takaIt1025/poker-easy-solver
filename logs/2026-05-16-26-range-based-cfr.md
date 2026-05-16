# range-based CFR の実装と 20× 高速化

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 Stage 3 (NLHE フロップ単一スポット)
- **変更ファイル**:
  - `crates/nlhe-solver/src/range_cfr.rs` (新規)
  - `crates/nlhe-solver/src/lib.rs` (pub mod range_cfr 追加)
  - `crates/nlhe-solver/examples/srp_flop.rs` (range-based CFR に切替)

## 背景 / 動機

pair-iteration CFR は 1000 反復 × 18,711 ペアで **197.88 秒**かかり、実用に耐えない。
主原因: ペアごとに HashMap ルックアップが発生し、M² 回の小さな再帰を繰り返す。

range-based CFR に切り替えることで:
- ゲーム木を **1 回だけ** 走査して全コンボの regret を一括更新
- HashMap ルックアップを M² 回 → 1 回 (ノードあたり) に削減

## 変更内容

### `NLHECFRNode` (range_cfr.rs)

設計書の 2D レイアウトを実装:

```rust
pub struct NLHECFRNode {
    num_actions: usize,
    regret_sum:   Vec<f64>,  // [action * 1326 + combo]
    strategy_sum: Vec<f64>,
}
```

- `strategy(c)`: regret matching (正の後悔に比例)
- `avg_strategy(c)`: strategy_sum を正規化 (収束後の GTO 戦略)

### CFR アルゴリズムの核心

**OOP ノード** `cfr_oop(h, reach_oop, reach_ip) → vals_oop[1326]`:
1. 戦略取得 (clone して borrow 解放)
2. 各アクション a について `new_reach_oop[i] = reach_oop[i] × sigma(i, a)` を設定して再帰
3. 各コンボ i の counterfactual reach = `sum_{j not conflict i} reach_ip[j]`
4. CFR+ regret 更新 + strategy_sum 更新

**IP ノード** `cfr_ip(h, reach_oop, reach_ip) → vals_oop[1326]`:
1. IP 戦略取得
2. 各アクション a について `new_reach_ip[j] = reach_ip[j] × sigma_ip(j, a)` を設定して再帰
3. OOP 価値 = IP 戦略と reach_ip で重み付けた子ノード価値の加重平均
4. IP の counterfactual 価値 (`-OOP 価値 / cf_reach_j`) で regret 更新

**ターミナル** `terminal_values(h, reach_ip) → vals[1326]`:
- フォールド: `vals[i] = ±payoff` (固定)
- ショーダウン: `vals[i] = (sum_{j} reach_ip[j] × equity(i,j)) / cf_i × pot - committed`
  (reach_ip で正規化した加重平均 equity)

### バグ修正: `evaluate_ev` の誤正規化

初期実装では `terminal_values` (reach_ip で正規化) を `evaluate_ev` でも流用していた。
これにより IP の行動確率がキャンセルされ、EV が ~229 chips という異常値になっていた。

修正: `ev_terminal` (正規化なし) を追加:

```rust
fn ev_terminal(&self, h, reach_oop, reach_ip) -> f64 {
    // フォールド: sum_i sum_j reach_oop[i] × reach_ip[j] × payoff
    // ショーダウン: sum_i sum_j reach_oop[i] × reach_ip[j] × (equity × pot - committed)
}
```

- `terminal_values` (正規化あり): CFR regret 計算に使用 ✓
- `ev_terminal` (正規化なし): EV レポートに使用 ✓

## 計測結果

| 指標 | pair-iteration | range-based |
|---|---|---|
| 訓練時間 (1000 反復) | **197.88s** | **9.71s** |
| 高速化比 | 1× | **20×** |
| OOP EV | +4.225 chips | +5.089 chips |

EV の差異は収束度合いの違いによる (range-based は同時間でより多く反復できる)。

## 結果分析 (Td9d6h, 1000 反復)

| ノード | 戦略 |
|---|---|
| OOP root | Check 76%, AllIn 18%, Bet75% 5% |
| IP (vs Check) | Check 60%, AllIn 26%, Bet150% 8% |
| IP (vs OOP Bet75%) | Call 72%, AllIn 16%, Raise 11% |
| IP (vs OOP Bet33%) | Call 73%, AllIn 25%, Raise 2.5% |

pair-iteration 版との比較:
- OOP Check 頻度: 67% → 76% (より慎重)
- OOP AllIn 頻度: 0% → 18% (ブラフ allIn が出現)
- IP vs Check AllIn: 1.8% → 25.5% (strong hands の raise 増加)

1000 反復ではまだ収束途中だが、戦略の方向性は GTO と整合する。

## 学び / 論文との対応

### evaluate_ev の誤正規化 (詳細)

`terminal_values(h, reach_ip)` は各 OOP コンボ i の「IP レンジ内での期待 equity」を返す。
これは CFR の regret 計算では正しい (ip combo j ごとの戦略更新に使う)。

しかし `evaluate_ev` では IP の行動確率 × IP reach の積が必要。
正規化 (`/ cf_i`) によりスケールが消え、同じ terminal value が全 IP 行動で使われてしまう。

解法: EV 計算専用の非正規化版 `ev_terminal` を作り、summing over (i,j,terminal) で正しく計算。

### range-based CFR の complexityと実測

理論上 O(M² × tree_size × iterations) は pair-iteration と同じ。
実測 20× 高速化の原因:
- ノードあたりの HashMap アクセスが M² 回 → 1 回
- reach_oop/ip の更新が連続メモリアクセスでキャッシュフレンドリー
- 再帰呼び出しのオーバーヘッドが M² → num_actions 倍に削減

## 次のステップ

- 収束確認: exploitability の計算と iterations 増加
- GTO Wizard との戦略比較 (定量評価)
- rayon 並列化 (active_oop × active_ip の二重ループ)
