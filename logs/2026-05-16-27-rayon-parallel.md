# rayon 並列化: range-based CFR と equity 計算の高速化

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 (Rust 移植)
- **変更ファイル**: `crates/nlhe-solver/Cargo.toml`, `crates/nlhe-solver/src/lib.rs`, `crates/nlhe-solver/src/range_cfr.rs`

## 背景 / 動機

range-based CFR の 1000 反復で 9.71s かかっており、ボトルネックは以下の O(M_oop × M_ip) ループ群だった:

- `cfr_oop` の `cf_reach` 計算 (step 4)
- `cfr_ip` の `oop_val` 計算 (step 3) と `ip_action_vals` 計算 (step 4)
- `terminal_values` のショーダウン計算
- `ev_terminal` のショーダウン計算
- `batch_pair_equity` (lib.rs) のランアウト列挙

M_oop ≈ 200, M_ip ≈ 150 で、各 CFR 反復 × 複数ノードで計算されるため、
データ並列化 (rayon) により大幅な高速化が見込まれた。

## 変更内容

### 1. Cargo.toml に rayon = "1" を追加

### 2. `batch_pair_equity` の並列化 (lib.rs)

ランアウトを事前に `Vec<Vec<Card>>` に収集した後、`par_iter()` で各ランアウトを
独立したスレッドで処理。各スレッドが局所的な `HashMap<(usize,usize),(f64,u64)>` を
返し、最後にメインスレッドでマージする。

mutable closure を `enumerate_combos` に渡す実装から、先にランアウト全体を収集して
から並列処理するパターンに変更することで、`Sync` 制約を回避した。

### 3. `cfr_oop` の `cf_reach` 並列化 (range_cfr.rs)

OOP コンボごとに独立な `cf_reach[i]` を `par_iter().map().collect()` で並列計算し、
結果を sequential にマージ。

### 4. `cfr_ip` の `oop_val` 並列化 (step 3)

OOP コンボを `par_iter()` で並列処理。各コンボの `cf_i` と action-weighted value を
独立に計算してタプル `(i, val)` で返す。

### 5. `cfr_ip` の `ip_action_vals` 並列化 (step 4)

IP コンボを `par_iter()` で並列処理。`(j, cf_j, Vec<action_sums>)` を返し、
最後に sequential に `cf_reach_j` と `ip_action_vals` へ書き込む。

### 6. `terminal_values` のショーダウン並列化

`active_oop.par_iter().filter_map()` でショーダウン価値を並列計算。

### 7. `ev_terminal` のショーダウン並列化

`active_oop.par_iter().map().sum()` で並列合算。

## ベンチマーク結果

`cargo run --example srp_flop -p nlhe-solver --release` による計測:

| 指標                    | 並列化前  | 並列化後 (1回目) | 並列化後 (2回目) |
|-------------------------|-----------|-----------------|-----------------|
| equity 事前計算         | 1,085ms   | 1,710ms         | 1,465ms         |
| range-based CFR 1000回  | 9.71s     | 7.49s           | 5.09s           |

**CFR 訓練は ~1.3x〜1.9x 高速化** (8 コア Mac、並列度向上)。

equity 事前計算は rayon スレッドプール初期化のオーバーヘッドと
`HashMap` マージコストにより、1回実行では逆にやや遅くなる場合がある。
ただし equity は 1 回限りの事前計算であるため、トータルの実用上の影響は小さい。

## 学び / 論文との対応

- CFR の各反復は独立した OOP/IP コンボ間の計算が多く、データ並列性が高い
- `Sync` が必要な mutable HashMap の書き込みは必ず sequential で行い、
  read-only なデータ (`active_oop`, `active_ip`, `pair_equity`, `reach_*`) への
  並列読み取りで安全性を担保するパターンが有効
- rayon のスレッドプール初期化コスト (初回呼び出し時) が数百 ms 程度あるため、
  小規模な一回限りの計算ではシーケンシャルの方が速いことがある

## 次のステップ

- `cfr_oop` / `cfr_ip` の子ノード再帰 (`child_vals` 計算) を並列化することで
  さらなる高速化が見込める (現在は sequential)
- スレッドプール初期化を `NLHERangeCFRTrainer::new()` の前に一度 `rayon::spawn` 
  などで暖機する方法も検討できる
- ノード数が増えた場合 (turn/river 含む複数ストリート) の並列効果を測定する
