/// GTO Wizard 風のポーカーテーブル可視化 Widget。
///
/// 緑フェルトの楕円テーブルの周りに 6 ポジション (UTG/HJ/CO/BTN/SB/BB)
/// を角丸長方形で配置し、中央に POT 額と大きい白カード 3 枚を表示する。
/// アクティブな 2 ポジションは緑グロー、BTN にディーラーボタン (白丸 + D)。
library;

import 'dart:math' as math;

import 'package:flutter/material.dart';

class TableSeat {
  final String position;
  final double stack;
  final bool active;
  final bool dealer;

  const TableSeat({
    required this.position,
    required this.stack,
    this.active = false,
    this.dealer = false,
  });
}

class PokerTableView extends StatelessWidget {
  final List<TableSeat> seats;
  final List<int> board;
  final double pot;
  final double aspectRatio;

  const PokerTableView({
    super.key,
    required this.seats,
    required this.board,
    required this.pot,
    this.aspectRatio = 0.62,
  });

  /// ポジションごとの楕円上の角度 (Flutter は y 下向きなので上は負 sin)。
  static const _seatAngles = <String, double>{
    'CO': -2.4,
    'UTG': -1.0,
    'BTN': -0.7,
    'SB': 0.0,
    'BB': 1.0,
    'HJ': 2.4,
  };

  /// 画像のレイアウトに合わせた配置:
  ///   上: UTG / BTN
  ///   左: CO / HJ
  ///   右: SB
  ///   下: BB
  static const _seatAnglesV2 = <String, double>{
    'UTG': -1.6,    // 上左
    'BTN': -0.6,    // 上右
    'CO': math.pi - 0.5,  // 左 (やや上)
    'SB': 0.0,      // 右
    'HJ': math.pi - 1.6,  // 左下に近い → 実際は左
    'BB': 1.2,      // 下右寄り
  };

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final w = constraints.maxWidth;
        final h = w * aspectRatio;
        return Container(
          width: w,
          height: h,
          color: Colors.black,
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 20),
          child: Stack(
            clipBehavior: Clip.none,
            children: [
              Positioned.fill(child: CustomPaint(painter: _FeltPainter())),
              // 中央: POT + Board
              Center(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      'POT: ${pot.toStringAsFixed(0)}',
                      style: const TextStyle(
                        color: Color(0xFFE6E84A),
                        fontSize: 16,
                        fontWeight: FontWeight.w700,
                        letterSpacing: 1.0,
                      ),
                    ),
                    const SizedBox(height: 10),
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        for (final c in board) ...[
                          _BigCardChip(card: c),
                          const SizedBox(width: 6),
                        ],
                      ],
                    ),
                  ],
                ),
              ),
              // シート
              for (final seat in seats) _seatPositioned(seat, w, h),
            ],
          ),
        );
      },
    );
  }

  Widget _seatPositioned(TableSeat seat, double w, double h) {
    final angle = _seatAnglesV2[seat.position] ?? _seatAngles[seat.position] ?? 0;
    final innerW = w - 32;
    final innerH = h - 40;
    final cx = w / 2;
    final cy = h / 2;
    final rx = innerW * 0.46;
    final ry = innerH * 0.50;
    const seatW = 70.0;
    const seatH = 48.0;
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

class _FeltPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final rect = Rect.fromLTWH(0, 0, size.width, size.height);
    final rrect = RRect.fromRectAndRadius(rect, Radius.circular(size.height / 2));

    // フェルト緑のグラデーション (中央が明るい)
    final shader = RadialGradient(
      center: Alignment.center,
      radius: 0.9,
      colors: [
        const Color(0xFF1F7A55),
        const Color(0xFF0E4F3A),
      ],
    ).createShader(rect);
    canvas.drawRRect(rrect, Paint()..shader = shader);

    canvas.drawRRect(
      rrect,
      Paint()
        ..color = const Color(0xFF34D399).withValues(alpha: 0.15)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5,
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
    final glow = isActive
        ? [
            BoxShadow(
              color: const Color(0xFF34D399).withValues(alpha: 0.6),
              blurRadius: 16,
              spreadRadius: 1,
            ),
          ]
        : null;
    final borderColor =
        isActive ? const Color(0xFF34D399) : Colors.white.withValues(alpha: 0.18);
    final textColor = isActive ? const Color(0xFF34D399) : Colors.white70;
    return Stack(
      clipBehavior: Clip.none,
      children: [
        Container(
          decoration: BoxDecoration(
            color: const Color(0xFF1A1A1A),
            borderRadius: BorderRadius.circular(8),
            border: Border.all(color: borderColor, width: 2),
            boxShadow: glow,
          ),
          padding: const EdgeInsets.symmetric(vertical: 4, horizontal: 6),
          alignment: Alignment.center,
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Text(
                seat.position,
                style: TextStyle(
                  color: textColor,
                  fontSize: 12,
                  fontWeight: FontWeight.w700,
                  letterSpacing: 0.5,
                ),
              ),
              const SizedBox(height: 1),
              Text(
                seat.stack.toStringAsFixed(seat.stack % 1 == 0 ? 0 : 1),
                style: TextStyle(color: textColor, fontSize: 12),
              ),
            ],
          ),
        ),
        if (seat.dealer)
          Positioned(
            right: -6,
            top: -8,
            child: Container(
              width: 20,
              height: 20,
              decoration: BoxDecoration(
                color: Colors.white,
                shape: BoxShape.circle,
                boxShadow: [
                  BoxShadow(
                      color: Colors.black.withValues(alpha: 0.4),
                      blurRadius: 4),
                ],
              ),
              alignment: Alignment.center,
              child: const Text(
                'D',
                style: TextStyle(
                  color: Color(0xFFC97B0E),
                  fontSize: 12,
                  fontWeight: FontWeight.w900,
                ),
              ),
            ),
          ),
      ],
    );
  }
}

class _BigCardChip extends StatelessWidget {
  final int card;
  const _BigCardChip({required this.card});

  @override
  Widget build(BuildContext context) {
    final rank = card ~/ 4;
    final suit = card % 4;
    const ranks = '23456789TJQKA';
    const suitSymbols = ['♣', '♦', '♥', '♠'];
    final isRed = suit == 1 || suit == 2;
    final color = isRed ? const Color(0xFFD32F2F) : Colors.black87;
    return Container(
      width: 44,
      height: 60,
      decoration: BoxDecoration(
        color: Colors.white,
        borderRadius: BorderRadius.circular(6),
        boxShadow: [
          BoxShadow(
            color: Colors.black.withValues(alpha: 0.3),
            blurRadius: 4,
            offset: const Offset(0, 2),
          ),
        ],
      ),
      alignment: Alignment.center,
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Text(
            ranks[rank],
            style: TextStyle(
              color: color,
              fontSize: 22,
              fontWeight: FontWeight.w800,
              height: 1.0,
            ),
          ),
          Text(
            suitSymbols[suit],
            style: TextStyle(color: color, fontSize: 18, height: 1.0),
          ),
        ],
      ),
    );
  }
}
