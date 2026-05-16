# Phase 3 → Phase 4 シリアライズ層 (`solution-export` クレート) 実装

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 Stage 4 → Phase 4 接続
- **変更ファイル**:
  - `crates/solution-export/` (新規クレート一式)
    - `Cargo.toml`
    - `proto/spot_solution.proto`
    - `build.rs` (prost-build で .proto → Rust 生成)
    - `src/lib.rs`, `src/encode.rs`, `src/io.rs`
    - `tests/round_trip.rs`
    - `examples/export_td9d6h.rs`
  - `crates/nlhe-solver/src/range_cfr.rs` — `board` フィールド追加 + `active_*_combos()` 公開

## 背景 / 動機

Phase 4 (Flutter モバイル) 設計書 (`docs/phase4-design.md`) で **protobuf 採用**を確定済み。
Phase 3 段階で「Rust ソルバーの解を protobuf としてファイルに書き出す」最小実装を仕上げ、
Phase 4 着手時に Dart 側へ同じ `.proto` を渡せば即読み込めるようにする。

直前のセッションで `docs/phase3-stage4-serialization-design.md` に方針メモを書いていた
ものを実装に落とした。

## 変更内容

### クレート構成

```
crates/solution-export/
├── Cargo.toml          # prost 0.13 + prost-build + sha2 + tempfile (dev)
├── proto/
│   └── spot_solution.proto
├── build.rs            # prost-build::compile_protos
├── src/
│   ├── lib.rs          # 再エクスポート + SCHEMA_VERSION
│   ├── encode.rs       # NLHERangeCFRTrainer → SpotSolution + SHA256
│   └── io.rs           # write/read/verify_checksum
├── tests/
│   └── round_trip.rs   # 4 件: encode 構造 / round-trip / checksum OK & NG
└── examples/
    └── export_td9d6h.rs
```

### .proto スキーマ (最上位)

```protobuf
message SpotSolution {
  SpotMeta meta = 1;
  RangeVector oop_range = 2;    // 1326 要素の重みベクトル
  RangeVector ip_range = 3;
  repeated InfosetStrategy strategies = 4;
}

message InfosetStrategy {
  string player        = 1;    // "oop" or "ip"
  string history       = 2;    // Rust `{:?}` 形式 (例: "[Check, Bet(Pot75)]")
  uint32 combo_idx     = 3;    // 0-1325
  repeated float probs = 4 [packed = true];
}

message SpotMeta {
  string spot_id = 1;
  repeated uint32 board = 2;            // 0-51
  float pot, ip_stack, oop_stack;
  repeated string action_labels = 6;    // ルートノードでの順序
  string oop_range_text, ip_range_text;
  uint32 schema_version = 9;
  bytes checksum = 10;                  // SHA256 of strategies
}
```

### 検証結果

- 全 4 round-trip テスト pass:
  - `encode_produces_meta_and_strategies` — meta フィールド + probs 健全性
  - `round_trip_file_preserves_content` — write → read で同値性
  - `checksum_validates_after_roundtrip` — checksum が一致
  - `checksum_fails_when_strategy_mutated` — 改竄を検出

- Td9d6h スポット (1000 反復) の実エクスポート:
  - infoset 数: **4214**
  - ファイルサイズ: **203 KB** (生 protobuf、未圧縮)
  - 書き出し + 読み戻し + checksum 検証 すべて OK

### サイズ感の考察

Phase 4 設計書 (`phase4-design.md`) では「フロップ単一・ベット 2 択で 5-10 MB」と
見積もっていたが、実測は **200 KB** と 1 桁少ない。原因:

- アクション 5 択 × 4 byte (float) × 4214 行 ≒ 84 KB が本体
- 残り 120 KB は history 文字列 + meta + protobuf 構造オーバーヘッド

→ 仮にターン/リバー全列挙でノード数が 100 倍 (40 万) に増えても **20 MB 程度**で収まる
見込み。bundle 制約 (iOS/Android で 100MB) には余裕。圧縮 (gzip) は当面不要。

## 学び / 論文との対応

### prost エコシステムの感触

- `prost-build` を build.rs で 1 行呼ぶだけで `.proto` → Rust 構造体生成が完結
- 生成された構造体は `prost::Message` トレイト経由で `encode_len()` / `encode()` / `decode()`
- `derive(PartialEq, Clone, Debug)` も自動付与されるので、round-trip 比較が `assert_eq!`
  1 行で書ける

### Rust の所有権と protobuf の Option<MessageField>

`SpotMeta` などのネストメッセージは Rust 側で `Option<SpotMeta>` として現れる
(proto3 は all-optional のため)。`solution.meta.as_ref().unwrap()` がイディオム。
Cap'n Proto や FlatBuffers の zero-copy アプローチと違い、prost は素直なデコード
(構造体への完全コピー) なので、ファイル全体をメモリに乗せる前提なら問題なし。

### 設計上の妥協点 (今後の改善余地)

- **action_labels はルートのみ**メタに記録。各ノードの probs 長は legal_actions に
  依存して可変。Flutter 側で `history` 文字列を再パースして legal_actions を導出する
  設計 — Dart 実装時に再パーサを書くか、`InfosetStrategy` に `actions` を per-row で
  持たせる拡張を検討する必要がある。

- **history は Rust `{:?}` の文字列**。Phase 4 で Dart からは「不透明な一意キー」として
  扱う前提だが、Dart 側で「次に何を選んだら子ノードか」を計算するにはこの文字列の
  文法 (例: `[Check, Bet(Pot75)]`) を Dart 側でも理解できる形に合わせる必要がある。
  protobuf レベルで構造化 (例: `repeated Action actions`) する方が将来的に楽。

- **EV は未保存**。設計メモでは optional フィールド案だったが、現状は probs のみ。
  Phase 4 で学習モード (EV 差分表示) を作る段階で追加する。

## 実戦への示唆

シリアライズ層は学習プロジェクトの中で **CFR とは独立した技術領域**だが、
「Rust → Flutter にデータを渡す最小経路」を一度自分で組むと、Phase 4 着手時の
不確実性が大幅に減る。学習用ツールとしての完成形 (= 自分のスマホで GTO を引ける)
へ向けたインフラの最も大きな1つが片付いた。

## 次のステップ

Phase 3 / Phase 4 接続の準備としては:

1. **EV を InfosetStrategy に optional で追加** (Flutter 学習モードの基礎)
2. **history を構造化** (`message ActionPath { repeated Action actions = 1; }` を proto に
   追加し、Dart 側のパース不要にする)
3. **gzip 圧縮版** (`.pb.gz`) で書き出すユーティリティを追加 — Phase 4 設計書方針
4. **複数スポットのバッチエクスポート** (Phase 4 初期バンドルの 20-30 スポット相当)

並列して Phase 3 Stage 4 の他項目:

- DCFR チューニング (log 32 の続き) — 学習関心が高ければ
- NLHE への exploitability 適用 — 反復停止条件の自動化
