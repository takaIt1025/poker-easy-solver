/// GTO Wizard 風のポーカーテーブル可視化 Widget。
///
/// 楕円テーブルの周りに 6 ポジション (UTG / HJ / CO / BTN / SB / BB) を
/// 配置し、中央に POT 額と board cards を表示する。アクティブな 2 ポジション
/// (例: BTN vs BB SRP) は緑のアウトラインで強調する。
library;

import 'dart:math' as math;

import 'package:flutter/material.dart';

/// 1 ポジション分の表示データ。
class TableSeat {
  final String position; // 'UTG' / 'HJ' / 'CO' / 'BTN' / 'SB' / 'BB'
  final double stack;
  /// アクティブ (実際にアクションを行うプレイヤー) かどうか。
  final bool active;
  /// ディーラーボタンを付けるか (BTN のみ true)。
  final bool dealer;

  const TableSeat({
    required this.position,
    required this.stack,
    this.active = false,
    this.dealer = false,
  });
}

/// 楕円テーブル Widget。
class PokerTableView extends StatelessWidget {
  /// 6 シートのデータ。順序は描画位置とは無関係 (内部で position 文字列で配置決定)。
  final List<TableSeat> seats;

  /// ボードカード (Rust 側 `eval::Card(u8)` の生値、`rank * 4 + suit`)。
  final List<int> board;

  /// ポット (chips)。
  final double pot;

  /// 表示の縦横比 (高さ / 幅)。
  final double aspectRatio;

  const PokerTableView({
    super.key,
    required this.seats,
    required this.board,
    required this.pot,
    this.aspectRatio = 0.55,
  });

  /// ポジションごとの楕円上の角度 (radian、Flutter 座標 = y 下向き)。
  static const _seatAngles = <String, double>{
    'CO': -2.0,    // 上 (やや左)
    'BTN': -1.0,   // 上 (やや右)
    'SB': 0.0,     // 右
    'BB': 1.0,     // 下 (やや右)
    'UTG': 2.0,    // 下 (やや左)
    'HJ': math.pi, // 左
  };

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final w = constraints.maxWidth;
        final h = w * aspectRatio;
        return SizedBox(
          width: w,
          height: h,
          child: Stack(
            clipBehavior: Clip.none,
            children: [
              // テーブル本体 (角丸長方形)
              Positioned.fill(
                child: CustomPaint(painter: _TableShapePainter()),
              ),
              // 中央: POT + Board
              Center(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      'POT: ${pot.toStringAsFixed(0)}',
                      style: const TextStyle(
                        color: Colors.white70,
                        fontSize: 14,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                    const SizedBox(height: 6),
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        for (final c in board) ...[
                          _CardChip(card: c),
                          const SizedBox(width: 4),
                        ],
                      ],
                    ),
                  ],
                ),
              ),
              // 6 ポジションの席
              for (final seat in seats) _positionSeat(seat, w, h),
            ],
          ),
        );
      },
    );
  }

  Widget _positionSeat(TableSeat seat, double w, double h) {
    final angle = _seatAngles[seat.position] ?? 0;
    final cx = w / 2;
    final cy = h / 2;
    final rx = w * 0.46;
    final ry = h * 0.50;
    const seatW = 64.0;
    const seatH = 44.0;
    final dx = rx * math.cos(angle);
    final dy = ry * math.sin(angle);
    return Positioned(
      left: cx + dx - seatW / 2,
      top: cy + dy - seatH / 2,
      width: seatW,
      height: seatH,
      child: _SeatChip(seat: seat),
    );
  }
}

class _TableShapePainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final rect = Rect.fromLTWH(0, 0, size.width, size.height);
    final shrunk = rect.deflate(8);
    final rrect =
        RRect.fromRectAndRadius(shrunk, Radius.circular(size.height / 2));

    canvas.drawRRect(rrect, Paint()..color = const Color(0xFF1B1B1B));
    canvas.drawRRect(
      rrect,
      Paint()
        ..color = const Color(0xFF424242)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2,
    );
  }

  @override
  bool shouldRepaint(covariant CustomPainter old) => false;
}

class _SeatChip extends StatelessWidget {
  final TableSeat seat;
  const _SeatChip({required this.seat});

  @override
  Widget build(BuildContext context) {
    final isActive = seat.active;
    final borderColor = isActive ? const Color(0xFF66BB6A) : Colors.white24;
    final textColor = isActive ? const Color(0xFF66BB6A) : Colors.white70;
    return Stack(
      clipBehavior: Clip.none,
      children: [
        Container(
          decoration: BoxDecoration(
            color: Colors.black54,
            borderRadius: BorderRadius.circular(40),
            border: Border.all(color: borderColor, width: 2),
          ),
          alignment: Alignment.center,
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Text(
                seat.position,
                style: TextStyle(
                  color: textColor,
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                ),
              ),
              Text(
                seat.stack.toStringAsFixed(seat.stack % 1 == 0 ? 0 : 1),
                style: TextStyle(color: textColor, fontSize: 11),
              ),
            ],
          ),
        ),
        if (seat.dealer)
          Positioned(
            right: -4,
            bottom: -2,
            child: Container(
              width: 16,
              height: 16,
              decoration: BoxDecoration(
                color: Colors.white,
                shape: BoxShape.circle,
                border: Border.all(color: Colors.black54),
              ),
              alignment: Alignment.center,
              child: const Text(
                'D',
                style: TextStyle(
                  color: Colors.black87,
                  fontSize: 10,
                  fontWeight: FontWeight.bold,
                ),
              ),
            ),
          ),
      ],
    );
  }
}

class _CardChip extends StatelessWidget {
  final int card; // Rust 側 Card.0 (rank * 4 + suit)
  const _CardChip({required this.card});

  @override
  Widget build(BuildContext context) {
    final rank = card ~/ 4;
    final suit = card % 4;
    const ranks = '23456789TJQKA';
    const suitSymbols = ['♣', '♦', '♥', '♠'];
    final isRed = suit == 1 || suit == 2;
    final bg = isRed ? const Color(0xFFB71C1C) : const Color(0xFFE0E0E0);
    final fg = isRed ? Colors.white : Colors.black87;
    return Container(
      width: 28,
      height: 40,
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(4),
      ),
      alignment: Alignment.center,
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Text(
            ranks[rank],
            style: TextStyle(
              color: fg,
              fontSize: 18,
              fontWeight: FontWeight.bold,
              height: 1.0,
            ),
          ),
          Text(
            suitSymbols[suit],
            style: TextStyle(color: fg, fontSize: 12, height: 1.0),
          ),
        ],
      ),
    );
  }
}
