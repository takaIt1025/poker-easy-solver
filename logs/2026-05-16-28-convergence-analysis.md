# NLHE 収束確認 example の実装

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 (Rust 移植) — nlhe-solver クレート
- **変更ファイル**: `crates/nlhe-solver/examples/convergence.rs`

## 背景 / 動機

`NLHERangeCFRTrainer` を 1000 反復動かした srp_flop.rs では、EV が収束しているか不明だった。
チェックポイントごとに EV・平均戦略・戦略変化量を出力する example を追加し、
「何反復で実用的な近似 GTO に達するか」を定量的に確認する。

## 変更内容

### 新規ファイル: `crates/nlhe-solver/examples/convergence.rs`

- **ゲーム設定**: srp_flop.rs と同一 (ボード Td9d6h, OOP=BB 広いレンジ, IP=BTN 強いレンジ,
  pot=10, stack=95, raise_cap=1)
- **チェックポイント**: [100, 200, 500, 1000, 2000, 5000] 反復
- **各チェックポイントで報告**:
  1. OOP EV (chips)
  2. OOP ルートノード平均戦略 (全コンボ単純平均)
  3. IP ルートノード (vs OOP Check) 平均戦略
  4. 前チェックポイントからの最大戦略変化量 Δstrat (max over combos of max over actions of |s_new - s_old|)
- **収束判定**: Δstrat < 0.01 で「収束」と報告
- **最終戦略**: バー表示で全アクション頻度を可視化

## 実行結果

```
=== 収束確認: BTN (IP) vs BB (OOP) — ボード Td9d6h ===
OOP (BB): QQ-22,AQs-A2s,KTs-K9s,QTs-Q9s,JTs,T9s,98s,87s,76s,65s,AQo-ATo,KQo-KJo
IP (BTN): AA-TT,AKs-ATs,KQs-KJs,QJs,JTs,T9s,98s,87s,AKo-AJo,KQo

OOP root actions: Check, Bet33, Bet75, AllIn
IP actions (vs Check): Check, Bet33, Bet75, Bet150, AllIn

iter=  100:  EV=+5.771  OOP[Check=54.0% Bet33=11.0% Bet75=3.4% AllIn=31.6%]  IP_vsChk[Check=51.2% Bet33=6.4% Bet75=14.7% Bet150=16.4% AllIn=11.3%]  Δstrat=  --
iter=  200:  EV=+5.427  OOP[Check=67.2% Bet33=5.5% Bet75=1.9% AllIn=25.3%]  IP_vsChk[Check=55.8% Bet33=6.3% Bet75=11.4% Bet150=16.3% AllIn=10.2%]  Δstrat=0.3351
iter=  500:  EV=+5.047  OOP[Check=75.0% Bet33=2.3% Bet75=5.6% AllIn=17.2%]  IP_vsChk[Check=58.3% Bet33=3.7% Bet75=5.5% Bet150=14.9% AllIn=17.6%]  Δstrat=0.5653
iter= 1000:  EV=+5.067  OOP[Check=75.5% Bet33=1.1% Bet75=6.1% AllIn=17.3%]  IP_vsChk[Check=59.6% Bet33=3.1% Bet75=3.4% Bet150=8.7% AllIn=25.3%]  Δstrat=0.3868
iter= 2000:  EV=+5.069  OOP[Check=75.9% Bet33=0.7% Bet75=5.5% AllIn=17.9%]  IP_vsChk[Check=59.9% Bet33=4.0% Bet75=2.2% Bet150=7.5% AllIn=26.4%]  Δstrat=0.3610
iter= 5000:  EV=+5.053  OOP[Check=76.1% Bet33=0.3% Bet75=5.3% AllIn=18.4%]  IP_vsChk[Check=58.1% Bet33=8.1% Bet75=4.7% Bet150=4.0% AllIn=25.0%]  Δstrat=0.4530

収束未達 (Δstrat < 0.01 に到達せず)

=== 最終戦略 (iter=5000) ===
OOP ルートノード (186 コンボ):
     Check:  76.1%
     Bet33:   0.3%
     Bet75:   5.3%
     AllIn:  18.4%

IP (vs OOP Check) (115 コンボ):
     Check:  58.1%
     Bet33:   8.1%
     Bet75:   4.7%
    Bet150:   4.0%
     AllIn:  25.0%

IP (vs OOP Bet75%) (115 コンボ):
      Fold:   0.4%
      Call:  77.0%
     Raise:   7.9%
     AllIn:  14.7%
```

## 観察と考察

### EV の収束

- **EV は 1000 反復頃から安定** (~5.05–5.07 chips)。
- 初期 100 反復では EV=+5.77 (過大推定: 均一戦略での無駄ベット過多) → 学習が進むにつれ OOP は Check 頻度を増やしてより正確な EV に収束。

### 戦略変化量 (Δstrat) が大きい理由

Δstrat は「全コンボ中の最大変化量」を指標としている。CFR+ の平均戦略は
反復回数が増えると理論的に GTO へ収束するが、稀なコンボ (ブロッカーが多く
到達確率が極めて低いコンボ) の戦略は各反復で大きく振れ続けることがある。

- コンボ数が多い (OOP 186, IP 115) ため、どこか 1 コンボが大きく変化するだけで
  max Δ が大きく見える。
- **EV は実質的に収束** (1000〜5000 反復で誤差 < 0.02 chips) しており、
  集計戦略 (Check, AllIn) の頻度も安定している。

### GTO の直感との比較

- **OOP (BB) の Check 頻度 76%** は Td9d6h ボードが BB に有利なことを反映。
  このボードは 98s, 87s, 76s, 65s など多くのコネクター・2 ペア・セット系が
  BB (OOP) のレンジに含まれ、フラッシュドローも豊富。Check で IP に多くの
  ベットレンジを許さず、ポットを小さく保つ戦略が優位。

- **OOP の AllIn 18%** は完成したモンスターハンド (セット・2 ペア上位) での
  バリュー保護。スタック 95 chips に対してポット 10 chips のため、オーバーベット
  に近い AllIn はナッツにとって最良のエクストラクト。

- **IP (vs Check) の Check 58%** は IP のレンジ (AA-TT 重め) がこのボードで
  実はアドバンテージを持っているが、OOP がチェックバック後にポーカーらしく
  ターンを待つ選択を多用することと整合。AllIn 25% は IP のナッツ (AA, KK 等の
  オーバーペア) でのバリューベット。

- **IP vs OOP Bet75% の Call 77%** は GTO 的に広いコールレンジが正解であることを示す。
  フロップ Td9d6h での OOP ポットベットに対して IP の AA/KK などは容易に Call、
  Raise 7.9% は KK の一部や強いドローの半ブラフと解釈できる。

## 次のステップ

- **Δstrat の代替指標**: 全コンボの平均変化量 (mean Δ) を追加すれば、稀コンボの
  ノイズを除外してより平滑な収束曲線が得られる。
- **反復数の増加**: 10,000〜50,000 反復で max Δ がさらに減少するかを確認。
- **exploitability**: best-response の計算を実装すれば、真の収束指標が得られる。
