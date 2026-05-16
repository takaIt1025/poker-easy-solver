/// Phase 4 (Flutter) からアセット内の .pb ファイルを読み込むリポジトリ。
///
/// Rust の `crates/solution-export` で生成された `SpotSolution` / `SpotBundle`
/// バイナリを `protobuf` パッケージでデコードする。
library;

import 'package:flutter/services.dart' show rootBundle;

import 'proto/spot_solution.pb.dart';

class SpotRepository {
  /// 単一スポット (例: `assets/spots/td9d6h.pb`) を読み込む。
  Future<SpotSolution> loadSpot(String assetPath) async {
    final bytes = await rootBundle.load(assetPath);
    return SpotSolution.fromBuffer(bytes.buffer.asUint8List());
  }

  /// バンドル (複数スポット) を読み込む。
  Future<SpotBundle> loadBundle(String assetPath) async {
    final bytes = await rootBundle.load(assetPath);
    return SpotBundle.fromBuffer(bytes.buffer.asUint8List());
  }
}

/// 1 つの戦略エントリを「Check 80%, Bet75 15%, AllIn 5%」のような
/// 表示用文字列に整形する。
String formatStrategy(InfosetStrategy s, List<String> rootActionLabels) {
  final probs = s.probs;
  // ノードのアクション集合はルートと一致しない場合があるため、
  // ラベルが足りなければ "act{idx}" でフォールバック表示する。
  final parts = <String>[];
  for (var i = 0; i < probs.length; i++) {
    final label = i < rootActionLabels.length ? rootActionLabels[i] : 'act$i';
    parts.add('$label=${(probs[i] * 100).toStringAsFixed(1)}%');
  }
  return parts.join(' ');
}

/// `combo_idx` (0-1325) → ("AsKs" 形式の文字列) を返す。
///
/// **重要**: Rust 側 `eval::range::index_to_combo` と完全一致する必要がある。
/// 規約: `idx = h * (h - 1) / 2 + l` (h > l, h と l はカードの u8 インデックス)。
/// 単純な `i < j` 二重ループとは別物 — 過去にここで仕様ズレがあった。
/// `mobile/test/combo_index_golden_test.dart` のゴールデン値で保護。
String formatComboIndex(int comboIdx) {
  var higher = 1;
  while (higher * (higher - 1) ~/ 2 <= comboIdx) {
    higher++;
  }
  higher--;
  final lower = comboIdx - higher * (higher - 1) ~/ 2;
  return '${_cardLabel(higher)}${_cardLabel(lower)}';
}

String _cardLabel(int card) {
  // Rust 側 `eval::Card(u8)` の慣習: card = rank * 4 + suit。
  // ranks = "23456789TJQKA", suits = "cdhs"
  const ranks = '23456789TJQKA';
  const suits = 'cdhs';
  return '${ranks[card ~/ 4]}${suits[card % 4]}';
}
