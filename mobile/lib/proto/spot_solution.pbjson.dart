// This is a generated file - do not edit.
//
// Generated from spot_solution.proto.

// @dart = 3.3

// ignore_for_file: annotate_overrides, camel_case_types, comment_references
// ignore_for_file: constant_identifier_names
// ignore_for_file: curly_braces_in_flow_control_structures
// ignore_for_file: deprecated_member_use_from_same_package, library_prefixes
// ignore_for_file: non_constant_identifier_names, prefer_relative_imports
// ignore_for_file: unused_import

import 'dart:convert' as $convert;
import 'dart:core' as $core;
import 'dart:typed_data' as $typed_data;

@$core.Deprecated('Use actionKindDescriptor instead')
const ActionKind$json = {
  '1': 'ActionKind',
  '2': [
    {'1': 'ACTION_UNSPECIFIED', '2': 0},
    {'1': 'ACTION_CHECK', '2': 1},
    {'1': 'ACTION_FOLD', '2': 2},
    {'1': 'ACTION_CALL', '2': 3},
    {'1': 'ACTION_BET_33', '2': 10},
    {'1': 'ACTION_BET_75', '2': 11},
    {'1': 'ACTION_BET_150', '2': 12},
    {'1': 'ACTION_RAISE', '2': 20},
    {'1': 'ACTION_ALLIN', '2': 21},
  ],
};

/// Descriptor for `ActionKind`. Decode as a `google.protobuf.EnumDescriptorProto`.
final $typed_data.Uint8List actionKindDescriptor = $convert.base64Decode(
    'CgpBY3Rpb25LaW5kEhYKEkFDVElPTl9VTlNQRUNJRklFRBAAEhAKDEFDVElPTl9DSEVDSxABEg'
    '8KC0FDVElPTl9GT0xEEAISDwoLQUNUSU9OX0NBTEwQAxIRCg1BQ1RJT05fQkVUXzMzEAoSEQoN'
    'QUNUSU9OX0JFVF83NRALEhIKDkFDVElPTl9CRVRfMTUwEAwSEAoMQUNUSU9OX1JBSVNFEBQSEA'
    'oMQUNUSU9OX0FMTElOEBU=');

@$core.Deprecated('Use actionPathDescriptor instead')
const ActionPath$json = {
  '1': 'ActionPath',
  '2': [
    {
      '1': 'actions',
      '3': 1,
      '4': 3,
      '5': 14,
      '6': '.poker_easy_solver.v1.ActionKind',
      '10': 'actions'
    },
  ],
};

/// Descriptor for `ActionPath`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List actionPathDescriptor = $convert.base64Decode(
    'CgpBY3Rpb25QYXRoEjoKB2FjdGlvbnMYASADKA4yIC5wb2tlcl9lYXN5X3NvbHZlci52MS5BY3'
    'Rpb25LaW5kUgdhY3Rpb25z');

@$core.Deprecated('Use spotMetaDescriptor instead')
const SpotMeta$json = {
  '1': 'SpotMeta',
  '2': [
    {'1': 'spot_id', '3': 1, '4': 1, '5': 9, '10': 'spotId'},
    {'1': 'board', '3': 2, '4': 3, '5': 13, '10': 'board'},
    {'1': 'pot', '3': 3, '4': 1, '5': 2, '10': 'pot'},
    {'1': 'ip_stack', '3': 4, '4': 1, '5': 2, '10': 'ipStack'},
    {'1': 'oop_stack', '3': 5, '4': 1, '5': 2, '10': 'oopStack'},
    {'1': 'action_labels', '3': 6, '4': 3, '5': 9, '10': 'actionLabels'},
    {'1': 'oop_range_text', '3': 7, '4': 1, '5': 9, '10': 'oopRangeText'},
    {'1': 'ip_range_text', '3': 8, '4': 1, '5': 9, '10': 'ipRangeText'},
    {'1': 'schema_version', '3': 9, '4': 1, '5': 13, '10': 'schemaVersion'},
    {'1': 'checksum', '3': 10, '4': 1, '5': 12, '10': 'checksum'},
    {'1': 'iterations', '3': 11, '4': 1, '5': 13, '10': 'iterations'},
    {
      '1': 'total_ev',
      '3': 12,
      '4': 1,
      '5': 2,
      '9': 0,
      '10': 'totalEv',
      '17': true
    },
    {
      '1': 'exploitability',
      '3': 13,
      '4': 1,
      '5': 2,
      '9': 1,
      '10': 'exploitability',
      '17': true
    },
  ],
  '8': [
    {'1': '_total_ev'},
    {'1': '_exploitability'},
  ],
};

/// Descriptor for `SpotMeta`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List spotMetaDescriptor = $convert.base64Decode(
    'CghTcG90TWV0YRIXCgdzcG90X2lkGAEgASgJUgZzcG90SWQSFAoFYm9hcmQYAiADKA1SBWJvYX'
    'JkEhAKA3BvdBgDIAEoAlIDcG90EhkKCGlwX3N0YWNrGAQgASgCUgdpcFN0YWNrEhsKCW9vcF9z'
    'dGFjaxgFIAEoAlIIb29wU3RhY2sSIwoNYWN0aW9uX2xhYmVscxgGIAMoCVIMYWN0aW9uTGFiZW'
    'xzEiQKDm9vcF9yYW5nZV90ZXh0GAcgASgJUgxvb3BSYW5nZVRleHQSIgoNaXBfcmFuZ2VfdGV4'
    'dBgIIAEoCVILaXBSYW5nZVRleHQSJQoOc2NoZW1hX3ZlcnNpb24YCSABKA1SDXNjaGVtYVZlcn'
    'Npb24SGgoIY2hlY2tzdW0YCiABKAxSCGNoZWNrc3VtEh4KCml0ZXJhdGlvbnMYCyABKA1SCml0'
    'ZXJhdGlvbnMSHgoIdG90YWxfZXYYDCABKAJIAFIHdG90YWxFdogBARIrCg5leHBsb2l0YWJpbG'
    'l0eRgNIAEoAkgBUg5leHBsb2l0YWJpbGl0eYgBAUILCglfdG90YWxfZXZCEQoPX2V4cGxvaXRh'
    'YmlsaXR5');

@$core.Deprecated('Use infosetStrategyDescriptor instead')
const InfosetStrategy$json = {
  '1': 'InfosetStrategy',
  '2': [
    {'1': 'player', '3': 1, '4': 1, '5': 9, '10': 'player'},
    {'1': 'history', '3': 2, '4': 1, '5': 9, '10': 'history'},
    {'1': 'combo_idx', '3': 3, '4': 1, '5': 13, '10': 'comboIdx'},
    {
      '1': 'probs',
      '3': 4,
      '4': 3,
      '5': 2,
      '8': {'2': true},
      '10': 'probs',
    },
    {
      '1': 'action_path',
      '3': 5,
      '4': 1,
      '5': 11,
      '6': '.poker_easy_solver.v1.ActionPath',
      '10': 'actionPath'
    },
    {'1': 'ev', '3': 6, '4': 1, '5': 2, '9': 0, '10': 'ev', '17': true},
  ],
  '8': [
    {'1': '_ev'},
  ],
};

/// Descriptor for `InfosetStrategy`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List infosetStrategyDescriptor = $convert.base64Decode(
    'Cg9JbmZvc2V0U3RyYXRlZ3kSFgoGcGxheWVyGAEgASgJUgZwbGF5ZXISGAoHaGlzdG9yeRgCIA'
    'EoCVIHaGlzdG9yeRIbCgljb21ib19pZHgYAyABKA1SCGNvbWJvSWR4EhgKBXByb2JzGAQgAygC'
    'QgIQAVIFcHJvYnMSQQoLYWN0aW9uX3BhdGgYBSABKAsyIC5wb2tlcl9lYXN5X3NvbHZlci52MS'
    '5BY3Rpb25QYXRoUgphY3Rpb25QYXRoEhMKAmV2GAYgASgCSABSAmV2iAEBQgUKA19ldg==');

@$core.Deprecated('Use rangeVectorDescriptor instead')
const RangeVector$json = {
  '1': 'RangeVector',
  '2': [
    {
      '1': 'weights',
      '3': 1,
      '4': 3,
      '5': 2,
      '8': {'2': true},
      '10': 'weights',
    },
  ],
};

/// Descriptor for `RangeVector`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List rangeVectorDescriptor = $convert.base64Decode(
    'CgtSYW5nZVZlY3RvchIcCgd3ZWlnaHRzGAEgAygCQgIQAVIHd2VpZ2h0cw==');

@$core.Deprecated('Use spotSolutionDescriptor instead')
const SpotSolution$json = {
  '1': 'SpotSolution',
  '2': [
    {
      '1': 'meta',
      '3': 1,
      '4': 1,
      '5': 11,
      '6': '.poker_easy_solver.v1.SpotMeta',
      '10': 'meta'
    },
    {
      '1': 'oop_range',
      '3': 2,
      '4': 1,
      '5': 11,
      '6': '.poker_easy_solver.v1.RangeVector',
      '10': 'oopRange'
    },
    {
      '1': 'ip_range',
      '3': 3,
      '4': 1,
      '5': 11,
      '6': '.poker_easy_solver.v1.RangeVector',
      '10': 'ipRange'
    },
    {
      '1': 'strategies',
      '3': 4,
      '4': 3,
      '5': 11,
      '6': '.poker_easy_solver.v1.InfosetStrategy',
      '10': 'strategies'
    },
  ],
};

/// Descriptor for `SpotSolution`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List spotSolutionDescriptor = $convert.base64Decode(
    'CgxTcG90U29sdXRpb24SMgoEbWV0YRgBIAEoCzIeLnBva2VyX2Vhc3lfc29sdmVyLnYxLlNwb3'
    'RNZXRhUgRtZXRhEj4KCW9vcF9yYW5nZRgCIAEoCzIhLnBva2VyX2Vhc3lfc29sdmVyLnYxLlJh'
    'bmdlVmVjdG9yUghvb3BSYW5nZRI8CghpcF9yYW5nZRgDIAEoCzIhLnBva2VyX2Vhc3lfc29sdm'
    'VyLnYxLlJhbmdlVmVjdG9yUgdpcFJhbmdlEkUKCnN0cmF0ZWdpZXMYBCADKAsyJS5wb2tlcl9l'
    'YXN5X3NvbHZlci52MS5JbmZvc2V0U3RyYXRlZ3lSCnN0cmF0ZWdpZXM=');

@$core.Deprecated('Use spotBundleDescriptor instead')
const SpotBundle$json = {
  '1': 'SpotBundle',
  '2': [
    {'1': 'schema_version', '3': 1, '4': 1, '5': 13, '10': 'schemaVersion'},
    {
      '1': 'spots',
      '3': 2,
      '4': 3,
      '5': 11,
      '6': '.poker_easy_solver.v1.SpotSolution',
      '10': 'spots'
    },
  ],
};

/// Descriptor for `SpotBundle`. Decode as a `google.protobuf.DescriptorProto`.
final $typed_data.Uint8List spotBundleDescriptor = $convert.base64Decode(
    'CgpTcG90QnVuZGxlEiUKDnNjaGVtYV92ZXJzaW9uGAEgASgNUg1zY2hlbWFWZXJzaW9uEjgKBX'
    'Nwb3RzGAIgAygLMiIucG9rZXJfZWFzeV9zb2x2ZXIudjEuU3BvdFNvbHV0aW9uUgVzcG90cw==');
