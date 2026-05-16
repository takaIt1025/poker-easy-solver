import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:poker_easy_solver_mobile/main.dart';

void main() {
  testWidgets('App boots and shows the spot list app bar', (tester) async {
    await tester.pumpWidget(const PokerEasySolverApp());

    expect(find.byType(MaterialApp), findsOneWidget);
    expect(find.text('Poker Easy Solver — スポット一覧'), findsOneWidget);
  });
}
