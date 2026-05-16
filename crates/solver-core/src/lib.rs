//! CFR ファミリーの Rust 実装 (Vanilla CFR / CFR+)。
//!
//! ゲーム非依存の `Game` トレイト + `CFRTrainer` / `CFRPlusTrainer` を提供する。
//! 各ゲーム (Kuhn, Leduc, ...) は別クレートで `Game` を実装する。
//!
//! Python 側の `src/poker_easy_solver/algorithms/cfr.py` および `cfr_plus.py` の
//! 移植版。インターフェイス・数値結果が完全に対応する設計。

pub mod exploitability;
pub mod game;
pub mod node;
pub mod trainer;
pub mod trainer_dcfr;
pub mod trainer_plus;

pub use exploitability::{average_strategies_from_nodes, best_response_value, exploitability};
pub use game::Game;
pub use node::CFRNode;
pub use trainer::CFRTrainer;
pub use trainer_dcfr::DCFRTrainer;
pub use trainer_plus::CFRPlusTrainer;
