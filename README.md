# poker-easy-solver

ポーカーのGTO理論を学びながら、実戦力を高めるための学習用ソルバー。

## 目的

- 不完備情報ゲームの研究論文 (CFR, CFR+, Deep CFR 等) を読みながら、実装を通して理論を体得する
- 自分のプレイの癖をソルバー解と比較し、上達につなげる
- 最終的にはスマートフォン上で動く学習アプリとして展開する

## ロードマップ概要

| Phase | 内容 | 言語 |
|---|---|---|
| 1 | Kuhn Poker + Vanilla CFR | Python |
| 2 | Leduc Hold'em + CFR+ | Python |
| 3 | NLHE ポストフロップ単一スポット | Python → Rust 移植 |
| 4 | 学習ループ UI / モバイルアプリ | Flutter + Rust core |
| 5 | 発展 (Deep CFR, Player of Games 等) | - |

詳細は [docs/approach.md](docs/approach.md) を参照。

## 開発ログ

設計・実装の変更履歴は [logs/](logs/) に時系列で保存する。運用ルールは [CLAUDE.md](CLAUDE.md) を参照。
