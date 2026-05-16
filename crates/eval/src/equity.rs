//! Range vs Range の per-hand equity 計算。
//!
//! NLHE フロップ単一スポット (Phase 3 Stage 3) の主用途:
//!
//! - 入力: 両者のレンジ + ボード (3-5 枚)
//! - 出力: 各レンジの combo ごとの equity (勝率、引き分けは 0.5 でカウント)
//!
//! アルゴリズム (exact):
//!
//! 1. ボードを除いた残りデッキを列挙
//! 2. ターン/リバーが未確定なら、残り deck から不足分を全列挙
//! 3. 各 (combo_a, combo_b, runout) 組合せで 7 カードハンド強度を比較
//! 4. 勝ち/負け/引き分けを accumulate し、最後に正規化
//!
//! `rust_poker` のような lookup table evaluator は使わず自前実装の `evaluate_7card`
//! を呼ぶ。性能が必要なら Phase 3 Stage 4 で rayon 並列化と高速 evaluator に置き換える。

use crate::card::{Card, NUM_CARDS};
use crate::hand::evaluate_7card;
use crate::range::{combo_index, Range, NUM_COMBOS};

/// レンジ A / B 双方の combo ごとの equity 計算結果。
#[derive(Debug, Clone)]
pub struct EquityResult {
    /// レンジ A の各 combo の equity (アクティブでない combo は 0.0)
    pub equity_a: [f64; NUM_COMBOS],
    /// レンジ B の各 combo の equity
    pub equity_b: [f64; NUM_COMBOS],
}

impl EquityResult {
    pub fn empty() -> Self {
        Self {
            equity_a: [0.0; NUM_COMBOS],
            equity_b: [0.0; NUM_COMBOS],
        }
    }

    /// レンジ A 全体の重み付き平均 equity (確率分布のように weights が正規化されている前提)。
    pub fn overall_equity_a(&self, range_a: &Range) -> f64 {
        let mut total_w = 0.0;
        let mut weighted = 0.0;
        for (i, _, _) in range_a.active_combos() {
            let w = range_a.weights[i] as f64;
            weighted += w * self.equity_a[i];
            total_w += w;
        }
        if total_w > 0.0 {
            weighted / total_w
        } else {
            0.0
        }
    }
}

/// equity 計算エンジン。`exact` でフロップ固定の完全列挙、`preflop` でプリフロップ全列挙。
#[derive(Debug, Clone, Copy, Default)]
pub struct EquityCalc;

impl EquityCalc {
    pub fn new() -> Self {
        Self
    }

    /// フロップ (またはターン、リバー) 固定で残り全 runouts を列挙し、per-hand equity を返す。
    ///
    /// - `board.len()` が 3 ならフロップ固定、残り 2 枚 (ターン+リバー) を全列挙
    /// - `board.len()` が 4 ならターン固定、残り 1 枚 (リバー) を全列挙
    /// - `board.len()` が 5 ならリバー固定、ランアウトなし (showdown のみ)
    pub fn exact(&self, range_a: &Range, range_b: &Range, board: &[Card]) -> EquityResult {
        assert!(
            board.len() >= 3 && board.len() <= 5,
            "board must be 3-5 cards, got {}",
            board.len()
        );

        let mut result = EquityResult::empty();
        let mut count_a = [0u64; NUM_COMBOS];
        let mut count_b = [0u64; NUM_COMBOS];

        let board_mask = cards_to_mask(board);

        let runouts_needed = 5 - board.len();
        let remaining_deck: Vec<Card> = (0..NUM_CARDS as u8)
            .map(Card)
            .filter(|c| board_mask & (1u64 << c.0) == 0)
            .collect();

        let mut runout_buf = vec![Card(0); runouts_needed];
        enumerate_runouts(&remaining_deck, 0, &mut runout_buf, &mut |runout| {
            let mut full_board = [Card(0); 5];
            for (i, &b) in board.iter().enumerate() {
                full_board[i] = b;
            }
            for (i, &r) in runout.iter().enumerate() {
                full_board[board.len() + i] = r;
            }
            let full_mask = board_mask | cards_to_mask(runout);

            tally_one_runout(
                range_a,
                range_b,
                &full_board,
                full_mask,
                &mut result,
                &mut count_a,
                &mut count_b,
            );
        });

        // 正規化
        for i in 0..NUM_COMBOS {
            if count_a[i] > 0 {
                result.equity_a[i] /= count_a[i] as f64;
            }
            if count_b[i] > 0 {
                result.equity_b[i] /= count_b[i] as f64;
            }
        }
        result
    }
}

fn tally_one_runout(
    range_a: &Range,
    range_b: &Range,
    board: &[Card; 5],
    board_mask: u64,
    result: &mut EquityResult,
    count_a: &mut [u64; NUM_COMBOS],
    count_b: &mut [u64; NUM_COMBOS],
) {
    // ボードと被る combo は事前にフィルタ
    let active_a: Vec<(usize, Card, Card)> = range_a
        .active_combos()
        .filter(|(_, a, b)| board_mask & (1u64 << a.0) == 0 && board_mask & (1u64 << b.0) == 0)
        .collect();
    let active_b: Vec<(usize, Card, Card)> = range_b
        .active_combos()
        .filter(|(_, a, b)| board_mask & (1u64 << a.0) == 0 && board_mask & (1u64 << b.0) == 0)
        .collect();

    // 各 combo の 7 カード hand strength を pre-compute (キャッシュ)
    let strength_a: Vec<u32> = active_a
        .iter()
        .map(|(_, c1, c2)| evaluate_7card(&[*c1, *c2, board[0], board[1], board[2], board[3], board[4]]))
        .collect();
    let strength_b: Vec<u32> = active_b
        .iter()
        .map(|(_, c1, c2)| evaluate_7card(&[*c1, *c2, board[0], board[1], board[2], board[3], board[4]]))
        .collect();

    for (i_a, &(idx_a, ca1, ca2)) in active_a.iter().enumerate() {
        let a_mask = (1u64 << ca1.0) | (1u64 << ca2.0);
        let s_a = strength_a[i_a];
        for (i_b, &(idx_b, cb1, cb2)) in active_b.iter().enumerate() {
            // combo_a と combo_b が同じカードを共有していたらスキップ
            let b_mask = (1u64 << cb1.0) | (1u64 << cb2.0);
            if a_mask & b_mask != 0 {
                continue;
            }
            let s_b = strength_b[i_b];

            count_a[idx_a] += 1;
            count_b[idx_b] += 1;

            if s_a > s_b {
                result.equity_a[idx_a] += 1.0;
            } else if s_a < s_b {
                result.equity_b[idx_b] += 1.0;
            } else {
                result.equity_a[idx_a] += 0.5;
                result.equity_b[idx_b] += 0.5;
            }
        }
    }
}

fn cards_to_mask(cards: &[Card]) -> u64 {
    let mut m = 0u64;
    for c in cards {
        m |= 1u64 << c.0;
    }
    m
}

/// 残りデッキから `buf.len()` 枚を順序固定で全列挙し、毎回コールバックを呼ぶ。
fn enumerate_runouts<F: FnMut(&[Card])>(
    remaining: &[Card],
    start: usize,
    buf: &mut [Card],
    cb: &mut F,
) {
    let needed = buf.len();
    let filled = buf.iter().position(|c| *c == Card(0)).unwrap_or(needed);
    if filled == needed {
        cb(buf);
        return;
    }
    // 残り枚数を埋める
    let buf_pos = filled;
    let end = remaining.len() - (needed - buf_pos - 1);
    for i in start..end {
        buf[buf_pos] = remaining[i];
        // ガード: 次の埋め始めの起点
        enumerate_runouts_inner(remaining, i + 1, buf, buf_pos + 1, cb);
    }
}

fn enumerate_runouts_inner<F: FnMut(&[Card])>(
    remaining: &[Card],
    start: usize,
    buf: &mut [Card],
    buf_pos: usize,
    cb: &mut F,
) {
    let needed = buf.len();
    if buf_pos == needed {
        cb(buf);
        return;
    }
    let end = remaining.len() - (needed - buf_pos - 1);
    for i in start..end {
        buf[buf_pos] = remaining[i];
        enumerate_runouts_inner(remaining, i + 1, buf, buf_pos + 1, cb);
    }
}

// suppress dead code warning if combo_index isn't used here
#[allow(dead_code)]
fn _silence_unused() {
    let _ = combo_index;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Card;

    fn parse_board(s: &str) -> Vec<Card> {
        s.split_whitespace().map(|t| Card::parse(t).unwrap()).collect()
    }

    fn parse_range(s: &str) -> Range {
        Range::parse(s).unwrap()
    }

    #[test]
    fn equity_results_sum_to_one_per_runout_basis() {
        // 単純な 1v1: AhKd vs QcQs on 2c 7d 8h
        let mut a = Range::empty();
        a.add_combo(Card::parse("Ah").unwrap(), Card::parse("Kd").unwrap());
        let mut b = Range::empty();
        b.add_combo(Card::parse("Qc").unwrap(), Card::parse("Qs").unwrap());

        let board = parse_board("2c 7d 8h");
        let result = EquityCalc::new().exact(&a, &b, &board);

        let idx_a = combo_index(Card::parse("Ah").unwrap(), Card::parse("Kd").unwrap());
        let idx_b = combo_index(Card::parse("Qc").unwrap(), Card::parse("Qs").unwrap());
        let eq_a = result.equity_a[idx_a];
        let eq_b = result.equity_b[idx_b];
        // ペアごとの equity は AKa + QQb で 1 になる (引き分けは 0.5/0.5)
        assert!(
            (eq_a + eq_b - 1.0).abs() < 1e-9,
            "eq_a + eq_b = {} (expected 1.0)",
            eq_a + eq_b
        );
    }

    #[test]
    fn ak_vs_qq_on_dry_board_in_expected_range() {
        // AhKd vs QcQs on 2c 7d 8h (rainbow, A/K どちらも来てない)
        // AK は overcards で改善余地あり: 約 25-30% equity が期待値
        let mut a = Range::empty();
        a.add_combo(Card::parse("Ah").unwrap(), Card::parse("Kd").unwrap());
        let mut b = Range::empty();
        b.add_combo(Card::parse("Qc").unwrap(), Card::parse("Qs").unwrap());

        let board = parse_board("2c 7d 8h");
        let result = EquityCalc::new().exact(&a, &b, &board);

        let idx_a = combo_index(Card::parse("Ah").unwrap(), Card::parse("Kd").unwrap());
        let eq_a = result.equity_a[idx_a];
        assert!(eq_a > 0.20 && eq_a < 0.35, "AK vs QQ equity = {eq_a}, expected ~0.25-0.30");
    }

    #[test]
    fn made_set_dominates_overpair() {
        // 既にセットを引いた状態: AhAd 持ちで board 2h 2c 8d
        // KhKd (overpair未満) は to-1-out-er みたいな状況
        // AA は (実質) trips でほぼ勝ち。equity > 0.85 を想定
        let mut a = Range::empty();
        a.add_combo(Card::parse("Ah").unwrap(), Card::parse("Ad").unwrap());
        let mut b = Range::empty();
        b.add_combo(Card::parse("Kh").unwrap(), Card::parse("Kd").unwrap());

        let board = parse_board("2h 2c 8d");
        let result = EquityCalc::new().exact(&a, &b, &board);

        let idx_a = combo_index(Card::parse("Ah").unwrap(), Card::parse("Ad").unwrap());
        let eq_a = result.equity_a[idx_a];
        assert!(eq_a > 0.85, "AA full-house-ish on 22-board vs KK equity = {eq_a}");
    }

    #[test]
    fn overall_equity_aggregates_per_combo() {
        // 全 AA range vs 全 KK range on rainbow low board
        // AA は overpair で大幅有利、約 85-90% を期待
        let a = parse_range("AA");
        let b = parse_range("KK");

        let board = parse_board("2c 7d 8h");
        let result = EquityCalc::new().exact(&a, &b, &board);

        let overall = result.overall_equity_a(&a);
        assert!(
            overall > 0.80 && overall < 0.95,
            "AA vs KK on 2c 7d 8h: AA equity = {overall} (expected 0.80-0.95)"
        );
    }

    #[test]
    fn river_fixed_returns_single_runout() {
        // ボード 5 枚指定すると runout なしで単一 showdown
        let mut a = Range::empty();
        a.add_combo(Card::parse("Ah").unwrap(), Card::parse("Kd").unwrap());
        let mut b = Range::empty();
        b.add_combo(Card::parse("Qc").unwrap(), Card::parse("Qs").unwrap());

        // AhKd: K がヒット → pair K with A kicker
        // QcQs: 単独 pair Q (board に K 1 枚)
        let board = parse_board("Kh 9c 4d 2c 7s");
        let result = EquityCalc::new().exact(&a, &b, &board);

        let idx_a = combo_index(Card::parse("Ah").unwrap(), Card::parse("Kd").unwrap());
        let idx_b = combo_index(Card::parse("Qc").unwrap(), Card::parse("Qs").unwrap());
        let eq_a = result.equity_a[idx_a];
        let eq_b = result.equity_b[idx_b];
        // pair K > pair Q なので AK が確定勝ち
        assert_eq!(eq_a, 1.0, "AK pair-of-K should beat QQ on K-high board");
        assert_eq!(eq_b, 0.0);
    }
}
