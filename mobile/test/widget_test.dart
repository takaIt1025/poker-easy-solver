import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'package:poker_easy_solver_mobile/main.dart';

void main() {
  testWidgets('App boots and shows the spot list app bar', (tester) async {
    await tester.pumpWidget(
      const ProviderScope(child: PokerEasySolverApp()),
    );

    expect(find.byType(MaterialApp), findsOneWidget);
    expect(find.text('Poker Easy Solver — スポット一覧'), findsOneWidget);
  });
}
