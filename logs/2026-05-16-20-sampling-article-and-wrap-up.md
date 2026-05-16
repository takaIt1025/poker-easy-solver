# Phase 2 拡張完了 — サンプリング解説記事 + プロジェクト総括

- **日付**: 2026-05-16
- **関連Phase**: Phase 2 拡張完成
- **変更ファイル**: `docs/articles/sampling-vs-full-traversal.md`

## 背景 / 動機

外出中の並列タスクで Phase 2 を更に拡張:

- **A (Opus)**: MCCFR 実装 + 3 アルゴリズム比較
- **B (Sonnet, 並列)**: CFR+ vs Vanilla 高反復挙動調査
- **C (Sonnet, 並列)**: Phase 3 (NLHE + Rust) 設計書

これらを総合した「サンプリング vs 全列挙」記事を最終アウトプットとして残す。

## 変更内容

### `docs/articles/sampling-vs-full-traversal.md`

3 アルゴリズム (Vanilla CFR / CFR+ / MCCFR) を**実装で比較した結果から、ゲーム規模ごとの推奨**を整理する記事。
これにより Phase 2 で学んだ「アルゴリズム選択は技術判断」を言語化。

主な構成:

1. **TL;DR**: ゲーム規模ごとの推奨 (Kuhn → Vanilla、Limit → CFR+、NLHE → MCCFR/Deep)
2. **3 アルゴリズムの差分表**: chance/相手/自分のアクション処理、後悔クリップ、更新方式、平均戦略の重み
3. **Leduc ベンチマーク**: 反復軸 / ウォールタイム軸の両方
4. **Leduc で Vanilla が最強な理由**: 「ゲームが小さすぎて CFR+/MCCFR の優位が出ない」
5. **規模ごとの推奨表**: 10² 〜 10¹⁵+ の領域別
6. **実装の共通基盤**: 継承による多態のメリット
7. **Phase 3 への布石**: NLHE では CFR+ から始め、必要に応じて Deep CFR
8. **まとめ**: 「論文ベンチマークの相対値は自分のドメインで再評価が必要」という普遍的教訓

## プロジェクト現在状況の総括

### 完成した Phase

| Phase | 内容 | 主要成果物 |
|---|---|---|
| Phase 1 | Kuhn Poker + Vanilla CFR | 12 infoset / EV -1/18 / [Kuhn 記事](../articles/kuhn-equilibrium-by-card.md) |
| Phase 2 | Leduc + CFR+ | 288 infoset / EV -0.086 / [Leduc 記事](../articles/leduc-equilibrium.md) |
| Phase 2 拡張 | MCCFR + 3 アルゴリズム比較 | [サンプリング記事](../articles/sampling-vs-full-traversal.md) |

### 完成した論文メモ (`docs/papers/`)

- Zinkevich 2007 (Vanilla CFR)
- Tammelin 2014 (CFR+)
- Lanctot 2009 (MCCFR)

### 実装 (162 テスト全パス想定)

| モジュール | 機能 |
|---|---|
| `games/kuhn.py` | Kuhn ゲーム木 |
| `games/leduc.py` | Leduc ゲーム木 |
| `algorithms/cfr.py` | Vanilla CFR (CFRNode + CFRTrainer) |
| `algorithms/cfr_plus.py` | CFR+ (CFRPlusTrainer extends CFRTrainer) |
| `algorithms/mccfr.py` | MCCFR (MCCFRTrainer extends CFRTrainer) |
| `algorithms/evaluation.py` | Best Response (情報集合 DP) + Exploitability |

### スクリプト

- `train_kuhn.py` — Kuhn 学習 + 戦略表示
- `plot_kuhn_convergence.py` — Kuhn 単独収束プロット
- `plot_cfr_vs_cfr_plus.py` — CFR vs CFR+ 比較
- `plot_three_algorithms.py` — 3 アルゴリズム比較

### 解説記事

- Kuhn 均衡戦略 (4 原理: ポラライズ/ブラフ比/MDF/スロープレイ)
- Leduc 均衡戦略 (4 新原理: improvement/役の急変/コンディショナル/サイズ)
- サンプリング vs 全列挙 (アルゴリズム選択の指針)

### Phase 3 準備

- `docs/phase3-design.md` (NLHE + Rust 移植の詳細設計)
- `docs/investigations/cfr-plus-vs-vanilla-high-iter.md` (CFR+ 挙動の根拠資料)

## 学び / 論文との対応 (総括)

### 「論文 → 実装 → ポーカー実戦への示唆」サイクルが 3 周完走

1. **Phase 1 周**: Zinkevich 2007 → Vanilla CFR → Kuhn 4 原理
2. **Phase 2 周**: Tammelin 2014 → CFR+ → Leduc のストリート間レンジ進化
3. **Phase 2 拡張周**: Lanctot 2009 → MCCFR → アルゴリズム選択の指針

各サイクルで実戦への示唆を言語化することで、ポーカー理論の体系的理解が進んだ。

### 並列 subagent によるリサーチ加速の検証

外出中の 90 分で:

- メイン (Opus) で MCCFR 実装 + 3 アルゴリズム比較 + 記事
- subagent B (Sonnet) で CFR+ 詳細分析レポート
- subagent C (Sonnet) で Phase 3 設計書

逐次なら 3-4 時間かかる仕事を時間多重で完了。worktree 隔離 + Sonnet の組み合わせでレート制限リスクも抑制。

### 学習プロジェクトとして得たもの

- ゲーム理論 (情報集合、反実仮想値、ナッシュ均衡) の理論的理解
- CFR ファミリーの実装的理解 (なぜ動くか、なぜ収束するか、いつ何を使うか)
- 4+4 個のポーカー原理 (ポラライズ、ブラフ比、MDF、スロープレイ、improvement、役急変、コンディショナル、サイズ)
- 実装上の重要な学び:
  - 情報集合 DP (Best Response の正しい計算)
  - chance prob の初期 reach 注入 (Leduc で気づいた重要なバグ)
  - サンプリングと全列挙のトレードオフ

## 次のステップ (Phase 3 着手時)

`docs/phase3-design.md` を出発点に:

1. Rust ワークスペース作成 (`cargo new --lib crates/solver-core`)
2. `Game` トレイト + `CFRPlusTrainer` の Rust 実装
3. Kuhn を Rust 移植して Python と数値一致を検証
4. Leduc を Rust 移植
5. NLHE 単一スポット (フロップ SRP IP c-bet) 実装
6. equity 計算 (`rust_poker` クレート) 統合
7. 並列化 + シリアライズ (Phase 4 のモバイル配信用)

各 Stage で「Python の結果と一致するか」を回帰テストで確認することで、Rust 実装の正確性を保証する設計。
