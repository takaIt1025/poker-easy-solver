//! ハンドレンジ表現と equilab 文字列パーサ。
//!
//! 1326 = C(52, 2) のハンド combo を bitmask + weight 配列で保持する。
//!
//! サポートする入力フォーマット (equilab 互換):
//!
//! - `"AA"`: ペア (6 combos)
//! - `"AKs"`: スーテッド (4 combos)
//! - `"AKo"`: オフスーツ (12 combos)
//! - `"AK"`: スーテッド + オフスーツ (16 combos)
//! - `"QQ+"`: QQ 以上のペア (QQ, KK, AA)
//! - `"QQ-77"`: QQ から 77 のペア範囲
//! - `"T9s+"`: T9s 以上のスーテッド (T9s, JTs, QJs, KQs)
//! - `"A5s-A2s"`: A5s から A2s 範囲
//! - カンマ区切り: 複数を結合 `"AA,KK,AKs,AQs"`

use std::fmt;

use crate::card::{Card, Rank, Suit};

pub const NUM_COMBOS: usize = 1326; // C(52, 2)

#[derive(Debug, Clone, thiserror::Error)]
pub enum RangeParseError {
    #[error("invalid token: {0}")]
    InvalidToken(String),
    #[error("invalid rank char: {0}")]
    InvalidRank(char),
    #[error("range bound invalid: {lo} > {hi}")]
    InvalidRangeBound { lo: char, hi: char },
}

/// 1326 combo に対する bitmask + weight 配列。
///
/// インデックス計算: `higher * (higher - 1) / 2 + lower` (higher > lower、両者 0..52)。
#[derive(Debug, Clone)]
pub struct Range {
    /// 各 combo がレンジに含まれるか
    pub combos: [bool; NUM_COMBOS],
    /// 各 combo のウェイト (部分インクルージョン用、0.0..=1.0)
    pub weights: [f32; NUM_COMBOS],
}

impl Range {
    /// 空 (含む combo なし)。
    pub fn empty() -> Self {
        Self {
            combos: [false; NUM_COMBOS],
            weights: [0.0; NUM_COMBOS],
        }
    }

    /// 全 1326 combo を含むレンジ ("random")。
    pub fn full() -> Self {
        let mut r = Self::empty();
        for i in 0..NUM_COMBOS {
            r.combos[i] = true;
            r.weights[i] = 1.0;
        }
        r
    }

    /// 含む combo の数。
    pub fn count(&self) -> usize {
        self.combos.iter().filter(|&&b| b).count()
    }

    /// 単一 combo を加える。
    pub fn add_combo(&mut self, a: Card, b: Card) {
        if a == b {
            return;
        }
        let idx = combo_index(a, b);
        self.combos[idx] = true;
        self.weights[idx] = 1.0;
    }

    /// equilab 文字列をパースする。
    pub fn parse(s: &str) -> Result<Self, RangeParseError> {
        let mut range = Self::empty();
        for token in s.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            expand_token(token, &mut range)?;
        }
        Ok(range)
    }

    /// ボードと被る combo (1 枚でもボードに含まれる) を除去する。
    pub fn remove_blockers(&mut self, board: &[Card]) {
        for i in 0..NUM_COMBOS {
            if !self.combos[i] {
                continue;
            }
            let (a, b) = index_to_combo(i);
            if board.contains(&a) || board.contains(&b) {
                self.combos[i] = false;
                self.weights[i] = 0.0;
            }
        }
    }

    /// アクティブな combo のイテレータ (idx, card_a, card_b)。
    pub fn active_combos(&self) -> impl Iterator<Item = (usize, Card, Card)> + '_ {
        self.combos.iter().enumerate().filter(|(_, &b)| b).map(|(i, _)| {
            let (a, b) = index_to_combo(i);
            (i, a, b)
        })
    }
}

impl fmt::Display for Range {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Range({} combos)", self.count())
    }
}

/// 2 枚から combo index へ。
pub fn combo_index(a: Card, b: Card) -> usize {
    let (h, l) = if a.0 > b.0 { (a.0, b.0) } else { (b.0, a.0) };
    (h as usize) * (h as usize - 1) / 2 + (l as usize)
}

/// combo index から 2 枚のカードへ。
pub fn index_to_combo(idx: usize) -> (Card, Card) {
    // higher * (higher - 1) / 2 + lower = idx
    // higher を逆算
    let mut higher = 1u8;
    while (higher as usize) * (higher as usize - 1) / 2 <= idx {
        higher += 1;
    }
    higher -= 1;
    let lower = idx - (higher as usize) * (higher as usize - 1) / 2;
    (Card(higher), Card(lower as u8))
}

// ---------------------------------------------------------------------------
// 内部パーサ
// ---------------------------------------------------------------------------

fn expand_token(token: &str, range: &mut Range) -> Result<(), RangeParseError> {
    let token = token.trim();
    // ペア検出: 2 文字または 3 文字 (末尾 +) または 5 文字 (range like "QQ-77")
    if let Some(stripped) = token.strip_suffix('+') {
        // "QQ+" or "T9s+" or "AJo+"
        if let Some((r1, r2, suit_marker)) = split_two_rank_token(stripped) {
            if r1 == r2 {
                // pair plus: "QQ+" → QQ, KK, AA
                return expand_pair_plus(r1, range);
            } else {
                // non-pair plus: "T9s+" → T9s, JTs, QJs, KQs (kicker 固定、higher 上昇)
                return expand_nonpair_plus(r1, r2, suit_marker, range);
            }
        }
        return Err(RangeParseError::InvalidToken(token.into()));
    }
    if let Some((before, after)) = token.split_once('-') {
        // range: "QQ-77" or "A5s-A2s"
        let (r1a, r2a, sa) = split_two_rank_token(before).ok_or_else(|| RangeParseError::InvalidToken(token.into()))?;
        let (r1b, r2b, sb) = split_two_rank_token(after).ok_or_else(|| RangeParseError::InvalidToken(token.into()))?;
        if sa != sb {
            return Err(RangeParseError::InvalidToken(token.into()));
        }
        if r1a == r2a && r1b == r2b {
            // pair range "QQ-77"
            return expand_pair_range(r1a, r1b, range);
        }
        if r1a == r1b {
            // suited or offsuit kicker range "A5s-A2s"
            return expand_kicker_range(r1a, r2a, r2b, sa, range);
        }
        return Err(RangeParseError::InvalidToken(token.into()));
    }
    // 単独トークン
    if let Some((r1, r2, suit_marker)) = split_two_rank_token(token) {
        if r1 == r2 {
            return expand_pair_single(r1, range);
        }
        return expand_nonpair_single(r1, r2, suit_marker, range);
    }
    Err(RangeParseError::InvalidToken(token.into()))
}

/// "AKs" → (A, K, Some('s')); "AK" → (A, K, None); "AA" → (A, A, None)。
fn split_two_rank_token(token: &str) -> Option<(Rank, Rank, Option<char>)> {
    let token = token.to_uppercase();
    let chars: Vec<char> = token.chars().collect();
    if chars.len() == 2 {
        let r1 = Rank::from_char(chars[0])?;
        let r2 = Rank::from_char(chars[1])?;
        Some((r1, r2, None))
    } else if chars.len() == 3 {
        let r1 = Rank::from_char(chars[0])?;
        let r2 = Rank::from_char(chars[1])?;
        let suit = chars[2].to_ascii_lowercase();
        if suit != 's' && suit != 'o' {
            return None;
        }
        Some((r1, r2, Some(suit)))
    } else {
        None
    }
}

fn expand_pair_single(r: Rank, range: &mut Range) -> Result<(), RangeParseError> {
    for s1 in 0..4u8 {
        for s2 in (s1 + 1)..4u8 {
            let c1 = Card::new(r, Suit(s1));
            let c2 = Card::new(r, Suit(s2));
            range.add_combo(c1, c2);
        }
    }
    Ok(())
}

fn expand_nonpair_single(
    r_high: Rank,
    r_low: Rank,
    suit_marker: Option<char>,
    range: &mut Range,
) -> Result<(), RangeParseError> {
    let (high, low) = order_pair(r_high, r_low);
    match suit_marker {
        Some('s') => expand_suited(high, low, range),
        Some('o') => expand_offsuit(high, low, range),
        None => {
            expand_suited(high, low, range)?;
            expand_offsuit(high, low, range)?;
            Ok(())
        }
        Some(_) => Err(RangeParseError::InvalidToken(format!("{}{}", high.to_char(), low.to_char()))),
    }
}

fn expand_suited(high: Rank, low: Rank, range: &mut Range) -> Result<(), RangeParseError> {
    for s in 0..4u8 {
        let c1 = Card::new(high, Suit(s));
        let c2 = Card::new(low, Suit(s));
        range.add_combo(c1, c2);
    }
    Ok(())
}

fn expand_offsuit(high: Rank, low: Rank, range: &mut Range) -> Result<(), RangeParseError> {
    for s1 in 0..4u8 {
        for s2 in 0..4u8 {
            if s1 == s2 {
                continue;
            }
            let c1 = Card::new(high, Suit(s1));
            let c2 = Card::new(low, Suit(s2));
            range.add_combo(c1, c2);
        }
    }
    Ok(())
}

fn expand_pair_plus(base: Rank, range: &mut Range) -> Result<(), RangeParseError> {
    for r in base.0..13u8 {
        expand_pair_single(Rank(r), range)?;
    }
    Ok(())
}

fn expand_pair_range(hi: Rank, lo: Rank, range: &mut Range) -> Result<(), RangeParseError> {
    let (top, bot) = if hi.0 >= lo.0 { (hi, lo) } else { (lo, hi) };
    for r in bot.0..=top.0 {
        expand_pair_single(Rank(r), range)?;
    }
    Ok(())
}

/// "T9s+" → T9s, JTs, QJs, KQs (kicker は high - 1 で固定的に下がる)
fn expand_nonpair_plus(
    r1: Rank,
    r2: Rank,
    suit_marker: Option<char>,
    range: &mut Range,
) -> Result<(), RangeParseError> {
    let (mut high, low) = order_pair(r1, r2);
    let gap = high.0 - low.0;
    if gap == 0 {
        return Err(RangeParseError::InvalidToken(format!("{}{}+", high.to_char(), low.to_char())));
    }
    // high を上げて gap を保ったまま展開
    while high.0 < 13 {
        let cur_low = Rank(high.0 - gap);
        expand_nonpair_single(high, cur_low, suit_marker, range)?;
        high = Rank(high.0 + 1);
    }
    Ok(())
}

/// "A5s-A2s" → A5s, A4s, A3s, A2s (top 固定、kicker が hi から lo へ降順)
fn expand_kicker_range(
    top: Rank,
    kicker_hi: Rank,
    kicker_lo: Rank,
    suit_marker: Option<char>,
    range: &mut Range,
) -> Result<(), RangeParseError> {
    if kicker_hi.0 < kicker_lo.0 {
        return Err(RangeParseError::InvalidRangeBound {
            lo: kicker_lo.to_char(),
            hi: kicker_hi.to_char(),
        });
    }
    for k in kicker_lo.0..=kicker_hi.0 {
        let kicker = Rank(k);
        if kicker == top {
            continue;
        }
        expand_nonpair_single(top, kicker, suit_marker, range)?;
    }
    Ok(())
}

fn order_pair(r1: Rank, r2: Rank) -> (Rank, Rank) {
    if r1.0 >= r2.0 { (r1, r2) } else { (r2, r1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_index_round_trip() {
        for idx in 0..NUM_COMBOS {
            let (a, b) = index_to_combo(idx);
            assert_eq!(combo_index(a, b), idx, "idx {idx}");
        }
    }

    /// Dart 側 (`mobile/test/combo_index_golden_test.dart`) と一致させるためのゴールデン値。
    /// Dart の `formatComboIndex` を Rust と完全互換に保つための仕様固定テスト。
    /// 規約: `idx = h * (h - 1) / 2 + l` (h > l), Card = rank*4 + suit, "23456789TJQKA" / "cdhs"
    #[test]
    fn combo_index_golden_values_for_cross_language_check() {
        let cases: &[(usize, &str, &str)] = &[
            (0, "2d", "2c"),
            (1, "2h", "2c"),
            (2, "2h", "2d"),
            (50, "4h", "3d"),
            (100, "5h", "4d"),
            (500, "Tc", "3c"),
            (1000, "Kd", "4h"),
            (1325, "As", "Ah"),
        ];
        for &(idx, hi, lo) in cases {
            let (h, l) = index_to_combo(idx);
            assert_eq!(format!("{}", h), hi, "idx {idx} higher");
            assert_eq!(format!("{}", l), lo, "idx {idx} lower");
        }
    }

    #[test]
    fn full_range_has_1326_combos() {
        let r = Range::full();
        assert_eq!(r.count(), NUM_COMBOS);
    }

    #[test]
    fn pair_token_has_six_combos() {
        let r = Range::parse("AA").unwrap();
        assert_eq!(r.count(), 6);
    }

    #[test]
    fn suited_token_has_four_combos() {
        let r = Range::parse("AKs").unwrap();
        assert_eq!(r.count(), 4);
    }

    #[test]
    fn offsuit_token_has_twelve_combos() {
        let r = Range::parse("AKo").unwrap();
        assert_eq!(r.count(), 12);
    }

    #[test]
    fn unsuited_token_has_sixteen_combos() {
        let r = Range::parse("AK").unwrap();
        assert_eq!(r.count(), 16);
    }

    #[test]
    fn pair_plus_qq_includes_qq_kk_aa() {
        let r = Range::parse("QQ+").unwrap();
        assert_eq!(r.count(), 18); // 3 pairs × 6 combos
    }

    #[test]
    fn pair_range_qq_to_77() {
        let r = Range::parse("QQ-77").unwrap();
        // 77,88,99,TT,JJ,QQ = 6 pairs × 6 combos = 36
        assert_eq!(r.count(), 36);
    }

    #[test]
    fn suited_plus_expands_upward() {
        let r = Range::parse("T9s+").unwrap();
        // equilab 慣用: T9s, JTs, QJs, KQs, AKs = 5 × 4 combos
        assert_eq!(r.count(), 20);
    }

    #[test]
    fn kicker_range_a5s_to_a2s() {
        let r = Range::parse("A5s-A2s").unwrap();
        // A5s, A4s, A3s, A2s = 4 × 4 combos
        assert_eq!(r.count(), 16);
    }

    #[test]
    fn comma_separated_tokens_merge() {
        let r = Range::parse("AA,KK,AKs").unwrap();
        // 6 + 6 + 4
        assert_eq!(r.count(), 16);
    }

    #[test]
    fn whitespace_tolerated() {
        let r = Range::parse(" AA , KK ,  AKs ").unwrap();
        assert_eq!(r.count(), 16);
    }

    #[test]
    fn remove_blockers_drops_overlapping_combos() {
        // フルレンジから「As が出ているボード」でブロッカー除去
        let mut r = Range::full();
        let board = vec![Card::parse("As").unwrap()];
        r.remove_blockers(&board);
        // As を含む combo (51 個: As + 他の 51 枚) が消える
        assert_eq!(r.count(), NUM_COMBOS - 51);
    }

    #[test]
    fn invalid_token_returns_error() {
        assert!(Range::parse("XYZ").is_err());
        assert!(Range::parse("AAA").is_err()); // pair + suit marker と紛らわしいが invalid
    }

    #[test]
    fn case_insensitive() {
        let r = Range::parse("aa,akS").unwrap();
        assert_eq!(r.count(), 6 + 4);
    }
}
