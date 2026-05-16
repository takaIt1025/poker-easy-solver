# 開発ログ

設計・実装の変更ごとに、その意図と学びを残すディレクトリ。

運用ルール (ファイル命名、テンプレート、書くタイミング) は [../CLAUDE.md](../CLAUDE.md) を参照。

## 一覧

時系列順 (新しい順):

- [2026-05-16-22-eval-crate-foundation.md](2026-05-16-22-eval-crate-foundation.md) — eval クレート (Card / Range / Hand 評価 / Equity 計算) で Phase 3 Stage 3 着手、33 テスト全パス
- [2026-05-16-21-phase3-stage-1-and-2.md](2026-05-16-21-phase3-stage-1-and-2.md) — Phase 3 Stage 1+2 完了 (Kuhn + Leduc の Rust 移植、21 テスト全パス)
- [2026-05-16-20-sampling-article-and-wrap-up.md](2026-05-16-20-sampling-article-and-wrap-up.md) — サンプリング解説記事 + Phase 2 拡張完成総括
- [2026-05-16-19-three-algorithms-plot.md](2026-05-16-19-three-algorithms-plot.md) — Vanilla / CFR+ / MCCFR の 3 アルゴリズム比較プロット
- [2026-05-16-18-subagent-results.md](2026-05-16-18-subagent-results.md) — 並列 subagent (Phase 3 設計 + CFR+ 調査) の成果統合
- [2026-05-16-17-lanctot-paper-note.md](2026-05-16-17-lanctot-paper-note.md) — Lanctot 2009 (MCCFR) 論文要点メモ追加、用語集も拡張
- [2026-05-16-16-leduc-article.md](2026-05-16-16-leduc-article.md) — Leduc 均衡戦略の解説記事 (Phase 2 の言語化アウトプット)
- [2026-05-16-15-cfr-chance-prob-bug-fix-and-comparison-plot.md](2026-05-16-15-cfr-chance-prob-bug-fix-and-comparison-plot.md) — chance prob 重み付けバグ修正 + Leduc 収束プロット
- [2026-05-16-14-cfr-plus.md](2026-05-16-14-cfr-plus.md) — CFR+ (Regret Matching+ / 交互更新 / 線形重み付き平均) を実装
- [2026-05-16-13-cfr-variable-actions.md](2026-05-16-13-cfr-variable-actions.md) — CFR を可変アクション数に対応させて Leduc で動作確認
- [2026-05-16-12-leduc-game.md](2026-05-16-12-leduc-game.md) — Leduc Hold'em ゲームモジュールの実装とテスト
- [2026-05-16-11-cfrplus-paper-note.md](2026-05-16-11-cfrplus-paper-note.md) — Tammelin 2014 (CFR+) 論文要点メモと用語集追加
- [2026-05-16-10-br-dp-rewrite.md](2026-05-16-10-br-dp-rewrite.md) — Best Response を情報集合 DP に書き換え (Leduc スケーラビリティ準備)
- [2026-05-16-09-kuhn-article.md](2026-05-16-09-kuhn-article.md) — Kuhn 均衡戦略の解説記事を docs/articles/ に作成
- [2026-05-16-08-exploitability-convergence-plot.md](2026-05-16-08-exploitability-convergence-plot.md) — Best Response / Exploitability 実装と CFR 収束プロット
- [2026-05-16-07-vanilla-cfr.md](2026-05-16-07-vanilla-cfr.md) — Vanilla CFR 実装と Kuhn Poker の均衡収束
- [2026-05-16-06-glossary.md](2026-05-16-06-glossary.md) — 用語集 (glossary.md) の追加と運用ルール策定
- [2026-05-16-05-kuhn-game.md](2026-05-16-05-kuhn-game.md) — Kuhn Poker ゲーム木の実装とテスト
- [2026-05-16-04-zinkevich-paper-note.md](2026-05-16-04-zinkevich-paper-note.md) — Zinkevich 2007 (CFR原論文) の要点メモを追加
- [2026-05-16-03-commit-language-jp.md](2026-05-16-03-commit-language-jp.md) — コミット/プッシュ言語規約を日本語に変更
- [2026-05-16-02-python-skeleton.md](2026-05-16-02-python-skeleton.md) — Python パッケージスケルトン (pyproject, src layout, dev deps)
- [2026-05-16-01-initial-setup.md](2026-05-16-01-initial-setup.md) — 初期ドキュメント整備とログ運用開始
