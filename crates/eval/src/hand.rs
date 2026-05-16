//! 5 カード / 7 カードのテキサスホールデムハンド強度評価。
//!
//! 自前実装 (外部依存なし)。crate.io の `rust_poker` v0.1.14 は nightly のみで
//! 動作するため、自前で軽量実装する。
//!
//! 戦略:
//!
//! - 5 カード hand strength を u32 にパッキング: `category * 13^5 + r1 * 13^4 + ... + r5`
//! - 7 カードは C(7,5) = 21 通りの 5 カード combo を全列挙して最良を取る
//! - 比較は単純な u32 の大小比較 (高 = 強い)

use crate::card::Card;

pub type HandStrength = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HandCategory {
    HighCard = 0,
    OnePair = 1,
    TwoPair = 2,
    ThreeOfAKind = 3,
    Straight = 4,
    Flush = 5,
    FullHouse = 6,
    FourOfAKind = 7,
    StraightFlush = 8,
}

impl HandCategory {
    pub fn from_strength(s: HandStrength) -> Self {
        let cat = s / 13u32.pow(5);
        match cat {
            0 => HandCategory::HighCard,
            1 => HandCategory::OnePair,
            2 => HandCategory::TwoPair,
            3 => HandCategory::ThreeOfAKind,
            4 => HandCategory::Straight,
            5 => HandCategory::Flush,
            6 => HandCategory::FullHouse,
            7 => HandCategory::FourOfAKind,
            8 => HandCategory::StraightFlush,
            _ => panic!("invalid hand strength: {s}"),
        }
    }
}

fn pack(category: HandCategory, tiebreakers: [u8; 5]) -> HandStrength {
    let mut v = category as u32;
    for &t in &tiebreakers {
        v = v * 13 + t as u32;
    }
    v
}

/// 5 カードハンドの強度。
pub fn evaluate_5card(cards: &[Card; 5]) -> HandStrength {
    let mut ranks = [0u8; 5];
    let mut suits = [0u8; 5];
    for (i, c) in cards.iter().enumerate() {
        ranks[i] = c.rank().0;
        suits[i] = c.suit().0;
    }
    // 降順ソート
    ranks.sort_unstable_by(|a, b| b.cmp(a));

    let is_flush = suits.iter().all(|&s| s == suits[0]);
    let straight_top = check_straight_5(&ranks);

    if is_flush && straight_top.is_some() {
        return pack(HandCategory::StraightFlush, [straight_top.unwrap(), 0, 0, 0, 0]);
    }

    let mut rank_counts = [0u8; 13];
    for &r in &ranks {
        rank_counts[r as usize] += 1;
    }

    let mut quad = None;
    let mut trips: Vec<u8> = Vec::new();
    let mut pairs: Vec<u8> = Vec::new();
    let mut singles: Vec<u8> = Vec::new();
    for r in (0..13u8).rev() {
        match rank_counts[r as usize] {
            4 => quad = Some(r),
            3 => trips.push(r),
            2 => pairs.push(r),
            1 => singles.push(r),
            _ => {}
        }
    }

    if let Some(q) = quad {
        let k = singles[0];
        return pack(HandCategory::FourOfAKind, [q, k, 0, 0, 0]);
    }
    if !trips.is_empty() && !pairs.is_empty() {
        return pack(HandCategory::FullHouse, [trips[0], pairs[0], 0, 0, 0]);
    }
    if is_flush {
        return pack(HandCategory::Flush, [ranks[0], ranks[1], ranks[2], ranks[3], ranks[4]]);
    }
    if let Some(top) = straight_top {
        return pack(HandCategory::Straight, [top, 0, 0, 0, 0]);
    }
    if !trips.is_empty() {
        let t = trips[0];
        return pack(HandCategory::ThreeOfAKind, [t, singles[0], singles[1], 0, 0]);
    }
    if pairs.len() >= 2 {
        return pack(HandCategory::TwoPair, [pairs[0], pairs[1], singles[0], 0, 0]);
    }
    if !pairs.is_empty() {
        return pack(
            HandCategory::OnePair,
            [pairs[0], singles[0], singles[1], singles[2], 0],
        );
    }
    pack(
        HandCategory::HighCard,
        [ranks[0], ranks[1], ranks[2], ranks[3], ranks[4]],
    )
}

/// 7 カードから最良の 5 カードハンド強度を返す。
pub fn evaluate_7card(cards: &[Card; 7]) -> HandStrength {
    let mut best: HandStrength = 0;
    for i0 in 0..3 {
        for i1 in (i0 + 1)..4 {
            for i2 in (i1 + 1)..5 {
                for i3 in (i2 + 1)..6 {
                    for i4 in (i3 + 1)..7 {
                        let combo = [cards[i0], cards[i1], cards[i2], cards[i3], cards[i4]];
                        let s = evaluate_5card(&combo);
                        if s > best {
                            best = s;
                        }
                    }
                }
            }
        }
    }
    best
}

/// 5 カード昇順ランクから straight の top rank を返す (なければ None)。
/// Wheel (A-5-4-3-2) は top を 5 (rank 3) とみなす。
fn check_straight_5(sorted_desc: &[u8; 5]) -> Option<u8> {
    let r = sorted_desc;
    // 通常ストレート: 5 連続
    if r[0] == r[1] + 1 && r[1] == r[2] + 1 && r[2] == r[3] + 1 && r[3] == r[4] + 1 {
        return Some(r[0]);
    }
    // Wheel: A(12) - 5(3) - 4(2) - 3(1) - 2(0)。 top を 5 = rank 3 とする
    if r[0] == 12 && r[1] == 3 && r[2] == 2 && r[3] == 1 && r[4] == 0 {
        return Some(3);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cards(strs: &[&str]) -> Vec<Card> {
        strs.iter().map(|s| Card::parse(s).unwrap()).collect()
    }

    fn c5(strs: &[&str]) -> [Card; 5] {
        let v = cards(strs);
        assert_eq!(v.len(), 5);
        [v[0], v[1], v[2], v[3], v[4]]
    }

    fn c7(strs: &[&str]) -> [Card; 7] {
        let v = cards(strs);
        assert_eq!(v.len(), 7);
        [v[0], v[1], v[2], v[3], v[4], v[5], v[6]]
    }

    fn cat(strs: &[&str]) -> HandCategory {
        HandCategory::from_strength(evaluate_5card(&c5(strs)))
    }

    #[test]
    fn category_recognized() {
        assert_eq!(cat(&["Ah", "Kh", "Qh", "Jh", "Th"]), HandCategory::StraightFlush);
        assert_eq!(cat(&["Ah", "Ad", "Ac", "As", "Kd"]), HandCategory::FourOfAKind);
        assert_eq!(cat(&["Ah", "Ad", "Ac", "Kd", "Kh"]), HandCategory::FullHouse);
        assert_eq!(cat(&["Ah", "Jh", "9h", "5h", "2h"]), HandCategory::Flush);
        assert_eq!(cat(&["9h", "8d", "7c", "6s", "5h"]), HandCategory::Straight);
        assert_eq!(cat(&["Ah", "Ad", "As", "Kc", "9d"]), HandCategory::ThreeOfAKind);
        assert_eq!(cat(&["Ah", "Ad", "Kc", "Ks", "9d"]), HandCategory::TwoPair);
        assert_eq!(cat(&["Ah", "Ad", "Kc", "9s", "5d"]), HandCategory::OnePair);
        assert_eq!(cat(&["Ah", "Jd", "9c", "5s", "3d"]), HandCategory::HighCard);
    }

    #[test]
    fn wheel_straight_recognized() {
        // A-5-4-3-2 はストレート。トップは 5
        assert_eq!(cat(&["Ah", "5d", "4c", "3s", "2d"]), HandCategory::Straight);
        // フラッシュ含めばストレートフラッシュ
        assert_eq!(cat(&["Ah", "5h", "4h", "3h", "2h"]), HandCategory::StraightFlush);
    }

    #[test]
    fn category_ordering() {
        let sf = evaluate_5card(&c5(&["Ah", "Kh", "Qh", "Jh", "Th"]));
        let quads = evaluate_5card(&c5(&["Ah", "Ad", "Ac", "As", "Kd"]));
        let fh = evaluate_5card(&c5(&["Ah", "Ad", "Ac", "Kd", "Kh"]));
        let fl = evaluate_5card(&c5(&["Ah", "Jh", "9h", "5h", "2h"]));
        let st = evaluate_5card(&c5(&["9h", "8d", "7c", "6s", "5h"]));
        let tr = evaluate_5card(&c5(&["Ah", "Ad", "As", "Kc", "9d"]));
        let tp = evaluate_5card(&c5(&["Ah", "Ad", "Kc", "Ks", "9d"]));
        let pa = evaluate_5card(&c5(&["Ah", "Ad", "Kc", "9s", "5d"]));
        let hc = evaluate_5card(&c5(&["Ah", "Jd", "9c", "5s", "3d"]));

        assert!(sf > quads);
        assert!(quads > fh);
        assert!(fh > fl);
        assert!(fl > st);
        assert!(st > tr);
        assert!(tr > tp);
        assert!(tp > pa);
        assert!(pa > hc);
    }

    #[test]
    fn kicker_comparison_within_category() {
        // A ペア with K kicker vs A ペア with Q kicker
        let ak = evaluate_5card(&c5(&["Ah", "Ad", "Kc", "9s", "5d"]));
        let aq = evaluate_5card(&c5(&["Ah", "Ad", "Qc", "9s", "5d"]));
        assert!(ak > aq);

        // 同じカテゴリのフラッシュで比較
        let ah = evaluate_5card(&c5(&["Ah", "Jh", "9h", "5h", "2h"]));
        let kh = evaluate_5card(&c5(&["Kh", "Jh", "9h", "5h", "2h"]));
        assert!(ah > kh);
    }

    #[test]
    fn higher_straight_beats_lower() {
        let high = evaluate_5card(&c5(&["Ah", "Kd", "Qc", "Js", "Td"]));
        let low = evaluate_5card(&c5(&["9h", "8d", "7c", "6s", "5h"]));
        let wheel = evaluate_5card(&c5(&["5h", "4d", "3c", "2s", "Ad"]));
        assert!(high > low);
        assert!(low > wheel);
    }

    #[test]
    fn evaluate_7_returns_best_5() {
        // 7 カード: ペア K + ペア 7 + キッカー = ツーペア
        let s = evaluate_7card(&c7(&["Kh", "Kd", "7c", "7s", "3h", "2d", "9c"]));
        assert_eq!(HandCategory::from_strength(s), HandCategory::TwoPair);
    }

    #[test]
    fn evaluate_7_includes_made_flush() {
        // 7 カード中 5 枚が同スーツ → フラッシュ
        let s = evaluate_7card(&c7(&["Ah", "Kh", "9h", "5h", "2h", "3c", "4d"]));
        assert_eq!(HandCategory::from_strength(s), HandCategory::Flush);
    }

    #[test]
    fn evaluate_7_finds_straight_across_hole_and_board() {
        // ホール: T9, ボード: 8c 7d 6h 2s 3d → ストレート (T-9-8-7-6)
        let s = evaluate_7card(&c7(&["Th", "9d", "8c", "7d", "6h", "2s", "3d"]));
        assert_eq!(HandCategory::from_strength(s), HandCategory::Straight);
    }

    #[test]
    fn evaluate_7_best_5_for_full_house() {
        // ホール: AA, ボード: A22KQ → AAA + 22 = フルハウス
        let s = evaluate_7card(&c7(&["Ah", "Ad", "Ac", "2d", "2h", "Kh", "Qc"]));
        assert_eq!(HandCategory::from_strength(s), HandCategory::FullHouse);
    }
}
