//! Kuhn Poker: 2 人・3 カード・1 ベットラウンドの最小ポーカー。
//!
//! Python 側の `src/poker_easy_solver/games/kuhn.py` の Rust 移植。
//!
//! - デッキ: ``J, Q, K`` の 3 枚。各プレイヤーは 1 アンティし 1 枚配られる
//! - アクション: ``Pass`` (check or fold) / ``Bet`` (bet or call)
//! - 終端: ``pp``, ``pbp``, ``pbb``, ``bp``, ``bb``
//! - 利得 (P0 視点):
//!   - ``pp``: 高ランクが +1
//!   - ``pbp``: P0 フォールド → -1
//!   - ``pbb`` / ``bb``: 高ランクが +2
//!   - ``bp``: P1 フォールド → +1

use solver_core::Game;

/// Kuhn のアクション。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KuhnAction {
    Pass,
    Bet,
}

/// Kuhn の状態: (P0 のカード, P1 のカード)。
pub type KuhnState = (char, char);

/// Kuhn Poker ゲーム。
#[derive(Debug, Clone, Copy)]
pub struct KuhnPoker;

impl KuhnPoker {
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

impl Game for KuhnPoker {
    type State = KuhnState;
    type Action = KuhnAction;

    fn chance_outcomes(&self) -> Vec<(Self::State, f64)> {
        let mut outcomes = Vec::with_capacity(6);
        for &c1 in &Self::CARDS {
            for &c2 in &Self::CARDS {
                if c1 != c2 {
                    outcomes.push(((c1, c2), 1.0 / 6.0));
                }
            }
        }
        outcomes
    }

    fn is_terminal(&self, history: &[Self::Action]) -> bool {
        use KuhnAction::*;
        matches!(
            history,
            [Pass, Pass]
                | [Pass, Bet, Pass]
                | [Pass, Bet, Bet]
                | [Bet, Pass]
                | [Bet, Bet]
        )
    }

    fn current_player(&self, history: &[Self::Action]) -> usize {
        history.len() % 2
    }

    fn legal_actions(&self, _history: &[Self::Action]) -> Vec<Self::Action> {
        vec![KuhnAction::Pass, KuhnAction::Bet]
    }

    fn payoff(&self, state: &Self::State, history: &[Self::Action]) -> f64 {
        use KuhnAction::*;
        let (p0, p1) = *state;
        let p0_higher = Self::rank(p0) > Self::rank(p1);

        match history {
            [Pass, Pass] => {
                if p0_higher {
                    1.0
                } else {
                    -1.0
                }
            }
            [Pass, Bet, Pass] => -1.0,
            [Pass, Bet, Bet] | [Bet, Bet] => {
                if p0_higher {
                    2.0
                } else {
                    -2.0
                }
            }
            [Bet, Pass] => 1.0,
            _ => panic!("non-terminal history: {history:?}"),
        }
    }

    fn infoset_key(&self, state: &Self::State, history: &[Self::Action]) -> String {
        let player = self.current_player(history);
        let own = if player == 0 { state.0 } else { state.1 };
        let hist_str: String = history
            .iter()
            .map(|a| match a {
                KuhnAction::Pass => 'p',
                KuhnAction::Bet => 'b',
            })
            .collect();
        format!("{own}:{hist_str}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solver_core::{CFRPlusTrainer, CFRTrainer};

    #[test]
    fn chance_outcomes_are_uniform_six() {
        let outcomes = KuhnPoker.chance_outcomes();
        assert_eq!(outcomes.len(), 6);
        let sum: f64 = outcomes.iter().map(|(_, p)| p).sum();
        assert!((sum - 1.0).abs() < 1e-12);
    }

    #[test]
    fn vanilla_cfr_converges_to_minus_one_eighteenth() {
        // Python 側で確認した P0 EV = -1/18 ≈ -0.0556 への収束を Rust でも再現
        let mut trainer = CFRTrainer::new(KuhnPoker);
        trainer.train(10_000);
        let ev = trainer.expected_value();
        let target = -1.0 / 18.0;
        assert!(
            (ev - target).abs() < 0.01,
            "P0 EV = {ev}, expected ≈ {target}"
        );
    }

    #[test]
    fn cfr_plus_converges_to_minus_one_eighteenth() {
        let mut trainer = CFRPlusTrainer::new(KuhnPoker);
        trainer.train(2_000);
        let ev = trainer.expected_value();
        let target = -1.0 / 18.0;
        assert!(
            (ev - target).abs() < 0.01,
            "P0 EV (CFR+) = {ev}, expected ≈ {target}"
        );
    }

    #[test]
    fn equilibrium_strategies_match_python_observations() {
        // Python テストで検証した均衡性質を Rust 実装でも確認:
        // - Q を持つ P0 はほぼ常にチェック
        // - check-bet 後の J はほぼ常にフォールド
        // - P1 が J を持って P0 のチェック後にブラフする頻度はおよそ 1/3
        // - P1 が Q を持って P0 のベット後にコールする頻度はおよそ 1/3
        let mut trainer = CFRPlusTrainer::new(KuhnPoker);
        trainer.train(5_000);

        let q_root = trainer.nodes.get("Q:").expect("Q: visited");
        let s = q_root.average_strategy();
        // index 0 = Pass, 1 = Bet
        assert!(s[0] > 0.95, "Q: P0 checks ~always, got {s:?}");

        let j_pb = trainer.nodes.get("J:pb").expect("J:pb visited");
        let s = j_pb.average_strategy();
        assert!(s[0] > 0.95, "J:pb folds ~always, got {s:?}");

        let j_p = trainer.nodes.get("J:p").expect("J:p visited");
        let s = j_p.average_strategy();
        assert!(
            (s[1] - 1.0 / 3.0).abs() < 0.05,
            "P1 J bluff after check ≈ 1/3, got {}",
            s[1]
        );

        let q_b = trainer.nodes.get("Q:b").expect("Q:b visited");
        let s = q_b.average_strategy();
        assert!(
            (s[1] - 1.0 / 3.0).abs() < 0.05,
            "P1 Q call after bet ≈ 1/3, got {}",
            s[1]
        );
    }
}
