/// 169 セルのポーカーハンドマトリクス Widget。
///
/// 配置 (GTO Wizard 系の慣習):
/// - 左上 = AA、右下 = 22 (対角はペア)
/// - 右上 (row < col) = suited
/// - 左下 (row > col) = offsuit
///
/// row/col は 0..12 で、`rank_index = 12 - row` の関係。
/// 選択中アクションの確率を輝度 (= 透明度) として `actionColors[selectedAction]`
/// の濃淡で塗る。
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
  /// 0..12 に対応する行インデックス。**0 = A、12 = 2** (左上が AA)。
  final int row;

  /// 0..12 に対応する列インデックス。**0 = A、12 = 2** (左上が AA)。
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
///
/// 各セルは混合戦略を **横方向の積み上げ帯** で表示する
/// (GTO Wizard 系の慣習): 左から `actionFreqs[i]` の幅で `actionColors[i]` を
/// 塗り、合計幅 = セル幅 = 100%。
class HandMatrix extends StatelessWidget {
  /// 1326 combos の戦略を 169 セル に集約したデータ。
  final List<HandCellData> cells;

  /// マトリクス全体の正方形サイズ (px)。
  final double size;

  /// アクション別の色 (例: [Colors.grey, Colors.green, ...])。
  /// `cell.actionFreqs[i]` を `actionColors[i]` で塗る。
  /// 長さは `cell.actionFreqs.length` 以上を期待する。
  final List<Color> actionColors;

  /// セルタップ時のコールバック (オプション)。
  final void Function(HandCellData)? onCellTap;

  const HandMatrix({
    super.key,
    required this.cells,
    required this.size,
    required this.actionColors,
    this.onCellTap,
  });

  @override
  Widget build(BuildContext context) {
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
  final List<Color> actionColors;

  _HandMatrixPainter({
    required this.cells,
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
    final emptyPaint = Paint()..color = const Color(0xFF2A2A2A);

    for (final cell in cells) {
      final left = cell.col * cellW;
      final top = cell.row * cellH;
      final rect = Rect.fromLTWH(left, top, cellW, cellH);

      if (cell.actionFreqs.isEmpty) {
        // 該当 combo が無いセル: 暗灰色で埋めるのみ。
        canvas.drawRect(rect, emptyPaint);
        canvas.drawRect(rect, borderPaint);
        _drawLabel(canvas, cell.label, rect, cellH, Colors.white38);
        continue;
      }

      // 混合戦略を「左から右」に積み上げ表示。
      // 浮動小数誤差を吸収するため最後のアクションでセル右端まで埋める。
      double xCursor = left;
      final n = cell.actionFreqs.length;
      for (var i = 0; i < n; i++) {
        final freq = cell.actionFreqs[i].clamp(0.0, 1.0);
        final color = i < actionColors.length
            ? actionColors[i]
            : Colors.grey;
        final segmentW = (i == n - 1)
            ? (left + cellW - xCursor)
            : cellW * freq;
        if (segmentW > 0) {
          canvas.drawRect(
            Rect.fromLTWH(xCursor, top, segmentW, cellH),
            Paint()..color = color,
          );
        }
        xCursor += cellW * freq;
      }

      canvas.drawRect(rect, borderPaint);
      // ラベルはセル中央に白文字 (背景がカラフルなので)。
      _drawLabel(canvas, cell.label, rect, cellH, Colors.white);
    }
  }

  void _drawLabel(
    Canvas canvas,
    String label,
    Rect rect,
    double cellH,
    Color textColor,
  ) {
    final tp = TextPainter(
      text: TextSpan(
        text: label,
        style: TextStyle(
          color: textColor,
          fontSize: cellH * 0.32,
          fontFamily: 'monospace',
          fontWeight: FontWeight.w600,
          shadows: const [
            Shadow(color: Colors.black87, blurRadius: 1.5),
          ],
        ),
      ),
      textDirection: TextDirection.ltr,
    )..layout(maxWidth: rect.width);
    tp.paint(
      canvas,
      Offset(
        rect.left + (rect.width - tp.width) / 2,
        rect.top + (rect.height - tp.height) / 2,
      ),
    );
  }

  @override
  bool shouldRepaint(covariant _HandMatrixPainter old) {
    return !identical(old.cells, cells) ||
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
/// 集約規則 (左上=AA, 右下=22, 右上=suited, 左下=offsuit):
/// - combo_idx → 2 枚のカード (rank, suit) に展開
/// - ペア (rank r): row = col = 12 - r
/// - suited (同スート): 高ランク → row、低ランク → col → 右上 (row < col)
/// - offsuit: 高ランク → col、低ランク → row → 左下 (row > col)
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
    final hr = r1 > r2 ? r1 : r2; // 高ランク
    final lr = r1 > r2 ? r2 : r1; // 低ランク
    if (r1 == r2) {
      // ペア: row = col = 12 - rank
      row = 12 - r1;
      col = 12 - r1;
    } else if (s1 == s2) {
      // suited (右上): 高ランクが row (上)、低ランクが col (右)
      row = 12 - hr;
      col = 12 - lr;
    } else {
      // offsuit (左下): 低ランクが row (下)、高ランクが col (左)
      row = 12 - lr;
      col = 12 - hr;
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
      // 該当 combo が無いセルは actionFreqs を **空** にする (= "empty cell")。
      // 全 0 ベクトルにすると、描画側の「最後のアクションで右端まで埋める」処理
      // (浮動小数誤差を吸収するための実装) が最後の色 (例: AllIn) でセル全体を
      // 塗ってしまうため。
      final List<double> freqs;
      if (c > 0) {
        freqs = List<double>.filled(probsLen, 0.0);
        for (var k = 0; k < probsLen; k++) {
          freqs[k] = sums[idx][k] / c;
        }
      } else {
        freqs = const <double>[];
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

/// `combo_idx` (0..1325) → (low, high) (low < high, それぞれ 0..51)。
/// Rust 側 `eval::range::index_to_combo` と同じ規約: `idx = h*(h-1)/2 + l`。
/// `mobile/test/combo_index_golden_test.dart` でゴールデン値を保護。
(int, int)? _comboIndexToCards(int comboIdx) {
  if (comboIdx < 0 || comboIdx >= 1326) return null;
  var higher = 1;
  while (higher * (higher - 1) ~/ 2 <= comboIdx) {
    higher++;
  }
  higher--;
  final lower = comboIdx - higher * (higher - 1) ~/ 2;
  return (lower, higher);
}

/// (row, col) → "AA" / "AKs" / "AKo" のような hand class ラベル。
/// 座標: 左上=AA(0,0)、右下=22(12,12)。`row` が `col` 未満なら suited (右上)、
/// 超過なら offsuit (左下)。
String _cellLabel(int row, int col) {
  const ranks = '23456789TJQKA';
  String rankAt(int idx) => ranks[12 - idx];
  if (row == col) {
    final r = rankAt(row);
    return '$r$r';
  }
  // 高ランクは min(row, col) のセル、低ランクは max(row, col) のセル。
  final hi = row < col ? row : col;
  final lo = row < col ? col : row;
  final high = rankAt(hi);
  final low = rankAt(lo);
  final suffix = row < col ? 's' : 'o';
  return '$high$low$suffix';
}
