import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'proto/spot_solution.pb.dart';
import 'providers.dart';
import 'widgets/hand_matrix.dart';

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
                '${spot.strategies.length} infoset / '
                'EV=${meta.hasTotalEv() ? meta.totalEv.toStringAsFixed(3) : "—"} / '
                'iter=${meta.iterations}',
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

class SpotDetailScreen extends StatefulWidget {
  const SpotDetailScreen({super.key, required this.spot});

  final SpotSolution spot;

  @override
  State<SpotDetailScreen> createState() => _SpotDetailScreenState();
}

class _SpotDetailScreenState extends State<SpotDetailScreen> {
  /// アクションラベル → 色のマッピング (GTO Wizard 慣習)。
  /// Check/Fold/Call = 緑系 (受動)、Bet 小〜大 = 黄→赤、AllIn = 濃赤/紫。
  Color _colorForAction(String label) {
    switch (label) {
      case 'Check':
        return const Color(0xFF2E7D32); // 濃緑
      case 'Call':
        return const Color(0xFF66BB6A); // 緑
      case 'Fold':
        return const Color(0xFF455A64); // ブルーグレー
      case 'Bet33':
        return const Color(0xFFF9A825); // 黄
      case 'Bet75':
        return const Color(0xFFEF6C00); // オレンジ
      case 'Bet150':
        return const Color(0xFFC62828); // 赤
      case 'Raise':
        return const Color(0xFFAD1457); // 濃ピンク
      case 'AllIn':
        return const Color(0xFF6A1B9A); // 紫
      default:
        return Colors.grey;
    }
  }

  @override
  Widget build(BuildContext context) {
    final meta = widget.spot.meta;
    final rootLabels = meta.actionLabels;
    final colors = rootLabels.map(_colorForAction).toList();

    final rootStrategies = widget.spot.strategies
        .where((s) => s.player == 'oop' && s.history == '[]')
        .toList();

    final cells = aggregateStrategiesToCells(rootStrategies);
    final matrixSize = (MediaQuery.of(context).size.width - 24).clamp(0.0, 500.0);

    return Scaffold(
      appBar: AppBar(title: Text(meta.spotId)),
      body: SingleChildScrollView(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            _metaBlock(meta),
            const SizedBox(height: 12),
            Center(
              child: HandMatrix(
                cells: cells,
                size: matrixSize,
                actionColors: colors,
              ),
            ),
            const SizedBox(height: 8),
            _legend(rootLabels, colors),
            const SizedBox(height: 8),
            Text(
              'OOP ルート (${rootStrategies.length} combo) の混合戦略',
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ],
        ),
      ),
    );
  }

  Widget _legend(List<String> labels, List<Color> colors) {
    return Wrap(
      spacing: 8,
      runSpacing: 4,
      children: [
        for (var i = 0; i < labels.length; i++)
          Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Container(
                width: 14,
                height: 14,
                color: colors[i],
              ),
              const SizedBox(width: 4),
              Text(labels[i], style: const TextStyle(fontSize: 12)),
            ],
          ),
      ],
    );
  }

  Widget _metaBlock(SpotMeta meta) {
    final boardStr = meta.board.map(_card).join(' ');
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text('Board: $boardStr'),
            Text('Pot: ${meta.pot}  Stack: ${meta.oopStack}'),
            Text('OOP range: ${meta.oopRangeText}'),
            Text('IP range:  ${meta.ipRangeText}'),
            Text('Actions: ${meta.actionLabels.join(", ")}'),
            Text(
                'Schema v${meta.schemaVersion}  Iter: ${meta.iterations}'),
            if (meta.hasTotalEv())
              Text('Total EV: ${meta.totalEv.toStringAsFixed(3)}'),
          ],
        ),
      ),
    );
  }

  String _card(int c) {
    const ranks = '23456789TJQKA';
    const suits = 'cdhs';
    return '${ranks[c ~/ 4]}${suits[c % 4]}';
  }
}
