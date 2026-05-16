# 3 アルゴリズム比較プロット (Vanilla / CFR+ / MCCFR) on Leduc

- **日付**: 2026-05-16
- **関連Phase**: Phase 2 完成 (最終 plot)
- **変更ファイル**: `scripts/plot_three_algorithms.py`

## 背景 / 動機

Phase 2 拡張で MCCFR を実装したので、Vanilla CFR / CFR+ / MCCFR の 3 つを同じ Leduc Hold'em 上で比較するプロットを作成する。
**反復回数の意味が各アルゴリズムで異なる** (CFR+ は 1 反復で 2 木走査、MCCFR は 1 反復で 1 サンプル × 2 走査) ため、反復軸とウォールタイム軸の 2 つで比較するのが公平。

## 変更内容

### `scripts/plot_three_algorithms.py`

`scripts/plot_cfr_vs_cfr_plus.py` の発展形。2 サブプロットを並べる:

- **左**: 反復回数 vs exploitability
- **右**: ウォールタイム時間 vs exploitability

CFR / CFR+ は 2000 反復、MCCFR は 20000 反復まで回す (per-iter コストが大きく違うため、ウォールタイム比較で公平になる)。

## 結果 (artifacts/leduc_three_algorithms.png)

### 反復軸での比較 (左)

| 反復 | Vanilla | CFR+ | MCCFR |
|---|---|---|---|
| 100 | 0.18 | 0.10 | - |
| 500 | 0.06 | 0.05 | - |
| 1,000 | 0.037 | 0.040 | - |
| 2,000 | 0.024 | 0.029 | - |
| 5,000 | - | - | 0.33 |
| 10,000 | - | - | 0.28 |
| 15,000 | - | - | 0.19 |
| 20,000 | - | - | 0.20 |

- MCCFR は 20000 反復でもまだ 0.20 付近で、Vanilla の 2000 反復 (0.024) より遥かに悪い
- 1 反復あたりの「計算量」が桁違いに違うため、当然の結果

### ウォールタイム軸での比較 (右)

| 経過時間 | Vanilla 到達 exp | CFR+ 到達 exp | MCCFR 到達 exp |
|---|---|---|---|
| 1s | 0.18 (100 iter) | - | 0.5 (1000 iter) |
| 5s | 0.06 (500 iter) | 0.10 (100 iter) | 0.30 (8000 iter) |
| 20s | 0.027 (2000 iter) | 0.04 (1000 iter) | 0.20 (20000 iter) |
| 40s | - | 0.029 (2000 iter) | - |

- **同じ時間予算では Vanilla CFR が一貫して最良**
- CFR+ は ウォールタイムで Vanilla の半分程度の進捗 (alternating updates のコスト)
- MCCFR は Leduc 規模では大きく劣る

## 学び / 論文との対応

### Leduc 規模では Vanilla CFR が最強

288 infoset と小規模なため、Vanilla CFR の完全走査が一番効率的:

- **CFR+**: 交互更新のために 2x のコスト、reward は同等または小さい
- **MCCFR**: サンプリング分散がボトルネック。`O(1/√T)` バウンドの定数が大きい

これは Tammelin 2014 / Lanctot 2009 の主張と整合: 両者とも **「大規模ゲームで本領発揮」** と書かれており、Leduc 規模では Vanilla CFR が打ち負かしにくい。

### アルゴリズム選択は「ゲーム規模」次第

| 規模 | 推奨 |
|---|---|
| Kuhn / Leduc (10²-10³ infoset) | Vanilla CFR で十分 |
| Limit Hold'em 級 (10⁹-10¹⁰) | CFR+ が圧倒的に有利 |
| HULHE / NLHE 級 (10¹³ 以上) | MCCFR or Deep CFR が必須 |

Phase 3 (NLHE) では MCCFR (または Deep CFR) が必要になる。今回 MCCFR を実装したのは Phase 3 への布石でもある。

### 実装メリット: 共通基盤の活用

`CFRTrainer` を継承して `CFRPlusTrainer` / `MCCFRTrainer` を作る設計が綺麗に機能した:

- `CFRNode` (regret_sum / strategy_sum / 戦略生成) は完全に共通
- 評価系 (`evaluation.py`) も `trainer.nodes` のインターフェイスだけで動く
- アルゴリズム差分は `_cfr` / `_es_cfr` / `train` の 1-2 メソッドのみ

これは継承による多態の良いユースケース。Rust に移植する際も `Game` トレイト + `CFRTrainer` を共通実装し、CFR/CFR+/MCCFR を差分実装する形が踏襲できる。

## 次のステップ

- 任意: 「サンプリング vs 全列挙」の解説記事 (`docs/articles/sampling-vs-full-traversal.md`) を執筆
- もしくは: Phase 2 完成として一旦区切る
- 次回着手時は Phase 3 (NLHE + Rust) を `docs/phase3-design.md` を出発点に開始
