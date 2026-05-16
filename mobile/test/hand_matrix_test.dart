/// `hand_matrix.dart` の集約ヘルパーに対するユニットテスト。
///
/// - 1326 combo を入れたとき正しく 169 セルに分配されるか
/// - AA / AKs / AKo のセル位置と平均値が仕様どおりか
library;

import 'package:flutter_test/flutter_test.dart';
import 'package:poker_easy_solver_mobile/proto/spot_solution.pb.dart';
import 'package:poker_easy_solver_mobile/widgets/hand_matrix.dart';

/// テスト用ユーティリティ: combo_idx (0..1325) ↔ (i, j) の対応。
/// hand_matrix.dart の内部実装と同じ C(52,2) 列挙順。
int cardsToComboIdx(int i, int j) {
  if (i >= j) throw ArgumentError('i<j required');
  var c = 0;
  for (var a = 0; a < 52; a++) {
    for (var b = a + 1; b < 52; b++) {
      if (a == i && b == j) return c;
      c++;
    }
  }
  throw StateError('not reachable');
}

/// `probs` を持つ最小の InfosetStrategy を作る。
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
    test('1326 combo すべて入れると 169 セル × 期待 combo 数で集約される', () {
      // すべての combo に同じ probs を割り当てる。
      final strategies = <InfosetStrategy>[];
      for (var i = 0; i < 52; i++) {
        for (var j = i + 1; j < 52; j++) {
          strategies.add(makeStrategy(
            cardsToComboIdx(i, j),
            [0.25, 0.75],
          ));
        }
      }
      expect(strategies.length, 1326);

      final cells = aggregateStrategiesToCells(strategies);
      expect(cells.length, 169);

      // すべて同じ probs なので、空でないセルは [0.25, 0.75] になる。
      for (final cell in cells) {
        expect(cell.actionFreqs.length, 2);
        // 全 combo を入れているので空セルは無いはず。
        expect(cell.actionFreqs[0], closeTo(0.25, 1e-9));
        expect(cell.actionFreqs[1], closeTo(0.75, 1e-9));
      }
    });

    test('AA のセルは row=12, col=12 で平均が正しい', () {
      // AA を構成する 6 通りの combo: (A♣A♦)(A♣A♥)(A♣A♠)(A♦A♥)(A♦A♠)(A♥A♠)。
      // A のランク = 12、suit = 0..3 → card = 12*4 + suit = 48..51。
      final strategies = <InfosetStrategy>[];
      for (var s1 = 0; s1 < 4; s1++) {
        for (var s2 = s1 + 1; s2 < 4; s2++) {
          strategies.add(makeStrategy(
            cardsToComboIdx(48 + s1, 48 + s2),
            // 半分のセルだけ Bet 100%、残りは Check 100% で平均 0.5 を期待。
            (s1 + s2) % 2 == 0 ? [0.0, 1.0] : [1.0, 0.0],
          ));
        }
      }
      expect(strategies.length, 6);

      final cells = aggregateStrategiesToCells(strategies);
      final aaIdx = cells.indexWhere((c) => c.row == 12 && c.col == 12);
      expect(aaIdx, isNot(-1));
      final aa = cells[aaIdx];
      expect(aa.label, 'AA');
      // 入れた 6 combo の [check, bet] の平均。
      // s1+s2 が偶数のペアは (0,2),(1,3) の 2 つ、奇数は (0,1),(0,3),(1,2),(2,3) の 4 つ。
      // → check = 4/6, bet = 2/6
      expect(aa.actionFreqs[0], closeTo(4 / 6, 1e-9));
      expect(aa.actionFreqs[1], closeTo(2 / 6, 1e-9));
    });

    test('AKs (suited) は row=12, col=11、AKo (offsuit) は row=11, col=12', () {
      // AKs: A と K の同スート 4 combo。A=12, K=11 → A=48..51, K=44..47
      // suit が同じものを揃える: (44,48),(45,49),(46,50),(47,51)。
      final suited = <InfosetStrategy>[];
      for (var s = 0; s < 4; s++) {
        suited.add(makeStrategy(
          cardsToComboIdx(44 + s, 48 + s),
          [1.0, 0.0],
        ));
      }

      // AKo: A と K の異スート 12 combo。
      final offsuit = <InfosetStrategy>[];
      for (var sa = 0; sa < 4; sa++) {
        for (var sk = 0; sk < 4; sk++) {
          if (sa == sk) continue;
          offsuit.add(makeStrategy(
            cardsToComboIdx(44 + sk, 48 + sa),
            [0.0, 1.0],
          ));
        }
      }
      expect(suited.length, 4);
      expect(offsuit.length, 12);

      final cells = aggregateStrategiesToCells([...suited, ...offsuit]);
      final aks = cells.firstWhere((c) => c.row == 12 && c.col == 11);
      final ako = cells.firstWhere((c) => c.row == 11 && c.col == 12);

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

    test('row/col のラベル付け規約: 対角はペア、上三角は suited、下三角は offsuit', () {
      // 1 つだけ combo を入れて、空セルでも label が正しく付くか確認。
      final cells = aggregateStrategiesToCells([]);
      // AA (row=12, col=12)
      expect(cells.firstWhere((c) => c.row == 12 && c.col == 12).label, 'AA');
      // 22 (row=0, col=0)
      expect(cells.firstWhere((c) => c.row == 0 && c.col == 0).label, '22');
      // AKs (row=12, col=11)
      expect(cells.firstWhere((c) => c.row == 12 && c.col == 11).label, 'AKs');
      // AKo (row=11, col=12)
      expect(cells.firstWhere((c) => c.row == 11 && c.col == 12).label, 'AKo');
      // 32s (row=1, col=0)
      expect(cells.firstWhere((c) => c.row == 1 && c.col == 0).label, '32s');
      // 32o (row=0, col=1)
      expect(cells.firstWhere((c) => c.row == 0 && c.col == 1).label, '32o');
    });
  });
}
