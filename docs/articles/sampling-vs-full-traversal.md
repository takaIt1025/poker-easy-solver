# サンプリング vs 全列挙 — CFR ファミリーの選び方

ポーカー GTO ソルバーで使われる CFR (Counterfactual Regret Minimization) 系アルゴリズムは複数のバリアントがある。本記事では Vanilla CFR / CFR+ / MCCFR の 3 つを **同じゲーム (Leduc Hold'em) で同じインターフェイスで実装** して比較した結果から、**いつどれを使うべきか** を整理する。

## TL;DR

- 小規模ゲーム (10² infoset) → **Vanilla CFR** が最強。シンプル & 速い
- 中規模 (10⁹-10¹⁰) → **CFR+** が圧倒的有利
- 大規模 (10¹³+、NLHE 等) → **MCCFR** や Deep CFR が必須
- アルゴリズム選択は「より新しいから良い」ではなく「ゲーム規模で決まる」

## 3 アルゴリズムの違い (技術的差分)

| 要素 | Vanilla CFR | CFR+ | MCCFR (External Sampling) |
|---|---|---|---|
| chance 処理 | 全 outcome を列挙 | 全 outcome を列挙 | **1 outcome をサンプル** |
| 相手の行動 | 全列挙 | 全列挙 | **1 アクションをサンプル** |
| 自分の行動 | 全列挙 | 全列挙 | 全列挙 |
| 累積後悔 | 負値も保持 | **0 にクリップ** | 負値も保持 |
| 更新タイミング | 同時 | **交互 (1 反復で片プレイヤー)** | 交互 |
| 平均戦略の重み | 等価 | **線形 (t に比例)** | 等価 |
| 1 反復のコスト | O(\|tree\|) | O(2 × \|tree\|) | **O(深さ × 自アクション)** |
| 理論バウンド | O(1/√T) | O(1/√T) | O(1/√T) |
| 実測 | 〜 O(1/√T) | しばしば O(1/T) | 高分散だが超高速 |

## Leduc Hold'em でのベンチマーク (288 infoset)

`scripts/plot_three_algorithms.py` の結果より:

### 反復軸での到達 exploitability

| 反復 | Vanilla | CFR+ | MCCFR |
|---:|---:|---:|---:|
| 100 | 0.18 | **0.10** | — |
| 1,000 | **0.037** | 0.040 | — |
| 2,000 | **0.024** | 0.029 | — |
| 20,000 | — | — | 0.20 |

- **早期反復 (100 まで)** は CFR+ が優位 (Regret Matching+ の効果)
- **以降は Vanilla が逆転** (CFR+ は交互更新で 2x のコスト)
- MCCFR は per-iter コストが桁違いに小さいが、サンプリング分散により絶対値の収束は遅い

### ウォールタイム軸での到達 exploitability

| 経過時間 | Vanilla | CFR+ | MCCFR |
|---:|---:|---:|---:|
| 1 秒 | 0.18 | — | 0.50 |
| 10 秒 | 0.04 | 0.10 | 0.30 |
| 40 秒 | 0.024 | 0.03 | 0.16 |

→ **同じ時間予算で Vanilla CFR が一貫して最良**。Leduc 規模では CFR+ も MCCFR も Vanilla に勝てない。

## なぜ Leduc では Vanilla が最強なのか

論文 (Tammelin 2014 / Lanctot 2009) では CFR+ / MCCFR が「桁違いに速い」と報告されている。しかし Leduc では出ない。理由は **「ゲームが小さすぎる」**:

- **CFR+ の優位は infoset 数が多い時に出る**: 大規模ゲームでは負後悔のクリップが「過去の悪い経験を引きずらない」ことに大きな価値があり、これが線形重みと合わさって急速収束を生む。infoset 288 の Leduc では、Vanilla の「負後悔の記憶」がむしろ早い学習に役立つケースが多い
- **MCCFR の優位は計算が爆発する時に出る**: HULHE (10¹⁴ infoset) では Vanilla は 1 反復が現実時間で完了しないが、MCCFR は 1 反復が 1 軌道なので動く。Leduc では完全走査も十分高速で、サンプリング分散の代償だけが残る

## ゲーム規模ごとの推奨

| ゲーム規模 | 代表例 | 推奨アルゴリズム |
|---|---|---|
| 10²-10³ infoset | Kuhn, Leduc | **Vanilla CFR** で十分。CFR+ も問題なく動く |
| 10⁴-10⁸ | 簡略化 NLHE フロップ | **CFR+** が定番 |
| 10⁹-10¹¹ | Limit Hold'em | **CFR+** が最強 (Bowling 2015 はこれで HULHE 解いた) |
| 10¹²-10¹⁵+ | NLHE 完全形 | **MCCFR / Deep CFR / Player of Games** |

## 実装の共通基盤 (継承による多態)

本プロジェクトの 3 アルゴリズムは継承で実現:

```python
class CFRTrainer:               # Vanilla
    def _cfr(self, ...): ...
    def train(self, T): ...

class CFRPlusTrainer(CFRTrainer):     # 差分 2 メソッド
    def _cfr(self, ..., training_player, iteration): ...  # alternating + linear
    def train(self, T): ...

class MCCFRTrainer(CFRTrainer):       # 差分 2 メソッド
    def _es_cfr(self, ..., training_player): ...  # sampling
    def train(self, T): ...
```

共通基盤 (`CFRNode`、`_get_node`、`_evaluate`、`expected_value`) は全て継承で得られる。
評価ユーティリティ (`evaluation.exploitability`) も `trainer.nodes` のインターフェイスだけで動くため、どのアルゴリズムでもそのまま使える。

**良い設計の証拠**: 新しい CFR バリアントを追加するのが容易。Phase 3 で Deep CFR を試す時も、`DeepCFRTrainer(CFRTrainer)` で済むはず。

## NLHE では何を使うか (Phase 3 への布石)

NLHE フロップ単一スポット (10⁵-10⁶ infoset 想定) では:

- **CFR+** が現実的: PioSolver / GTO Wizard も CFR+ 系
- **MCCFR** は更にスケールアップ時 (ターン/リバー含む) に必要

Phase 3 では Rust 移植と並行して **`CFRPlusTrainer` を Rust に書き写す** ところからスタートする。設計は `docs/phase3-design.md` 参照。

## 参考: 実装

- 3 アルゴリズムの実装: [`src/poker_easy_solver/algorithms/`](../../src/poker_easy_solver/algorithms/)
- ベンチマーク: [`scripts/plot_three_algorithms.py`](../../scripts/plot_three_algorithms.py)
- 論文要点メモ:
  - [Zinkevich 2007](../papers/zinkevich-2007-cfr.md) — Vanilla CFR
  - [Tammelin 2014](../papers/tammelin-2014-cfrplus.md) — CFR+
  - [Lanctot 2009](../papers/lanctot-2009-mccfr.md) — MCCFR

## まとめ

「アルゴリズム選択は技術的判断であり、より新しいから良いわけではない」というのが Phase 2 拡張で得た最大の学び。

具体的なゲームのスケール (infoset 数、深さ、chance branching) を見て、それに合ったアルゴリズムを選ぶ。論文ベンチマークは大規模ゲームでの相対比較なので、自分のターゲットドメインで再評価する必要がある。

Phase 3 で NLHE を扱う時、これを念頭に置くことで「PioSolver と同じく CFR+」あるいは「Deep CFR に挑戦」のような実用的判断ができる。
