# Phase 3 設計書: NLHE ポストフロップ + Rust 移植

> Sonnet 4.6 subagent による調査・設計成果を統合したドキュメント。Phase 3 着手時に再評価・更新する想定。

## 1. Phase 3 のスコープ

**対象スポット (初期):** SRP (Single Raised Pot) IP フロップ c-bet の1ストリート完結版。具体的には「BTN open → BB call → フロップ」の OOP/IP 2 者。ターン・リバーは Stage 3 以降に順次拡張する。

**簡略化の境界:**

- フロップのみ (チェック / ベット / コール / フォールド / レイズ 1 周まで)
- レンジは equilab 文字列で入力 (例: `"66+,A8s+,AJo+"`)
- ランアウト (ターン/リバー) は将来 Stage 4 で追加

## 2. アクション抽象化

NLHE の連続ベットサイズを以下の離散ラベルに圧縮する。

| アクション | 内容 |
|---|---|
| `Fold` | フォールド |
| `Check` | チェック (ベット権利あり時) |
| `Call` | コール |
| `Bet33` | ポットの 33% ベット |
| `Bet75` | ポットの 75% ベット |
| `Bet150` | ポットの 150% (オーバーベット) |
| `Raise` | ポットの 2.5x レイズ (ベットへの応手) |
| `AllIn` | オールイン (残りスタックが SPR ≤ 0.15 相当のとき強制提案) |

初期実装では IP 側のベットサイズのみ上記 3 種+オールインを提供し、OOP は 33%/75% の 2 種とする (木の深さを抑えるため)。`postflop-solver` の `BetSizings` 表現 (`"33%, 75%, e, a"`) を参考に設定する。

## 3. カード抽象化

**フロップ 1 ストリートの場合は不要。** 52 枚フルデッキから 2 者のレンジを列挙すると情報集合数は大きくなるが、フロップ固定かつ 1 ストリートであればスート同型 (isomorphism) で削減できる。

- **Stage 3 (フロップ):** カード抽象化なし。スート等価なボードは `postflop-solver` の手法を参考に統合 (例: `AsKdQc` と `AsKhQc` はスートが独立なら同一視)
- **Stage 4 (ターン/リバー追加):** ターンカードが 1225 枚分の枝を生むため **バケット抽象化** (EHS/EHS² 等でハンドを k クラスタに分類) が必要になる。これは Stage 4 の設計課題として先送り。

## 4. Rust ワークスペース構造案

```
poker-solver/
├── Cargo.toml          # workspace
├── crates/
│   ├── solver-core/    # CFR+アルゴリズム本体 (ゲーム非依存)
│   ├── game-nlhe/      # NLHEゲームロジック (CardConfig, TreeConfig, ActionTree)
│   ├── eval/           # rust_poker ラッパー (equity, hand strength)
│   ├── cli/            # バイナリ: コマンドラインソルバー
│   └── py/             # オプション: PyO3 Python バインディング
└── solver-core/src/
    ├── lib.rs
    ├── node.rs          # CFRNode 相当
    ├── trainer.rs       # CFRPlusTrainer
    └── game.rs          # Game / GameNode トレイト定義
```

**Cargo.toml 依存案 (workspace-level):**

```toml
[workspace]
members = ["crates/*"]

[workspace.dependencies]
rayon = "1.8"
rust_poker = { git = "https://github.com/kmurf1999/rust_poker" }
# postflop-solver は fork して game-nlhe から参照 or 内部 API 参考にして自作
bincode = "2.0.0-rc.3"
serde = { version = "1", features = ["derive"] }
anyhow = "1"
```

**コアの構造体案:**

```rust
// crates/solver-core/src/node.rs
pub struct CFRNode {
    pub regret_sum: Vec<f32>,
    pub strategy_sum: Vec<f32>,
    pub num_actions: usize,
}

impl CFRNode {
    pub fn current_strategy(&self) -> Vec<f32> {
        let pos: Vec<f32> = self.regret_sum.iter().map(|r| r.max(0.0)).collect();
        let total: f32 = pos.iter().sum();
        if total > 0.0 { pos.iter().map(|r| r / total).collect() }
        else { vec![1.0 / self.num_actions as f32; self.num_actions] }
    }
    pub fn average_strategy(&self) -> Vec<f32> {
        let total: f32 = self.strategy_sum.iter().sum();
        if total > 0.0 { self.strategy_sum.iter().map(|s| s / total).collect() }
        else { vec![1.0 / self.num_actions as f32; self.num_actions] }
    }
}

// crates/solver-core/src/game.rs
pub trait Game: Send + Sync {
    type State: Clone + Send + Sync;
    fn chance_outcomes(&self) -> Vec<(Self::State, f64)>;
    fn is_terminal(&self, state: &Self::State, history: &[Action]) -> bool;
    fn current_player(&self, history: &[Action]) -> usize;
    fn legal_actions(&self, state: &Self::State, history: &[Action]) -> Vec<Action>;
    fn payoff(&self, state: &Self::State, history: &[Action]) -> f64;
    fn infoset_key(&self, state: &Self::State, history: &[Action]) -> InfosetKey;
}
```

## 5. 既存 OSS 活用 vs 自作のトレードオフ

### オプション A: postflop-solver を直接クレートとして使用

| メリット | デメリット |
|---|---|
| NLHE 固有ロジック (バンチング効果・スート同型) が既製品 | AGPL-3.0 ライセンス (商用に制約) |
| 高速 SIMD 実装が即利用可能 | 2023 年 10 月開発停止・breaking changes 無通告 |
| CFR アルゴリズム (DCFR) が実証済み | 内部設計を理解しにくく学習目的に反する |

### オプション B: fork して改造

| メリット | デメリット |
|---|---|
| AGPL のまま独自改変可能 | fork 管理コスト、アップストリームと乖離 |
| 必要な部分だけ切り出せる | ライセンス問題は残る |

### オプション C: 内部 API を参考に自作 (推奨)

| メリット | デメリット |
|---|---|
| MIT/Apache 2.0 ライセンスで自由に展開 | 初期実装コスト大 (2 〜 4 週間) |
| 学習目的に完全合致・全コードを把握 | スート同型・バンチング効果は後回し |
| Python 実装との直接対応が取れる | 性能チューニングは別途必要 |

**推奨:** オプション C (内部参照のみ自作)。Phase 3 はスポット数が少なく学習目的であり、AGPL の制約はモバイル展開 (Phase 4) で問題になる。エクイティ計算のみ `rust_poker` (MIT ライセンス) を使用する。

## 6. 移植プラン (段階的)

### Stage 1: Kuhn を Rust 移植 (1 〜 2 週間)
- `solver-core` に `Game` トレイト + `CFRPlusTrainer` を実装
- `game-nlhe` の代わりに `game-kuhn` クレートで Kuhn を実装
- Python の `expected_value()` と小数点以下 4 桁一致することを検証

### Stage 2: Leduc を Rust 移植 (1 〜 2 週間)
- `game-leduc` クレートを追加
- `exploitability()` (Best Response) を Rust 実装
- Python CFR+ と Rust CFR+ の均衡戦略が一致することを確認

### Stage 3: NLHE フロップ単一スポット (3 〜 4 週間)
- `eval` クレート: `rust_poker` で range vs range equity を計算
- `game-nlhe` クレート: CardConfig (レンジ文字列パース)、ActionTree (ベットサイズ離散化)、ゲーム木走査
- フロップ固定 (例: `Td9d6h`) で SRP IP c-bet スポットを解く
- 既知の GTO ソルバー (GTO Wizard 等) と戦略の方向性を比較

### Stage 4: 抽象化・最適化 (2 〜 3 週間)
- スート同型による情報集合削減
- ターン/リバーのカードバケット抽象化
- rayon によるマルチスレッド並列化
- 解データのバイナリシリアライズ (bincode) → Flutter アプリへ配信

## 7. テスト戦略

1. **単体テスト (Rust):** CFRNode の `current_strategy` / `average_strategy` が Python 実装と同一の数値を返すこと (f64 精度で誤差 < 1e-9)
2. **結合テスト (Kuhn/Leduc):** Python の `exploitability()` と Rust 版が 1000 イテレーション後に < 1e-4 の差であること
3. **スナップショットテスト:** フロップ `Td9d6h` の SRP IP c-bet スポットで、1 万イテレーション後のノード戦略を JSON で保存し回帰テスト
4. **エクイティ整合性:** `rust_poker` の `approx_equity()` と既知の equity 計算ツールの結果が < 0.5% の差

## 8. 性能目標

| スポット | 目標時間 | 根拠 |
|---|---|---|
| Kuhn (Rust) | < 0.1 秒 / 10,000 反復 | Python で ~1 秒 → 10x 改善見込み |
| Leduc (Rust) | < 5 秒 / 10,000 反復 | Python で ~30 秒 → 6x 改善 |
| NLHE フロップ単一 | **< 5 分** / exploitability < 0.5% pot | M シリーズ Mac (Apple Silicon) で 8 コア並列 |

`postflop-solver` の実績では A10o+ でフロップ単一スポットを数分で解いており、rayon 並列化 + f32 演算で達成可能と見る。

## 9. 未解決の論点

1. **ライセンス**: `rust_poker` の正確なライセンス確認 (MIT と記載されているが Cargo.toml を精査要)
2. **レンジ表現の正規化**: `"66+,A8s+"` をどの内部形式 (ビットマスク 1326 エントリ) に変換するか
3. **ターンのチャンスノード分岐数**: フロップ後のターンカードは最大 47 枚 × スート同型削減。これをフルツリーで走査するか MCCFR でサンプリングするかは Stage 4 で決定
4. **exploitability の高速化**: NLHE スケールでの Best Response 計算は O(レンジ × ノード数) となり重い。反復数のマイルストーンで近似値チェックに留めるか
5. **PyO3 バインディング**: Python バインディング (py クレート) が Phase 4 前に必要かは UI 設計次第

## 10. 次の具体的アクション (Phase 3 着手時の最初の 3 ステップ)

1. **`poker-solver` ワークスペースを作成**: `cargo new --lib crates/solver-core` + `Cargo.toml` のワークスペース設定。`Game` トレイトと `CFRPlusTrainer` のスケルトンをコンパイル通るレベルで書く
2. **Kuhn を Rust 移植して検証**: `crates/game-kuhn` を実装し、Python の `cfr_plus.py` と同一の Kuhn 均衡値 (Nash: P0 bet freq ≈ 1/3) が Rust でも出ることを `cargo test` で確認。これで `Game` トレイト設計の妥当性を固める
3. **`eval` クレートで equity 計算を検証**: `rust_poker` を依存に追加し、典型レンジ (例: `QQ-22,AQs-A2s` vs `66+,A8s+`) × ボード `Td9d6h` の equity が既知の値と一致することをテスト。これで NLHE ゲームロジックの土台を確保する
