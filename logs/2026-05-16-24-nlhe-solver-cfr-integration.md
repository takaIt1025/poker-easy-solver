# nlhe-solver クレート: NLHE CFR ソルバー統合

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 Stage 3 (NLHE フロップ単一スポット)
- **変更ファイル**:
  - `crates/nlhe-solver/Cargo.toml` (新規)
  - `crates/nlhe-solver/src/lib.rs` (新規)

## 背景 / 動機

`game-nlhe` (アクション木) と `eval` (equity 計算) の両クレートが完成し、
CFR ソルバー本体を組み立てる段階。

`docs/phase3-detailed-design.md` セクション 4 の CFR 統合仕様に沿って
`nlhe-solver` クレートを実装し、NLHE フロップ単一スポットを実際に解く。

## 変更内容

### `NLHEPostflopGame`

`solver-core::Game` トレイトを NLHE ポストフロップ向けに実装した構造体。

```
配牌 (チャンスノード) = (OOP combo idx, IP combo idx) の全有効ペア
    ↓ 事前列挙 → pairs[]
アクション木 = game-nlhe::PostflopGame
payoff      = per-pair equity × pot (事前キャッシュ)
```

**設計上のキーポイント:**

| 項目 | 決定 | 理由 |
|---|---|---|
| State 型 | `(usize, usize)` | OOP/IP それぞれの combo インデックス |
| infoset キー | `"<history>\|oop:<i>"` / `"<history>\|ip:<j>"` | 手札は自分だけが知る |
| payoff | `payoff_oop(equity_cache[(i,j)])` | フォールド/ショーダウン共通 |
| equity | `eval::EquityCalc::exact` で per-pair 事前計算 | CFR 中は配列参照のみ |

#### per-pair equity の事前計算

```rust
fn pair_equity(c1a, c1b, c2a, c2b, board, calc) -> f64 {
    // combo_i 単体レンジ vs combo_j 単体レンジで EquityCalc::exact を呼ぶ
    // フロップ固定なら 1081 ランアウトの平均を返す
}
```

AA vs KK のような小さいレンジ (36 ペア) では一瞬。
BTN vs BB の大きなレンジ (~500 × ~500 = 250K ペア) はキャッシュを活用しても
数秒かかるため、Phase 3 Stage 4 で並列化 + ベクトル化を予定。

#### ランタイムアーキテクチャ

```
CFRTrainer<NLHEPostflopGame>
    train(iterations):
        for each pair (i, j) in pairs:         # チャンスノード列挙
            cfr(state=(i,j), history=[], p0, p1)
                → 内部は既存 solver-core::CFRTrainer と同じロジック
    
    nodes: HashMap<"[…]|oop:42" → CFRNode>     # per-combo の regret/strategy
```

この設計で既存の `CFRTrainer<G>` を**そのまま再利用**できる。
`NLHECFRNode` (2D レイアウト) は将来の性能最適化時に置き換える。

### `train(game, iterations) -> CFRTrainer`

利便性のためのラッパー関数。

### `oop_avg_strategy / ip_avg_strategy`

訓練済みトレーナーから per-combo の平均戦略を抽出するヘルパー。

### テスト (8 件)

| テスト | 検証内容 |
|---|---|
| `pair_count_aa_vs_kk` | AA (6) × KK (6) = 36 ペア |
| `chance_probs_sum_to_one` | チャンス確率の正規化 |
| `aa_equity_vs_kk_is_high` | AA vs KK equity > 80% (実戦値と整合) |
| `payoff_fold_oop` | OOP フォールド時の利得 = 0 (未コミット) |
| `payoff_fold_ip` | IP フォールド時の OOP 利得 = 10 (ポット) |
| `cfr_trains_without_panic` | 100 回反復でパニックなし |
| `cfr_oop_ev_positive_with_aa` | AA vs KK: OOP EV > 0 |
| `oop_bets_frequently_with_nuts` | AA でのベット頻度 > チェック頻度 |

全ワークスペース 88 テスト合格。

## 学び / 論文との対応

### per-combo infoset のトレードオフ

「1 combo = 1 CFRNode」のアプローチは設計書の `NLHECFRNode` (2D) とは異なるが、
**既存 CFRTrainer を完全再利用できる**最小変更実装として有効。

メモリ量: combo 数 (最大 1326) × tree ノード数 (~5) × アクション数 (~4) × 8 byte
= ~200KB 程度。問題なし。

性能ボトルネックは per-pair equity 事前計算 (O(M²) × runouts)。
AA vs KK (36 ペア): ~0.5 秒。BTN vs BB full range (~250K ペア): ~数分。

Phase 3 Stage 4 での最適化候補:
1. equity 計算を rayon で並列化
2. 2D `NLHECFRNode` で CFR 内のキャッシュ効率向上

### CFRTrainer の「定和ゲーム」での動作

このゲームは出力 = `payoff_OOP` であり、真にゼロ和ではない (合計 = starting_pot)。
しかし既存 CFRTrainer の符号反転 (`sign = -1 for player 1`) は
「P1 は P0 の利得を最小化する」という定和ゲームの性質と等価で、
戦略収束に問題はない。

### AA vs KK の実戦示唆

テスト結果: OOP (AA) は Check より Bet を多用し、EV > 0。
実戦でも AA でのポストフロップ c-bet は high EV となるが、
相手レンジが KK だけという極端なシナリオでの検証。
より現実的なシナリオは Phase 3 Stage 3 の BTN vs BB SRP フロップテストで行う。

## 次のステップ

1. **BTN open vs BB call、フロップ `Td9d6h` での SRP テスト**
   - OOP (BB): `QQ-22,AQs-A2s,KJs-K9s,QJs-Q9s,JTs-J9s,T9s,98s` 等
   - IP (BTN): `AA-QQ,AKs-ATs,KQs-KJs,QJs` 等
   - 両者のルートでの平均戦略を出力・確認
2. **既存ソルバー (GTO Wizard) との戦略比較**
3. (将来) equity 事前計算の rayon 並列化
