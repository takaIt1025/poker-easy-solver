# 用語集 (Glossary)

ゲーム理論・ポーカー・アルゴリズム関連の用語を蓄積するファイル。新しい用語が会話・論文・実装で初出したら、対応するセクションに追記する。

## 索引 (アルファベット順 / 50 音順)

英語表記:

- [Alternating updates](#交互更新-alternating-updates)
- [Average strategy](#平均戦略-average-strategy)
- [Behavior strategy](#行動戦略-behavior-strategy)
- [Best response](#ベスト応答-best-response)
- [Bet sizing](#ベットサイジング-bet-sizing)
- [Blocker](#ブロッカー-blocker)
- [Board texture](#ボードテクスチャー-board-texture)
- [c-bet (Continuation bet)](#c-bet-continuation-bet)
- [CFR / CFR+ / DCFR / MCCFR / Deep CFR](#5-アルゴリズム名)
- [Chance Sampling MCCFR](#5-アルゴリズム名)
- [Combo](#コンボ-combo)
- [Counterfactual regret](#反実仮想後悔-counterfactual-regret)
- [Counterfactual value](#反実仮想値-counterfactual-value)
- [Donk bet](#ドンクベット-donk-bet)
- [Equity](#エクイティ-equity)
- [EV (Expected Value)](#ev-期待値-expected-value)
- [External Sampling MCCFR](#5-アルゴリズム名)
- [ε-Nash 均衡](#ε-nash-均衡)
- [Exploitability](#exploitability-搾取可能性)
- [Extensive-form game (EFG)](#展開形ゲーム-extensive-form-game-efg)
- [Flush draw / Straight draw](#フラッシュドロー--ストレートドロー-flush-draw--straight-draw)
- [GTO](#gto-game-theory-optimal)
- [Heads-up (HU)](#hu-heads-up)
- [Information set (infoset)](#情報集合-information-set-infoset)
- [IP / OOP (In Position / Out of Position)](#ip--oop-in-position--out-of-position)
- [Linear averaging](#線形重み付き平均-linear-averaging)
- [Mixed / Pure strategy](#戦略-strategy)
- [Nash equilibrium](#ナッシュ均衡-nash-equilibrium)
- [NLHE (No-Limit Hold'em)](#nlhe-no-limit-holdem)
- [Normal-form game](#正規形ゲーム-normal-form-game)
- [Outcome Sampling MCCFR](#5-アルゴリズム名)
- [Overbet](#オーバーベット-overbet)
- [Pair-iteration CFR / Range-based CFR](#pair-iteration-cfr--range-based-cfr)
- [Protocol Buffers / prost / protoc](#55-シリアライズツールチェイン)
- [Polarized / Merged](#ポラライズ--マージ-polarized--merged)
- [Raise cap](#レイズキャップ-raise-cap)
- [Range](#レンジ-range)
- [Reach probability](#到達確率-reach-probability)
- [Regret](#後悔-regret)
- [Regret Matching](#regret-matching)
- [Regret Matching+](#regret-matching-1)
- [Runout](#ランアウト-runout)
- [Slow play](#スロープレイ-slow-play)
- [SPR (Stack-to-Pot Ratio)](#spr-スタックポット比-stack-to-pot-ratio)
- [SRP / 3bet pot](#srp--3bet-pot)
- [Strategy profile](#戦略プロファイル-strategy-profile)
- [Zero-sum game](#ゼロ和ゲーム-zero-sum-game)

---

## 1. ゲーム理論の基礎

### ゲーム理論 (Game theory)
複数の意思決定主体 (プレイヤー) がいて、自分の利得が相手の選択にも依存する状況を数学的に分析する学問。ポーカー、ジャンケン、価格競争などが対象。

### ゼロ和ゲーム (Zero-sum game)
全プレイヤーの利得の合計が常にゼロ。「誰かの得は誰かの損」になる。ジャンケンや HU ポーカーが典型例。

### 戦略 (Strategy)
プレイヤーが「どんな状況でどう動くか」の決定ルール全体。

- **純粋戦略 (Pure strategy)**: 各状況で必ず1つの行動を取る (例: 常にグー)
- **混合戦略 (Mixed strategy)**: 確率的に複数行動を取る (例: グー 1/3、チョキ 1/3、パー 1/3)

### 戦略プロファイル (Strategy profile)
全プレイヤーの戦略の組。`σ = (σ_1, σ_2, …, σ_n)` のように書く。

### ナッシュ均衡 (Nash equilibrium)
誰も自分の戦略を変える動機がない状態。相手の戦略を所与とすると自分の戦略がベストになっている。
例: ジャンケンの均衡は「1/3 ずつの混合戦略」。

### ベスト応答 (Best response)
相手の戦略を固定したとき、自分の利得を最大化する戦略。ナッシュ均衡は「全員が同時に互いのベスト応答」の状態。

---

## 2. ゲームの種類

### 正規形ゲーム (Normal-form game)
全員が同時に1回だけ選択する形式。ジャンケンが典型。利得行列で表せる。

### 展開形ゲーム (Extensive-form game; EFG)
順番に行動する形式。木構造で表す。ポーカー、将棋、チェスなど。

### 完備情報 vs 不完備情報
- **完備情報**: ゲームのルール・利得構造が全員に既知
- **不完備情報**: 一部の情報がプレイヤーごとに違う (ポーカーは相手のカードが見えない)

ポーカーは厳密には「完備情報・不完全情報ゲーム」(ルールは皆知っているが、隠された手札がある)。論文では便宜上「不完備情報」と呼ぶことが多い。

---

## 3. 不完備情報ゲーム特有の概念

### 情報集合 (Information set; infoset)
プレイヤーが区別できない複数の状態の集合。
例: あなたが K を持ち、相手がチェック。このとき相手のカード (J か Q) は分からないので、2つの状態は同じ情報集合に属する → 同じ行動を取らざるを得ない。
**戦略は情報集合ごとに定義される** (履歴ごとではない)。

### 行動戦略 (Behavior strategy)
各情報集合に対して「各行動を選ぶ確率」を割り当てるルール。

---

## 4. 後悔最小化と CFR の核心概念

### 後悔 (Regret)
過去を振り返って「あの行動を取っていればもっと得していた」という量。
例: グーを出して負けた → パーを出していれば勝っていた → パーへの後悔 = 3 (差分)。

### Regret Matching
累積後悔に比例した確率で次の行動を選ぶ手法。「後悔が大きい行動ほど次は多く取る」。正規形ゲームではこれを繰り返すと平均戦略がナッシュ均衡に収束する。

### Regret Matching+
CFR+ で使う改良版。累積後悔そのものを毎反復で `max(0, ·)` にクリップする (Vanilla CFR は戦略生成時のみクリップ)。
「過去の悪い経験」が将来の柔軟な再評価を妨げないため、実用上の収束が大幅に速くなる。

### 交互更新 (Alternating updates)
CFR+ で採用される更新方式。1反復で **片方のプレイヤーの後悔だけ** 更新し、次の反復でもう一方を更新する。
Vanilla CFR は両プレイヤー同時更新だが、交互にすることで相手の最新戦略への応答が早くなり、実測の収束が速い。

### 線形重み付き平均 (Linear averaging)
CFR+ で採用される平均戦略の重み付け。反復 `t` の戦略に重み `t` を付けて平均する (Vanilla CFR は等重み)。
後半の精緻化された戦略を重視できる。
```
σ̄^T(I, a) = Σ_t t · π_i^{σ^t}(I) · σ^t(I, a) / Σ_t t · π_i^{σ^t}(I)
```

### 反実仮想値 (Counterfactual value)
情報集合 `I` で「自分はこの情報集合に来るつもりだった」と仮定したときの期待利得。**相手の到達確率だけで重み付け** するのが特徴。
なぜ必要か: 不完備情報では自分の戦略によって情報集合への到達確率も変わるため、自分の到達確率を抜いて評価しないと公平な比較にならない。

### 反実仮想後悔 (Counterfactual regret)
「この情報集合で別の行動を取っていたら反実仮想値がどれだけ変わったか」。CFR の中心量。

### 平均戦略 (Average strategy)
CFR の実行中の現在戦略 `σ^t` 自体は振動して均衡に収束しない。**全イテレーションの戦略を時間平均** したものが収束する。CFR の最終出力。

### ε-Nash 均衡
完全なナッシュ均衡からの「ズレ」が `ε` 以下に収まっている戦略。CFR は厳密均衡ではなく ε-Nash に収束する (反復回数を増やすと ε が小さくなる)。

### Exploitability (搾取可能性)
ある戦略に対して、相手がベスト応答した場合の利得差。均衡からの距離を測る指標。
均衡では exploitability = 0 (相手がどう動いても搾取できない)。

---

## 5. アルゴリズム名

| 用語 | 意味 |
|---|---|
| **CFR** | Counterfactual Regret Minimization。Zinkevich 2007 の元祖アルゴリズム |
| **Vanilla CFR** | CFR の素朴な実装。毎反復でゲーム木全体を完全走査する版。サンプリングしないため小〜中規模ゲームでは精度が高く決定的に収束する。本プロジェクトの Phase 1 で実装 |
| **CFR+** | 累積後悔の負値を 0 にクリップする改良版。Tammelin 2014。収束が速い |
| **Discounted CFR (DCFR)** | 累積後悔と平均戦略をそれぞれ別の指数 (α, β, γ) で discount する一般化。Brown & Sandholm 2019。標準パラメタは (1.5, 0, 2)。CFR+ の "負後悔即 0" を「`t^β/(t^β+1)` 倍」に緩和し、平均戦略は古い寄与を `((t-1)/t)^γ` で減衰させる |
| **MCCFR** | Monte Carlo CFR (Lanctot 2009)。木全体を辿らず行動・チャンスをサンプリングする版。大規模ゲーム向け。下記の 4 バリアントがある |
| **External Sampling MCCFR (ES-MCCFR)** | MCCFR の最も実用的なバリアント。chance + 相手の行動をサンプリング、自分の行動だけ全列挙。1 反復が O(深さ × 自アクション) で済む |
| **Outcome Sampling MCCFR (OS-MCCFR)** | 1 トラジェクトリのみサンプリング。自分の行動もサンプルするため重要度補正が必要 |
| **Chance Sampling MCCFR (CS-MCCFR)** | chance だけサンプリングし、両プレイヤーの行動は完全走査。最も保守的 |
| **Deep CFR** | ニューラルネットで価値関数を近似する版。Brown 2019 |

---

## 5.5. シリアライズ・ツールチェイン

### Protocol Buffers (protobuf)
Google が策定した言語非依存のバイナリシリアライズ規格。`.proto` ファイルでスキーマ (型) を定義し、各言語のコード生成器でクラス/構造体に変換。`proto3` 構文と「フィールド番号を維持すれば後方互換」のルールで進化させる。Phase 4 (Flutter) で Rust ↔ Dart の解データ受け渡しに採用。

### protoc
Protocol Buffers の公式 CLI コンパイラ。`.proto` ファイルを各言語のソースコードに変換する。Rust の `prost-build` は内部でこれを呼び出す。`brew install protobuf` で導入。

### prost / prost-build
Rust 用 protobuf ライブラリ。`prost-build` を build.rs で呼ぶと protoc 経由で `.proto` → Rust 構造体を自動生成。`prost::Message` トレイトが `encode`/`decode` を提供。`derive(PartialEq, Clone, Debug)` 付きで round-trip 比較が容易。

### SHA256 (checksum)
任意バイト列から 32 byte のハッシュを生成するハッシュ関数 (SHA-2 ファミリ)。本プロジェクトでは `SpotSolution.strategies` の整合性検証 (改竄・破損検出) に使用。Rust 側は `sha2` クレート。

---

## 6. ポーカー用語

### GTO (Game Theory Optimal)
ナッシュ均衡に基づく「搾取されない」プレイ。相手がどんなプレイをしても損しない戦略。

### エクスプロイト (Exploit)
相手の癖を突いて GTO から逸脱し、より多く勝つこと。均衡を「捨てる」ため、相手の癖の読みが外れると逆に搾取されるリスクと表裏一体。

### レンジ (Range)
ある状況で持ちうるハンドの集合と各ハンドの頻度。「プリフロップ BTN open のレンジは上位 40%」のように使う。

### ポットオッズ (Pot odds)
ポット : 必要コール額 の比。コール判断の基準となる勝率の閾値。

### ブラフ頻度 (Bluff frequency)
強くないハンドでベットする頻度。均衡では「相手の続行頻度 × ブラフが通る得 = 相手が降りる頻度 × ブラフ損」が釣り合うよう決まる。

### ポラライズ / マージ (Polarized / Merged)
- **ポラライズ**: レンジが「最強 + ブラフ」の二極構成。中位ハンドが抜けている
- **マージ**: レンジが中位中心でまとまっている構成

### ストリート (Street)
プリフロップ / フロップ / ターン / リバーの各局面。

### c-bet (Continuation bet)
プリフロップの最後のレイザーがフロップでベットすること。

### SRP / 3bet pot
- **SRP (Single Raised Pot)**: プリフロップで誰かが1回だけレイズして決着したポット
- **3bet pot**: プリフロップで再レイズ (3bet) が入って決着したポット

### NLHE (No-Limit Hold'em)
ノーリミット・ホールデム。各プレイヤーに 2 枚の手札 (ホールカード) を配り、共通の 5 枚 (ボード) と組み合わせる最強ポーカー形式。「ノーリミット」はベット額の上限がないことを意味する。本プロジェクトの Phase 3 以降の対象ゲーム。

### IP / OOP (In Position / Out of Position)
- **IP (In Position)**: ポストフロップで後に行動するプレイヤー。相手のアクションを見てから決断できるため情報優位。通常はプリフロップのアグレッサー (例: BTN)
- **OOP (Out of Position)**: ポストフロップで先に行動するプレイヤー。情報劣位。通常はコーラー (例: BB)

情報優位は勝率に直結するため、ポジションはポーカー戦略の最重要要素の一つ。

### エクイティ (Equity)
ショーダウンしたときの期待勝率 (0〜1 または 0〜100%)。
例: ポケット AA vs KK のフロップ前エクイティは AA ≈ 82%。
CFR ではターミナルノードの報酬計算に使う。フロップ固定の場合はターン+リバーの全 runout に対して平均する。

### EV (期待値; Expected Value)
ある行動・戦略をとったときの平均利得。長期的な収支の見込み。
例: ブラフコールが EV+ = コールしたほうが長期的に得。
CFR の目的は自分の EV を最大化する均衡戦略を求めること。

### コンボ (Combo)
ホールカードの具体的な 2 枚のカードの組み合わせ。
例: AA は 6 combo (Ah-Ad, Ah-Ac, Ah-As, Ad-Ac, Ad-As, Ac-As)。AKs は 4 combo。52 枚デッキの全 combo 数は C(52,2) = 1326。
「レンジ」は combo の集合として表現される。

### ブロッカー (Blocker)
手札にあることで、相手が特定のハンドを持つ確率を下げるカード。
例: Ah を持っていると相手の AA や Ad-Xd (ナッツフラッシュ) の combo 数が減る。
CFR ではボードカードや自分のホールカードを「ブロック」されたとして combo を除外する。

### ボードテクスチャー (Board texture)
フロップ・ターン・リバーのカードの性質。
- **ドライ (Dry)**: ドローが少なく、強いハンドが変わりにくい (例: A-7-2 rainbow)
- **ウェット (Wet)**: フラッシュドローやストレートドローが豊富 (例: T-9-8 two-tone)
ウェットなボードほど相手のレンジが広くなり、GTO 戦略が複雑になる。

### ランアウト (Runout)
フロップ後に出るターン・リバーのカード。「ランアウトを列挙する」= 残りデッキからの全組み合わせを計算する。
フロップ固定で残り 49 枚から 2 枚 = C(49,2) = 1081 通りのランアウトが存在する。

### フラッシュドロー / ストレートドロー (Flush draw / Straight draw)
- **フラッシュドロー (FD)**: 同スーツが 4 枚揃い、あと 1 枚で完成するドロー (成立確率 ≈ 35%)
- **ストレートドロー (SD)**: 連番が 4 枚揃い連続、あと 1 枚で完成 (OESD ≈ 31%)
- **ガットショット**: 連番の途中が 1 枚欠ける 4 枚のドロー (≈ 16%)
ドローを持つハンドは「エクイティ + フォールドエクイティ」で大きくベットする戦略が均衡上頻出する。

### ドンクベット (Donk bet)
OOP プレイヤーが、前のストリートのアグレッサー (IP) を待たずに先制ベットすること。
均衡上は頻度が低くなることが多いが、ナッツハンドやドローのポラライズされたレンジで使われる。

### オーバーベット (Overbet)
ポットサイズを超えるベット (100%+)。極端にポラライズされたレンジ (ナッツ or ブラフ) で使用。
相手は良いポットオッズを得られないため、ナッツ頻度が高いと判断できなければ降りる必要がある。
本プロジェクトでは Bet150% (ポットの 150%) や AllIn (全額) がオーバーベットに該当する。

### スロープレイ (Slow play)
非常に強いハンドをあえて小さくベット、またはチェックして相手をポットに引き込む戦略。
均衡上は過剰なスロープレイは損 (将来のバレットを失う) だが、特定のボード・スタック深さでは最適になる。
例: TT セット on T-9-6 — 相手のドローがより完成したときに大きく稼げる。

### ポジション (Position)
BTN (ボタン), CO (カットオフ), HJ (ハイジャック), MP (ミドル), UTG (アンダー・ザ・ガン), SB (スモールブラインド), BB (ビッグブラインド) などのテーブル上の席。アクション順や情報優位に影響する。

### HU (Heads-up)
2人ヘッズアップ。多くの理論研究は HU が前提。

### ベットサイジング (Bet sizing)
ベット額の設定。ポット比 (33%, 75%, 150%) で表現することが多い。
小サイズ (33%) はレンジ全体でベット可能 (レンジベット)、大サイズ (75%+) はポラライズされたレンジ向け。
サイズの選択が均衡戦略に大きく影響するため、ソルバーでは複数サイズを設定してゲーム木を構築する。

### SPR (スタックポット比; Stack-to-Pot Ratio)
実効スタック ÷ ポット。残りのベットの余地を示す指標。
- SPR が高い (例: 10+): 複数ストリートにわたるプレイが重要
- SPR が低い (例: 1-2): フロップで全額入れることが多い
本プロジェクトのデフォルト設定 (pot=10, stack=95) は SPR ≈ 9.5 で典型的な SRP 相当。

---

## 7. 実装概念 (CFR エンジン固有)

### 到達確率 (Reach probability)
ゲームのある局面 (履歴 `h`) に「どれだけの確率で到達するか」。
両プレイヤーとチャンス (カードの配り方) の行動確率の積で決まる。
CFR の regret 更新では「相手の到達確率 (= 反実仮想到達確率)」と「自分の到達確率」を別々に管理する。

### Pair-iteration CFR / Range-based CFR

| 手法 | 概要 | 計算量 |
|---|---|---|
| **Pair-iteration CFR** | 全 (OOP combo, IP combo) ペアを chance outcome として列挙し、ペアごとに既存の CFRTrainer を実行する最もシンプルな実装 | O(M² × ゲーム木 × 反復) |
| **Range-based CFR** | reach 確率ベクトルを全コンボ分まとめて伝搬し、ゲーム木を 1 回走査する高速版。1 反復あたり HashMap ルックアップが M² 回 → 1 回 (ノードあたり) に削減 | O(M² × ゲーム木 × 反復) だが定数倍が ~20× 小さい |

`M` = アクティブ combo 数 (例: 200)。本プロジェクトで実測 197s → 9.7s (20×) の高速化を達成。

### レイズキャップ (Raise cap)
1 ストリートに許容するレイズ回数の上限。`raise_cap = 1` はベット → レイズ → コール/フォールドまでで、それ以上のレイズを禁止する。
ゲーム木の深さを制限し、計算量を現実的に保つための設定。商用ソルバーでは通常 1〜2。

### Regret sum / Strategy sum (後悔累積 / 戦略累積)
CFR ノードの内部状態:
- **Regret sum**: 各アクションへの累積後悔量。CFR の regret matching はこれから現在戦略を計算する
- **Strategy sum**: 各反復での戦略の加重累積。この正規化が「平均戦略 (GTO に収束する最終出力)」になる

現在戦略 (振動する) と平均戦略 (収束する) は別物。出力するのは常に平均戦略。

---

## 用語間の関係 (ざっくり俯瞰)

```
ゲーム理論
  ├─ 正規形ゲーム ──── 後悔最小化 (Regret Matching) で均衡に収束
  └─ 展開形ゲーム
       ├─ 完備情報 (将棋・チェス) ──── ミニマックス等
       └─ 不完備情報 (NLHE ポーカー)
            ├─ 情報集合 = プレイヤーが区別できない状態の集合
            ├─ 戦略 = 情報集合ごとの行動確率 (行動戦略)
            ├─ レンジ = combo の集合 (エクイティで評価)
            └─ アルゴリズム: CFR (反実仮想後悔の最小化)
                ├─ 到達確率 (reach) を伝搬
                ├─ 各情報集合で独立に Regret Matching
                ├─ regret_sum → 現在戦略 / strategy_sum → 平均戦略
                └─ 平均戦略が ε-Nash 均衡に収束

ポーカーゲーム構造 (NLHE ポストフロップ)
  IP (後行, 情報優位)  vs  OOP (先行, 情報劣位)
  ├─ ボードテクスチャー → どちらのレンジに有利か
  ├─ エクイティ = ランアウト全列挙での combo 別勝率
  ├─ ベットサイジング: Bet33 / Bet75 / Bet150 / AllIn
  │    └─ サイズが多いほど均衡が精緻化、ゲーム木が深くなる
  └─ GTO 戦略の特徴
       ├─ チェック: OOP は不利なボードで多用
       ├─ ポラライズ: オーバーベット = ナッツ or ブラフ
       └─ スロープレイ: 状況によりチェックで遅らせる
```

---

## このファイルへの追記ルール

1. **新規用語が初出したら**: 該当するセクションに「### 用語名 (English)」見出しで追加する
2. **新しいトピックの場合**: 新セクションを作る
3. **索引にも追加**: 冒頭の索引にリンクを足す (アルファベット/50音順)
4. **記述の粒度**: 2-4 行で十分。詳しい話は論文メモ (`docs/papers/`) や実装コメントに委ねる
