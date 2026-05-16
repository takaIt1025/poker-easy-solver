//! CFR+ (Tammelin 2014) の Rust 実装。
//!
//! Vanilla CFR (`CFRTrainer`) からの差分は 3 点:
//!
//! 1. **Regret Matching+**: 累積後悔そのものを `max(0, ·)` でクリップ
//! 2. **交互更新**: 1 反復で片方のプレイヤーだけ更新
//! 3. **線形重み付き平均**: 反復 `t` の戦略に重み `t`

use std::collections::HashMap;

use crate::game::Game;
use crate::node::CFRNode;

pub struct CFRPlusTrainer<G: Game> {
    pub game: G,
    pub nodes: HashMap<String, CFRNode>,
}

impl<G: Game> CFRPlusTrainer<G> {
    pub fn new(game: G) -> Self {
        Self {
            game,
            nodes: HashMap::new(),
        }
    }

    /// 全配牌で各反復 (両プレイヤー交互更新) を `iterations` 回行う。
    pub fn train(&mut self, iterations: usize) {
        let outcomes = self.game.chance_outcomes();
        let num_players = self.game.num_players();
        for t in 1..=iterations {
            for training_player in 0..num_players {
                for (state, prob) in &outcomes {
                    let mut history: Vec<G::Action> = Vec::new();
                    self.cfr_plus(state, &mut history, *prob, *prob, training_player, t);
                }
            }
        }
    }

    pub fn expected_value(&self) -> f64 {
        let outcomes = self.game.chance_outcomes();
        let mut total = 0.0;
        for (state, prob) in &outcomes {
            let mut history: Vec<G::Action> = Vec::new();
            total += prob * self.evaluate(state, &mut history);
        }
        total
    }

    fn cfr_plus(
        &mut self,
        state: &G::State,
        history: &mut Vec<G::Action>,
        p0: f64,
        p1: f64,
        training_player: usize,
        iteration: usize,
    ) -> f64 {
        if self.game.is_terminal(history) {
            return self.game.payoff(state, history);
        }

        let player = self.game.current_player(history);
        let actions = self.game.legal_actions(history);
        let key = self.game.infoset_key(state, history);

        let strategy = {
            let node = self
                .nodes
                .entry(key.clone())
                .or_insert_with(|| CFRNode::new(actions.len()));
            node.current_strategy()
        };

        let mut action_utils = vec![0.0; actions.len()];
        let mut node_util = 0.0;

        for (i, &a) in actions.iter().enumerate() {
            history.push(a);
            let (new_p0, new_p1) = if player == 0 {
                (p0 * strategy[i], p1)
            } else {
                (p0, p1 * strategy[i])
            };
            action_utils[i] =
                self.cfr_plus(state, history, new_p0, new_p1, training_player, iteration);
            history.pop();
            node_util += strategy[i] * action_utils[i];
        }

        // 交互更新: training_player の手番でのみ regret/strategy を更新
        if player == training_player {
            let (counterfactual_reach, own_reach) = if player == 0 { (p1, p0) } else { (p0, p1) };
            let sign = if player == 0 { 1.0 } else { -1.0 };
            let weight = iteration as f64;

            let node = self.nodes.get_mut(&key).expect("node was just inserted");
            for i in 0..actions.len() {
                let regret = sign * (action_utils[i] - node_util);
                // Regret Matching+: クリップを累積時に行う
                node.regret_sum[i] =
                    (node.regret_sum[i] + counterfactual_reach * regret).max(0.0);
                // 線形重み付き平均
                node.strategy_sum[i] += weight * own_reach * strategy[i];
            }
        }

        node_util
    }

    fn evaluate(&self, state: &G::State, history: &mut Vec<G::Action>) -> f64 {
        if self.game.is_terminal(history) {
            return self.game.payoff(state, history);
        }
        let actions = self.game.legal_actions(history);
        let key = self.game.infoset_key(state, history);
        let strategy = if let Some(node) = self.nodes.get(&key) {
            node.average_strategy()
        } else {
            let n = actions.len();
            vec![1.0 / n as f64; n]
        };

        let mut value = 0.0;
        for (i, &a) in actions.iter().enumerate() {
            history.push(a);
            value += strategy[i] * self.evaluate(state, history);
            history.pop();
        }
        value
    }
}
