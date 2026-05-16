# Riverpod 導入 + Rust↔Dart ゴールデンテスト + HandMatrix 統合

- **日付**: 2026-05-16
- **関連Phase**: Phase 4 (Flutter モバイル)
- **変更ファイル**:
  - `mobile/pubspec.yaml` (`flutter_riverpod: ^2.6.1`)
  - `mobile/lib/providers.dart` (新規)
  - `mobile/lib/main.dart` (Riverpod 化 + HandMatrix 統合)
  - `mobile/lib/spot_repository.dart` (`formatComboIndex` 公式修正)
  - `mobile/test/widget_test.dart` (ProviderScope 対応)
  - `mobile/test/combo_index_golden_test.dart` (新規)
  - `crates/eval/src/range.rs` (Rust 側ゴールデンテスト追加)

## 背景 / 動機

Phase 4 のメイン UI (169 セル ハンドマトリクス) と状態管理基盤 (Riverpod) を一気通貫で整える。
あわせて、`combo_idx` の解釈が Rust と Dart で一致していることを **ゴールデンテスト** で
固定化する。後者は前回の log 38 で「仕様ズレリスクあり」と書いていた箇所。

## 変更内容

### 1. Riverpod 導入

`flutter_riverpod: ^2.6.1` を追加。`providers.dart` で 2 つの Provider:

- `spotRepositoryProvider: Provider<SpotRepository>`
- `bundleProvider: FutureProvider<SpotBundle>`

`main.dart` のルートを `ProviderScope` でラップし、`SpotListScreen` を `ConsumerWidget` に
変更して `ref.watch(bundleProvider).when(loading/error/data)` で非同期を扱う。

### 2. **ゴールデンテストで発見した重大なバグ**

Dart 側 `formatComboIndex` が **Rust の `index_to_combo` と一致していなかった**。

| 規約 | 公式 |
|---|---|
| Rust (正) | `idx = h * (h - 1) / 2 + l` (h > l) |
| Dart (誤) | 単純な `i < j` 二重ループ |

例:
- `idx=0`: Rust → `(Card 1, Card 0)` = `"2d2c"`、Dart (誤) → `(Card 0, Card 1)` = `"2c2d"`
- `idx=100`: Rust → `"5h4d"`、Dart (誤) → `"2c???"`

つまり今までの表示が **全部間違いだった**。`formatComboIndex` を Rust 公式準拠に書き直し、
ゴールデン値 8 件 (0/1/2/50/100/500/1000/1325) を `mobile/test/combo_index_golden_test.dart` と
`crates/eval/src/range.rs` の両方に同じ値で記述。

両方が pass してはじめて「Rust ↔ Dart 仕様一致」と言える。次に proto スキーマや combo 番号
規約を変えたときも、このテストが落ちれば即気付ける。

### 3. HandMatrix を SpotDetailScreen に統合

subagent A (`logs/2026-05-16-39-hand-matrix-widget.md`) で実装された `HandMatrix` Widget を
`SpotDetailScreen` の中央に配置。`ChoiceChip` でアクションを切り替えると `selectedAction` が
更新されて再描画。これでようやく **GTO の戦略を 169 セルで一目把握できる UI** が動く。

主な配置:
- 上: メタブロック (board / pot / range / iter / EV)
- 中: `ChoiceChip` のアクション切替
- 中央: `HandMatrix(cells, size, selectedAction, actionColors)`
- 下: 該当アクションの説明テキスト

## 検証結果

- Rust workspace test: **137 件 pass / 0 失敗**
  - 内 1 件は新規ゴールデンテスト `combo_index_golden_values_for_cross_language_check`
- Flutter analyze: **No issues found**
- Flutter test: **14 件 pass** (起動 + HandMatrix + ゴールデン 8 件 + その他)

## 学び / 論文との対応

### ゴールデンテストの価値

ゴールデンテストは「実装内容」よりも「**実装の振る舞いを言語間で固定する**」ことに価値がある。
今回は `formatComboIndex` のバグを「テスト書こうとして実装をなぞった瞬間」に発見した。
**先にゴールデンを書く** ことの利点を実体験。

### Riverpod が解く問題

`SpotRepository` を StatefulWidget で持ち回ると以下が辛い:
- 複数画面で同じ `loadBundle` Future を共有 (キャッシュ) しにくい
- テストで Mock を差し込みにくい
- 子 Widget へ参照を渡すボイラープレートが多い

Riverpod の `Provider` でこれが全て解決。`FutureProvider` で非同期も簡潔に書ける
(`AsyncValue.when` パターン)。学習目的の小規模アプリでもプロビジネスロジックの整理は早く
入れた方が後で得をするはず。

## 実戦への示唆

UI 上で 169 セル の色合いを見ると、戦略の **構造** (= どのハンド類型が同じ動きをするか) が
直感的に把握できる。例えば AA, KK 等のオーバーペアが同色 = 同じアクションを取る、
ミドルポケットがマージナルカラー、ローポケットが別カラーなど。
これは個別 combo を読むだけでは見えにくい構造。

## 次のステップ

- **history を辿って子ノードに入れる UI**: 現状はルート (history=[]) のみ。`action_path` を
  使ってツリーをブラウズできるようにする
- **混合戦略の表示**: 現状は selectedAction の輝度のみ。1 セルを縦分割して全アクションを
  積み上げ表示する CustomPainter 拡張
- **クイズモード**: ランダムスポット → ユーザーがアクション選択 → 正解 (EV 差) を表示
- **iOS シミュレータ / macOS デスクトップ でのスクリーンショット**: 実機での見た目を
  ユーザー側で確認

## 既知の制限

- アクションパレットは 7 色だけハードコード (action_labels が 7 を超えると色不足)
- `HandMatrix` は単純平均 (レンジウェイト未対応)
- ChoiceChip 切替時にマトリクス全体を再描画 (`identical` 比較を使えば差分のみ)
