//! 52 枚カードの表現。
//!
//! - インデックス: `0..52` の `u8`
//! - `rank * 4 + suit` でエンコード
//! - rank: 0 = 2, 1 = 3, ..., 12 = A
//! - suit: 0 = c, 1 = d, 2 = h, 3 = s
//!
//! このエンコーディングは `rust_poker` 等の主要クレートと互換。

use std::fmt;

pub const NUM_CARDS: usize = 52;
pub const NUM_RANKS: usize = 13;
pub const NUM_SUITS: usize = 4;

pub const RANKS: [char; 13] = ['2', '3', '4', '5', '6', '7', '8', '9', 'T', 'J', 'Q', 'K', 'A'];
pub const SUITS: [char; 4] = ['c', 'd', 'h', 's'];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Card(pub u8);

impl Card {
    /// `rank` (0..13) と `suit` (0..4) から構築。
    pub fn new(rank: Rank, suit: Suit) -> Self {
        Card(rank.0 * 4 + suit.0)
    }

    /// このカードの rank。
    pub fn rank(self) -> Rank {
        Rank(self.0 / 4)
    }

    /// このカードの suit。
    pub fn suit(self) -> Suit {
        Suit(self.0 % 4)
    }

    /// 文字列 (例 `"Ah"`, `"Td"`) からパース。
    pub fn parse(s: &str) -> Option<Self> {
        let bytes = s.as_bytes();
        if bytes.len() != 2 {
            return None;
        }
        let rank = Rank::from_char(bytes[0] as char)?;
        let suit = Suit::from_char(bytes[1] as char)?;
        Some(Card::new(rank, suit))
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", RANKS[self.rank().0 as usize], SUITS[self.suit().0 as usize])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rank(pub u8);

impl Rank {
    pub fn from_char(c: char) -> Option<Self> {
        let c = c.to_ascii_uppercase();
        let idx = match c {
            '2' => 0,
            '3' => 1,
            '4' => 2,
            '5' => 3,
            '6' => 4,
            '7' => 5,
            '8' => 6,
            '9' => 7,
            'T' => 8,
            'J' => 9,
            'Q' => 10,
            'K' => 11,
            'A' => 12,
            _ => return None,
        };
        Some(Rank(idx))
    }

    pub fn to_char(self) -> char {
        RANKS[self.0 as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Suit(pub u8);

impl Suit {
    pub fn from_char(c: char) -> Option<Self> {
        let c = c.to_ascii_lowercase();
        let idx = match c {
            'c' => 0,
            'd' => 1,
            'h' => 2,
            's' => 3,
            _ => return None,
        };
        Some(Suit(idx))
    }

    pub fn to_char(self) -> char {
        SUITS[self.0 as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_round_trip() {
        for i in 0..52 {
            let c = Card(i);
            let parsed = Card::parse(&c.to_string()).expect("parse");
            assert_eq!(parsed, c, "{c}");
        }
    }

    #[test]
    fn rank_suit_compose() {
        let ace_spades = Card::new(Rank::from_char('A').unwrap(), Suit::from_char('s').unwrap());
        assert_eq!(ace_spades.to_string(), "As");
        assert_eq!(ace_spades.rank().to_char(), 'A');
        assert_eq!(ace_spades.suit().to_char(), 's');
    }

    #[test]
    fn parse_invalid_returns_none() {
        assert!(Card::parse("").is_none());
        assert!(Card::parse("A").is_none());
        assert!(Card::parse("Axx").is_none());
        assert!(Card::parse("1h").is_none()); // invalid rank
        assert!(Card::parse("Az").is_none()); // invalid suit
    }

    #[test]
    fn lowercase_rank_and_uppercase_suit_accepted() {
        // Rank: 大文字小文字を許容
        assert_eq!(Card::parse("ah").unwrap().to_string(), "Ah");
        // Suit: 大文字小文字を許容
        assert_eq!(Card::parse("AH").unwrap().to_string(), "Ah");
    }
}
