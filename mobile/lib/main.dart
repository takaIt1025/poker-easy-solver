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
  int _selectedAction = 0;

  static const _actionPalette = <Color>[
    Colors.grey,
    Colors.lightGreen,
    Colors.green,
    Colors.deepOrange,
    Colors.red,
    Colors.purple,
    Colors.blue,
  ];

  @override
  Widget build(BuildContext context) {
    final meta = widget.spot.meta;
    final rootLabels = meta.actionLabels;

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
            Wrap(
              spacing: 6,
              children: [
                for (var i = 0; i < rootLabels.length; i++)
                  ChoiceChip(
                    label: Text(rootLabels[i]),
                    selected: _selectedAction == i,
                    onSelected: (_) => setState(() => _selectedAction = i),
                  ),
              ],
            ),
            const SizedBox(height: 12),
            Center(
              child: HandMatrix(
                cells: cells,
                size: matrixSize,
                selectedAction: _selectedAction,
                actionColors: _actionPalette,
              ),
            ),
            const SizedBox(height: 12),
            Text(
              'OOP ルート (${rootStrategies.length} combo) — 選択中: ${rootLabels[_selectedAction]}',
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ],
        ),
      ),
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
