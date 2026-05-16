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

  /// spot_id (例: "td9d6h_btn_vs_bb_srp") から IP/OOP のポジション文字列を推定。
  /// 現状サポートするスポットは BTN vs BB SRP のみ。それ以外は (IP, OOP) を返す。
  (String, String) _positionsFromSpotId(String spotId) {
    final s = spotId.toLowerCase();
    if (s.contains('btn_vs_bb')) return ('BTN', 'BB');
    if (s.contains('co_vs_bb')) return ('CO', 'BB');
    if (s.contains('btn_vs_sb')) return ('BTN', 'SB');
    return ('BTN', 'BB');
  }

  /// 6 max テーブルのシート構成を組む。アクティブな 2 ポジションだけ
  /// プレイヤースタックを meta から、それ以外は 100 BB 相当 (effective_stack の参考値)。
  List<TableSeat> _buildSeats(SpotMeta meta) {
    final (ip, oop) = _positionsFromSpotId(meta.spotId);
    final ipStack = meta.ipStack;
    final oopStack = meta.oopStack;
    final restStack = meta.ipStack; // 表示用の参考値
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
    final meta = widget.spot.meta;
    final rootLabels = meta.actionLabels;
    final colors = rootLabels.map(_colorForAction).toList();

    final rootStrategies = widget.spot.strategies
        .where((s) => s.player == 'oop' && s.history == '[]')
        .toList();

    final cells = aggregateStrategiesToCells(rootStrategies);
    final matrixSize = (MediaQuery.of(context).size.width - 24).clamp(0.0, 500.0);

    final seats = _buildSeats(meta);

    return Scaffold(
      appBar: AppBar(title: Text(meta.spotId)),
      body: SingleChildScrollView(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            PokerTableView(
              seats: seats,
              board: meta.board.map((c) => c.toInt()).toList(),
              pot: meta.pot,
            ),
            const SizedBox(height: 12),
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
              'OOP ルート (${rootStrategies.length} コンボ) の混合戦略',
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ],
        ),
      ),
    );
  }

  Widget _legend(List<String> labels, List<Color> colors) {
    final entries = <(String, Color)>[
      for (var i = 0; i < labels.length; i++) (labels[i], colors[i]),
      // 該当 combo が無いセル (レンジ外 / ボードブロック) は暗灰色で塗る。
      // hand_matrix.dart::_HandMatrixPainter の emptyPaint と同じ色。
      ('レンジ外', const Color(0xFF2A2A2A)),
    ];
    return Wrap(
      spacing: 8,
      runSpacing: 4,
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
                  border: Border.all(color: Colors.black26, width: 0.5),
                ),
              ),
              const SizedBox(width: 4),
              Text(label, style: const TextStyle(fontSize: 12)),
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
            Text('ボード: $boardStr'),
            Text('ポット: ${meta.pot}  スタック: ${meta.oopStack}'),
            Text('OOP レンジ: ${meta.oopRangeText}'),
            Text('IP レンジ:  ${meta.ipRangeText}'),
            Text('アクション: ${meta.actionLabels.join(", ")}'),
            Text(
                'スキーマ v${meta.schemaVersion}  反復: ${meta.iterations}'),
            if (meta.hasTotalEv())
              Text('EV 合計: ${meta.totalEv.toStringAsFixed(3)}'),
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
