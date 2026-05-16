import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'proto/spot_solution.pb.dart';
import 'providers.dart';
import 'widgets/hand_matrix.dart';
import 'widgets/poker_table_view.dart';

void main() {
  runApp(const ProviderScope(child: PokerEasySolverApp()));
}

class PokerEasySolverApp extends StatelessWidget {
  const PokerEasySolverApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Poker Easy Solver',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(seedColor: Colors.green),
        useMaterial3: true,
        scaffoldBackgroundColor: const Color(0xFFF7F7F8),
      ),
      home: const SpotListScreen(),
    );
  }
}

class SpotListScreen extends ConsumerWidget {
  const SpotListScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final bundleAsync = ref.watch(bundleProvider);
    return Scaffold(
      appBar: AppBar(title: const Text('Poker Easy Solver — スポット一覧')),
      body: bundleAsync.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (e, _) => Center(child: Text('読み込みエラー: $e')),
        data: (bundle) => ListView.builder(
          itemCount: bundle.spots.length,
          itemBuilder: (context, i) {
            final spot = bundle.spots[i];
            final meta = spot.meta;
            return ListTile(
              title: Text(meta.spotId),
              subtitle: Text(
                '${spot.strategies.length} 情報集合 / '
                'EV=${meta.hasTotalEv() ? meta.totalEv.toStringAsFixed(3) : "—"} / '
                '${meta.iterations} 反復',
              ),
              trailing: const Icon(Icons.chevron_right),
              onTap: () {
                Navigator.of(context).push(
                  MaterialPageRoute(
                    builder: (_) => SpotDetailScreen(spot: spot),
                  ),
                );
              },
            );
          },
        ),
      ),
    );
  }
}

// ============================================================================
// SpotDetailScreen
// ============================================================================

class SpotDetailScreen extends StatelessWidget {
  const SpotDetailScreen({super.key, required this.spot});

  final SpotSolution spot;

  Color _colorForAction(String label) {
    switch (label) {
      case 'Check':
        return const Color(0xFF1B9E5C);
      case 'Call':
        return const Color(0xFF34D399);
      case 'Fold':
        return const Color(0xFF455A64);
      case 'Bet33':
        return const Color(0xFFEFB100);
      case 'Bet75':
        return const Color(0xFFEF6C00);
      case 'Bet150':
        return const Color(0xFFC62828);
      case 'Raise':
        return const Color(0xFFAD1457);
      case 'AllIn':
        return const Color(0xFF1A1A1A);
      default:
        return Colors.grey;
    }
  }

  (String, String) _positionsFromSpotId(String spotId) {
    final s = spotId.toLowerCase();
    if (s.contains('btn_vs_bb')) return ('BTN', 'BB');
    if (s.contains('co_vs_bb')) return ('CO', 'BB');
    if (s.contains('btn_vs_sb')) return ('BTN', 'SB');
    return ('BTN', 'BB');
  }

  List<TableSeat> _buildSeats(SpotMeta meta) {
    final (ip, oop) = _positionsFromSpotId(meta.spotId);
    final ipStack = meta.ipStack;
    final oopStack = meta.oopStack;
    final restStack = meta.ipStack;
    const allPositions = ['UTG', 'HJ', 'CO', 'BTN', 'SB', 'BB'];
    return [
      for (final p in allPositions)
        TableSeat(
          position: p,
          stack: p == ip ? ipStack : (p == oop ? oopStack : restStack),
          active: p == ip || p == oop,
          dealer: p == 'BTN',
        ),
    ];
  }

  @override
  Widget build(BuildContext context) {
    final meta = spot.meta;
    final rootLabels = meta.actionLabels;
    final colors = rootLabels.map(_colorForAction).toList();
    final rootStrategies = spot.strategies
        .where((s) => s.player == 'oop' && s.history == '[]')
        .toList();
    final cells = aggregateStrategiesToCells(rootStrategies);
    final seats = _buildSeats(meta);
    final (ipPos, oopPos) = _positionsFromSpotId(meta.spotId);

    return Scaffold(
      body: CustomScrollView(
        slivers: [
          SliverAppBar(
            pinned: true,
            backgroundColor: Colors.black,
            foregroundColor: Colors.white,
            title: Text(
              meta.spotId,
              style: const TextStyle(
                fontSize: 16,
                fontWeight: FontWeight.w600,
              ),
            ),
            actions: const [
              Padding(
                padding: EdgeInsets.only(right: 12),
                child: _LiveBadge(),
              ),
            ],
          ),
          // ─ テーブル領域 ─────────────────────────────────────
          SliverToBoxAdapter(
            child: Stack(
              children: [
                PokerTableView(
                  seats: seats,
                  board: meta.board.map((c) => c.toInt()).toList(),
                  pot: meta.pot,
                ),
                const Positioned(top: 12, right: 12, child: _DemoBadge()),
              ],
            ),
          ),
          // ─ Solver Summary ────────────────────────────────────
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.fromLTRB(16, 20, 16, 8),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text(
                          'Solver Summary',
                          style: TextStyle(
                            fontSize: 20,
                            fontWeight: FontWeight.w800,
                          ),
                        ),
                        const SizedBox(height: 2),
                        Text(
                          '$ipPos vs $oopPos single-raised pot',
                          style: TextStyle(
                            fontSize: 12,
                            color: Colors.black.withValues(alpha: 0.6),
                          ),
                        ),
                      ],
                    ),
                  ),
                  _BoardMini(board: meta.board.map((c) => c.toInt()).toList()),
                ],
              ),
            ),
          ),
          // ─ POT / STACK ──────────────────────────────────────
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
              child: Row(
                children: [
                  Expanded(child: _StatCard(label: 'POT', value: meta.pot.toStringAsFixed(1))),
                  const SizedBox(width: 12),
                  Expanded(
                      child: _StatCard(
                          label: 'STACK', value: meta.oopStack.toStringAsFixed(1))),
                ],
              ),
            ),
          ),
          // ─ OOP / IP RANGE ──────────────────────────────────
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Expanded(
                    child: _RangeCard(
                      title: 'OOP RANGE',
                      badge: oopPos,
                      badgeColor: const Color(0xFF2D7BD3),
                      bgColor: const Color(0xFFEFF6FF),
                      borderColor: const Color(0xFF2D7BD3),
                      tokens: meta.oopRangeText.split(',').map((e) => e.trim()).toList(),
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: _RangeCard(
                      title: 'IP RANGE',
                      badge: ipPos,
                      badgeColor: const Color(0xFFEA8A1F),
                      bgColor: const Color(0xFFFFF6E5),
                      borderColor: const Color(0xFFEA8A1F),
                      tokens: meta.ipRangeText.split(',').map((e) => e.trim()).toList(),
                    ),
                  ),
                ],
              ),
            ),
          ),
          // ─ ACTIONS ────────────────────────────────────────
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.center,
                children: [
                  Text(
                    'ACTIONS',
                    style: TextStyle(
                      fontSize: 11,
                      letterSpacing: 1,
                      fontWeight: FontWeight.w600,
                      color: Colors.black.withValues(alpha: 0.5),
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      alignment: WrapAlignment.end,
                      children: [
                        for (var i = 0; i < rootLabels.length; i++)
                          _ActionPill(label: rootLabels[i], color: colors[i]),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
          // ─ Meta / EV 合計 ───────────────────────────────────
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
              child: Row(
                children: [
                  Expanded(
                    flex: 4,
                    child: _SimpleCard(
                      title: 'Meta',
                      body:
                          'スキーマ v${meta.schemaVersion}・反復 ${meta.iterations}',
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    flex: 5,
                    child: _EvCard(
                      value: meta.hasTotalEv() ? meta.totalEv : 0,
                      hasValue: meta.hasTotalEv(),
                    ),
                  ),
                ],
              ),
            ),
          ),
          // ─ 13×13 Starting-Hand Range ─────────────────────────
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.fromLTRB(16, 20, 16, 4),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  const Text(
                    '13×13 Starting-Hand Range',
                    style: TextStyle(
                      fontSize: 18,
                      fontWeight: FontWeight.w800,
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    'board action mix by hand class',
                    style: TextStyle(
                      fontSize: 12,
                      color: Colors.black.withValues(alpha: 0.6),
                    ),
                  ),
                ],
              ),
            ),
          ),
          SliverToBoxAdapter(
            child: LayoutBuilder(
              builder: (context, constraints) {
                final size = constraints.maxWidth - 32;
                return Padding(
                  padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
                  child: HandMatrix(
                    cells: cells,
                    size: size,
                    actionColors: colors,
                  ),
                );
              },
            ),
          ),
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.fromLTRB(16, 4, 16, 4),
              child: _MatrixLegend(labels: rootLabels, colors: colors),
            ),
          ),
          SliverToBoxAdapter(
            child: Padding(
              padding: const EdgeInsets.fromLTRB(16, 4, 16, 32),
              child: Text(
                'OOP ルート (${rootStrategies.length} コンボ) の混合戦略',
                style: Theme.of(context).textTheme.bodySmall,
              ),
            ),
          ),
        ],
      ),
    );
  }
}

// ============================================================================
// 小コンポーネント
// ============================================================================

class _LiveBadge extends StatelessWidget {
  const _LiveBadge();
  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: Colors.black,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: Colors.white24),
      ),
      child: const Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(Icons.circle, color: Color(0xFF34D399), size: 8),
          SizedBox(width: 6),
          Text(
            'LIVE',
            style: TextStyle(
              color: Colors.white,
              fontSize: 11,
              fontWeight: FontWeight.w700,
              letterSpacing: 1,
            ),
          ),
        ],
      ),
    );
  }
}

class _DemoBadge extends StatelessWidget {
  const _DemoBadge();
  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
      decoration: BoxDecoration(
        color: const Color(0xFFEA8A1F),
        borderRadius: BorderRadius.circular(6),
      ),
      child: const Text(
        'DEMO',
        style: TextStyle(
          color: Colors.white,
          fontSize: 12,
          fontWeight: FontWeight.w800,
          letterSpacing: 1.2,
        ),
      ),
    );
  }
}

class _BoardMini extends StatelessWidget {
  final List<int> board;
  const _BoardMini({required this.board});
  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
      decoration: BoxDecoration(
        color: Colors.white,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: Colors.black.withValues(alpha: 0.08)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(
            'Board',
            style: TextStyle(
              fontSize: 11,
              color: Colors.black.withValues(alpha: 0.6),
            ),
          ),
          const SizedBox(width: 6),
          for (final c in board) ...[
            _MiniCardChip(card: c),
            const SizedBox(width: 2),
          ],
        ],
      ),
    );
  }
}

class _MiniCardChip extends StatelessWidget {
  final int card;
  const _MiniCardChip({required this.card});
  @override
  Widget build(BuildContext context) {
    final rank = card ~/ 4;
    final suit = card % 4;
    const ranks = '23456789TJQKA';
    const suitSymbols = ['♣', '♦', '♥', '♠'];
    final isRed = suit == 1 || suit == 2;
    final color = isRed ? const Color(0xFFD32F2F) : Colors.black87;
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 2),
      child: Text(
        '${ranks[rank]}${suitSymbols[suit]}',
        style: TextStyle(
          fontWeight: FontWeight.bold,
          color: color,
          fontSize: 14,
        ),
      ),
    );
  }
}

class _StatCard extends StatelessWidget {
  final String label;
  final String value;
  const _StatCard({required this.label, required this.value});
  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 14, 16, 16),
      decoration: BoxDecoration(
        color: const Color(0xFFF1F1F3),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            label,
            style: TextStyle(
              fontSize: 11,
              color: Colors.black.withValues(alpha: 0.55),
              letterSpacing: 1.2,
              fontWeight: FontWeight.w600,
            ),
          ),
          const SizedBox(height: 6),
          Text(
            value,
            style: const TextStyle(
              fontSize: 28,
              fontWeight: FontWeight.w800,
            ),
          ),
        ],
      ),
    );
  }
}

class _RangeCard extends StatelessWidget {
  final String title;
  final String badge;
  final Color badgeColor;
  final Color bgColor;
  final Color borderColor;
  final List<String> tokens;

  const _RangeCard({
    required this.title,
    required this.badge,
    required this.badgeColor,
    required this.bgColor,
    required this.borderColor,
    required this.tokens,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.fromLTRB(12, 12, 12, 12),
      decoration: BoxDecoration(
        color: bgColor,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: borderColor.withValues(alpha: 0.4)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  title,
                  style: TextStyle(
                    fontSize: 12,
                    fontWeight: FontWeight.w700,
                    color: borderColor,
                    letterSpacing: 0.5,
                  ),
                ),
              ),
              Container(
                padding:
                    const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                decoration: BoxDecoration(
                  color: badgeColor,
                  borderRadius: BorderRadius.circular(12),
                ),
                child: Text(
                  badge,
                  style: const TextStyle(
                    color: Colors.white,
                    fontSize: 10,
                    fontWeight: FontWeight.w800,
                    letterSpacing: 0.5,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 10),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: [
              for (final t in tokens) _RangeChip(text: t, color: borderColor),
            ],
          ),
        ],
      ),
    );
  }
}

class _RangeChip extends StatelessWidget {
  final String text;
  final Color color;
  const _RangeChip({required this.text, required this.color});
  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(
        color: Colors.white,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: color.withValues(alpha: 0.4)),
      ),
      child: Text(
        text,
        style: TextStyle(
          color: color,
          fontSize: 11,
          fontWeight: FontWeight.w600,
        ),
      ),
    );
  }
}

class _ActionPill extends StatelessWidget {
  final String label;
  final Color color;
  const _ActionPill({required this.label, required this.color});
  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
      decoration: BoxDecoration(
        color: color,
        borderRadius: BorderRadius.circular(16),
      ),
      child: Text(
        label,
        style: const TextStyle(
          color: Colors.white,
          fontSize: 12,
          fontWeight: FontWeight.w700,
        ),
      ),
    );
  }
}

class _SimpleCard extends StatelessWidget {
  final String title;
  final String body;
  const _SimpleCard({required this.title, required this.body});
  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.fromLTRB(14, 12, 14, 14),
      decoration: BoxDecoration(
        color: const Color(0xFFF1F1F3),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            title,
            style: const TextStyle(
              fontSize: 14,
              fontWeight: FontWeight.w800,
            ),
          ),
          const SizedBox(height: 6),
          Text(
            body,
            style: TextStyle(
              fontSize: 12,
              color: Colors.black.withValues(alpha: 0.7),
            ),
          ),
        ],
      ),
    );
  }
}

class _EvCard extends StatelessWidget {
  final double value;
  final bool hasValue;
  const _EvCard({required this.value, required this.hasValue});
  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 14),
      decoration: BoxDecoration(
        color: const Color(0xFF0F1A2A),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'EV 合計',
            style: TextStyle(
              color: Colors.white.withValues(alpha: 0.7),
              fontSize: 11,
              letterSpacing: 1.2,
              fontWeight: FontWeight.w600,
            ),
          ),
          const SizedBox(height: 4),
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Text(
                hasValue ? value.toStringAsFixed(3) : '—',
                style: const TextStyle(
                  color: Color(0xFF34D399),
                  fontSize: 28,
                  fontWeight: FontWeight.w900,
                ),
              ),
              const SizedBox(width: 6),
              Padding(
                padding: const EdgeInsets.only(bottom: 4),
                child: Text(
                  'bb',
                  style: TextStyle(
                    color: Colors.white.withValues(alpha: 0.7),
                    fontSize: 14,
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class _MatrixLegend extends StatelessWidget {
  final List<String> labels;
  final List<Color> colors;
  const _MatrixLegend({required this.labels, required this.colors});

  @override
  Widget build(BuildContext context) {
    final entries = <(String, Color)>[
      for (var i = 0; i < labels.length; i++) (labels[i], colors[i]),
      ('レンジ外', const Color(0xFF2A2A2A)),
    ];
    return Wrap(
      spacing: 10,
      runSpacing: 6,
      children: [
        for (final (label, color) in entries)
          Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Container(
                width: 14,
                height: 14,
                decoration: BoxDecoration(
                  color: color,
                  borderRadius: BorderRadius.circular(2),
                ),
              ),
              const SizedBox(width: 4),
              Text(label, style: const TextStyle(fontSize: 12)),
            ],
          ),
      ],
    );
  }
}
