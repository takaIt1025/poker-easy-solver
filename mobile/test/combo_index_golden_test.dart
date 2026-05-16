// Rust 側 `eval::range::index_to_combo` との仕様一致を保つゴールデンテスト。
//
// 同じゴールデン値が `crates/eval/src/range.rs` の
// `combo_index_golden_values_for_cross_language_check` テストにもある。
// 両方が pass してはじめて Rust ↔ Dart の combo_idx 解釈が一致していると言える。

import 'package:flutter_test/flutter_test.dart';
import 'package:poker_easy_solver_mobile/spot_repository.dart';

void main() {
  group('formatComboIndex golden values', () {
    // (combo_idx, expected "higher+lower" 文字列)。
    // Rust 側 `index_to_combo` の規約: idx = h*(h-1)/2 + l (h > l) に従う。
    final cases = <int, String>{
      0: '2d2c',
      1: '2h2c',
      2: '2h2d',
      50: '4h3d',
      100: '5h4d',
      500: 'Tc3c',
      1000: 'Kd4h',
      1325: 'AsAh',
    };

    cases.forEach((idx, expected) {
      test('combo_idx=$idx -> $expected', () {
        expect(formatComboIndex(idx), equals(expected));
      });
    });
  });
}
