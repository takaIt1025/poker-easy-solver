# solution-export 拡張: EV / ActionPath / SpotBundle

- **日付**: 2026-05-16
- **関連Phase**: Phase 3 Stage 4 → Phase 4 接続
- **変更ファイル**:
  - `crates/solution-export/proto/spot_solution.proto` (スキーマ拡張)
  - `crates/solution-export/src/encode.rs` (新フィールド埋め込み + history パーサ)
  - `crates/solution-export/src/io.rs` (`write_spot_bundle` / `read_spot_bundle` 追加)
  - `crates/solution-export/src/lib.rs` (再エクスポート更新)
  - `crates/solution-export/tests/round_trip.rs` (追加テスト 4 件)
  - `crates/solution-export/examples/export_batch.rs` (新規 — 複数スポット一括)
  - `crates/solution-export/examples/export_td9d6h.rs` (新フィールド対応)

## 背景 / 動機

log 34 で初版を切ったときに「次の改善余地」として挙げた 3 点を実装:

1. **EV を持つフィールド** (Phase 4 学習モードの基礎)
2. **history の構造化** (Dart 側で文字列パース不要にする)
3. **バッチエクスポート** (Phase 4 の初期バンドル想定)

## 変更内容

### スキーマ拡張 (後方互換)

```protobuf
// 新規追加
enum ActionKind {
  ACTION_UNSPECIFIED = 0;
  ACTION_CHECK = 1;
  ACTION_FOLD = 2;
  ACTION_CALL = 3;
  ACTION_BET_33 = 10;
  ACTION_BET_75 = 11;
  ACTION_BET_150 = 12;
  ACTION_RAISE = 20;
  ACTION_ALLIN = 21;
}

message ActionPath { repeated ActionKind actions = 1; }

message InfosetStrategy {
  // 既存フィールド (変更なし)
  string player = 1;
  string history = 2;       // 互換用に残存
  uint32 combo_idx = 3;
  repeated float probs = 4 [packed = true];
  // 新規追加
  ActionPath action_path = 5;
  optional float ev = 6;
}

message SpotMeta {
  // 既存 (変更なし)
  ...
  // 新規追加
  uint32 iterations = 11;
  optional float total_ev = 12;
  optional float exploitability = 13;
}

// 新規メッセージ (バッチ配信用)
message SpotBundle {
  uint32 schema_version = 1;
  repeated SpotSolution spots = 2;
}
```

- `schema_version` は据え置き (1) — フィールド番号を維持しているので proto3 後方互換ルール上は破壊変更なし

### history → ActionKind のパース

`encode.rs::parse_history_string` で Rust の `format!("{:?}", &Vec<Action>)` 出力を Action 列に
逆パース。`Vec<Action>::fmt::Debug` の出力フォーマットに依存する点に注意 (ユニットテスト 3 件で保護)。

### バッチエクスポート

`SpotBundle` を作る `encode_bundle()` と、I/O 関数 `write_spot_bundle` / `read_spot_bundle` を追加。
example `export_batch.rs` で 3 ボード (Td9d6h, Ah7d2c, Ks8h3s) × 1000 反復を一括書き出し。

## 検証結果

### テスト 12/12 pass

- 既存 round-trip 4 件 (pre-existing, 互換維持)
- 新規 4 件 (action_path 構造 / iterations & EV 保持 / bundle round-trip / root path 確認)
- 内部 4 件 (history パーサ + ActionKind 変換)

### Td9d6h 単一エクスポート

- 1000 反復 → 4214 infoset → 200 KB → round-trip OK
- ActionPath フィールド込みでも前バージョンとほぼ同サイズ

### バッチエクスポート (3 ボード × 1000 反復)

```
[td9d6h_btn_vs_bb_srp] iter=1000 EV=+5.127 elapsed=5.9s → 4214 infoset
[ah7d2c_btn_vs_bb_srp] iter=1000 EV=+4.663 elapsed=5.7s → 3990 infoset
[ks8h3s_btn_vs_bb_srp] iter=1000 EV=+4.158 elapsed=5.8s → 4200 infoset
書き出し: artifacts/spots_demo.bundle.pb (660 KB)
```

3 ボード合計 12,404 infoset / **660 KB**。Phase 4 設計書の「初期バンドル 20-30 スポット」を
全部含めても **6-7 MB 程度** で収まる見込み (圧縮なしで)。

## 学び / 論文との対応

### proto3 の optional フィールド

`optional float ev = 6;` のように optional キーワードを使うと、prost 生成コードでは
`Option<f32>` になる。proto3 では当初削除された機能だが、proto 3.15 以降で復活。
「未設定」と「ゼロ値」を区別したい場合に必須。EV 未計算ノード vs 計算済み EV=0 を
区別するためここで採用。

### スキーマ進化のお作法

- フィールド番号は **絶対に再利用しない** (proto3 の不文律)
- 既存フィールドの **削除** は型互換性を破る → `reserved` キーワードで予約しておく
- 新規フィールドは optional or repeated にしておけば古いクライアントが無視できる

今回は新規フィールド追加のみで既存削除なし → 旧 `.pb` ファイルもそのまま読める。

## 実戦への示唆

学習プロジェクトとしては「**プロトコル進化を実体験できる**」点が価値:
- バイナリ規格を一度作って、後から拡張するときに何を守るべきか
- スキーマバージョン管理の必要性 (今回は版を据え置き、破壊変更時に上げる)

## 次のステップ

- **D (Phase 4 着手)**: Flutter プロジェクト初期化 → .pb 読み込み
- EV を `InfosetStrategy.ev` に計算ロジック付きで埋める (現状は optional のみ、未計算)
- 圧縮 (`.pb.gz`) 対応 — 6-7 MB で済むなら不要かも
- スポットのカタログ (どのボードを bundle に含めるか) の選定

## 既知の制限

- `history` 文字列 (互換用) と `action_path` (新) の両方を持つので冗長性あり。
  schema_version 2 で `history` を `reserved` にする計画。
- ActionPath の値域は `BetSize` enum (Pot33/75/150) のみカバー。ベットサイズ追加時に
  enum 拡張が必要。
