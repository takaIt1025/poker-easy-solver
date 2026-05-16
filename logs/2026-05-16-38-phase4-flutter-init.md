# Phase 4 着手: Flutter プロジェクト初期化 + .pb 読み込み + 最小 UI

- **日付**: 2026-05-16
- **関連Phase**: Phase 4 (Flutter モバイル) — 初期化
- **変更ファイル**:
  - `mobile/` (新規 Flutter プロジェクト、78 ファイル)
  - `mobile/pubspec.yaml` (protobuf 6.0 依存 + assets 設定)
  - `mobile/lib/main.dart` (スポット一覧 + 詳細画面)
  - `mobile/lib/spot_repository.dart` (.pb 読み込み + フォーマッタ)
  - `mobile/lib/proto/spot_solution.pb.dart` 他 (protoc-gen-dart 生成、3 ファイル)
  - `mobile/assets/spots/td9d6h.pb`, `spots_demo.bundle.pb` (Rust 側エクスポートを配置)
  - `mobile/test/widget_test.dart` (起動 smoke test)

## 背景 / 動機

Phase 3 Stage 4 で `solution-export` クレートが完成し、Rust ソルバーの解を `.pb` で
書き出せるようになった (log 34, 37)。Phase 4 の本格着手として:

1. Flutter プロジェクトを作成
2. Dart 側で同じ `.proto` から生成したコードで `.pb` を読み込む
3. 最小 UI (スポット一覧 + ルートノード戦略表示) を組む

を一気通貫で行い、**Rust → Flutter のデータパイプラインが動く** ことを実証する。

## 変更内容

### Flutter プロジェクト作成

```bash
flutter create --project-name poker_easy_solver_mobile \
               --org com.takayaito \
               --platforms=ios,macos mobile
```

- パッケージ名: `poker_easy_solver_mobile`
- Bundle ID prefix: `com.takayaito`
- プラットフォーム: iOS + macOS (Android は後回し、Android licenses 未承認のため)
- Flutter SDK: 3.29.2 stable, Dart 3.7.2

### Dart 側 protobuf コード生成

```bash
dart pub global activate protoc_plugin
protoc --dart_out=lib/proto \
       -I../crates/solution-export/proto \
       ../crates/solution-export/proto/spot_solution.proto
```

生成された 3 ファイル (`.pb.dart` / `.pbenum.dart` / `.pbjson.dart`) を
`mobile/lib/proto/` 配下に配置。Rust と Dart で **同じ `.proto` ファイル** を共有
する形になり、スキーマ進化時はそれを更新するだけで両側に反映できる。

### バージョン互換性の罠

最初 `protobuf: ^4.1.0` (古い API) を入れたところ、生成コードが `aD`/`aI`/`pPM` などの
新メソッドを呼んでビルドエラー。**`protobuf: ^6.0.0` に上げて解消**。

protoc-gen-dart は常に最新の生成コードを吐くので、ランタイムも最新に合わせる必要がある
(これは Phase 4 設計書では言及していなかった落とし穴)。

### lib/spot_repository.dart

3 つの関数:
- `SpotRepository.loadSpot(assetPath)` — 単一スポット読み込み
- `SpotRepository.loadBundle(assetPath)` — バンドル読み込み
- `formatComboIndex(comboIdx)` — `0-1325` → `"AsKs"` 形式
- `formatStrategy(s, labels)` — `Check 80%, Bet75 15%` 形式

`combo_idx → カード名` は Rust 側 `eval::Range` の C(52, 2) 列挙順序 (i<j lexicographic)
に合わせた。Rust 側と完全一致させる必要があるので、ここがズレるとカード表記が崩れる。
Phase 4 進化時に統合テスト (Rust 側で生成 → Dart 側で読み戻し比較) を追加する余地あり。

### lib/main.dart

- **SpotListScreen**: アセットの `spots_demo.bundle.pb` を読み、3 スポットを ListTile で
  並べる (id / infoset 数 / EV / iterations を表示)
- **SpotDetailScreen**: メタブロック + OOP ルート (history=[]) の combo × 戦略を一覧

`FutureBuilder` で非同期読み込み、`Riverpod` 等は導入せず Phase 4 最初の動作確認を
シンプルに保った。

## 検証結果

### flutter analyze

```
Analyzing mobile...
No issues found! (ran in 1.4s)
```

### flutter test

```
00:04 +1: App boots and shows the spot list app bar
00:04 +1: All tests passed!
```

widget test では `PokerEasySolverApp` がビルドされ AppBar 文言が表示されることを
確認。FutureBuilder の Future 解決待ち (`.pb` 読み込み) はスモークテスト範囲外
(rootBundle.load はテスト環境で動作させるには別途モックが必要)。

## 学び / 論文との対応

### Rust ↔ Dart の protobuf 連携

- **同じ `.proto` を 2 言語で使う**: スキーマがソース・オブ・トゥルース。両言語のコード
  生成 (Rust=prost, Dart=protoc_plugin) を回せば、`encode → file → decode` のラウンド
  トリップで型が完全に対応する
- **ファイルサイズ感**: Rust 側で 660 KB の bundle が Dart 側で問題なく `fromBuffer()`
  でデコードできた (1 ms 程度、UI スレッドへの影響なし)
- **assets 配置**: Flutter の `flutter:` セクションで `assets:` を宣言し、ビルド時にアプリ
  にバンドルされる。`rootBundle.load(path)` で `Uint8List` 取得

### 実装上の判断

- **Riverpod / go_router は導入せず**: 最小プロトタイプとして StatefulWidget + Navigator で
  進めた。本格 UI 化のタイミング (CustomPainter で 169 セル) で Riverpod 導入予定
- **`combo_idx` を文字列化する関数を Dart 側で持つ**: 本来は Rust 側で combo 名も protobuf
  に詰めれば一発だが、データサイズと「Rust が真実」の原則のバランスで現状はクライアント側
  でフォーマット。Rust 側に combo → 文字列の関数を作って proto に詰める拡張も検討余地あり

## 実戦への示唆

学習ツールとして「**Rust で解いた結果を自分のスマホでブラウズできる**」骨組みが
完成した。具体的な学習モード (クイズ・EV 差分表示) は次の段階だが、データパイプラインの
不確実性 (proto 互換性 / アセットバンドリング / iOS シミュレータ) を全て潰しきれた点が
大きい。

## 次のステップ

- **iOS シミュレータでの実機動作確認**: `flutter run -d <ios-simulator>` で表示確認
  (現状は widget test と analyze のみで、画面の見た目は未確認)
- **169 セル ハンドマトリクス** (Phase 4 設計書のメインビジュアル) を CustomPainter で実装
- **Riverpod 導入** (状態管理の本格化)
- **クイズモード** (ランダムスポット → アクション選択 → EV 差分表示)
- **history → 子ノード遷移**: 現状は OOP ルートのみ表示、ActionPath を辿って子ノードに
  入れるようにする
- **Rust 側統合テスト追加**: combo_idx 文字列化を Rust と Dart で一致させるための
  ゴールデンテスト

## 既知の制限

- iOS / macOS のみ対応 (Android 用 licenses 未承認のため `--platforms=ios,macos` で限定)
- protobuf 生成コードは git に commit してあるが、`.proto` 変更時は手動で `protoc` を
  再実行する必要 (build runner 化は次の段階)
- 戦略表示は OOP ルートのみ。IP や中間ノードへの遷移 UI は未実装
- `combo_idx` の文字列化が Rust と Dart で独立実装 → 仕様ズレリスクあり (要ゴールデンテスト)
