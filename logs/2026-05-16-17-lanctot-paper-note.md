# Lanctot 2009 (MCCFR) 論文要点メモ + 用語集拡張

- **日付**: 2026-05-16
- **関連Phase**: Phase 2 拡張 (MCCFR 実装の準備)
- **変更ファイル**: `docs/papers/lanctot-2009-mccfr.md`, `docs/glossary.md`, `logs/README.md`

## 背景 / 動機

Phase 2 拡張として MCCFR (Monte Carlo CFR、Lanctot et al. 2009) を実装する前段。
3 アルゴリズム (Vanilla CFR / CFR+ / MCCFR) の比較プロットで Phase 2 をより豊かに締めくくる狙い。

## 変更内容

### `docs/papers/lanctot-2009-mccfr.md`

7 セクション:

1. **なぜ MCCFR が必要か**: Vanilla / CFR+ の限界 (HULHE 規模で破綻)
2. **4 つのバリアント**: CS / ES / OS / Average-Strategy Sampling — 本実装は ES
3. **External Sampling MCCFR の擬似コード**: 自分の行動だけ全列挙、相手 + chance はサンプル
4. **収束性**: O(1/√T) は同じ、1 反復が桁違いに速い
5. **実装上の注意点** (本プロジェクト向け):
   - CFRNode は流用可
   - chance prob 重み付け不要 (サンプル分布が確率を反映するため)
   - alternating updates は CFR+ と同じく流用
6. **ポーカープレイへの示唆**: 計算技法だが Phase 3 (NLHE) には必須
7. **次の論文**: Targeted MCCFR, Deep CFR, Player of Games

### `docs/glossary.md` の更新

§5 (アルゴリズム名) に 3 つ追加:

- **External Sampling MCCFR** — chance + 相手をサンプリング
- **Outcome Sampling MCCFR** — 全アクションをサンプリング
- **Chance Sampling MCCFR** — chance のみサンプリング

索引にも追加。

## 学び / 論文との対応

MCCFR の本質は「不偏推定でサンプリングしても理論バウンドが保たれる」こと。サンプリングが counterfactual reach の重み付けを自然に行う。

Phase 2 で見つけた「chance prob の初期 reach 注入」のような工夫が、MCCFR では原理的に不要になるのが対比として面白い。Vanilla CFR が「全 chance を等価扱いして補正で正す」のに対し、MCCFR は「サンプル分布で自然に正しい確率分布を反映する」。

## 次のステップ

`src/poker_easy_solver/algorithms/mccfr.py` で External Sampling MCCFR を実装。
