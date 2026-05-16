//! CFR ファミリーの Rust 実装 (Vanilla CFR / CFR+)。
//!
//! ゲーム非依存の `Game` トレイト + `CFRTrainer` / `CFRPlusTrainer` を提供する。
//! 各ゲーム (Kuhn, Leduc, ...) は別クレートで `Game` を実装する。
//!
//! Python 側の `src/poker_easy_solver/algorithms/cfr.py` および `cfr_plus.py` の
//! 移植版。インターフェイス・数値結果が完全に対応する設計。

pub mod game;
pub mod node;
pub mod trainer;
pub mod trainer_plus;

pub use game::Game;
pub use node::CFRNode;
pub use trainer::CFRTrainer;
pub use trainer_plus::CFRPlusTrainer;
