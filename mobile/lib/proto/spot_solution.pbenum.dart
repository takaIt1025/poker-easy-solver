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

/// Rust 側 `game_nlhe::Action` に対応する enum。
/// 文字列ベースの history (例: "[Check, Bet(Pot75)]") を Dart で再パースする手間を
/// 避けるため構造化したフォーマットを併用する。
///
/// 番号は ベットサイズ拡張時の余裕を確保するため離散的に振っている。
class ActionKind extends $pb.ProtobufEnum {
  static const ActionKind ACTION_UNSPECIFIED =
      ActionKind._(0, _omitEnumNames ? '' : 'ACTION_UNSPECIFIED');
  static const ActionKind ACTION_CHECK =
      ActionKind._(1, _omitEnumNames ? '' : 'ACTION_CHECK');
  static const ActionKind ACTION_FOLD =
      ActionKind._(2, _omitEnumNames ? '' : 'ACTION_FOLD');
  static const ActionKind ACTION_CALL =
      ActionKind._(3, _omitEnumNames ? '' : 'ACTION_CALL');

  /// Bet (ベットサイズはポット比のセント単位): 番号 10-19
  static const ActionKind ACTION_BET_33 =
      ActionKind._(10, _omitEnumNames ? '' : 'ACTION_BET_33');
  static const ActionKind ACTION_BET_75 =
      ActionKind._(11, _omitEnumNames ? '' : 'ACTION_BET_75');
  static const ActionKind ACTION_BET_150 =
      ActionKind._(12, _omitEnumNames ? '' : 'ACTION_BET_150');

  /// Raise / AllIn: 番号 20-
  static const ActionKind ACTION_RAISE =
      ActionKind._(20, _omitEnumNames ? '' : 'ACTION_RAISE');
  static const ActionKind ACTION_ALLIN =
      ActionKind._(21, _omitEnumNames ? '' : 'ACTION_ALLIN');

  static const $core.List<ActionKind> values = <ActionKind>[
    ACTION_UNSPECIFIED,
    ACTION_CHECK,
    ACTION_FOLD,
    ACTION_CALL,
    ACTION_BET_33,
    ACTION_BET_75,
    ACTION_BET_150,
    ACTION_RAISE,
    ACTION_ALLIN,
  ];

  static final $core.Map<$core.int, ActionKind> _byValue =
      $pb.ProtobufEnum.initByValue(values);
  static ActionKind? valueOf($core.int value) => _byValue[value];

  const ActionKind._(super.value, super.name);
}

const $core.bool _omitEnumNames =
    $core.bool.fromEnvironment('protobuf.omit_enum_names');
