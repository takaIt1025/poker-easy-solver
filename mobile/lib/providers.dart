/// Riverpod プロバイダ群。
///
/// SpotRepository をシングルトンとして提供し、各画面が
/// `ref.watch(bundleProvider)` で非同期にスポットデータを取得する。
library;

import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'proto/spot_solution.pb.dart';
import 'spot_repository.dart';

/// 解データへのアクセス窓口 (シングルトン)。
final spotRepositoryProvider = Provider<SpotRepository>((ref) {
  return SpotRepository();
});

/// アセットにバンドルされたデモ用 SpotBundle。
final bundleProvider = FutureProvider<SpotBundle>((ref) async {
  final repo = ref.watch(spotRepositoryProvider);
  return repo.loadBundle('assets/spots/spots_demo.bundle.pb');
});
