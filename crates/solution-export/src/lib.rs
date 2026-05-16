//! NLHE ソルバー解 (`NLHERangeCFRTrainer` の学習結果) を protobuf へエクスポートする。
//!
//! Phase 3 ソルバーと Phase 4 (Flutter) を繋ぐシリアライズ層。
//! 詳細設計は `docs/phase3-stage4-serialization-design.md` 参照。

pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/poker_easy_solver.v1.rs"));
}

pub mod encode;
pub mod io;

pub use encode::{encode_bundle, encode_spot_solution, SpotExportParams};
pub use io::{
    read_spot_bundle, read_spot_solution, verify_checksum, write_spot_bundle, write_spot_solution,
};
pub use proto::{
    ActionKind, ActionPath, InfosetStrategy, RangeVector, SpotBundle, SpotMeta, SpotSolution,
};

/// 現在のスキーマバージョン。`.proto` を後方互換的に変更した場合は据え置き、
/// 破壊的変更時にインクリメントする。
pub const SCHEMA_VERSION: u32 = 1;
