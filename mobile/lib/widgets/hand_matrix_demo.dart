/// HandMatrix Widget のプレビュー用デモ。
///
/// `flutter run` で動作確認するときは `main.dart` の `home:` を
/// `const HandMatrixDemo()` に差し替えるとそのまま表示できる。
///
/// 169 セル分のランダム頻度を生成し、AppBar からアクション切替できる
/// 最小サンプル。
library;

import 'dart:math';

import 'package:flutter/material.dart';

import 'hand_matrix.dart';

class HandMatrixDemo extends StatefulWidget {
  const HandMatrixDemo({super.key});

  @override
  State<HandMatrixDemo> createState() => _HandMatrixDemoState();
}

class _HandMatrixDemoState extends State<HandMatrixDemo> {
  // ダミーアクション (色とラベル)。
  static const _labels = ['Check', 'Bet33', 'Bet75', 'AllIn'];
  static const _colors = [
    Colors.grey,
    Colors.lightGreen,
    Colors.green,
    Colors.deepOrange,
  ];

  late final List<HandCellData> _cells;
  int _selected = 1;
  HandCellData? _tapped;

  @override
  void initState() {
    super.initState();
    final rng = Random(42);
    _cells = <HandCellData>[];
    for (var row = 0; row < 13; row++) {
      for (var col = 0; col < 13; col++) {
        // 各セルにダミー確率分布を割り当てる (正規化済み)。
        final raw = List<double>.generate(
          _labels.length,
          (_) => rng.nextDouble(),
        );
        final sum = raw.fold<double>(0.0, (a, b) => a + b);
        final freqs = raw.map((x) => x / sum).toList();
        _cells.add(HandCellData(
          row: row,
          col: col,
          label: _label(row, col),
          actionFreqs: freqs,
        ));
      }
    }
  }

  String _label(int row, int col) {
    const ranks = '23456789TJQKA';
    if (row == col) {
      final r = ranks[row];
      return '$r$r';
    }
    final high = row > col ? ranks[row] : ranks[col];
    final low = row > col ? ranks[col] : ranks[row];
    final suffix = row > col ? 's' : 'o';
    return '$high$low$suffix';
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('HandMatrix デモ'),
      ),
      body: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            // アクション切替のトグル。
            Wrap(
              spacing: 8,
              children: [
                for (var i = 0; i < _labels.length; i++)
                  ChoiceChip(
                    label: Text(_labels[i]),
                    selected: _selected == i,
                    selectedColor: _colors[i].withValues(alpha: 0.4),
                    onSelected: (_) => setState(() => _selected = i),
                  ),
              ],
            ),
            const SizedBox(height: 12),
            // マトリクス本体。レイアウト幅に合わせて正方形を表示。
            Expanded(
              child: LayoutBuilder(
                builder: (context, constraints) {
                  final side = constraints.maxWidth < constraints.maxHeight
                      ? constraints.maxWidth
                      : constraints.maxHeight;
                  return Center(
                    child: HandMatrix(
                      cells: _cells,
                      size: side,
                      selectedAction: _selected,
                      actionColors: _colors,
                      onCellTap: (cell) => setState(() => _tapped = cell),
                    ),
                  );
                },
              ),
            ),
            const SizedBox(height: 8),
            // タップされたセルの内訳。
            if (_tapped != null)
              Text(
                'Tapped: ${_tapped!.label}  '
                '(${[
                  for (var i = 0; i < _labels.length; i++)
                    '${_labels[i]}=${(_tapped!.actionFreqs[i] * 100).toStringAsFixed(1)}%'
                ].join(' ')})',
                style: const TextStyle(fontSize: 12),
              ),
          ],
        ),
      ),
    );
  }
}
