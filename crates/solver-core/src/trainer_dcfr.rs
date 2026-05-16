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
//!
//! ## チューニング用オプション
//!
//! 論文 Algorithm 1 を素直に実装した場合、β=0 でも `t^0 / (t^0 + 1) = 0.5` と
//! なり「負後悔を毎回半減」となる。論文の意図が CFR+ と同じ「即座に 0」かどうかは
//! 解釈の余地があるので、両方の挙動を切り替えられるようにしてある:
//!
//! - [`DCFRTrainer::with_beta_clip_at_zero`]: β=0 のとき係数を 0 として扱う
//!   (= 負後悔を即座に 0 にクリップ; CFR+ と同等の挙動)
//! - [`DCFRTrainer::with_simultaneous_updates`]: 1 反復で両プレイヤーを同時更新
//!   (論文 Algorithm 1 寄りの挙動。デフォルトは CFR+ 由来の交互更新)
//!
//! デフォルトは従来挙動 (両オプション false) を維持する。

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
    /// β=0 のとき、負後悔の係数を 0.5 (= t^0/(t^0+1)) ではなく 0 として扱うか。
    /// true: CFR+ と同じ「負後悔は即座に 0」挙動になる。
    /// false (デフォルト): 論文 Algorithm 1 の式をそのまま適用 (係数 0.5)。
    pub beta_clip_at_zero: bool,
    /// 1 反復で両プレイヤーを同時更新するか。
    /// true: 論文 Algorithm 1 寄り (1 反復 = 1 回ツリー走査して両者の regret/strategy_sum を更新)。
    /// false (デフォルト): CFR+ 由来の交互更新 (1 反復で training_player を切り替えて 2 回走査)。
    pub simultaneous_updates: bool,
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
            beta_clip_at_zero: false,
            simultaneous_updates: false,
        }
    }

    /// β=0 のときに負後悔を即座に 0 にクリップするかを設定する (Builder スタイル)。
    pub fn with_beta_clip_at_zero(mut self, v: bool) -> Self {
        self.beta_clip_at_zero = v;
        self
    }

    /// 同時更新版に切り替える (Builder スタイル)。
    pub fn with_simultaneous_updates(mut self, v: bool) -> Self {
        self.simultaneous_updates = v;
        self
    }

    /// 全配牌で各反復を `iterations` 回行う。
    /// `simultaneous_updates` フラグに応じて 1 反復で 1 回 / 2 回ツリー走査する。
    pub fn train(&mut self, iterations: usize) {
        let outcomes = self.game.chance_outcomes();
        let num_players = self.game.num_players();
        for t in 1..=iterations {
            if self.simultaneous_updates {
                // 同時更新: 1 反復で 1 回だけツリー走査し、全プレイヤーの regret/strategy_sum を一度に更新。
                // training_player = usize::MAX を「全プレイヤーを更新する」マーカーとして扱う。
                for (state, prob) in &outcomes {
                    let mut history: Vec<G::Action> = Vec::new();
                    self.dcfr(state, &mut history, *prob, *prob, usize::MAX, t);
                }
            } else {
                // 交互更新 (CFR+ 由来): training_player を切り替えながら 2 回走査。
                for training_player in 0..num_players {
                    for (state, prob) in &outcomes {
                        let mut history: Vec<G::Action> = Vec::new();
                        self.dcfr(state, &mut history, *prob, *prob, training_player, t);
                    }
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

        // 更新対象判定:
        // - 交互更新: training_player == player のときのみ更新
        // - 同時更新: training_player == usize::MAX (= 全員更新) を表すマーカー
        let should_update = self.simultaneous_updates || player == training_player;
        if should_update {
            let (counterfactual_reach, own_reach) = if player == 0 { (p1, p0) } else { (p0, p1) };
            let sign = if player == 0 { 1.0 } else { -1.0 };

            // DCFR の discount 係数を反復 t = iteration から計算する。
            // 通常の論文式: 正後悔に t^α/(t^α+1)、負後悔に t^β/(t^β+1)。
            // ただし beta_clip_at_zero が true かつ β=0 のときは neg_factor = 0 として扱い、
            // CFR+ 同様「負後悔を即座に 0 にクリップ」する挙動にする。
            let t = iteration as f64;
            let t_alpha = t.powf(self.alpha);
            let t_beta = t.powf(self.beta);
            let pos_factor = t_alpha / (t_alpha + 1.0);
            let neg_factor = if self.beta_clip_at_zero && self.beta == 0.0 {
                0.0
            } else {
                t_beta / (t_beta + 1.0)
            };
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
        // 新規オプションのデフォルトは false (= 従来挙動を保つ)。
        assert!(!trainer.beta_clip_at_zero);
        assert!(!trainer.simultaneous_updates);
    }

    #[test]
    fn custom_params_are_stored() {
        let trainer = DCFRTrainer::with_params(TrivialGame, 1.0, 0.5, 1.5);
        assert_eq!(trainer.alpha, 1.0);
        assert_eq!(trainer.beta, 0.5);
        assert_eq!(trainer.gamma, 1.5);
    }

    #[test]
    fn builder_methods_toggle_options() {
        // Builder スタイルでオプションを切り替えられることを確認する。
        let trainer = DCFRTrainer::new(TrivialGame)
            .with_beta_clip_at_zero(true)
            .with_simultaneous_updates(true);
        assert!(trainer.beta_clip_at_zero);
        assert!(trainer.simultaneous_updates);
    }

    #[test]
    fn beta_clip_at_zero_with_nonzero_beta_does_nothing() {
        // beta_clip_at_zero=true でも β≠0 なら通常の式が使われる (条件は beta==0 のみ)。
        // 軽い動作確認として trivial game で収束することだけ見ておく。
        let mut trainer = DCFRTrainer::with_params(TrivialGame, 1.5, 1.0, 2.0)
            .with_beta_clip_at_zero(true);
        trainer.train(500);
        let s = trainer.nodes["root"].average_strategy();
        assert!(s[0] > 0.95);
    }
}
