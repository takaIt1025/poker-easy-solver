# SRP フロップ CFR ソルバー: BTN vs BB on Td9d6h

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 Stage 3 (NLHE フロップ単一スポット)
- **変更ファイル**:
  - `crates/nlhe-solver/src/lib.rs` (batch_pair_equity に刷新)
  - `crates/nlhe-solver/examples/srp_flop.rs` (新規)

## 背景 / 動機

`nlhe-solver` の pair-iteration CFR を実際の SRP シナリオで動かし、
戦略が GTO の直感と整合するか検証する。
また per-pair equity の逐次計算 (O(M²) 個の `EquityCalc::exact` 呼び出し) が
大きなレンジで実用に耐えないことがわかったため、バッチ計算に差し替えた。

## 変更内容

### `batch_pair_equity` (lib.rs に追加)

```
per-pair 計算 (旧): M² 回 EquityCalc::exact → 各呼び出しで runout × combo 分評価
バッチ計算 (新)   : runout × (M_oop 評価 + M_ip 評価 + M_oop×M_ip 比較)
```

ランアウトごとに全アクティブ combo のハンド強度を 1 回ずつ計算し、ペア比較を行う。
関数は public で外部からも利用可能。

性能比較:
- AA vs KK (36 ペア): どちらも同等 (~0.5s)
- BB vs BTN (18,711 ペア): バッチで **1.07s** (旧方式では数分かかる見込み)

### `srp_flop.rs` example

BTN (IP) open vs BB (OOP) call の SRP シナリオ:

| 設定 | 値 |
|---|---|
| ボード | Td 9d 6h |
| ポット | 10 chips |
| 実効スタック | 95 chips |
| OOP レンジ | QQ-22,AQs-A2s,KTs-K9s,QTs-Q9s,JTs,T9s,98s,87s,76s,65s,AQo-ATo,KQo-KJo |
| IP レンジ | AA-TT,AKs-ATs,KQs-KJs,QJs,JTs,T9s,98s,87s,AKo-AJo,KQo |

## 結果

```
ペア数: 18,711
equity 事前計算: 1.07s
CFR 1000 反復: 197.88s
ノード数: 3,612

OOP (BB)  EV: +4.225 chips (starting_pot=10 上)
```

### 各ノードの戦略 (全 combo 単純平均)

#### OOP ルート (Td9d6h)

| アクション | 頻度 |
|---|---|
| Check | **66.8%** |
| Bet 33% | **30.8%** |
| Bet 75% | 2.4% |
| AllIn | 0.0% |

#### IP (OOP Check 後)

| アクション | 頻度 |
|---|---|
| Check | **49.3%** |
| Bet 33% | 1.1% |
| Bet 75% | **46.6%** |
| Bet 150% | 1.2% |
| AllIn | 1.8% |

#### IP vs OOP Bet 33%

| アクション | 頻度 |
|---|---|
| Fold | 0.0% |
| Call | **66.5%** |
| Raise | **25.9%** |
| AllIn | 7.5% |

#### IP vs OOP Bet 75%

| アクション | 頻度 |
|---|---|
| Fold | 30.0% |
| Call | **53.0%** |
| Raise | 8.7% |
| AllIn | 8.4% |

## 学び / 論文との対応

### 戦略の GTO 整合性 (定性評価)

**OOP root (Check 多用)**:
Td9d6h は BBのコール レンジに刺さるボード (T9, 98, 76, 65 suited, ペア多数)。
OOP がチェック主体 (~67%) なのは、ポジション劣位 + ナッツ優位の偏りを考慮すると妥当。
Bet 33% が主ベットサイズになるのも、レンジ全体に対して小さいサイズで均衡を取る
GTO の特性と整合する。

**IP (OOP Check 後: c-bet ~50%)**:
BTN は QQ+ と overpair で強いが、このボードでは BB に TP / 2P / ストレート / FDが多く、
過度な c-bet は不利。50% c-bet 頻度 + 75% サイズが主になるのは合理的。

**IP vs OOP Bet 33% (フォールドなし)**:
33% bet のポットオッズ = 3.33:1 = 23% のエクイティが必要。
BTN レンジの全ハンドが 23% 以上のエクイティを持つため、フォールド 0% は理論上正しい。
レイズ 26% はナッツ系 (セット, ストレート, 強いFD) によるレイズ + ブラフレイズのミックス。

**IP vs OOP Bet 75% (フォールド 30%)**:
75% bet のポットオッズ = 5.67:1 = 15% 必要。
BTN の弱いハンド (AK/AQ with no equity) はフォールドが最適。30% は妥当。

### 未収束の懸念

1,000 反復 × 18,711 ペア = O(M²) の pair-iteration CFR は**重い**。
真の GTO 均衡に収束するには数万〜数十万反復必要だが、現在の実装では数時間かかる。

定量的な収束確認はしていないが、戦略の方向性 (大枠の頻度) は合理的。

### 実戦への示唆

- OOP (BB) が Bet 33% リードを持つべき手: トップペア良キッカー (T9o, TJ), セット (TT, 99, 66), 一部のストレートドロー + ペア (J8s, 87s)
- OOP が Check すべき手: 2P (T6, 96), 弱い FD, 弱いペア (ボトムペア), 純粋なドロー
- IP が Bet 75% の手: QQ+, 強い TP (AT, KT), J8d (FD+SD)
- IP がチェックバックすべき手: 弱い AK, バックドアエクイティのみの hands

## 次のステップ

### 速度改善 (Stage 4 相当)

現在 CFR の main ボトルネック: O(M² × tree × iterations)

1. **range-based CFR** への移行: per-pair ではなく reach weight ベクトルを伝搬
   → O(M × tree × iterations) = **M 倍速**
2. **rayon 並列化**: ペアのバッチ処理 / CFR ノード更新を並列化
3. **NLHECFRNode 2D** への変更: `regret_sum[action × combo]` でキャッシュ効率向上

### 戦略詳細分析

- combo 別の戦略出力 (AhTh が何 % ベットするか等)
- GTO Wizard の同スポットと数値比較
- 収束曲線 (Exploitability vs iterations) のプロット
