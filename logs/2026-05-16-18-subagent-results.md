# 並列 subagent の調査・設計成果を統合

- **日付**: 2026-05-16
- **関連Phase**: Phase 2 完成 (並列調査・Phase 3 準備)
- **変更ファイル**: `docs/phase3-design.md`, `docs/investigations/cfr-plus-vs-vanilla-high-iter.md`

## 背景 / 動機

ユーザー外出中に Phase 2 拡張 (MCCFR 実装) と並行して、Sonnet 4.6 subagent を 2 つ起動して以下の独立調査を実行:

- **B**: CFR+ vs Vanilla CFR が Leduc 高反復で示す不思議な挙動の原因究明
- **C**: Phase 3 (NLHE + Rust 移植) の設計書作成

両者とも worktree 隔離で本番コードに干渉せず、結果をテキストで返す形式。

## 変更内容

### `docs/phase3-design.md` (subagent C の成果)

NLHE + Rust 移植の設計書。10 セクション構成:

1. Phase 3 のスコープ (SRP IP フロップ c-bet を出発点)
2. アクション抽象化 (Fold/Check/Call + Bet33/Bet75/Bet150 + Raise + AllIn)
3. カード抽象化 (フロップ単一は不要、ターン以降は EHS² でバケット化)
4. Rust ワークスペース構造 (solver-core / game-nlhe / eval / cli / py の 5 クレート)
5. 既存 OSS 活用 vs 自作のトレードオフ (推奨: 内部 API のみ参考に自作。AGPL を回避)
6. 移植プラン (Stage 1-4 計 7-11 週間)
7. テスト戦略 (Rust の結果が Python と一致することを保証)
8. 性能目標 (NLHE フロップ単一を M シリーズで 5 分以内)
9. 未解決の論点 (ライセンス、レンジ正規化、ターンの分岐数等)
10. 次の具体的アクション (ワークスペース作成 → Kuhn 移植 → equity 検証)

### `docs/investigations/cfr-plus-vs-vanilla-high-iter.md` (subagent B の成果)

Phase 2 Step 3 で観測された「CFR+ が Leduc 1000 反復以降 Vanilla に追い越される」現象の調査レポート。
結論: **実装は正しい**。原因は以下の組み合わせ:

a) **公平な計算量比較ではない** (最大要因): Vanilla CFR は同時更新で 1 反復 = 1 木走査、CFR+ は交互更新で 1 反復 = 2 木走査。ウォールタイム比較では両者ほぼ同等。
b) **Leduc 規模 (288 infoset) の小ささ**: Tammelin 2014 の「100-1000 倍速い」結果は HULHE スケールでの話。
c) **線形重み付き平均が早期反復で不利**: 序盤の戦略の影響が補正されにくい。

50,000 反復で再び CFR+ が Vanilla を追い越す傾向 (差が縮小) が見られた → 漸近的には CFR+ が有利。

## 学び / 論文との対応

### 並列 subagent の効果

3 トラック並列実行 (Opus メイン + Sonnet 2 つ) で:

- **時間効率**: 同じ 90 分で MCCFR 実装 + Phase 3 設計書 + CFR+ 詳細分析の 3 件を取得 (逐次なら 3 倍の時間)
- **コスト効率**: 重要度の高い実装はメインの Opus で、調査・設計は Sonnet で → Opus トークン消費を抑制
- **品質**: worktree 隔離で並列実行しても本番コードに副作用なし。結果のテキストを後で統合するだけで済む

これは大規模なプロジェクトで非常に有効な開発パターン。

### CFR+ の「追い越し」現象の解明

Phase 2 Step 3 で「テスト閾値を緩める」対応をしたが、その判断が正しかったことが本調査で裏付けられた:

- 実装は正しい
- 緩和した理由 (Leduc 規模では出にくい) は Tammelin 自身が示唆していた

ベンチマーク plot に **ウォールタイム軸** を追加することの重要性も確認できた。

### Phase 3 への準備

設計書により、Phase 3 着手時の最初の 3 ステップが明確化:

1. Rust ワークスペース作成 + `Game` トレイト設計
2. Kuhn を Rust 移植して Python 結果と数値一致を検証
3. `rust_poker` クレートで equity 計算を検証

これらは独立して進められるので、Phase 3 自体も「Kuhn 移植 + NLHE 設計 + equity 検証」を並列化できる構造になっている。

## 次のステップ

Phase 2 完成として最後の仕上げ:

- 3 アルゴリズム比較 (Vanilla / CFR+ / MCCFR) のプロット完成 → `scripts/plot_three_algorithms.py` (実装済み)
- 任意で「サンプリング vs 全列挙」の解説記事を作成
- 一旦のリポジトリの締めくくり log を作成

その後 Phase 3 着手時には `docs/phase3-design.md` を出発点に進む。
