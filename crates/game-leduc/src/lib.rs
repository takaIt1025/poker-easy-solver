//! Leduc Hold'em: 2 人・6 カード・2 ストリート・公開カード 1 枚の小ポーカー。
//!
//! Python 側の `src/poker_easy_solver/games/leduc.py` の Rust 移植。
//!
//! - デッキ: J,J,Q,Q,K,K の 6 枚
//! - 各 1 アンティ、1 枚配られる
//! - ラウンド 1 (bet size 2)、その後公開カード 1 枚、ラウンド 2 (bet size 4)
//! - 各ラウンド 最大 2 ベットレベル (initial bet + 1 raise)
//! - ペア (自分のランク == 公開) > 高ランク > 引き分け
//!
//! アクション記号 (文脈依存):
//! - `C` = check (no bet) or call
//! - `R` = bet (no bet) or raise
//! - `F` = fold (only when bet to face)

use solver_core::Game;

/// Leduc のアクション。文脈で意味が変わる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeducAction {
    /// check or call (no chip added when no bet to face; matches existing bet otherwise).
    C,
    /// bet or raise (add chip).
    R,
    /// fold.
    F,
}

/// 状態: (P0 のランク, P1 のランク, 公開カードのランク)。
pub type LeducState = (char, char, char);

#[derive(Debug, Clone, Copy)]
pub struct LeducPoker;

const ANTE: i32 = 1;
const ROUND_BET_SIZE: [i32; 2] = [2, 4];

/// ラウンド 1 の non-fold 終端パターン。これら 5 つは互いに prefix 関係になく、最大長 4。
const ROUND_END_NONFOLD: &[&[LeducAction]] = &[
    &[LeducAction::C, LeducAction::C],
    &[LeducAction::C, LeducAction::R, LeducAction::C],
    &[LeducAction::C, LeducAction::R, LeducAction::R, LeducAction::C],
    &[LeducAction::R, LeducAction::C],
    &[LeducAction::R, LeducAction::R, LeducAction::C],
];

impl LeducPoker {
    pub const CARDS: [char; 3] = ['J', 'Q', 'K'];

    fn rank(c: char) -> u8 {
        match c {
            'J' => 0,
            'Q' => 1,
            'K' => 2,
            _ => panic!("invalid card: {c}"),
        }
    }
}

fn split_rounds<'a>(history: &'a [LeducAction]) -> (&'a [LeducAction], Option<&'a [LeducAction]>) {
    for &ending in ROUND_END_NONFOLD {
        if history.starts_with(ending) {
            return (&history[..ending.len()], Some(&history[ending.len()..]));
        }
    }
    (history, None)
}

fn current_round_and_sub<'a>(history: &'a [LeducAction]) -> (u8, &'a [LeducAction]) {
    let (r1, r2) = split_rounds(history);
    match r2 {
        Some(r2) => (2, r2),
        None => (1, r1),
    }
}

fn is_round_end_nonfold(sub: &[LeducAction]) -> bool {
    for &ending in ROUND_END_NONFOLD {
        if sub == ending {
            return true;
        }
    }
    false
}

fn apply_round(commit: &mut [i32; 2], sub: &[LeducAction], bet_size: i32) {
    let round_start = *commit;
    let mut levels = [0i32; 2];
    for (i, &a) in sub.iter().enumerate() {
        let actor = i % 2;
        let other = 1 - actor;
        match a {
            LeducAction::F => break,
            LeducAction::C => {
                levels[actor] = levels[other];
            }
            LeducAction::R => {
                levels[actor] = levels[other] + bet_size;
            }
        }
    }
    commit[0] = round_start[0] + levels[0];
    commit[1] = round_start[1] + levels[1];
}

fn player_commitment(history: &[LeducAction]) -> (i32, i32) {
    let mut commit = [ANTE; 2];
    let (r1, r2) = split_rounds(history);
    apply_round(&mut commit, r1, ROUND_BET_SIZE[0]);
    if let Some(r2) = r2 {
        apply_round(&mut commit, r2, ROUND_BET_SIZE[1]);
    }
    (commit[0], commit[1])
}

impl Game for LeducPoker {
    type State = LeducState;
    type Action = LeducAction;

    fn chance_outcomes(&self) -> Vec<(Self::State, f64)> {
        let total = 120.0; // 6 * 5 * 4
        let mut outcomes = Vec::with_capacity(24);
        for &r1 in &Self::CARDS {
            let d1 = 2i32;
            for &r2 in &Self::CARDS {
                let d2 = if r2 == r1 { d1 - 1 } else { 2 };
                if d2 == 0 {
                    continue;
                }
                for &pub_c in &Self::CARDS {
                    let mut d3 = 2;
                    if pub_c == r1 {
                        d3 -= 1;
                    }
                    if pub_c == r2 {
                        d3 -= 1;
                    }
                    if d3 == 0 {
                        continue;
                    }
                    let count = (d1 * d2 * d3) as f64;
                    outcomes.push(((r1, r2, pub_c), count / total));
                }
            }
        }
        outcomes
    }

    fn is_terminal(&self, history: &[Self::Action]) -> bool {
        let (r1, r2_opt) = split_rounds(history);
        if let Some(r2) = r2_opt {
            r2.last() == Some(&LeducAction::F) || is_round_end_nonfold(r2)
        } else {
            r1.last() == Some(&LeducAction::F)
        }
    }

    fn current_player(&self, history: &[Self::Action]) -> usize {
        let (_, sub) = current_round_and_sub(history);
        sub.len() % 2
    }

    fn legal_actions(&self, history: &[Self::Action]) -> Vec<Self::Action> {
        use LeducAction::*;
        if self.is_terminal(history) {
            panic!("terminal history: {history:?}");
        }
        let (_, sub) = current_round_and_sub(history);
        match sub {
            [] => vec![C, R],
            [C] => vec![C, R],
            [R] => vec![C, R, F],
            [C, R] => vec![C, R, F],
            [R, R] => vec![C, F],
            [C, R, R] => vec![C, F],
            _ => panic!("unexpected sub-history: {sub:?} in history {history:?}"),
        }
    }

    fn payoff(&self, state: &Self::State, history: &[Self::Action]) -> f64 {
        assert!(self.is_terminal(history), "non-terminal history: {history:?}");
        let (c1, c2) = player_commitment(history);
        let (p0, p1, pubc) = *state;

        // Fold case
        if history.last() == Some(&LeducAction::F) {
            let (_, sub) = current_round_and_sub(history);
            let folder = (sub.len() - 1) % 2;
            return if folder == 0 { -(c1 as f64) } else { c2 as f64 };
        }

        // Showdown
        let p0_paired = p0 == pubc;
        let p1_paired = p1 == pubc;
        if p0_paired && p1_paired {
            // Impossible structurally but defensive.
            return 0.0;
        }
        if p0_paired {
            return c2 as f64;
        }
        if p1_paired {
            return -(c1 as f64);
        }
        match Self::rank(p0).cmp(&Self::rank(p1)) {
            std::cmp::Ordering::Greater => c2 as f64,
            std::cmp::Ordering::Less => -(c1 as f64),
            std::cmp::Ordering::Equal => 0.0,
        }
    }

    fn infoset_key(&self, state: &Self::State, history: &[Self::Action]) -> String {
        let player = self.current_player(history);
        let (p0, p1, pubc) = *state;
        let own = if player == 0 { p0 } else { p1 };
        let (round, _) = current_round_and_sub(history);
        let hist_str: String = history
            .iter()
            .map(|a| match a {
                LeducAction::C => 'c',
                LeducAction::R => 'r',
                LeducAction::F => 'f',
            })
            .collect();
        if round == 1 {
            format!("{own}:{hist_str}")
        } else {
            format!("{own}|{pubc}:{hist_str}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solver_core::{CFRPlusTrainer, CFRTrainer};

    #[test]
    fn chance_outcomes_are_24_with_total_one() {
        let outcomes = LeducPoker.chance_outcomes();
        assert_eq!(outcomes.len(), 24);
        let sum: f64 = outcomes.iter().map(|(_, p)| p).sum();
        assert!((sum - 1.0).abs() < 1e-12, "sum = {sum}");
    }

    #[test]
    fn chance_outcomes_exclude_impossible_triples() {
        let outcomes = LeducPoker.chance_outcomes();
        // (J, J, J) requires 3 of one rank but only 2 exist.
        for ((r1, r2, pub_c), _) in &outcomes {
            assert!(
                !(r1 == r2 && r1 == pub_c),
                "impossible triple: ({r1}, {r2}, {pub_c})"
            );
        }
    }

    #[test]
    fn chance_outcomes_match_python_probabilities() {
        let outcomes: std::collections::HashMap<_, _> = LeducPoker.chance_outcomes().into_iter().collect();
        // Python テストで検証済みのケース:
        // (J, J, Q): 2 * 1 * 2 / 120 = 4/120 = 1/30
        assert!((outcomes[&('J', 'J', 'Q')] - 4.0 / 120.0).abs() < 1e-12);
        // (J, Q, K): 2 * 2 * 2 / 120 = 8/120
        assert!((outcomes[&('J', 'Q', 'K')] - 8.0 / 120.0).abs() < 1e-12);
    }

    #[test]
    fn legal_actions_match_python_cases() {
        use LeducAction::*;
        let g = LeducPoker;
        assert_eq!(g.legal_actions(&[]), vec![C, R]);
        assert_eq!(g.legal_actions(&[C]), vec![C, R]);
        assert_eq!(g.legal_actions(&[R]), vec![C, R, F]);
        assert_eq!(g.legal_actions(&[C, R]), vec![C, R, F]);
        assert_eq!(g.legal_actions(&[R, R]), vec![C, F]);
        assert_eq!(g.legal_actions(&[C, R, R]), vec![C, F]);
        // Round 2 (after cc transition)
        assert_eq!(g.legal_actions(&[C, C]), vec![C, R]);
        assert_eq!(g.legal_actions(&[R, C]), vec![C, R]);
        assert_eq!(g.legal_actions(&[C, C, R, R]), vec![C, F]);
    }

    #[test]
    fn player_commitment_matches_python() {
        use LeducAction::*;
        // Python テストで検証した値:
        assert_eq!(player_commitment(&[]), (1, 1));
        assert_eq!(player_commitment(&[C]), (1, 1));
        assert_eq!(player_commitment(&[R]), (3, 1));
        assert_eq!(player_commitment(&[R, C]), (3, 3));
        assert_eq!(player_commitment(&[R, R]), (3, 5));
        assert_eq!(player_commitment(&[R, R, C]), (5, 5));
        assert_eq!(player_commitment(&[R, F]), (3, 1));
        assert_eq!(player_commitment(&[C, R, F]), (1, 3));
        // ラウンド 2 (rc, bet_size = 4)
        assert_eq!(player_commitment(&[R, C, R, C]), (7, 7));
        assert_eq!(player_commitment(&[R, C, R, R]), (7, 11)); // P0 raise 4, P1 reraise 8
        assert_eq!(player_commitment(&[R, C, R, R, C]), (11, 11));
        assert_eq!(player_commitment(&[R, C, R, F]), (7, 3));
    }

    #[test]
    fn payoff_fold_carries_loser_commitment() {
        use LeducAction::*;
        let g = LeducPoker;
        // P1 がフォールド (P0 が +commit[1])
        assert_eq!(g.payoff(&('J', 'Q', 'K'), &[R, F]), 1.0);
        // P0 がフォールド (P0 が -commit[0])
        assert_eq!(g.payoff(&('J', 'Q', 'K'), &[C, R, F]), -1.0);
    }

    #[test]
    fn payoff_showdown_pair_wins() {
        use LeducAction::*;
        let g = LeducPoker;
        // (J, K, J): P0 ペア → +7
        assert_eq!(g.payoff(&('J', 'K', 'J'), &[R, C, R, C]), 7.0);
        // (Q, K, K): P1 ペア → -7
        assert_eq!(g.payoff(&('Q', 'K', 'K'), &[R, C, R, C]), -7.0);
    }

    #[test]
    fn payoff_showdown_high_rank_wins_no_pair() {
        use LeducAction::*;
        let g = LeducPoker;
        // (Q, J, K): 両者無ペア、Q > J → +1
        assert_eq!(g.payoff(&('Q', 'J', 'K'), &[C, C, C, C]), 1.0);
    }

    #[test]
    fn payoff_showdown_split_pot_on_tie() {
        use LeducAction::*;
        let g = LeducPoker;
        // (J, J, K): 両者無ペア・同ランク → split (0)
        assert_eq!(g.payoff(&('J', 'J', 'K'), &[C, C, C, C]), 0.0);
    }

    #[test]
    fn infoset_key_format_round1_vs_round2() {
        use LeducAction::*;
        let g = LeducPoker;
        // ラウンド 1: 公開カードを含まない
        assert_eq!(g.infoset_key(&('J', 'Q', 'K'), &[]), "J:");
        assert_eq!(g.infoset_key(&('J', 'Q', 'K'), &[C]), "Q:c");
        // ラウンド 2: 公開カードを含む
        assert_eq!(g.infoset_key(&('J', 'Q', 'K'), &[C, C]), "J|K:cc");
        assert_eq!(g.infoset_key(&('J', 'Q', 'K'), &[R, C]), "J|K:rc");
    }

    #[test]
    fn cfr_plus_p0_ev_matches_python() {
        // Python の CFR+ 5000 反復で観測した P0 EV ≈ -0.086
        let mut trainer = CFRPlusTrainer::new(LeducPoker);
        trainer.train(2_000);
        let ev = trainer.expected_value();
        assert!(
            (ev - (-0.086)).abs() < 0.05,
            "P0 EV (Leduc CFR+) = {ev}, expected ≈ -0.086"
        );
    }

    #[test]
    fn vanilla_cfr_p0_ev_matches_python() {
        let mut trainer = CFRTrainer::new(LeducPoker);
        trainer.train(1_000);
        let ev = trainer.expected_value();
        // Vanilla CFR でも同じ均衡値に近づく
        assert!(
            (ev - (-0.086)).abs() < 0.05,
            "P0 EV (Leduc Vanilla) = {ev}, expected ≈ -0.086"
        );
    }

    #[test]
    fn leduc_has_288_infosets() {
        let mut trainer = CFRPlusTrainer::new(LeducPoker);
        trainer.train(200);
        assert_eq!(
            trainer.nodes.len(),
            288,
            "Leduc は 3×6 + 3×3×5×6 = 288 infoset を持つ"
        );
    }
}
