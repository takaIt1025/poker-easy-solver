# コンボ別戦略詳細出力 example の追加

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 (Rust 移植 — NLHE ソルバー)
- **変更ファイル**: `crates/nlhe-solver/examples/hand_strategy.rs`

## 背景 / 動機

`convergence.rs` / `srp_flop.rs` では全コンボの単純平均しか表示できていなかった。
GTO ソルバー（PioSOLVER 等）と比較したり、実戦での戦略解釈を行うためには
「特定のハンド (コンボ) がどのアクションを何 % で選んでいるか」が見えなければならない。

## 変更内容

### 新規ファイル: `crates/nlhe-solver/examples/hand_strategy.rs`

- ゲーム設定は srp_flop.rs / convergence.rs と共通 (ボード Td9d6h, starting_pot=10, effective_stack=95, raise_cap=1)
- 2000 反復でトレーニング
- `eval::range::combo_index` と `NLHECFRNode::avg_strategy` を組み合わせて特定コンボのインデックスを取得・表示

#### 出力セクション

| セクション | 内容 |
|---|---|
| [A] OOP ルートノード | 強いバリュー/中程度/弱いハンドの各コンボの Check/Bet33/Bet75/AllIn 頻度 |
| [B] IP ルートノード (OOP Check 後) | IP 視点の各コンボの Check/Bet33/Bet75/Bet150/AllIn 頻度 |
| [C] 全コンボ平均 | 従来通りの集計値（参考） |

#### ブロッカー・レンジ外の処理

- ボードカードと被るコンボ (`TT (Td Ts)` など) は `(board blockerにより除外)` を表示
- レンジ文字列に含まれないコンボは `(range外)` を表示
- ノードが未訪問の場合は `(ノードなし)` を表示

## 実行結果 (2026-05-16)

```
=== コンボ別戦略詳細 — ボード Td9d6h ===
OOP (BB): QQ-22,AQs-A2s,KTs-K9s,QTs-Q9s,JTs,T9s,98s,87s,76s,65s,AQo-ATo,KQo-KJo
IP (BTN): AA-TT,AKs-ATs,KQs-KJs,QJs,JTs,T9s,98s,87s,AKo-AJo,KQo

[1] トレーナー初期化 + 2000 反復学習中...
    → 完了

OOP ルートアクション: Check, Bet33, Bet75, AllIn
IP アクション (vs Check): Check, Bet33, Bet75, Bet150, AllIn
IP アクション (vs Bet75): Fold, Call, Raise, AllIn

=== [A] OOP ルートノード コンボ別戦略 ===
  (ボード: Td 9d 6h)

  手札                     Check         |  Bet33          |  Bet75          |  AllIn
  ------------------------------------------------------------------------------------------------
  --- 強いバリュー ---
  TT (Th Tc) セット         Check   54.5%  |  Bet33     0.6%  |  Bet75    23.0%  |  AllIn   21.9%
  TT (Td Ts) セット別スーツ     (board blockerにより除外)
  99 (9h 9c) セット         Check   86.1%  |  Bet33     0.5%  |  Bet75     8.6%  |  AllIn    4.9%
  87s (8h 7h) ストレート      Check   75.7%  |  Bet33     0.9%  |  Bet75     0.5%  |  AllIn   22.8%
  87s (8d 7d) ストレート♦     Check   95.1%  |  Bet33     1.2%  |  Bet75     0.4%  |  AllIn    3.4%
  T9s (Th 9h) ツーペア       Check    8.7%  |  Bet33     0.4%  |  Bet75     4.7%  |  AllIn   86.2%
  --- 中程度のハンド ---
  QQ (Qh Qs) オーバーペア      Check   34.3%  |  Bet33     0.3%  |  Bet75    52.7%  |  AllIn   12.6%
  AQs (Ah Qh) TP+バックドア   Check   98.5%  |  Bet33     1.0%  |  Bet75     0.2%  |  AllIn    0.2%
  ATs (Ah Th) TP+バックドアFD Check    3.3%  |  Bet33     0.2%  |  Bet75     5.5%  |  AllIn   91.0%
  JTs (Jh Th) FD+SD      Check    0.6%  |  Bet33     0.2%  |  Bet75    61.4%  |  AllIn   37.8%
  --- 弱いハンド ---
  AQo (Ah Qc) ノーペア高カード   Check   98.6%  |  Bet33     1.1%  |  Bet75     0.2%  |  AllIn    0.2%
  22 (2h 2c) 低いペア        Check   98.2%  |  Bet33     1.4%  |  Bet75     0.2%  |  AllIn    0.2%

=== [B] IP ルートノード (OOP Check 後) コンボ別戦略 ===
  (ボード: Td 9d 6h — OOP は Check を選択したと仮定)

  手札                     Check         |  Bet33          |  Bet75          |  Bet150          |  AllIn
  ------------------------------------------------------------------------------------------------------------------
  --- 強いバリュー ---
  TT (Th Tc) セット         Check    0.5%  |  Bet33     0.5%  |  Bet75     2.5%  |  Bet150     9.3%  |  AllIn   87.2%
  TT (Td Ts) セット別スーツ     (board blockerにより除外)
  AA (Ah Ad) オーバーペア最強    Check   87.3%  |  Bet33     5.3%  |  Bet75     1.9%  |  Bet150     5.0%  |  AllIn    0.4%
  ATs (Ah Th) ナッツFD+TP   Check    2.3%  |  Bet33     0.5%  |  Bet75     2.7%  |  Bet150     8.1%  |  AllIn   86.3%
  --- 中程度のハンド ---
  KQs (Kh Qh) バックドア      Check   70.9%  |  Bet33     2.7%  |  Bet75     2.4%  |  Bet150     6.4%  |  AllIn   17.7%
  JTs (Jh Th) FD+SD      Check    0.9%  |  Bet33     0.6%  |  Bet75     2.4%  |  Bet150     8.6%  |  AllIn   87.4%
  QJs (Qh Jh) FD+ガットショット Check   68.7%  |  Bet33     1.6%  |  Bet75     2.4%  |  Bet150     6.3%  |  AllIn   20.9%
  87s (8h 7h) ストレート      Check    3.7%  |  Bet33     5.5%  |  Bet75     3.1%  |  Bet150    20.0%  |  AllIn   67.6%
  --- 弱いハンド ---
  AKo (Ah Kc) ノーペア高カード   Check   96.7%  |  Bet33     0.8%  |  Bet75     1.6%  |  Bet150     0.6%  |  AllIn    0.3%
  AKo (As Kd) ノーペア高カード   Check   96.8%  |  Bet33     0.8%  |  Bet75     1.5%  |  Bet150     0.6%  |  AllIn    0.4%

=== [C] 参考: 全コンボ平均戦略 ===
OOP ルートノード (186 コンボ平均):
     Check:  75.9%  |##############################          |
     Bet33:   0.7%  |                                        |
     Bet75:   5.5%  |##                                      |
     AllIn:  17.9%  |#######                                 |

IP (vs OOP Check) (115 コンボ平均):
     Check:  59.9%  |#######################                 |
     Bet33:   4.0%  |#                                       |
     Bet75:   2.2%  |                                        |
    Bet150:   7.5%  |##                                      |
     AllIn:  26.4%  |##########                              |

OOP (BB) 期待値: +5.069 chips (starting_pot=10 基準)

=== 完了 ===
```

## 学び / 論文との対応

### GTO 的に注目すべき観察

**OOP (BB) ルートノード:**

- **T9s (Th 9h) ツーペア**: AllIn 86.2% と圧倒的に大きくベット。ボードに完全にヒットした最強手の一つとして攻撃的。
- **ATs (Ah Th) TP+FD**: AllIn 91.0%。トップペア+フラッシュドローは大きなエクイティアドバンテージがあり、プロテクション込みで大きくベット。
- **JTs (Jh Th) FD+SD**: Bet75 61.4%。フラッシュドロー+ストレートドローは混合ベット。中サイズが主体。
- **TT (Th Tc) セット**: Check 54.5%, Bet75 23.0%, AllIn 21.9%。セットは slow play の要素もあり、混合戦略。
- **87s ストレート**: スートによって戦略が大きく異なる。8h7h (ダイヤFD あり) と 8d7d (ダイヤFD なし) で AllIn 頻度 22.8% vs 3.4%。フラッシュドローの存在が追加エクイティを生み、より積極的にベット。
- **QQ**: Bet75 主体 (52.7%)。オーバーペアとして中サイズでバリューを取る。
- **AQs/AQo**: ほぼ Check 一択 (98.5%/98.6%)。Tボードでトップペアがなく弱いハンド扱い。
- **22**: Check 98.2%。低いポケットペアはブラフ価値も低くほぼチェック。

**IP (BTN) ルートノード (vs OOP Check):**

- **TT セット**: AllIn 87.2%。IP からも最強ハンドはオーバーベット志向。
- **AA オーバーペア**: Check 87.3%。AAはボードにヒットしておらずEQは高いがセット等に負けるため、IP からは slow play が多い。"Trap" の要素。
- **ATs (FD+TP)**: AllIn 86.3%。OOP と同様に非常に積極的。
- **JTs (FD+SD)**: AllIn 87.4%。OOP では Bet75 主体だったが、IP では AllIn 主体。ポジションの利により積極化。
- **87s ストレート**: AllIn 67.6%。IP からも強い手はオーバーベット傾向。
- **AKo ノーペア**: Check 96.7%。IP でもノーペア高カードはほぼチェック。

### 平均戦略との乖離の意義

全コンボ平均では OOP Check 75.9%, AllIn 17.9% だったが、コンボ別に見ると:
- ATs のような特定のコンボは AllIn 91.0% と平均を大幅に上回る
- 22 や AQo はほぼ Check (98%+)
- この二極化が GTO「レンジ構築」の本質 (強い手と弱い手を混ぜることで相手に読まれにくくする)

## 次のステップ

- IP が vs Bet75/Bet33 で受ける戦略のコンボ別表示 (現状は vs Check のみ)
- ターン・リバーのテキストアクション後のコンボ別戦略表示
- Exploitability (搾取可能性) 計算の追加
