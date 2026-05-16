// This is a generated file - do not edit.
//
// Generated from spot_solution.proto.

// @dart = 3.3

// ignore_for_file: annotate_overrides, camel_case_types, comment_references
// ignore_for_file: constant_identifier_names
// ignore_for_file: curly_braces_in_flow_control_structures
// ignore_for_file: deprecated_member_use_from_same_package, library_prefixes
// ignore_for_file: non_constant_identifier_names, prefer_relative_imports

import 'dart:core' as $core;

import 'package:protobuf/protobuf.dart' as $pb;

import 'spot_solution.pbenum.dart';

export 'package:protobuf/protobuf.dart' show GeneratedMessageGenericExtensions;

export 'spot_solution.pbenum.dart';

/// アクション列 (履歴やノードパスを構造化表現で持つ)。
class ActionPath extends $pb.GeneratedMessage {
  factory ActionPath({
    $core.Iterable<ActionKind>? actions,
  }) {
    final result = create();
    if (actions != null) result.actions.addAll(actions);
    return result;
  }

  ActionPath._();

  factory ActionPath.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory ActionPath.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'ActionPath',
      package: const $pb.PackageName(
          _omitMessageNames ? '' : 'poker_easy_solver.v1'),
      createEmptyInstance: create)
    ..pc<ActionKind>(1, _omitFieldNames ? '' : 'actions', $pb.PbFieldType.KE,
        valueOf: ActionKind.valueOf,
        enumValues: ActionKind.values,
        defaultEnumValue: ActionKind.ACTION_UNSPECIFIED)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ActionPath clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  ActionPath copyWith(void Function(ActionPath) updates) =>
      super.copyWith((message) => updates(message as ActionPath)) as ActionPath;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static ActionPath create() => ActionPath._();
  @$core.override
  ActionPath createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static ActionPath getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<ActionPath>(create);
  static ActionPath? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<ActionKind> get actions => $_getList(0);
}

class SpotMeta extends $pb.GeneratedMessage {
  factory SpotMeta({
    $core.String? spotId,
    $core.Iterable<$core.int>? board,
    $core.double? pot,
    $core.double? ipStack,
    $core.double? oopStack,
    $core.Iterable<$core.String>? actionLabels,
    $core.String? oopRangeText,
    $core.String? ipRangeText,
    $core.int? schemaVersion,
    $core.List<$core.int>? checksum,
    $core.int? iterations,
    $core.double? totalEv,
    $core.double? exploitability,
  }) {
    final result = create();
    if (spotId != null) result.spotId = spotId;
    if (board != null) result.board.addAll(board);
    if (pot != null) result.pot = pot;
    if (ipStack != null) result.ipStack = ipStack;
    if (oopStack != null) result.oopStack = oopStack;
    if (actionLabels != null) result.actionLabels.addAll(actionLabels);
    if (oopRangeText != null) result.oopRangeText = oopRangeText;
    if (ipRangeText != null) result.ipRangeText = ipRangeText;
    if (schemaVersion != null) result.schemaVersion = schemaVersion;
    if (checksum != null) result.checksum = checksum;
    if (iterations != null) result.iterations = iterations;
    if (totalEv != null) result.totalEv = totalEv;
    if (exploitability != null) result.exploitability = exploitability;
    return result;
  }

  SpotMeta._();

  factory SpotMeta.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SpotMeta.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SpotMeta',
      package: const $pb.PackageName(
          _omitMessageNames ? '' : 'poker_easy_solver.v1'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'spotId')
    ..p<$core.int>(2, _omitFieldNames ? '' : 'board', $pb.PbFieldType.KU3)
    ..aD(3, _omitFieldNames ? '' : 'pot', fieldType: $pb.PbFieldType.OF)
    ..aD(4, _omitFieldNames ? '' : 'ipStack', fieldType: $pb.PbFieldType.OF)
    ..aD(5, _omitFieldNames ? '' : 'oopStack', fieldType: $pb.PbFieldType.OF)
    ..pPS(6, _omitFieldNames ? '' : 'actionLabels')
    ..aOS(7, _omitFieldNames ? '' : 'oopRangeText')
    ..aOS(8, _omitFieldNames ? '' : 'ipRangeText')
    ..aI(9, _omitFieldNames ? '' : 'schemaVersion',
        fieldType: $pb.PbFieldType.OU3)
    ..a<$core.List<$core.int>>(
        10, _omitFieldNames ? '' : 'checksum', $pb.PbFieldType.OY)
    ..aI(11, _omitFieldNames ? '' : 'iterations',
        fieldType: $pb.PbFieldType.OU3)
    ..aD(12, _omitFieldNames ? '' : 'totalEv', fieldType: $pb.PbFieldType.OF)
    ..aD(13, _omitFieldNames ? '' : 'exploitability',
        fieldType: $pb.PbFieldType.OF)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SpotMeta clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SpotMeta copyWith(void Function(SpotMeta) updates) =>
      super.copyWith((message) => updates(message as SpotMeta)) as SpotMeta;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SpotMeta create() => SpotMeta._();
  @$core.override
  SpotMeta createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SpotMeta getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<SpotMeta>(create);
  static SpotMeta? _defaultInstance;

  /// 一意なスポット識別子 (例: "td9d6h_btn_vs_bb_srp")。
  @$pb.TagNumber(1)
  $core.String get spotId => $_getSZ(0);
  @$pb.TagNumber(1)
  set spotId($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasSpotId() => $_has(0);
  @$pb.TagNumber(1)
  void clearSpotId() => $_clearField(1);

  /// ボードカード (0-51、rank * 4 + suit)。フロップ 3 枚 / ターン 4 枚 / リバー 5 枚。
  @$pb.TagNumber(2)
  $pb.PbList<$core.int> get board => $_getList(1);

  /// ポットサイズ (chips)。
  @$pb.TagNumber(3)
  $core.double get pot => $_getN(2);
  @$pb.TagNumber(3)
  set pot($core.double value) => $_setFloat(2, value);
  @$pb.TagNumber(3)
  $core.bool hasPot() => $_has(2);
  @$pb.TagNumber(3)
  void clearPot() => $_clearField(3);

  /// IP / OOP の有効スタック (chips)。
  @$pb.TagNumber(4)
  $core.double get ipStack => $_getN(3);
  @$pb.TagNumber(4)
  set ipStack($core.double value) => $_setFloat(3, value);
  @$pb.TagNumber(4)
  $core.bool hasIpStack() => $_has(3);
  @$pb.TagNumber(4)
  void clearIpStack() => $_clearField(4);

  @$pb.TagNumber(5)
  $core.double get oopStack => $_getN(4);
  @$pb.TagNumber(5)
  set oopStack($core.double value) => $_setFloat(4, value);
  @$pb.TagNumber(5)
  $core.bool hasOopStack() => $_has(4);
  @$pb.TagNumber(5)
  void clearOopStack() => $_clearField(5);

  /// ルートノードでの利用可能アクションのラベル順 (例: ["Check", "Bet33", "Bet75", "Bet150", "AllIn"])。
  /// InfosetStrategy.probs はこの順序に対応する (各ノードのアクション集合は history から再導出)。
  @$pb.TagNumber(6)
  $pb.PbList<$core.String> get actionLabels => $_getList(5);

  /// OOP / IP のレンジ文字列 (equilab 風、例: "AA-22,AKs-A2s,...")。
  @$pb.TagNumber(7)
  $core.String get oopRangeText => $_getSZ(6);
  @$pb.TagNumber(7)
  set oopRangeText($core.String value) => $_setString(6, value);
  @$pb.TagNumber(7)
  $core.bool hasOopRangeText() => $_has(6);
  @$pb.TagNumber(7)
  void clearOopRangeText() => $_clearField(7);

  @$pb.TagNumber(8)
  $core.String get ipRangeText => $_getSZ(7);
  @$pb.TagNumber(8)
  set ipRangeText($core.String value) => $_setString(7, value);
  @$pb.TagNumber(8)
  $core.bool hasIpRangeText() => $_has(7);
  @$pb.TagNumber(8)
  void clearIpRangeText() => $_clearField(8);

  /// スキーマバージョン (このファイルの後方互換管理用)。
  @$pb.TagNumber(9)
  $core.int get schemaVersion => $_getIZ(8);
  @$pb.TagNumber(9)
  set schemaVersion($core.int value) => $_setUnsignedInt32(8, value);
  @$pb.TagNumber(9)
  $core.bool hasSchemaVersion() => $_has(8);
  @$pb.TagNumber(9)
  void clearSchemaVersion() => $_clearField(9);

  /// strategies フィールドの SHA256 (改竄/破損検出用)。
  @$pb.TagNumber(10)
  $core.List<$core.int> get checksum => $_getN(9);
  @$pb.TagNumber(10)
  set checksum($core.List<$core.int> value) => $_setBytes(9, value);
  @$pb.TagNumber(10)
  $core.bool hasChecksum() => $_has(9);
  @$pb.TagNumber(10)
  void clearChecksum() => $_clearField(10);

  /// 学習で実行された反復回数 (品質指標)。
  @$pb.TagNumber(11)
  $core.int get iterations => $_getIZ(10);
  @$pb.TagNumber(11)
  set iterations($core.int value) => $_setUnsignedInt32(10, value);
  @$pb.TagNumber(11)
  $core.bool hasIterations() => $_has(10);
  @$pb.TagNumber(11)
  void clearIterations() => $_clearField(11);

  /// 学習済みスポット全体の EV (OOP 視点、chips)。 optional。
  @$pb.TagNumber(12)
  $core.double get totalEv => $_getN(11);
  @$pb.TagNumber(12)
  set totalEv($core.double value) => $_setFloat(11, value);
  @$pb.TagNumber(12)
  $core.bool hasTotalEv() => $_has(11);
  @$pb.TagNumber(12)
  void clearTotalEv() => $_clearField(12);

  /// 学習後の exploitability (BR ベース均衡品質、低いほど良い)。 optional。
  @$pb.TagNumber(13)
  $core.double get exploitability => $_getN(12);
  @$pb.TagNumber(13)
  set exploitability($core.double value) => $_setFloat(12, value);
  @$pb.TagNumber(13)
  $core.bool hasExploitability() => $_has(12);
  @$pb.TagNumber(13)
  void clearExploitability() => $_clearField(13);
}

/// 1 つの (player, history, combo) に対応する戦略エントリ。
class InfosetStrategy extends $pb.GeneratedMessage {
  factory InfosetStrategy({
    $core.String? player,
    $core.String? history,
    $core.int? comboIdx,
    $core.Iterable<$core.double>? probs,
    ActionPath? actionPath,
    $core.double? ev,
  }) {
    final result = create();
    if (player != null) result.player = player;
    if (history != null) result.history = history;
    if (comboIdx != null) result.comboIdx = comboIdx;
    if (probs != null) result.probs.addAll(probs);
    if (actionPath != null) result.actionPath = actionPath;
    if (ev != null) result.ev = ev;
    return result;
  }

  InfosetStrategy._();

  factory InfosetStrategy.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory InfosetStrategy.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'InfosetStrategy',
      package: const $pb.PackageName(
          _omitMessageNames ? '' : 'poker_easy_solver.v1'),
      createEmptyInstance: create)
    ..aOS(1, _omitFieldNames ? '' : 'player')
    ..aOS(2, _omitFieldNames ? '' : 'history')
    ..aI(3, _omitFieldNames ? '' : 'comboIdx', fieldType: $pb.PbFieldType.OU3)
    ..p<$core.double>(4, _omitFieldNames ? '' : 'probs', $pb.PbFieldType.KF)
    ..aOM<ActionPath>(5, _omitFieldNames ? '' : 'actionPath',
        subBuilder: ActionPath.create)
    ..aD(6, _omitFieldNames ? '' : 'ev', fieldType: $pb.PbFieldType.OF)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InfosetStrategy clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  InfosetStrategy copyWith(void Function(InfosetStrategy) updates) =>
      super.copyWith((message) => updates(message as InfosetStrategy))
          as InfosetStrategy;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static InfosetStrategy create() => InfosetStrategy._();
  @$core.override
  InfosetStrategy createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static InfosetStrategy getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<InfosetStrategy>(create);
  static InfosetStrategy? _defaultInstance;

  /// "oop" または "ip"。
  @$pb.TagNumber(1)
  $core.String get player => $_getSZ(0);
  @$pb.TagNumber(1)
  set player($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasPlayer() => $_has(0);
  @$pb.TagNumber(1)
  void clearPlayer() => $_clearField(1);

  /// アクション履歴を Rust の `{:?}` 形式でそのまま保存 (例: "[Check, Bet(Pot75)]")。
  /// 互換用: 新規読み込みコードは action_path を優先すべき。
  @$pb.TagNumber(2)
  $core.String get history => $_getSZ(1);
  @$pb.TagNumber(2)
  set history($core.String value) => $_setString(1, value);
  @$pb.TagNumber(2)
  $core.bool hasHistory() => $_has(1);
  @$pb.TagNumber(2)
  void clearHistory() => $_clearField(2);

  /// コンボインデックス (0-1325)。eval::Range の内部表現と一致。
  @$pb.TagNumber(3)
  $core.int get comboIdx => $_getIZ(2);
  @$pb.TagNumber(3)
  set comboIdx($core.int value) => $_setUnsignedInt32(2, value);
  @$pb.TagNumber(3)
  $core.bool hasComboIdx() => $_has(2);
  @$pb.TagNumber(3)
  void clearComboIdx() => $_clearField(3);

  /// 各アクションへの確率分布。順序は SpotMeta.action_labels (= ルート) と異なる場合もある:
  /// ノードごとに legal_actions が異なるため、長さは action_path から再導出する必要がある。
  @$pb.TagNumber(4)
  $pb.PbList<$core.double> get probs => $_getList(3);

  /// 構造化された履歴。Dart 側で文字列再パース不要。
  @$pb.TagNumber(5)
  ActionPath get actionPath => $_getN(4);
  @$pb.TagNumber(5)
  set actionPath(ActionPath value) => $_setField(5, value);
  @$pb.TagNumber(5)
  $core.bool hasActionPath() => $_has(4);
  @$pb.TagNumber(5)
  void clearActionPath() => $_clearField(5);
  @$pb.TagNumber(5)
  ActionPath ensureActionPath() => $_ensure(4);

  /// この infoset の期待利得 (該当プレイヤー視点、chips)。optional (未計算時は未設定)。
  @$pb.TagNumber(6)
  $core.double get ev => $_getN(5);
  @$pb.TagNumber(6)
  set ev($core.double value) => $_setFloat(5, value);
  @$pb.TagNumber(6)
  $core.bool hasEv() => $_has(5);
  @$pb.TagNumber(6)
  void clearEv() => $_clearField(6);
}

/// レンジ全体 (1326 要素の確率ベクトル)。
class RangeVector extends $pb.GeneratedMessage {
  factory RangeVector({
    $core.Iterable<$core.double>? weights,
  }) {
    final result = create();
    if (weights != null) result.weights.addAll(weights);
    return result;
  }

  RangeVector._();

  factory RangeVector.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory RangeVector.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'RangeVector',
      package: const $pb.PackageName(
          _omitMessageNames ? '' : 'poker_easy_solver.v1'),
      createEmptyInstance: create)
    ..p<$core.double>(1, _omitFieldNames ? '' : 'weights', $pb.PbFieldType.KF)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RangeVector clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  RangeVector copyWith(void Function(RangeVector) updates) =>
      super.copyWith((message) => updates(message as RangeVector))
          as RangeVector;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static RangeVector create() => RangeVector._();
  @$core.override
  RangeVector createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static RangeVector getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<RangeVector>(create);
  static RangeVector? _defaultInstance;

  @$pb.TagNumber(1)
  $pb.PbList<$core.double> get weights => $_getList(0);
}

/// SpotSolution: 1 つのスポットを完全に表す最上位メッセージ。
class SpotSolution extends $pb.GeneratedMessage {
  factory SpotSolution({
    SpotMeta? meta,
    RangeVector? oopRange,
    RangeVector? ipRange,
    $core.Iterable<InfosetStrategy>? strategies,
  }) {
    final result = create();
    if (meta != null) result.meta = meta;
    if (oopRange != null) result.oopRange = oopRange;
    if (ipRange != null) result.ipRange = ipRange;
    if (strategies != null) result.strategies.addAll(strategies);
    return result;
  }

  SpotSolution._();

  factory SpotSolution.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SpotSolution.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SpotSolution',
      package: const $pb.PackageName(
          _omitMessageNames ? '' : 'poker_easy_solver.v1'),
      createEmptyInstance: create)
    ..aOM<SpotMeta>(1, _omitFieldNames ? '' : 'meta',
        subBuilder: SpotMeta.create)
    ..aOM<RangeVector>(2, _omitFieldNames ? '' : 'oopRange',
        subBuilder: RangeVector.create)
    ..aOM<RangeVector>(3, _omitFieldNames ? '' : 'ipRange',
        subBuilder: RangeVector.create)
    ..pPM<InfosetStrategy>(4, _omitFieldNames ? '' : 'strategies',
        subBuilder: InfosetStrategy.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SpotSolution clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SpotSolution copyWith(void Function(SpotSolution) updates) =>
      super.copyWith((message) => updates(message as SpotSolution))
          as SpotSolution;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SpotSolution create() => SpotSolution._();
  @$core.override
  SpotSolution createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SpotSolution getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SpotSolution>(create);
  static SpotSolution? _defaultInstance;

  @$pb.TagNumber(1)
  SpotMeta get meta => $_getN(0);
  @$pb.TagNumber(1)
  set meta(SpotMeta value) => $_setField(1, value);
  @$pb.TagNumber(1)
  $core.bool hasMeta() => $_has(0);
  @$pb.TagNumber(1)
  void clearMeta() => $_clearField(1);
  @$pb.TagNumber(1)
  SpotMeta ensureMeta() => $_ensure(0);

  @$pb.TagNumber(2)
  RangeVector get oopRange => $_getN(1);
  @$pb.TagNumber(2)
  set oopRange(RangeVector value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasOopRange() => $_has(1);
  @$pb.TagNumber(2)
  void clearOopRange() => $_clearField(2);
  @$pb.TagNumber(2)
  RangeVector ensureOopRange() => $_ensure(1);

  @$pb.TagNumber(3)
  RangeVector get ipRange => $_getN(2);
  @$pb.TagNumber(3)
  set ipRange(RangeVector value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasIpRange() => $_has(2);
  @$pb.TagNumber(3)
  void clearIpRange() => $_clearField(3);
  @$pb.TagNumber(3)
  RangeVector ensureIpRange() => $_ensure(2);

  @$pb.TagNumber(4)
  $pb.PbList<InfosetStrategy> get strategies => $_getList(3);
}

/// バッチエクスポート用: 複数スポットを 1 ファイルで配信する場合のラッパ。
/// Phase 4 でバンドル時の利便性のため。
class SpotBundle extends $pb.GeneratedMessage {
  factory SpotBundle({
    $core.int? schemaVersion,
    $core.Iterable<SpotSolution>? spots,
  }) {
    final result = create();
    if (schemaVersion != null) result.schemaVersion = schemaVersion;
    if (spots != null) result.spots.addAll(spots);
    return result;
  }

  SpotBundle._();

  factory SpotBundle.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromBuffer(data, registry);
  factory SpotBundle.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      create()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'SpotBundle',
      package: const $pb.PackageName(
          _omitMessageNames ? '' : 'poker_easy_solver.v1'),
      createEmptyInstance: create)
    ..aI(1, _omitFieldNames ? '' : 'schemaVersion',
        fieldType: $pb.PbFieldType.OU3)
    ..pPM<SpotSolution>(2, _omitFieldNames ? '' : 'spots',
        subBuilder: SpotSolution.create)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SpotBundle clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  SpotBundle copyWith(void Function(SpotBundle) updates) =>
      super.copyWith((message) => updates(message as SpotBundle)) as SpotBundle;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  static SpotBundle create() => SpotBundle._();
  @$core.override
  SpotBundle createEmptyInstance() => create();
  @$core.pragma('dart2js:noInline')
  static SpotBundle getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<SpotBundle>(create);
  static SpotBundle? _defaultInstance;

  @$pb.TagNumber(1)
  $core.int get schemaVersion => $_getIZ(0);
  @$pb.TagNumber(1)
  set schemaVersion($core.int value) => $_setUnsignedInt32(0, value);
  @$pb.TagNumber(1)
  $core.bool hasSchemaVersion() => $_has(0);
  @$pb.TagNumber(1)
  void clearSchemaVersion() => $_clearField(1);

  @$pb.TagNumber(2)
  $pb.PbList<SpotSolution> get spots => $_getList(1);
}

const $core.bool _omitFieldNames =
    $core.bool.fromEnvironment('protobuf.omit_field_names');
const $core.bool _omitMessageNames =
    $core.bool.fromEnvironment('protobuf.omit_message_names');
