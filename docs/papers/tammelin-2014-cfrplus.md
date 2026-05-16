# Tammelin (2014) — Solving Large Imperfect Information Games Using CFR+

Vanilla CFR を **実用的に大幅に高速化** した CFR+ アルゴリズムの提案論文。本ソルバーの Phase 2 で実装する。

- **著者**: Oskari Tammelin
- **出版**: arXiv 2014 (テクニカルレポート)。本格的な評価は Bowling et al. (2015) Science *"Heads-up limit hold'em poker is solved"* に統合される
- **キー貢献**: Vanilla CFR に対して3つの小さな変更を加えるだけで、理論バウンドは同じ O(1/√T) のままだが、**実測収束が桁違いに速く** (しばしば O(1/T) に近い) なる

## 1. なぜ CFR+ が必要か

Vanilla CFR は理論的には正しいが、実用的に以下の問題があった:

- **累積後悔の負値が消えにくい**: ある行動 a が一時期不利だった (大きな負の累積後悔) 後、状況が変わって a が有利になっても、累積後悔がゼロを上回るまで再びその行動を取れない。これが収束の足かせになる
- **すべての反復が等価重み**: 後半の精緻化された戦略と、初期のランダム近似戦略が同じ重みで平均される

これらを CFR+ の3つの変更で解決する。

## 2. CFR+ の3つの変更点 (Vanilla CFR からの差分)

### (A) Regret Matching+ — 累積後悔を非負にクリップ

Vanilla CFR:
```
R^T(I, a) = R^{T-1}(I, a) + r^t(I, a)            # 負値も累積する
σ^{T+1}(I, a) ∝ max(0, R^T(I, a))                 # 戦略生成時のみクリップ
```

CFR+:
```
R^{+,T}(I, a) = max(0, R^{+,T-1}(I, a) + r^t(I, a))   # 累積時にクリップ
σ^{T+1}(I, a) ∝ R^{+,T}(I, a)
```

**ポイント**: 累積後悔 **そのものが** 常に非負 (記号 ``R^+``)。
これにより、過去の悪い経験が将来の柔軟な再評価を妨げない。

### (B) 交互更新 (Alternating Updates)

Vanilla CFR: 1反復で両プレイヤーの後悔を **同時に** 更新
CFR+: 1反復で **片方のプレイヤーだけ** 更新。プレイヤー 0 → プレイヤー 1 → 0 → 1 → … と交互

利点: 相手の戦略が最新化された直後の自分の評価ができる (応答の遅れがない)

実装は CFR の再帰内で「更新対象プレイヤー以外は regret_sum / strategy_sum を更新しない」とするだけで実現できる。

### (C) 線形重み付き平均 (Linear Averaging)

Vanilla CFR: 平均戦略は全反復を等価に
```
σ̄^T(I, a) = Σ_t π_i^{σ^t}(I) σ^t(I, a) / Σ_t π_i^{σ^t}(I)
```

CFR+: 反復 t の戦略に重み **t** (線形) を付ける
```
σ̄^T(I, a) = Σ_t t · π_i^{σ^t}(I) · σ^t(I, a) / Σ_t t · π_i^{σ^t}(I)
```

直感: 後半 (T に近い反復) の戦略の方が精緻化されているので重く扱う。
実装: ``strategy_sum`` の更新時に係数 ``t`` を掛ける。

## 3. アルゴリズム擬似コード

```
function CFR+(history h, training_player i, p_self, p_opp, t):
    """t は現在のイテレーション番号 (1-indexed)。training_player のみ更新する。"""
    if h is terminal:
        return u_i(h)
    if h is a chance node:
        return weighted sum over chance actions
    
    I = infoset(h)
    σ(I) = R^+(I, ·) を正規化   # Regret Matching+ (clip 済みの累積後悔から直接)
    
    util[a] = 0  for each a
    node_util = 0
    
    for each action a at h:
        if h's player == i:
            util[a] = CFR+(h·a, i, p_self · σ(I, a), p_opp, t)
        else:
            util[a] = CFR+(h·a, i, p_self, p_opp · σ(I, a), t)
        node_util += σ(I, a) · util[a]
    
    if h's player == i:
        for each a:
            R^+(I, a) ← max(0, R^+(I, a) + p_opp · (util[a] - node_util))     # clip 累積
            S(I, a)   ← S(I, a) + t · p_self · σ(I, a)                          # 線形重み
    
    return node_util


function train(T):
    for t in 1, 2, ..., T:
        for each player i in {0, 1}:
            CFR+(root, i, 1, 1, t)        # 交互更新: i のみ更新
    return σ̄(I, a) = S(I, a) / Σ_a' S(I, a')
```

Vanilla CFR の擬似コード ([Zinkevich 2007 メモ](zinkevich-2007-cfr.md)) との差分:
- ``regret_sum`` の更新で ``max(0, ...)`` を取る
- ``strategy_sum`` の更新で ``t`` を掛ける
- 外側ループで「片方ずつ更新」(``training_player`` を渡す)

## 4. 収束性

- **ワーストケースバウンド**: O(1/√T) (Vanilla CFR と同じ)
- **実測**: しばしば **O(1/T)** に近い高速収束を示す。理由の完全な理論解明は当時オープンだったが、後の研究で部分的に解明 (e.g., Burch et al.)
- 大規模ゲーム (HULHE: Heads-Up Limit Texas Hold'em) では Vanilla CFR の 100 〜 1000 倍速いことが実証された
- HULHE (情報集合 3.16 × 10^14 程度) を CFR+ で実質的に解いた (Bowling et al. 2015)

## 5. 実装上の注意点 (本プロジェクト向け)

- **CFRNode の差分**: ``regret_sum`` を更新するたびに ``max(0, ...)`` を取るだけ。``current_strategy()`` の正値クリップは不要になる (常に非負)
- **イテレーション番号 t を渡す必要**: ``strategy_sum`` 更新で ``t`` を係数に使う。``train`` の外側ループで保持
- **交互更新の実装**: 既存 ``CFRTrainer`` の ``_cfr`` に ``training_player`` 引数を追加し、現在の手番プレイヤー ≠ ``training_player`` の場合は後悔・戦略累積を更新しない
- **Vanilla との互換性**: ``CFRTrainer`` をそのまま継承して差分メソッドだけ override する派生クラス ``CFRPlusTrainer`` にすると、両者の比較プロットが書きやすい
- **既存テストの再利用**: Kuhn の均衡は CFR+ でも同じ。``test_kuhn_cfr.py`` の収束性テストをそのまま流用できる (反復回数を減らして同じ精度を達成するはず)

## 6. ポーカープレイへの示唆 (CFR+ から見える原理)

CFR+ 自体は計算技法の改良なので、新しい戦略原理は導かない。
ただし「CFR+ は実用的に Vanilla CFR より遥かに速い」という事実は **ソルバー研究の社会への普及** を一気に進めた。
PioSolver、GTO Wizard、Solver+ など現代の市販ソルバーの基盤アルゴリズムは概ね CFR+ 系である。

Phase 2 で CFR+ を実装したら、同じ Leduc を CFR で解いた場合と比較し、収束プロットの傾きが急になることを目視で確認する。

## 7. 次に読むべき論文

- **Bowling et al. (2015) Science** — HULHE を解いた論文。CFR+ の大規模適用例
- **Brown & Sandholm (2017)** — Libratus / NLHE のサブゲーム解法。CFR+ がベース
- **Brown & Sandholm (2019)** — Pluribus / 6人 NLHE。CFR+ + 探索の統合

## 参考リンク

- 論文 PDF: https://arxiv.org/abs/1407.5042
- Science 論文 (Bowling 2015): https://www.science.org/doi/10.1126/science.1259433
