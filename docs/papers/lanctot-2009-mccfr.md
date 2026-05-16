# Lanctot et al. (2009) — Monte Carlo Sampling for Regret Minimization in Extensive Games

CFR をサンプリングで高速化する MCCFR (Monte Carlo CFR) アルゴリズム群の提案論文。本ソルバーの Phase 2 拡張として External Sampling 版を実装する。

- **著者**: Marc Lanctot, Kevin Waugh, Martin Zinkevich, Michael Bowling
- **会議**: NIPS 2009
- **キー貢献**: ゲーム木を毎反復で完全走査する Vanilla CFR の代わりに、**chance ノード および 相手の行動をサンプリング** することで、1 反復あたりの計算量を大幅に削減。理論的にも不偏推定で収束を保証

## 1. なぜ MCCFR が必要か

Vanilla CFR / CFR+ は 1 反復で **ゲーム木全体を完全に走査** する。これは:

- Kuhn (12 infoset、~30 ノード) では問題なし
- Leduc (288 infoset、数千ノード) ではまだ実用的
- HULHE (3 × 10^14 infoset) では絶望的 — 1 反復が現実的な時間で完了しない

サンプリングを導入すると、1 反復は **1 つの軌道だけ** を辿るので O(深さ × アクション数) に縮む。
ただし不偏推定の分散が大きくなるので、**より多くの反復** が必要。トレードオフ:

- 1 反復が桁違いに速い (1000-10000 倍)
- 反復回数は数倍〜数十倍必要
- 結果: 大規模ゲームで Vanilla を桁違いに上回る速度

## 2. MCCFR の主要バリアント

論文では 4 種類の MCCFR を提案:

### (A) Chance Sampling (CS)
**Chance ノードだけ** サンプリング。プレイヤー間は両者の行動を完全走査。
最も保守的。Leduc 規模だとあまり恩恵が出ない。

### (B) External Sampling (ES)  ← **本実装の対象**
**Chance + 相手の行動を サンプリング**。自分の行動は全列挙。
1 反復で 1 人のプレイヤーだけ更新 (CFR+ と同じく交互更新)。
実用上のスイートスポット。

### (C) Outcome Sampling (OS)
**1 トラジェクトリのみ** をサンプリング。自分の行動もサンプル。
最も aggressive。重要度補正が必要だが、超大規模ゲームでは最速。

### (D) Average-Strategy Sampling
平均戦略の更新も統計サンプリングで行う応用形。

## 3. External Sampling MCCFR の擬似コード

```
function ES-CFR(history h, training_player i):
    if h is terminal:
        return u_i(h)             # i 視点の利得
    
    if it's player i's turn at h:
        I = infoset(h)
        σ(I) = regret_matching(R[I])
        v_total = 0
        for each action a ∈ A(I):
            v[a] = ES-CFR(h·a, i)
            v_total += σ(I, a) · v[a]
        for each a:
            R[I, a] += v[a] - v_total         # 不偏推定の累積後悔更新
            S[I, a] += σ(I, a)                # 訪問ごとに戦略を累積
        return v_total
    else:  # 相手 or chance のターン
        if chance node:
            sample a ~ chance distribution
        else:
            σ(I_opp) = regret_matching(R[I_opp])
            sample a ~ σ(I_opp)
        return ES-CFR(h·a, i)


function train(T):
    for t in 1..T:
        for i ∈ {0, 1}:
            sample initial chance outcome
            ES-CFR(initial state, i)
    return σ̄ = strategy_sum 正規化
```

Vanilla CFR / CFR+ との差分:
- 相手の行動を 1 つだけサンプル (vs 全列挙)
- chance を 1 つだけサンプル (vs 全列挙)
- counterfactual reach の明示的な乗算が不要 (サンプリングが自然に π_{-i} の重み付けを行う)

## 4. 収束性

- ワーストケースバウンド: O(1/√T) (Vanilla CFR と同じ理論バウンド)
- 1 反復あたりの計算量: O(深さ × 自分のアクション数) — 大規模ゲームで Vanilla の数千分の一
- 分散の代償: 同じ精度に達するのに、より多くの反復が必要

実用的な性能: HULHE (3 × 10^14 infoset) を一晩で解くレベル (vs Vanilla で年単位)

## 5. 実装上の注意点 (本プロジェクト向け)

- **CFRNode は流用可能**: regret_sum / strategy_sum / current_strategy / average_strategy はそのまま使える
- **追加が必要なのはサンプリング**: `numpy.random.choice(p=strategy)` で 1 アクションサンプル、chance も同様
- **chance prob 重み付け不要**: chance を サンプリングするので、Phase 2 で見つけた CFR の `train(state, "", prob, prob)` のような chance prob 注入は不要 (サンプル分布自体が確率を反映)
- **strategy_sum の更新**: 訪問ごとに `σ` をそのまま加算 (CFR の π_i 重み付けは省略)
- **alternating updates の流用**: CFR+ と同様、1 反復で片方のプレイヤーのみ更新
- **シード制御**: 再現性のため `np.random.default_rng(seed)` で RNG を内部に持つ
- **既存テストの再利用**: Kuhn の均衡は MCCFR でも同じ。`test_kuhn_cfr.py` のような収束テストを流用可能 (反復回数を増やす必要)

## 6. ポーカープレイへの示唆

MCCFR は計算技法であり新しい戦略原理は導かない。
ただし「実用的に大規模ポーカーを解くための鍵」であり、PioSolver / GTO Wizard 等の商用ソルバーがプリフロップを含むレンジを扱える理由の一つ。
Phase 3 (NLHE) では Vanilla CFR / CFR+ では太刀打ちできなくなるので、MCCFR (またはその発展形) が必須となる。

## 7. 次に読むべき論文

- **Burch, Lanctot, Szafron, Gibson (2012)** — Targeted MCCFR (公開情報のみサンプリング、HULHE 完全解の一歩前)
- **Brown & Sandholm (2019) Deep CFR** — MCCFR + ニューラルネット価値関数近似
- **Schmid et al. (2021) Player of Games** — MCCFR + 探索の統合

## 参考リンク

- 論文 PDF: http://mlanctot.info/files/papers/nips09mccfr.pdf
- Neller & Lanctot CFR Tutorial (Section 6 で MCCFR を扱う): http://modelai.gettysburg.edu/2013/cfr/cfr.pdf
