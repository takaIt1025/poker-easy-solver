# Phase 3 Stage 4: シリアライズ層 設計メモ

> Phase 3 ソルバー (NLHE フロップ単一スポット) の解を Phase 4 (Flutter モバイル) に渡すための **最小プロトタイプ** 設計。
> Phase 4 設計書 (`phase4-design.md`) で確定済みの protobuf 採用を Phase 3 段階で先取り実装する。

## 確定事項 (Phase 4 設計書より)

- **シリアライズ形式**: protobuf (Rust 側 `prost`、Dart 側 `protobuf` v6)
- **理由**: bincode は開発停止、FlatBuffers は Dart 事例少、protobuf は Google 公式・Flutter 全プラットフォーム対応
- **配信モデル**: ファイル配信型 (FFI なし)

## Phase 3 段階でやること (最小)

Flutter アプリ着手前に、Rust 側で次を完成させる:

1. `.proto` スキーマ確定 (`proto/spot_solution.proto`)
2. `prost` で Rust 構造体生成 (build.rs)
3. `NLHERangeCFRTrainer` の最終戦略 → `SpotSolution` 変換関数
4. ファイル書き出し (`.pb` バイナリ + 圧縮版 `.pb.gz`)
5. 読み込み round-trip テスト (書いて読んで同値性確認)

## クレート構成案

```
crates/
├── solver-core/
├── game-nlhe/
├── nlhe-solver/
└── solution-export/      ← 新規
    ├── Cargo.toml
    ├── build.rs          # prost-build で .proto → .rs 生成
    ├── proto/
    │   └── spot_solution.proto
    └── src/
        ├── lib.rs
        ├── encode.rs     # Trainer → SpotSolution
        └── decode.rs     # SpotSolution → 検証用構造体
```

クレート分離の理由:
- `prost`/`prost-build` の依存を solver-core に持ち込まない
- 将来 (Phase 4) Dart 生成コードを別ディレクトリに置く際、`.proto` の所有者が明確

## .proto スキーマ (Phase 4 設計書を踏襲)

```protobuf
syntax = "proto3";
package poker_easy_solver.v1;

// ボードカードは 0-51 (rank * 4 + suit)。Phase 3 フロップは 3 枚。
message SpotMeta {
  string spot_id            = 1;
  repeated uint32 board     = 2;
  float pot                 = 3;
  float ip_stack            = 4;
  float oop_stack           = 5;
  repeated string bet_sizes = 6;   // 例: ["33", "75", "150", "allin"]
  uint32 schema_version     = 7;
  bytes  checksum           = 8;   // SHA256 of strategies blob
}

message RangeVector {
  repeated float weights = 1 [packed = true];  // 1326 combos × confidence
}

// infoset_id は学習時に生成する連番。infoset_key (String) との対応は別マップに保存
message InfosetStrategy {
  uint64 infoset_id    = 1;
  repeated float probs = 2 [packed = true];
  float ev             = 3;
}

// 各 infoset の意味を復元するためのアクション履歴 (デバッグ・学習 UI 用)
message InfosetMeta {
  uint64 infoset_id           = 1;
  string player               = 2;   // "oop" or "ip"
  repeated string action_path = 3;   // 例: ["check", "bet75"]
  string combo                = 4;   // 例: "AsKs"
}

message SpotSolution {
  SpotMeta meta                       = 1;
  RangeVector ip_range                = 2;
  RangeVector oop_range               = 3;
  repeated InfosetStrategy strategies = 4;
  repeated InfosetMeta infoset_metas  = 5;  // 任意 (デバッグ時のみ含める)
}
```

### infoset_id の設計

現状 `RangeCFR` の infoset_key は `String` (例: `"oop|AsKs|check"`)。
Flutter 側で扱いやすくするため、**書き出し時に連番 u64 にマップ** する:

```rust
// solution-export 内
pub struct InfosetIdAllocator {
    next: u64,
    map: HashMap<String, u64>,
}
```

学習時はキーで管理し、エクスポート時のみ ID 化するのが lazy で良い。

## 実装ステップ (おそらく 1-2 セッション)

1. `crates/solution-export/` 作成 + Cargo.toml
2. `proto/spot_solution.proto` 配置 + `build.rs` で生成確認
3. `NLHERangeCFRTrainer` の `oop_strategy()` / `ip_strategy()` を全 infoset 取得できる API に拡張
   (現状はパス指定でしか取れない。`fn all_infosets() -> Vec<(String, InfosetData)>` を足す)
4. `encode_spot_solution(trainer, meta) -> SpotSolution` 関数
5. ファイル書き出し + SHA256 計算
6. 単体テストで round-trip (encode → decode → 元の戦略と一致)
7. example: `cargo run --example export_spot -p solution-export --release`
   → `artifacts/td9d6h.pb` を生成

## 着手タイミング

DCFR / Exploitability の subagent 完了後、それらを統合してから着手。
理由: exploitability を SpotMeta に含めるか判断したい (含めると Flutter で品質バッジを出せる)。

## 開いている設計判断

| 項目 | 候補 | 暫定方針 |
|---|---|---|
| 圧縮 | gzip / zstd / 無圧縮 | gzip (Phase 4 設計書) |
| 確率の量子化 | `float` / `uint16` (0-65535) | float (まずは精度優先) |
| EV を全 infoset で持つか | yes / no | optional フィールド、書き出し時フラグ切替 |
| バージョニング | `schema_version` のみ | フィールド番号を後方互換に厳守 |

## 関連リンク

- 上流設計: `phase4-design.md` セクション 1
- ソルバー実体: `crates/nlhe-solver/src/range_cfr.rs`
- 既存解 example: `crates/nlhe-solver/examples/convergence.rs`
