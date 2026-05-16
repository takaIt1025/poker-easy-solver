//! NLHE 用のカード・レンジ・ハンド評価プリミティブ。
//!
//! Phase 3 Stage 3 (NLHE フロップ単一スポット) の基盤として:
//!
//! - [`Card`]: 52 枚 (0-51) の表現。`rank * 4 + suit`
//! - [`Range`]: 1326 combo の bitmask + weight 配列。equilab 文字列パーサ付き
//! - (将来) [`hand_eval`]: 5-7 カードの相対強度評価
//! - (将来) [`equity`]: range vs range の per-hand equity 計算

pub mod card;
pub mod equity;
pub mod hand;
pub mod range;

pub use card::{Card, Rank, Suit, NUM_CARDS, RANKS, SUITS};
pub use equity::{EquityCalc, EquityResult};
pub use hand::{evaluate_5card, evaluate_7card, HandCategory, HandStrength};
pub use range::{Range, RangeParseError};
