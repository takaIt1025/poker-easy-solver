# Flutter HandMatrix Widget の最小実装

- **日付**: 2026-05-16
- **関連Phase**: Phase 4
- **変更ファイル**: `mobile/lib/widgets/hand_matrix.dart`, `mobile/lib/widgets/hand_matrix_demo.dart`, `mobile/test/hand_matrix_test.dart`

## 背景 / 動機

Phase 4 設計書 (`docs/phase4-design.md` セクション 4) の「169 セル ハンドマトリクス」を具体化するための初期実装。学習者が GTO 戦略を直感的に把握できる UI の中核部品を、まずは単体で動かせる状態まで作る。

## 変更内容

- `mobile/lib/widgets/hand_matrix.dart` を新規追加:
  - `HandCellData` (row/col/label/actionFreqs) と `HandMatrix` Widget。
  - 内部に `CustomPainter` 実装を持ち、13x13 = 169 セルを `Canvas.drawRect` で 1 回ずつ描画。
  - 各セルは選択中アクションの確率を `Color.lerp(白, actionColors[selectedAction], freq)` の輝度ヒートマップとして塗る。
  - 輝度が高い (>0.5) セルではラベルを白文字に切り替え視認性を確保。
  - `RepaintBoundary` でレイヤ分離し、`shouldRepaint` は `identical(cells)` 比較で差分再描画。
  - `GestureDetector.onTapUp` の局所座標から `(row, col)` を算出し `onCellTap` を発火。
  - `aggregateStrategiesToCells(List<InfosetStrategy>)` ヘルパー: combo_idx → (i, j) → (rank, suit) → ペア/suited/offsuit 分類 → row/col 決定 → 単純平均で 169 セルに集約。
- `mobile/lib/widgets/hand_matrix_demo.dart`: ランダム頻度で 169 セルを表示するプレビュー Widget (ChoiceChip でアクション切替、タップ時に下部に詳細表示)。
- `mobile/test/hand_matrix_test.dart`: 集約ロジックのユニットテスト 5 件。

## 学び / 論文との対応

- combo_idx → (i, j) の C(52,2) lexicographic 列挙は `eval::Range` の Rust 側順序と一致させる必要がある (Phase 3 で固定された規約)。テスト内では `cardsToComboIdx` で逆引きすることで実装と独立に検算できる。
- ハンドマトリクスの「対角=ペア、上三角=suited、下三角=offsuit」は実戦的なレンジ可視化の標準。本実装では仕様に従い row=col に対角、AA を (12,12)、AKs を (12,11)、AKo を (11,12) に配置 (= AA が右下、22 が左上)。
- `CustomPainter` は 169 個の `Widget` を `Element` 化するより圧倒的に軽く、設計書 §4 の推奨に沿う。

## 次のステップ

- `SpotDetailScreen` から `HandMatrix` を呼び出して実データ (assets/spots/td9d6h.pb 等) を表示する統合作業。
- アクションラベルの動的取得 (`SpotMeta.actionLabels`)、混合戦略モード (縦分割積み上げ)、セルタップで詳細 BottomSheet 表示などの段階的な拡張。
- 重み付き平均 (レンジ重み × 戦略確率) への置き換え (現状は単純平均)。
