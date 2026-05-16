// `hand_matrix.dart` の集約ヘルパーに対するユニットテスト。
//
// 座標規約: 左上=AA(0,0)、右下=22(12,12)、右上=suited、左下=offsuit。
// combo_idx は Rust 規約: `idx = h * (h - 1) / 2 + l` (h > l)。

import 'package:flutter_test/flutter_test.dart';
import 'package:poker_easy_solver_mobile/proto/spot_solution.pb.dart';
import 'package:poker_easy_solver_mobile/widgets/hand_matrix.dart';

/// (lower, higher) → combo_idx (Rust の `combo_index` と一致)。
int cardsToComboIdx(int lower, int higher) {
  if (lower >= higher) throw ArgumentError('lower<higher required');
  return higher * (higher - 1) ~/ 2 + lower;
}

InfosetStrategy makeStrategy(int comboIdx, List<double> probs) {
  return InfosetStrategy(
    player: 'oop',
    history: '[]',
    comboIdx: comboIdx,
    probs: probs,
  );
}

void main() {
  group('aggregateStrategiesToCells', () {
    test('1326 combo すべて入れると 169 セルに集約される', () {
      final strategies = <InfosetStrategy>[];
      for (var lower = 0; lower < 52; lower++) {
        for (var higher = lower + 1; higher < 52; higher++) {
          strategies.add(makeStrategy(
            cardsToComboIdx(lower, higher),
            [0.25, 0.75],
          ));
        }
      }
      expect(strategies.length, 1326);

      final cells = aggregateStrategiesToCells(strategies);
      expect(cells.length, 169);

      for (final cell in cells) {
        expect(cell.actionFreqs.length, 2);
        expect(cell.actionFreqs[0], closeTo(0.25, 1e-9));
        expect(cell.actionFreqs[1], closeTo(0.75, 1e-9));
      }
    });

    test('AA のセルは row=0, col=0 (左上) で平均が正しい', () {
      // A = rank 12, suit 0..3 → card 48..51
      final strategies = <InfosetStrategy>[];
      for (var s1 = 0; s1 < 4; s1++) {
        for (var s2 = s1 + 1; s2 < 4; s2++) {
          strategies.add(makeStrategy(
            cardsToComboIdx(48 + s1, 48 + s2),
            (s1 + s2) % 2 == 0 ? [0.0, 1.0] : [1.0, 0.0],
          ));
        }
      }
      expect(strategies.length, 6);

      final cells = aggregateStrategiesToCells(strategies);
      final aa = cells.firstWhere((c) => c.row == 0 && c.col == 0);
      expect(aa.label, 'AA');
      // s1+s2 偶数ペア (0,2),(1,3) の 2 つは [0,1]、奇数 4 つは [1,0]
      // → 平均 [4/6, 2/6]
      expect(aa.actionFreqs[0], closeTo(4 / 6, 1e-9));
      expect(aa.actionFreqs[1], closeTo(2 / 6, 1e-9));
    });

    test('AKs (suited) は右上 (row=0, col=1)、AKo (offsuit) は左下 (row=1, col=0)',
        () {
      // A = card 48..51 (rank 12), K = card 44..47 (rank 11)
      final suited = <InfosetStrategy>[];
      for (var s = 0; s < 4; s++) {
        suited.add(makeStrategy(
          cardsToComboIdx(44 + s, 48 + s),
          [1.0, 0.0],
        ));
      }

      final offsuit = <InfosetStrategy>[];
      for (var sa = 0; sa < 4; sa++) {
        for (var sk = 0; sk < 4; sk++) {
          if (sa == sk) continue;
          // K と A の card index を比較して低いほうを lower に
          final ka = 44 + sk;
          final aa = 48 + sa;
          final lo = ka < aa ? ka : aa;
          final hi = ka < aa ? aa : ka;
          offsuit.add(makeStrategy(cardsToComboIdx(lo, hi), [0.0, 1.0]));
        }
      }
      expect(suited.length, 4);
      expect(offsuit.length, 12);

      final cells = aggregateStrategiesToCells([...suited, ...offsuit]);
      final aks = cells.firstWhere((c) => c.row == 0 && c.col == 1);
      final ako = cells.firstWhere((c) => c.row == 1 && c.col == 0);

      expect(aks.label, 'AKs');
      expect(aks.actionFreqs[0], closeTo(1.0, 1e-9));
      expect(aks.actionFreqs[1], closeTo(0.0, 1e-9));

      expect(ako.label, 'AKo');
      expect(ako.actionFreqs[0], closeTo(0.0, 1e-9));
      expect(ako.actionFreqs[1], closeTo(1.0, 1e-9));
    });

    test('空入力でも 169 セル × 空 actionFreqs が返る', () {
      final cells = aggregateStrategiesToCells([]);
      expect(cells.length, 169);
      for (final cell in cells) {
        expect(cell.actionFreqs, isEmpty);
      }
    });

    test('該当 combo が無いセルは actionFreqs が空 (全 0 ベクトルではない)', () {
      // AA だけを 1 つだけ入れる。他の 168 セルは「該当無し」になるはず。
      final strategies = [
        makeStrategy(cardsToComboIdx(48, 49), [1.0, 0.0]),
      ];
      final cells = aggregateStrategiesToCells(strategies);
      final aa = cells.firstWhere((c) => c.row == 0 && c.col == 0);
      expect(aa.actionFreqs, isNotEmpty);
      // KK セル (該当 combo 無し) は空であるべき (= 紫埋めバグの再発防止)
      final kk = cells.firstWhere((c) => c.row == 1 && c.col == 1);
      expect(kk.actionFreqs, isEmpty,
          reason: '該当 combo 無しセルは空リストでなければ最後アクション色で塗られてしまう');
    });

    test('ラベル付け規約: 対角=ペア、右上=suited、左下=offsuit', () {
      final cells = aggregateStrategiesToCells([]);
      expect(cells.firstWhere((c) => c.row == 0 && c.col == 0).label, 'AA');
      expect(cells.firstWhere((c) => c.row == 12 && c.col == 12).label, '22');
      expect(cells.firstWhere((c) => c.row == 0 && c.col == 1).label, 'AKs');
      expect(cells.firstWhere((c) => c.row == 1 && c.col == 0).label, 'AKo');
      expect(cells.firstWhere((c) => c.row == 11 && c.col == 12).label, '32s');
      expect(cells.firstWhere((c) => c.row == 12 && c.col == 11).label, '32o');
    });
  });
}
