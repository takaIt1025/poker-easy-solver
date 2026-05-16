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

/// `combo_idx` (0-1325) → "AsKs" のような hole-cards 文字列。
/// Rust 側 `eval::Range` の C(52,2) 列挙順序 (i<j の lexicographic) に合わせる。
String formatComboIndex(int comboIdx) {
  var c = 0;
  for (var i = 0; i < 52; i++) {
    for (var j = i + 1; j < 52; j++) {
      if (c == comboIdx) return '${_cardLabel(i)}${_cardLabel(j)}';
      c++;
    }
  }
  return '?';
}

String _cardLabel(int card) {
  // Rust 側 `eval::Card(u8)` の慣習に合わせる: card = rank * 4 + suit
  const ranks = '23456789TJQKA';
  const suits = 'cdhs';
  return '${ranks[card ~/ 4]}${suits[card % 4]}';
}
