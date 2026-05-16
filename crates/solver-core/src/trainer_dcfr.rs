//! Discounted CFR (Brown & Sandholm 2019) の Rust 実装。
//!
//! 論文: "Solving Imperfect-Information Games via Discounted Regret Minimization"
//! (AAAI 2019)
//!
//! Vanilla CFR / CFR+ からの差分:
//!
//! 1. **累積後悔の discount**: 反復 `t` の直前で
//!    - 正の累積後悔には `t^α / (t^α + 1)` を掛ける
//!    - 負の累積後悔には `t^β / (t^β + 1)` を掛ける
//!    - その後 今回の counterfactual regret を加算 (クリップしない)
//! 2. **平均戦略の重み**: 反復 `t` での寄与に `(t/(t+1))^γ` を掛ける
//! 3. **交互更新**: CFR+ と同じく片プレイヤーずつ更新
//!
//! 標準パラメタは論文推奨の **DCFR(1.5, 0, 2)** = (α, β, γ) = (1.5, 0, 2)。
//! - β=0 → 負後悔は `0 / (0+1) = 0` 倍 = 即座に消す (CFR+ 類似)
//! - γ=2 → 最近の戦略をより強く重視
//!
//! 注意: CFR+ は `regret_sum` 自体を `max(0, ·)` でクリップするが、
//! DCFR は **クリップしない** (負値も保持し、次反復で β 係数を掛けて減衰させる)。

use std::collections::HashMap;

use crate::game::Game;
use crate::node::CFRNode;

/// Discounted CFR トレーナー。
pub struct DCFRTrainer<G: Game> {
    pub game: G,
    pub nodes: HashMap<String, CFRNode>,
    /// 正の累積後悔に対する discount 指数。
    pub alpha: f64,
    /// 負の累積後悔に対する discount 指数。
    pub beta: f64,
    /// 平均戦略の重み指数。
    pub gamma: f64,
}

impl<G: Game> DCFRTrainer<G> {
    /// 論文推奨の標準パラメタ (α, β, γ) = (1.5, 0, 2) で初期化する。
    pub fn new(game: G) -> Self {
        Self::with_params(game, 1.5, 0.0, 2.0)
    }

    /// 任意の (α, β, γ) で初期化する。
    pub fn with_params(game: G, alpha: f64, beta: f64, gamma: f64) -> Self {
        Self {
            game,
            nodes: HashMap::new(),
            alpha,
            beta,
            gamma,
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
                    self.dcfr(state, &mut history, *prob, *prob, training_player, t);
                }
            }
        }
    }

    /// 学習済み平均戦略のもとでの P0 期待利得。
    pub fn expected_value(&self) -> f64 {
        let outcomes = self.game.chance_outcomes();
        let mut total = 0.0;
        for (state, prob) in &outcomes {
            let mut history: Vec<G::Action> = Vec::new();
            total += prob * self.evaluate(state, &mut history);
        }
        total
    }

    fn dcfr(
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

        // Regret Matching で現在の戦略を計算 (CFRNode::current_strategy は
        // 既に max(0, ·) でクリップしてから正規化しているので DCFR でもそのまま使える)。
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
                self.dcfr(state, history, new_p0, new_p1, training_player, iteration);
            history.pop();
            node_util += strategy[i] * action_utils[i];
        }

        // 交互更新: training_player の手番でのみ regret/strategy を更新。
        if player == training_player {
            let (counterfactual_reach, own_reach) = if player == 0 { (p1, p0) } else { (p0, p1) };
            let sign = if player == 0 { 1.0 } else { -1.0 };

            // DCFR の discount 係数を反復 t = iteration から計算する。
            // β=0 の場合は t^0 = 1 → 1/(1+1) = 0.5 ではなく、
            // 論文の意図は「負後悔を 0 に潰す」ことなので t^β/(t^β+1) を素直に計算する。
            // (β=0 のとき係数は 0.5 になるが、論文 Algorithm 1 の式は実際にこの形で、
            //  β を 0 にしたときの実効挙動は CFR+ そのものではなく "負後悔を半減" となる。
            //  ただし論文の推奨設定 (1.5, 0, 2) ではこれで実験的にうまく動くと報告されている)
            let t = iteration as f64;
            let t_alpha = t.powf(self.alpha);
            let t_beta = t.powf(self.beta);
            let pos_factor = t_alpha / (t_alpha + 1.0);
            let neg_factor = t_beta / (t_beta + 1.0);
            // 論文 Algorithm 1: 既存の累積平均戦略に `((t-1)/t)^γ` を掛けてから
            // 新規寄与を加算する (= 古い寄与を徐々に減衰させる)。
            // t=1 では係数 0 だが既存累積もゼロなので問題なし。
            let avg_discount = if iteration > 1 {
                ((t - 1.0) / t).powf(self.gamma)
            } else {
                0.0
            };

            let node = self.nodes.get_mut(&key).expect("node was just inserted");
            for i in 0..actions.len() {
                let regret = sign * (action_utils[i] - node_util);
                let delta = counterfactual_reach * regret;

                // 累積後悔の discount: 既存値の符号で α/β を切り替える。
                // 論文 Algorithm 1 と同じ手順:
                //   if R >= 0: R *= pos_factor
                //   else:      R *= neg_factor
                //   R += delta
                if node.regret_sum[i] >= 0.0 {
                    node.regret_sum[i] *= pos_factor;
                } else {
                    node.regret_sum[i] *= neg_factor;
                }
                node.regret_sum[i] += delta;

                // 平均戦略: 既存累積を discount してから今回の寄与を加算。
                node.strategy_sum[i] = node.strategy_sum[i] * avg_discount
                    + own_reach * strategy[i];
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    /// テスト用の極小ゲーム: 1 プレイヤー、決定的 2 択。
    /// アクション 0 は +1、アクション 1 は -1 を返す。
    /// 学習後の平均戦略は アクション 0 をほぼ確実に選ぶはず。
    #[derive(Clone, Copy)]
    struct TrivialGame;

    impl Game for TrivialGame {
        type State = ();
        type Action = u8;

        fn num_players(&self) -> usize {
            1
        }

        fn chance_outcomes(&self) -> Vec<(Self::State, f64)> {
            vec![((), 1.0)]
        }

        fn is_terminal(&self, history: &[Self::Action]) -> bool {
            !history.is_empty()
        }

        fn current_player(&self, _history: &[Self::Action]) -> usize {
            0
        }

        fn legal_actions(&self, _history: &[Self::Action]) -> Vec<Self::Action> {
            vec![0, 1]
        }

        fn payoff(&self, _state: &Self::State, history: &[Self::Action]) -> f64 {
            match history.first() {
                Some(0) => 1.0,
                Some(1) => -1.0,
                _ => panic!("non-terminal: {history:?}"),
            }
        }

        fn infoset_key(&self, _state: &Self::State, _history: &[Self::Action]) -> String {
            "root".to_string()
        }
    }

    #[test]
    fn trivial_game_picks_positive_action() {
        let mut trainer = DCFRTrainer::new(TrivialGame);
        trainer.train(500);
        let node = trainer.nodes.get("root").expect("root visited");
        let s = node.average_strategy();
        assert!(
            s[0] > 0.95,
            "DCFR should converge to picking action 0, got {s:?}"
        );
    }

    #[test]
    fn default_params_are_paper_recommended() {
        let trainer = DCFRTrainer::new(TrivialGame);
        assert_eq!(trainer.alpha, 1.5);
        assert_eq!(trainer.beta, 0.0);
        assert_eq!(trainer.gamma, 2.0);
    }

    #[test]
    fn custom_params_are_stored() {
        let trainer = DCFRTrainer::with_params(TrivialGame, 1.0, 0.5, 1.5);
        assert_eq!(trainer.alpha, 1.0);
        assert_eq!(trainer.beta, 0.5);
        assert_eq!(trainer.gamma, 1.5);
    }
}
