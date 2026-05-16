# Phase 4 詳細設計書: モバイル配信型 GTO 学習アプリ (Flutter + バイナリシリアライズ)

> Sonnet 4.6 subagent による調査・設計成果。Phase 3 (Rust ソルバー) 完了後の Flutter モバイルアプリ実装の指針。

## 前提

- **対象ゲーム**: NLHE ポストフロップ単一スポット (Phase 3 成果物)
- **配信モデル**: 解データ配信型 (PC で事前計算 → Flutter アプリにバンドル or DL)
- **目的**: 個人開発・学習。サーバーレスで動く学習ツール

## セクション 1: 解データのフォーマット

### 1 ファイルに含まれる内容

| フィールド | 内容 | 型 |
|---|---|---|
| `meta` | ゲーム状況メタ (ボード、ポット、スタック、ポジション、ベットツリー設定) | 構造体 |
| `board` | フロップ 3 枚 + ターン/リバー (5 枚まで) | `u8[5]` |
| `pot` | ポットサイズ | `f32` |
| `stacks` | IP/OOP 両者の残りスタック | `[f32; 2]` |
| `ranges` | IP/OOP 両者の初期レンジ (1326 コンボ × 確率) | `[[f32; 1326]; 2]` |
| `strategies` | 各 infoset → 各アクションの戦略確率分布 | HashMap<infoset_id, Vec<f32>> |
| `evs` | 各 infoset の EV (任意、表示用) | HashMap<infoset_id, f32> |
| `version` | スキーマバージョン | `u16` |
| `checksum` | SHA256 | `[u8; 32]` |

### バイナリフォーマット比較

| 方式 | メリット | デメリット | Dart サポート |
|---|---|---|---|
| **bincode** | Rust 簡単 | 開発停止 (v3.0.0 最終)、Dart 非対応 | × |
| **protobuf** | 言語間互換◎、公式 Dart サポート | 生成コード管理が必要 | ◎ |
| **FlatBuffers** | zero-copy、サイズ最小 | flatc 管理、Dart 事例少 | ○ |
| **MessagePack** | コンパクト、多言語 | 知名度低め | ○ |
| 自作バイナリ | 完全制御 | メンテ大変 | − |

### 推奨: **protobuf**

理由:
1. Google 公式 Dart パッケージ `protobuf` v6.0.0 (Flutter 全プラットフォーム対応)
2. Rust 側は `prost` クレートでシームレスに使える
3. スキーマ (`.proto`) がドキュメント代わりになる
4. bincode は開発停止 (メンテナ撤退)。FlatBuffers の zero-copy 恩恵は今回のユースケースで過剰
5. 後方互換ルール (`proto3` のフィールド番号維持) でスキーマ進化が安全

```protobuf
syntax = "proto3";

message SpotMeta {
  string spot_id      = 1;
  repeated uint32 board = 2;
  float pot           = 3;
  float ip_stack      = 4;
  float oop_stack     = 5;
  repeated float bet_sizes = 6;
  uint32 schema_version    = 7;
  bytes  checksum          = 8;
}

message RangeVector {
  repeated float weights = 1 [packed = true];
}

message InfosetStrategy {
  uint64 infoset_id      = 1;
  repeated float probs   = 2 [packed = true];
  float ev               = 3;
}

message SpotSolution {
  SpotMeta meta                        = 1;
  RangeVector ip_range                 = 2;
  RangeVector oop_range                = 3;
  repeated InfosetStrategy strategies = 4;
}
```

### ファイルサイズ見積もり

代表的 SRP IP c-bet スポット (フロップ 1 ストリート、ベット 3 択):

- infoset 数: 100 万〜200 万
- 1 infoset: 8 (id) + 12 (probs×3) + 4 (ev) ≒ 24 bytes
- 合計: 48 MB raw → protobuf packed + gzip で **25-35 MB**
- ベット 1 択 + ターン/リバー省略で **5-10 MB**

**方針**: バンドル版はフロップ単一・ベット 2 択で 10 MB 以内。ターン/リバーは DL 版で。

## セクション 2: Flutter アプリのアーキテクチャ

### 状態管理: **Riverpod 推奨**

| ライブラリ | 学習コスト | 個人開発適性 | 非同期対応 |
|---|---|---|---|
| **Riverpod** | 中 | ◎ | ◎ |
| Bloc | 高 | △ (ボイラープレート多) | ◎ |
| Provider | 低-中 | ○ | △ |

理由: Flutter Favorite、`FutureProvider`/`AsyncNotifier` でボイラープレートなしに非同期処理可、継続性のリスク低。

### 画面フロー

```
SpotListScreen → SpotDetailScreen → StrategyScreen
                                       ↓ セルタップ
                                   HandDetailBottomSheet
                                       ↓ (学習モード)
                                   QuizScreen (EV 差分表示)
```

### オフラインファースト

```
assets/spots/*.pb         ← バンドル済み (20-30 spots)
documents/spots/*.pb      ← DL 済みキャッシュ
```

ダウンロードは `dio` + カスタム `DownloadManager`。

### ディレクトリ構造

```
lib/
├── main.dart
├── app/
│   └── router.dart            # go_router
├── features/
│   ├── spot_list/
│   ├── strategy/
│   │   ├── hand_matrix_painter.dart   # CustomPainter
│   │   └── hand_detail_sheet.dart
│   └── quiz/
├── data/
│   ├── spot_repository.dart
│   └── proto/                 # 生成コード
└── core/
    ├── models/
    └── utils/
```

## セクション 3: 更新メカニズム

### 初期バンドル: 20-30 スポット

選定基準:
- ポジション: BTN vs BB SRP、CO vs BB SRP、BTN vs BB 3bet pot
- テクスチャ: dry/wet/paired/low/monotone 各 3-5 ボード
- 合計 200-300 MB (iOS/Android の許容範囲)

### 追加配信: **Firebase Storage**

| 選択肢 | メリット | デメリット |
|---|---|---|
| **Firebase Storage** | 無料 5GB、公式 Flutter SDK | プロジェクト設定が必要 |
| Supabase Storage | オープンソース | 非公式 Flutter SDK |
| 静的 CDN | 最安 | 認証・版管理を自前 |

### バージョニング + 整合性

```json
{
  "version": 2,
  "spots": [{
    "id": "btn_vs_bb_srp_kh7d2c",
    "filename": "btn_vs_bb_srp_kh7d2c.pb.gz",
    "size_bytes": 8741032,
    "sha256": "a3f1c2...",
    "schema_version": 1
  }]
}
```

- 起動時にマニフェスト fetch → ローカルと比較
- SHA256 で整合性検証 (tamper/破損検出)
- `schema_version` が旧ならば自動再 DL

### 更新通知 UX

- バックグラウンドチェック: 起動時 + 毎日 1 回
- インアプリバナー「N 件の新スポットあり」→ タップで DL 画面
- 強制更新なし (学習用途のため)

## セクション 4: 戦略可視化 UI

### 169 セル ハンドマトリクスの描画

**CustomPainter を強く推奨**:

- 169 個の Widget は `setState` ごとに全リビルドで重い
- `CustomPainter` は `Canvas.drawRect` × 169 回の直接描画でコスト最小
- 色補間は `Color.lerp` (例: fold=赤、call=青、bet=緑)

```dart
class HandMatrixPainter extends CustomPainter {
  final List<HandCellData> cells;
  final int selectedAction;

  @override
  void paint(Canvas canvas, Size size) {
    final cellW = size.width / 13;
    final cellH = size.height / 13;
    for (final cell in cells) {
      final color = _actionColor(cell.strategyProbs, selectedAction);
      canvas.drawRect(
        Rect.fromLTWH(cell.col * cellW, cell.row * cellH, cellW - 1, cellH - 1),
        Paint()..color = color,
      );
    }
  }
}
```

### ベットサイズごとの色分け

- **単一アクションモード**: スライダーで「fold / call / bet 1/3 / bet 2/3 / raise」を選択、選択アクションの混合比を輝度ヒートマップ
- **混合戦略モード**: 1 セルを縦分割で各アクション確率を積み上げ表示
- セルタップ → 詳細 BottomSheet で確率・EV を数値表示

### 高速描画

- `RepaintBoundary` でマトリクスを独立レイヤーに
- `shouldRepaint` で差分チェック
- protobuf decode は `compute()` (isolate) で UI スレッドをブロックしない

## セクション 5: 推奨技術スタックとトレードオフ

### 最小コスト構成

| 役割 | 採用 | 代替 | 選ばない理由 |
|---|---|---|---|
| シリアライズ | protobuf + `prost`/`protobuf` | FlatBuffers | Dart 事例少、zero-copy 過剰 |
| 状態管理 | Riverpod | Bloc | ボイラープレート多 |
| ルーティング | go_router | Navigator 2.0 直接 | 宣言的 URL ベース |
| 配信 | Firebase Storage | Supabase / 自前 CDN | 公式 SDK が最楽 |
| HTTP | dio | http | 進捗コールバック標準 |
| 描画 | CustomPainter | GridView + Container | リビルドコスト回避 |
| Rust→Dart | **不要** (配信型なので FFI 不要) | flutter_rust_bridge | 配信型ならファイル読みで完結 |

### リスクと対策

| リスク | 対策 |
|---|---|
| ファイルサイズ | バンドルはフロップ単一・ベット 2 択、ターン/リバーは DL |
| protobuf スキーマ変更 | フィールド番号維持 + `schema_version` で強制再 DL |
| Flutter Web | モバイルファースト、Web は Phase 5 以降 |
| Riverpod バージョン変動 | 公式マイグレーションガイド + `riverpod_lint` |
| bincode の代替 | postcard が後継候補だが Dart 非対応 → protobuf 一択 |

### 開発順序

1. **Phase 3 完了時**: Rust ソルバーに protobuf エクスポートコマンド追加
2. **Phase 4 開始**: Flutter プロジェクト作成 → ハードコードサンプルで UI 先行
3. **ステップ 3**: protobuf 生成コード組込 → 実 `.pb` ファイル読込で戦略マトリクス
4. **ステップ 4**: Firebase Storage + ダウンロード機能
5. **ステップ 5**: 学習クイズモード (QuizScreen) 追加

## まとめ

| 決定事項 | 採用 |
|---|---|
| シリアライズ | **protobuf** (Rust: prost, Dart: protobuf v6) |
| 状態管理 | **Riverpod** |
| 描画 | **CustomPainter** (169 セルヒートマップ) |
| 配信インフラ | **Firebase Storage** + SHA256 整合性チェック |
| Rust→Flutter 連携 | **ファイル配信** (FFI 不要) |
| 初期バンドル | **20-30 スポット**、フロップ単一、10 MB/ファイル以内 |

「個人開発・学習目的」の制約を守りつつ Phase 3 の Rust 資産をモバイル接続する最小の複雑さを実現する。Rust FFI や独自バイナリは採用せず、実績ある toolchain (protobuf + Riverpod + Firebase) でリスク最小化。

---

*設計書バージョン: 2026-05-16 / Phase 4 着手向け初版*
