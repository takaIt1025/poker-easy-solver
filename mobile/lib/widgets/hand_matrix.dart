/// 169 セルのポーカーハンドマトリクス Widget。
///
/// 13x13 の格子で「ペア (対角) / suited (row > col の上三角) / offsuit
/// (row < col の下三角)」を表示し、選択中アクションの確率を輝度
/// (= 透明度) として `actionColors[selectedAction]` の濃淡で塗る。
///
/// Phase 4 設計書 (`docs/phase4-design.md` セクション 4) の
/// "169 セル ハンドマトリクス" の最小実装。
library;

import 'package:flutter/material.dart';

import '../proto/spot_solution.pb.dart';

/// 1 セル分のデータ。
///
/// 169 個の固定セルに対し、同じ hand class (例: AA, AKs, AKo) に属する
/// combo の戦略を平均したものを保持する。
class HandCellData {
  /// 0..12 (2 → A) に対応する行インデックス。
  final int row;

  /// 0..12 (2 → A) に対応する列インデックス。
  final int col;

  /// 表示ラベル ("AA", "AKs", "AKo" など)。
  final String label;

  /// アクション別の頻度 (probs の平均)。
  /// 長さは戦略の `probs` と同じだが、空のセル (= 該当 combo が無い場合)
  /// は空リストになる。
  final List<double> actionFreqs;

  const HandCellData({
    required this.row,
    required this.col,
    required this.label,
    required this.actionFreqs,
  });
}

/// 169 セル ハンドマトリクス Widget。
class HandMatrix extends StatelessWidget {
  /// 1326 combos の戦略を 169 セル に集約したデータ。
  /// 各セルは 6 combo (ペア) / 4 combo (suited) / 12 combo (offsuit) の
  /// 重み付き平均だが、現状は単純平均。
  final List<HandCellData> cells;

  /// マトリクス全体の正方形サイズ (px)。
  final double size;

  /// 選択中アクションのインデックス (0..probs.length-1)。
  /// セルの色は `cell.actionFreqs[selectedAction]` を輝度として使う。
  final int selectedAction;

  /// アクション別の色 (例: [Colors.grey, Colors.green, ...])。
  /// 長さは `cell.actionFreqs.length` 以上を期待する。
  final List<Color> actionColors;

  /// セルタップ時のコールバック (オプション)。
  final void Function(HandCellData)? onCellTap;

  const HandMatrix({
    super.key,
    required this.cells,
    required this.size,
    required this.selectedAction,
    required this.actionColors,
    this.onCellTap,
  });

  @override
  Widget build(BuildContext context) {
    // CustomPainter で 169 セルを 1 回ずつ drawRect する。
    // タップ判定は GestureDetector + 座標 → (row, col) 変換で処理する。
    return SizedBox(
      width: size,
      height: size,
      child: GestureDetector(
        onTapUp: onCellTap == null
            ? null
            : (details) {
                final cellSize = size / 13;
                final col = (details.localPosition.dx / cellSize)
                    .floor()
                    .clamp(0, 12);
                final row = (details.localPosition.dy / cellSize)
                    .floor()
                    .clamp(0, 12);
                // cells は row-major 順なので index = row * 13 + col
                // とは限らない (任意順) ため線形探索で安全に取り出す。
                for (final cell in cells) {
                  if (cell.row == row && cell.col == col) {
                    onCellTap!(cell);
                    return;
                  }
                }
              },
        child: RepaintBoundary(
          child: CustomPaint(
            painter: _HandMatrixPainter(
              cells: cells,
              selectedAction: selectedAction,
              actionColors: actionColors,
            ),
            size: Size(size, size),
          ),
        ),
      ),
    );
  }
}

class _HandMatrixPainter extends CustomPainter {
  final List<HandCellData> cells;
  final int selectedAction;
  final List<Color> actionColors;

  _HandMatrixPainter({
    required this.cells,
    required this.selectedAction,
    required this.actionColors,
  });

  @override
  void paint(Canvas canvas, Size size) {
    final cellW = size.width / 13;
    final cellH = size.height / 13;

    final borderPaint = Paint()
      ..color = Colors.black54
      ..style = PaintingStyle.stroke
      ..strokeWidth = 0.5;

    for (final cell in cells) {
      final left = cell.col * cellW;
      final top = cell.row * cellH;
      final rect = Rect.fromLTWH(left, top, cellW, cellH);

      // 輝度 (= 透明度) の決定: 選択中アクションの確率を 0..1 に clamp。
      final freq = (selectedAction >= 0 &&
              selectedAction < cell.actionFreqs.length)
          ? cell.actionFreqs[selectedAction].clamp(0.0, 1.0)
          : 0.0;

      // 色の決定: selectedAction が actionColors の範囲外なら灰色にフォールバック。
      final baseColor = (selectedAction >= 0 &&
              selectedAction < actionColors.length)
          ? actionColors[selectedAction]
          : Colors.grey;

      // 背景は白、selectedAction の確率が高いほど baseColor が濃く乗る。
      // Color.lerp(背景, baseColor, freq) で単純な輝度ヒートマップに。
      final fillColor =
          Color.lerp(Colors.white, baseColor, freq) ?? baseColor;

      canvas.drawRect(rect, Paint()..color = fillColor);
      canvas.drawRect(rect, borderPaint);

      // ラベルをセル中央に描画。
      final textPainter = TextPainter(
        text: TextSpan(
          text: cell.label,
          style: TextStyle(
            // 輝度が高い = baseColor が濃い → 視認性のため白文字に切り替え。
            color: freq > 0.5 ? Colors.white : Colors.black87,
            fontSize: cellH * 0.32,
            fontFamily: 'monospace',
          ),
        ),
        textDirection: TextDirection.ltr,
      )..layout(maxWidth: cellW);
      final offset = Offset(
        left + (cellW - textPainter.width) / 2,
        top + (cellH - textPainter.height) / 2,
      );
      textPainter.paint(canvas, offset);
    }
  }

  @override
  bool shouldRepaint(covariant _HandMatrixPainter old) {
    // 参照同値なら差分なし。中身の比較は呼び出し側で StatelessWidget の
    // 再ビルドに任せる。
    return !identical(old.cells, cells) ||
        old.selectedAction != selectedAction ||
        !identical(old.actionColors, actionColors);
  }
}

// ===========================================================================
// 集約ヘルパー
// ===========================================================================

/// 戦略を hand class (169 セル) 別に集約する。
///
/// `strategies` は同一ノード (同一 player + history) の全 combo 戦略を想定。
/// 各 combo の `probs` 長は同じであるべき (異なる場合は最初の非空 probs に
/// 合わせ、不足分は 0 として扱う)。
///
/// 集約規則:
/// - combo_idx → 2 枚のカード (rank, suit) に展開
/// - ペア: row=col=rank
/// - suited (同スート): row=max(rank), col=min(rank) (= 上三角)
/// - offsuit: row=min(rank), col=max(rank) (= 下三角)
/// - 同じセルに集まった combo の probs を単純平均 (重み均等)
///
/// 戻り値は常に 169 要素。該当 combo が無いセルは `actionFreqs` が
/// `probsLen` 長の全 0 ベクトル。
List<HandCellData> aggregateStrategiesToCells(
  List<InfosetStrategy> strategies,
) {
  // probs 長を最初の非空エントリから推定。
  var probsLen = 0;
  for (final s in strategies) {
    if (s.probs.isNotEmpty) {
      probsLen = s.probs.length;
      break;
    }
  }

  // (row, col) → (sum, count)
  final sums = List<List<double>>.generate(
    169,
    (_) => List<double>.filled(probsLen, 0.0),
  );
  final counts = List<int>.filled(169, 0);

  for (final s in strategies) {
    final cards = _comboIndexToCards(s.comboIdx);
    if (cards == null) continue;
    final (i, j) = cards;
    final r1 = i ~/ 4;
    final r2 = j ~/ 4;
    final s1 = i % 4;
    final s2 = j % 4;
    final int row;
    final int col;
    if (r1 == r2) {
      // ペア。
      row = r1;
      col = r1;
    } else if (s1 == s2) {
      // suited: 高ランクを row に。
      row = r1 > r2 ? r1 : r2;
      col = r1 > r2 ? r2 : r1;
    } else {
      // offsuit: 低ランクを row に。
      row = r1 < r2 ? r1 : r2;
      col = r1 < r2 ? r2 : r1;
    }
    final idx = row * 13 + col;
    counts[idx] += 1;
    final n = s.probs.length < probsLen ? s.probs.length : probsLen;
    for (var k = 0; k < n; k++) {
      sums[idx][k] += s.probs[k];
    }
  }

  final cells = <HandCellData>[];
  for (var row = 0; row < 13; row++) {
    for (var col = 0; col < 13; col++) {
      final idx = row * 13 + col;
      final c = counts[idx];
      final freqs = List<double>.filled(probsLen, 0.0);
      if (c > 0) {
        for (var k = 0; k < probsLen; k++) {
          freqs[k] = sums[idx][k] / c;
        }
      }
      cells.add(HandCellData(
        row: row,
        col: col,
        label: _cellLabel(row, col),
        actionFreqs: freqs,
      ));
    }
  }
  return cells;
}

/// `combo_idx` (0..1325) → (i, j) (i < j, それぞれ 0..51)。
/// `spot_repository.dart::formatComboIndex` と同じ C(52,2) 列挙順。
(int, int)? _comboIndexToCards(int comboIdx) {
  var c = 0;
  for (var i = 0; i < 52; i++) {
    for (var j = i + 1; j < 52; j++) {
      if (c == comboIdx) return (i, j);
      c++;
    }
  }
  return null;
}

/// (row, col) → "AA" / "AKs" / "AKo" のような hand class ラベル。
String _cellLabel(int row, int col) {
  const ranks = '23456789TJQKA';
  if (row == col) {
    final r = ranks[row];
    return '$r$r';
  }
  // 仕様:
  //   suited は row > col (上三角): row が高ランク。
  //   offsuit は row < col (下三角): col が高ランク。
  final high = row > col ? ranks[row] : ranks[col];
  final low = row > col ? ranks[col] : ranks[row];
  final suffix = row > col ? 's' : 'o';
  return '$high$low$suffix';
}
