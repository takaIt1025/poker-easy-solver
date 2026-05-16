//! Vanilla CFR (Counterfactual Regret Minimization) の Rust 実装。
//!
//! Python 側の `CFRTrainer` (algorithms/cfr.py) と完全に対応する。
//!
//! 注意: チャンス確率を初期 reach 確率に乗じて渡すことで、`counterfactual_reach`
//! が `π_chance · π_{-i}` を正しく表す (Phase 2 で見つけた bug の修正と同じ)。

use std::collections::HashMap;

use crate::game::Game;
use crate::node::CFRNode;

/// Vanilla CFR で学習するトレーナー。
pub struct CFRTrainer<G: Game> {
    pub game: G,
    pub nodes: HashMap<String, CFRNode>,
}

impl<G: Game> CFRTrainer<G> {
    pub fn new(game: G) -> Self {
        Self {
            game,
            nodes: HashMap::new(),
        }
    }

    /// `iterations` 回 全配牌でフルツリー走査して学習する。
    pub fn train(&mut self, iterations: usize) {
        let outcomes = self.game.chance_outcomes();
        for _ in 0..iterations {
            for (state, prob) in &outcomes {
                let mut history: Vec<G::Action> = Vec::new();
                self.cfr(state, &mut history, *prob, *prob);
            }
        }
    }

    /// 学習済み平均戦略下でのプレイヤー 0 期待利得 (チャンス確率込み)。
    pub fn expected_value(&self) -> f64 {
        let outcomes = self.game.chance_outcomes();
        let mut total = 0.0;
        for (state, prob) in &outcomes {
            let mut history: Vec<G::Action> = Vec::new();
            total += prob * self.evaluate(state, &mut history);
        }
        total
    }

    fn cfr(
        &mut self,
        state: &G::State,
        history: &mut Vec<G::Action>,
        p0: f64,
        p1: f64,
    ) -> f64 {
        if self.game.is_terminal(history) {
            return self.game.payoff(state, history);
        }

        let player = self.game.current_player(history);
        let actions = self.game.legal_actions(history);
        let key = self.game.infoset_key(state, history);

        // 現在戦略を取得 (mut borrow を一度終わらせる)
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
            action_utils[i] = self.cfr(state, history, new_p0, new_p1);
            history.pop();
            node_util += strategy[i] * action_utils[i];
        }

        // 後悔と平均戦略を更新 (P1 は P0 視点利得を最小化するので符号反転)
        let (counterfactual_reach, own_reach) = if player == 0 { (p1, p0) } else { (p0, p1) };
        let sign = if player == 0 { 1.0 } else { -1.0 };

        let node = self.nodes.get_mut(&key).expect("node was just inserted");
        for i in 0..actions.len() {
            let regret = sign * (action_utils[i] - node_util);
            node.regret_sum[i] += counterfactual_reach * regret;
            node.strategy_sum[i] += own_reach * strategy[i];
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
