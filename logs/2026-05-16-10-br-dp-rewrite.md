# Best Response を情報集合 DP に書き換え

- **日付**: 2026-05-16
- **関連Phase**: Phase 2 準備 (スケーラビリティ確保)
- **変更ファイル**: `src/poker_easy_solver/algorithms/evaluation.py`, `tests/test_kuhn_exploitability.py`

## 背景 / 動機

Phase 1 で実装した `best_response_value` は br_player の決定論的戦略を **全列挙** (Kuhn は 2^6 = 64 通り) する素朴な実装だった。Kuhn では十分高速だが Leduc では情報集合が数十〜数百に増え、2^n が破綻する。

Phase 2 で Leduc を解く前に、線形オーダーの **情報集合 DP** に置き換える必要があった。

## 変更内容

### アルゴリズム (3 フェーズ)

**Phase 1: 収集**
- 全配牌から再帰的に降りる
- br_player の全情報集合を `info_set_states[key] = [(state, history, opp_reach), ...]` として記録
- `opp_reach` は相手 + チャンスの到達確率の累積。br_player の行動では更新しない (counterfactual)

**Phase 2: DP**
- 情報集合を **深さ降順** にソート
- 各情報集合 `I` について、各行動 `a` の q 値を計算:

  ```
  q(I, a) = Σ_{(state, history, opp_reach) ∈ I} opp_reach × value(state, history + a)
  ```

  ここで `value(...)` は子部分木の評価で、より深い br_action は既に確定済み (深さ降順なので)
- `br_action[I] = argmax_a q(I, a)`

**Phase 3: 評価**
- 全 br_action が確定したので、全配牌について `value(state, "")` を計算してチャンス確率で重み付け

### 計算量

旧実装: O(|A|^n × |tree|) (n = br_player の情報集合数)
新実装: O(|infosets| × |states_per_infoset| × |A| × |tree|)

Kuhn では:
- 旧: 64 × ~30 = 1920 操作
- 新: 6 × 2 × 2 × ~30 = 720 操作

実用上はどちらも一瞬。本質は **n に対する指数 vs 多項式** の差。Leduc (n ≈ 数百) では旧版が即破綻するのに対し新版は数秒で済む。

### 注意点 (実装の正しさを保つ要件)

「深さ降順に処理」が DP 成立の鍵。情報集合 I (深さ d) を処理するときに必要なのは、**I・a から到達可能な br_player のより深い情報集合の br_action がすでに確定していること**。
深さの定義: 履歴の長さ。`infoset_key = "<card>:<history>"` の history 部分の長さ。

### テスト

`tests/test_kuhn_exploitability.py` に追加:

- `test_dp_br_matches_brute_force[0]` / `[1]`: DP 版が 2^n 全列挙の結果と完全一致 (絶対誤差 < 1e-9)
- ✅ 両プレイヤーで一致

旧 brute force 実装は `_best_response_value_brute_force` として残し、テスト相互検証専用とした。

### 全テスト結果

`pytest -q` 62 件全パス (内訳: Kuhn 41 + CFR 14 + Exploitability 7)。

## 学び / 論文との対応

### 情報集合 DP の本質

不完備情報ゲームの BR 計算は、完備情報ゲームの「minimax + 各ノードで argmax」とは決定的に違う。
**同じ情報集合に属する複数の状態 (相手のカード違い等) を1つにまとめて、相手の到達確率重み付けで q 値を計算してから argmax** を取る必要がある。

これは Zinkevich 2007 の CFR でも同じ原理 (反実仮想値の計算) が現れる。CFR の各イテレーションで全情報集合の regret を計算するのと、BR で q 値を計算するのは、構造的に類似した処理。

### スケーラビリティの本質

br_player の戦略は「情報集合ごとに行動を1つ選ぶ」決定論的なものでよい (最大化問題は純粋戦略で達成される)。情報集合数 n に対して 2^n 通りあるが、各情報集合の選択は **独立に決定可能** なので、各情報集合での argmax を独立に行えば十分。これが DP で線形に落とせる理由。

## 次のステップ

Phase 2 本体に進む:

1. **Leduc Hold'em のルール調査** とゲームインターフェイスの設計 (内部チャンスノード = 公開カードを含むため、Kuhn のインターフェイス拡張が必要)
2. **Tammelin (2014) CFR+ 論文** の要点メモを `docs/papers/tammelin-2014-cfrplus.md` に作成
3. **`games/leduc.py`** 実装
4. **CFR+ 実装** (`algorithms/cfr_plus.py` または `cfr.py` 内のオプション)
5. **CFR vs CFR+ 収束比較プロット**
