import 'package:flutter/material.dart';

import 'proto/spot_solution.pb.dart';
import 'spot_repository.dart';

void main() {
  runApp(const PokerEasySolverApp());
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

class SpotListScreen extends StatefulWidget {
  const SpotListScreen({super.key});

  @override
  State<SpotListScreen> createState() => _SpotListScreenState();
}

class _SpotListScreenState extends State<SpotListScreen> {
  final _repo = SpotRepository();
  late Future<SpotBundle> _bundleFuture;

  @override
  void initState() {
    super.initState();
    _bundleFuture = _repo.loadBundle('assets/spots/spots_demo.bundle.pb');
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Poker Easy Solver — スポット一覧')),
      body: FutureBuilder<SpotBundle>(
        future: _bundleFuture,
        builder: (context, snap) {
          if (snap.connectionState != ConnectionState.done) {
            return const Center(child: CircularProgressIndicator());
          }
          if (snap.hasError) {
            return Center(child: Text('読み込みエラー: ${snap.error}'));
          }
          final bundle = snap.data!;
          return ListView.builder(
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
          );
        },
      ),
    );
  }
}

class SpotDetailScreen extends StatelessWidget {
  const SpotDetailScreen({super.key, required this.spot});

  final SpotSolution spot;

  @override
  Widget build(BuildContext context) {
    final meta = spot.meta;
    final rootLabels = meta.actionLabels;

    final rootStrategies = spot.strategies
        .where((s) => s.player == 'oop' && s.history == '[]')
        .toList();

    return Scaffold(
      appBar: AppBar(title: Text(meta.spotId)),
      body: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            _metaBlock(meta),
            const SizedBox(height: 12),
            Text(
              'OOP ルート (history=[]) の戦略 ${rootStrategies.length} combo',
              style: Theme.of(context).textTheme.titleMedium,
            ),
            const SizedBox(height: 8),
            Expanded(
              child: ListView.builder(
                itemCount: rootStrategies.length,
                itemBuilder: (context, i) {
                  final s = rootStrategies[i];
                  return ListTile(
                    dense: true,
                    leading: Text(
                      formatComboIndex(s.comboIdx),
                      style: const TextStyle(
                        fontFamily: 'monospace',
                        fontWeight: FontWeight.bold,
                      ),
                    ),
                    title: Text(
                      formatStrategy(s, rootLabels),
                      style: const TextStyle(fontSize: 12),
                    ),
                  );
                },
              ),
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
