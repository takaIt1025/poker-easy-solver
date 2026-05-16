//! range-based Discounted CFR (DCFR) トレーナー。
//!
//! `range_cfr.rs` の CFR+ ベース実装をテンプレートにして、Brown & Sandholm (2019) の
//! Discounted CFR の discount 係数を適用する。アクション伝搬・reach 計算・ターミナル
//! 評価は CFR+ 版と完全に同じで、`regret_sum` / `strategy_sum` 更新部分だけが異なる。
//!
//! ## CFR+ → DCFR の差分
//!
//! 1. `regret_sum` 更新:
//!    - CFR+: `R = max(0, R + regret)` (負後悔は捨てる)
//!    - DCFR: 既存値の符号で discount 係数を選んでから今回の regret を加算。
//!      正の R には `t^α / (t^α + 1)` を、負の R には `t^β / (t^β + 1)` を掛ける。
//!      クリップは行わない。
//! 2. `strategy_sum` 更新:
//!    - CFR+: `S += reach * sigma` (CFR+ は重み 1。本実装の `range_cfr.rs` がこの形)
//!    - DCFR: `S = S * ((t-1)/t)^γ + reach * sigma`
//!
//! ## 累積反復カウンタ
//!
//! `train(n)` を複数回呼んでも `t` を継続させるため、`iteration` フィールドを構造体に
//! 持たせる。`train(n)` は `iteration += 1` しながら走査するので、chunk 呼び出しでも
//! discount 係数が正しく振る舞う (log 35 の Leduc で見つかった「t リセット」バグ対策)。

use std::collections::HashMap;

use eval::{Card, Range};
use game_nlhe::{Action, PostflopGame};
use rayon::prelude::*;

use crate::batch_pair_equity;

/// `range_cfr.rs` の `NUM_COMBOS` と同じ値 (52C2 = 1326)。
/// 既存ファイルを触らない方針なので、本モジュールで定義し直す。
const NUM_COMBOS: usize = 1326;

// ─── NLHEDCFRNode ──────────────────────────────────────────────────────────

/// DCFR 用ノード。`NLHEDCFRNode` と同構造だが、本モジュール内で完結させるため再定義。
/// アクション × コンボ の 2D regret/strategy を保持する。
pub struct NLHEDCFRNode {
    num_actions: usize,
    /// regret_sum[action * NUM_COMBOS + combo]
    pub regret_sum: Vec<f64>,
    /// strategy_sum[action * NUM_COMBOS + combo]
    pub strategy_sum: Vec<f64>,
}

impl NLHEDCFRNode {
    fn new(num_actions: usize) -> Self {
        NLHEDCFRNode {
            num_actions,
            regret_sum: vec![0.0; num_actions * NUM_COMBOS],
            strategy_sum: vec![0.0; num_actions * NUM_COMBOS],
        }
    }

    /// combo c の現在戦略 (regret matching)。
    fn strategy(&self, c: usize) -> Vec<f64> {
        let n = self.num_actions;
        let pos: Vec<f64> = (0..n)
            .map(|a| self.regret_sum[a * NUM_COMBOS + c].max(0.0))
            .collect();
        let total: f64 = pos.iter().sum();
        if total > 0.0 {
            pos.iter().map(|&r| r / total).collect()
        } else {
            vec![1.0 / n as f64; n]
        }
    }

    /// combo c の平均戦略。
    pub fn avg_strategy(&self, c: usize) -> Vec<f64> {
        let n = self.num_actions;
        let sums: Vec<f64> = (0..n)
            .map(|a| self.strategy_sum[a * NUM_COMBOS + c])
            .collect();
        let total: f64 = sums.iter().sum();
        if total > 0.0 {
            sums.iter().map(|&s| s / total).collect()
        } else {
            vec![1.0 / n as f64; n]
        }
    }
}

// ─── NLHERangeDCFRTrainer ───────────────────────────────────────────────────

/// range-based DCFR トレーナー。
///
/// 構造は `NLHERangeCFRTrainer` と同じだが、CFR+ クリップを論文 DCFR の
/// discount 係数で置換し、平均戦略にも `((t-1)/t)^γ` の重みを掛ける。
pub struct NLHERangeDCFRTrainer {
    pub postflop: PostflopGame,
    pub range_oop: Range,
    pub range_ip: Range,
    /// 学習時に渡されたボードカード列。
    pub board: Vec<Card>,
    pub(crate) pair_equity: HashMap<(usize, usize), f64>,
    /// (combo_idx, card_mask_u64) for active OOP combos
    active_oop: Vec<(usize, u64)>,
    /// (combo_idx, card_mask_u64) for active IP combos
    active_ip: Vec<(usize, u64)>,
    pub(crate) init_reach_oop: Vec<f64>,
    pub(crate) init_reach_ip: Vec<f64>,
    /// OOP ノードのマップ
    pub nodes_oop: HashMap<String, NLHEDCFRNode>,
    /// IP ノードのマップ
    pub nodes_ip: HashMap<String, NLHEDCFRNode>,

    /// 正の累積後悔に対する discount 指数 (推奨: 1.5)。
    pub alpha: f64,
    /// 負の累積後悔に対する discount 指数 (推奨: 1。Leduc グリッドで最良)。
    pub beta: f64,
    /// 平均戦略の重み指数 (推奨: 2)。
    pub gamma: f64,

    /// 累積反復カウンタ。`train(n)` を複数回呼んでも t は継続する。
    iteration: usize,
}

fn card_mask(c1: Card, c2: Card) -> u64 {
    (1u64 << c1.0) | (1u64 << c2.0)
}

impl NLHERangeDCFRTrainer {
    /// 論文推奨に近い (α, β, γ) = (1.5, 1.0, 2.0) で初期化する。
    /// β=1 は Leduc グリッド (log 35) で最良だった値。
    pub fn new(
        postflop: PostflopGame,
        range_oop: Range,
        range_ip: Range,
        board: Vec<Card>,
    ) -> Self {
        Self::with_params(postflop, range_oop, range_ip, board, 1.5, 1.0, 2.0)
    }

    /// 任意の (α, β, γ) で初期化する。
    pub fn with_params(
        postflop: PostflopGame,
        mut range_oop: Range,
        mut range_ip: Range,
        board: Vec<Card>,
        alpha: f64,
        beta: f64,
        gamma: f64,
    ) -> Self {
        range_oop.remove_blockers(&board);
        range_ip.remove_blockers(&board);

        let raw_oop: Vec<(usize, Card, Card)> = range_oop.active_combos().collect();
        let raw_ip: Vec<(usize, Card, Card)> = range_ip.active_combos().collect();

        let pair_equity = batch_pair_equity(&raw_oop, &raw_ip, &board);

        let active_oop: Vec<(usize, u64)> = raw_oop
            .iter()
            .map(|&(i, c1, c2)| (i, card_mask(c1, c2)))
            .collect();
        let active_ip: Vec<(usize, u64)> = raw_ip
            .iter()
            .map(|&(j, c1, c2)| (j, card_mask(c1, c2)))
            .collect();

        let mut init_reach_oop = vec![0.0f64; NUM_COMBOS];
        let oop_sum: f64 = active_oop
            .iter()
            .map(|&(i, _)| range_oop.weights[i] as f64)
            .sum();
        for &(i, _) in &active_oop {
            init_reach_oop[i] = range_oop.weights[i] as f64 / oop_sum;
        }

        let mut init_reach_ip = vec![0.0f64; NUM_COMBOS];
        let ip_sum: f64 = active_ip
            .iter()
            .map(|&(j, _)| range_ip.weights[j] as f64)
            .sum();
        for &(j, _) in &active_ip {
            init_reach_ip[j] = range_ip.weights[j] as f64 / ip_sum;
        }

        NLHERangeDCFRTrainer {
            postflop,
            range_oop,
            range_ip,
            board,
            pair_equity,
            active_oop,
            active_ip,
            init_reach_oop,
            init_reach_ip,
            nodes_oop: HashMap::new(),
            nodes_ip: HashMap::new(),
            alpha,
            beta,
            gamma,
            iteration: 0,
        }
    }

    /// アクティブな OOP コンボ。
    pub fn active_oop_combos(&self) -> &[(usize, u64)] {
        &self.active_oop
    }

    /// アクティブな IP コンボ。
    pub fn active_ip_combos(&self) -> &[(usize, u64)] {
        &self.active_ip
    }

    /// 現在の累積反復カウンタ。
    pub fn iteration(&self) -> usize {
        self.iteration
    }

    /// `iterations` 回 DCFR を実行。t は構造体内で累積保持される。
    pub fn train(&mut self, iterations: usize) {
        for _ in 0..iterations {
            self.iteration += 1;
            let t = self.iteration as f64;
            // 論文 Algorithm 1 の discount 係数。t=1 では (t-1)/t = 0 だが、
            // その場合 strategy_sum 既存値もゼロなので問題なし。
            let t_alpha = t.powf(self.alpha);
            let t_beta = t.powf(self.beta);
            let pos_factor = t_alpha / (t_alpha + 1.0);
            let neg_factor = t_beta / (t_beta + 1.0);
            let avg_discount = if self.iteration > 1 {
                ((t - 1.0) / t).powf(self.gamma)
            } else {
                0.0
            };

            let ro = self.init_reach_oop.clone();
            let ri = self.init_reach_ip.clone();
            self.cfr(&[], &ro, &ri, pos_factor, neg_factor, avg_discount);
        }
    }

    /// OOP の期待利得 (chips)。
    pub fn expected_value(&self) -> f64 {
        self.evaluate_ev(
            &[],
            &self.init_reach_oop.clone(),
            &self.init_reach_ip.clone(),
        )
    }

    /// ノード `history` での OOP 平均戦略。
    pub fn oop_strategy(&self, history: &[Action]) -> Vec<(usize, Vec<f64>)> {
        let key = format!("{:?}", history);
        self.active_oop
            .iter()
            .filter_map(|&(i, _)| self.nodes_oop.get(&key).map(|n| (i, n.avg_strategy(i))))
            .collect()
    }

    /// ノード `history` での IP 平均戦略。
    pub fn ip_strategy(&self, history: &[Action]) -> Vec<(usize, Vec<f64>)> {
        let key = format!("{:?}", history);
        self.active_ip
            .iter()
            .filter_map(|&(j, _)| self.nodes_ip.get(&key).map(|n| (j, n.avg_strategy(j))))
            .collect()
    }

    // ─── EV 評価 (CFR+ 版と同じ) ───────────────────────────────────────────

    fn ev_terminal(&self, history: &[Action], reach_oop: &[f64], reach_ip: &[f64]) -> f64 {
        let state = self.postflop.compute_state(history);
        match state.fold_player {
            Some(0) => {
                let loss = -(state.committed[0] as f64);
                self.active_oop
                    .iter()
                    .map(|&(i, mi)| {
                        let ip_w: f64 = self
                            .active_ip
                            .iter()
                            .filter(|&&(_, mj)| mi & mj == 0)
                            .map(|&(j, _)| reach_ip[j])
                            .sum();
                        reach_oop[i] * ip_w * loss
                    })
                    .sum()
            }
            Some(1) => {
                let gain = (state.pot - state.committed[0]) as f64;
                self.active_oop
                    .iter()
                    .map(|&(i, mi)| {
                        let ip_w: f64 = self
                            .active_ip
                            .iter()
                            .filter(|&&(_, mj)| mi & mj == 0)
                            .map(|&(j, _)| reach_ip[j])
                            .sum();
                        reach_oop[i] * ip_w * gain
                    })
                    .sum()
            }
            _ => {
                let pot = state.pot as f64;
                let c = state.committed[0] as f64;
                self.active_oop
                    .par_iter()
                    .map(|&(i, mi)| {
                        self.active_ip
                            .iter()
                            .filter(|&&(_, mj)| mi & mj == 0)
                            .map(|&(j, _)| {
                                let eq = self.pair_equity.get(&(i, j)).copied().unwrap_or(0.5);
                                reach_oop[i] * reach_ip[j] * (eq * pot - c)
                            })
                            .sum::<f64>()
                    })
                    .sum()
            }
        }
    }

    fn evaluate_ev(&self, history: &[Action], reach_oop: &[f64], reach_ip: &[f64]) -> f64 {
        if self.postflop.is_terminal(history) {
            return self.ev_terminal(history, reach_oop, reach_ip);
        }
        let player = self.postflop.current_player(history);
        let actions = self.postflop.legal_actions(history);
        let key = format!("{:?}", history);

        if player == 0 {
            let strats: Vec<(usize, Vec<f64>)> = if let Some(node) = self.nodes_oop.get(&key) {
                self.active_oop
                    .iter()
                    .map(|&(i, _)| (i, node.avg_strategy(i)))
                    .collect()
            } else {
                let n = actions.len();
                self.active_oop
                    .iter()
                    .map(|&(i, _)| (i, vec![1.0 / n as f64; n]))
                    .collect()
            };
            let mut ev = 0.0;
            for (a_idx, &action) in actions.iter().enumerate() {
                let mut nr = reach_oop.to_vec();
                for &(i, ref s) in &strats {
                    nr[i] *= s[a_idx];
                }
                let mut ch = history.to_vec();
                ch.push(action);
                ev += self.evaluate_ev(&ch, &nr, reach_ip);
            }
            ev
        } else {
            let strats: Vec<(usize, Vec<f64>)> = if let Some(node) = self.nodes_ip.get(&key) {
                self.active_ip
                    .iter()
                    .map(|&(j, _)| (j, node.avg_strategy(j)))
                    .collect()
            } else {
                let n = actions.len();
                self.active_ip
                    .iter()
                    .map(|&(j, _)| (j, vec![1.0 / n as f64; n]))
                    .collect()
            };
            let mut ev = 0.0;
            for (a_idx, &action) in actions.iter().enumerate() {
                let mut nr = reach_ip.to_vec();
                for &(j, ref s) in &strats {
                    nr[j] *= s[a_idx];
                }
                let mut ch = history.to_vec();
                ch.push(action);
                ev += self.evaluate_ev(&ch, reach_oop, &nr);
            }
            ev
        }
    }

    // ─── DCFR 本体 ─────────────────────────────────────────────────────────

    fn cfr(
        &mut self,
        history: &[Action],
        reach_oop: &[f64],
        reach_ip: &[f64],
        pos_factor: f64,
        neg_factor: f64,
        avg_discount: f64,
    ) -> Vec<f64> {
        if self.postflop.is_terminal(history) {
            return self.terminal_values(history, reach_ip);
        }
        let player = self.postflop.current_player(history);
        let actions = self.postflop.legal_actions(history);
        if player == 0 {
            self.cfr_oop(
                history,
                &actions,
                reach_oop,
                reach_ip,
                pos_factor,
                neg_factor,
                avg_discount,
            )
        } else {
            self.cfr_ip(
                history,
                &actions,
                reach_oop,
                reach_ip,
                pos_factor,
                neg_factor,
                avg_discount,
            )
        }
    }

    fn cfr_oop(
        &mut self,
        history: &[Action],
        actions: &[Action],
        reach_oop: &[f64],
        reach_ip: &[f64],
        pos_factor: f64,
        neg_factor: f64,
        avg_discount: f64,
    ) -> Vec<f64> {
        let key = format!("{:?}", history);
        let na = actions.len();

        // 1. 戦略取得
        let strats: Vec<(usize, Vec<f64>)> = {
            let node = self
                .nodes_oop
                .entry(key.clone())
                .or_insert_with(|| NLHEDCFRNode::new(na));
            self.active_oop
                .iter()
                .map(|&(i, _)| (i, node.strategy(i)))
                .collect()
        };

        // 2. 各アクション再帰
        let mut child_vals: Vec<Vec<f64>> = Vec::with_capacity(na);
        for (a_idx, &action) in actions.iter().enumerate() {
            let mut nr = reach_oop.to_vec();
            for &(i, ref s) in &strats {
                nr[i] *= s[a_idx];
            }
            let mut ch = history.to_vec();
            ch.push(action);
            child_vals.push(self.cfr(&ch, &nr, reach_ip, pos_factor, neg_factor, avg_discount));
        }

        // 3. OOP ノード価値
        let mut node_val = vec![0.0f64; NUM_COMBOS];
        for &(i, ref s) in &strats {
            for (a, cv) in child_vals.iter().enumerate() {
                node_val[i] += s[a] * cv[i];
            }
        }

        // 4. counterfactual reach (OOP 視点なので相手 = IP の reach 合計)
        let cf_reach_vec: Vec<(usize, f64)> = self
            .active_oop
            .par_iter()
            .map(|&(i, mi)| {
                let cf: f64 = self
                    .active_ip
                    .iter()
                    .filter(|&&(_, mj)| mi & mj == 0)
                    .map(|&(j, _)| reach_ip[j])
                    .sum();
                (i, cf)
            })
            .collect();
        let mut cf_reach = vec![0.0f64; NUM_COMBOS];
        for (i, cf) in cf_reach_vec {
            cf_reach[i] = cf;
        }

        // 5. DCFR の regret / strategy_sum 更新
        //    regret: 既存値の符号で pos/neg factor を選んで discount → +regret
        //    strategy_sum: 既存値を avg_discount 倍して +reach * sigma
        {
            let node = self.nodes_oop.get_mut(&key).unwrap();
            for &(i, ref s) in &strats {
                for (a, cv) in child_vals.iter().enumerate() {
                    let slot = a * NUM_COMBOS + i;
                    let regret = cf_reach[i] * (cv[i] - node_val[i]);
                    let r = node.regret_sum[slot];
                    let r = if r >= 0.0 { r * pos_factor } else { r * neg_factor };
                    node.regret_sum[slot] = r + regret;
                    node.strategy_sum[slot] =
                        node.strategy_sum[slot] * avg_discount + reach_oop[i] * s[a];
                }
            }
        }

        node_val
    }

    fn cfr_ip(
        &mut self,
        history: &[Action],
        actions: &[Action],
        reach_oop: &[f64],
        reach_ip: &[f64],
        pos_factor: f64,
        neg_factor: f64,
        avg_discount: f64,
    ) -> Vec<f64> {
        let key = format!("{:?}", history);
        let na = actions.len();

        // 1. IP 戦略取得
        let strats_ip: Vec<(usize, Vec<f64>)> = {
            let node = self
                .nodes_ip
                .entry(key.clone())
                .or_insert_with(|| NLHEDCFRNode::new(na));
            self.active_ip
                .iter()
                .map(|&(j, _)| (j, node.strategy(j)))
                .collect()
        };

        // 2. 各アクション再帰
        let mut child_vals: Vec<Vec<f64>> = Vec::with_capacity(na);
        for (a_idx, &action) in actions.iter().enumerate() {
            let mut nr = reach_ip.to_vec();
            for &(j, ref s) in &strats_ip {
                nr[j] *= s[a_idx];
            }
            let mut ch = history.to_vec();
            ch.push(action);
            child_vals.push(self.cfr(&ch, reach_oop, &nr, pos_factor, neg_factor, avg_discount));
        }

        // 3. OOP 価値 (range_cfr.rs と同じ計算)
        let oop_val_vec: Vec<(usize, f64)> = self
            .active_oop
            .par_iter()
            .map(|&(i, mi)| {
                let cf_i: f64 = self
                    .active_ip
                    .iter()
                    .filter(|&&(_, mj)| mi & mj == 0)
                    .map(|&(j, _)| reach_ip[j])
                    .sum();
                if cf_i <= 0.0 {
                    return (i, 0.0);
                }
                let val: f64 = self
                    .active_ip
                    .iter()
                    .enumerate()
                    .filter(|(_, &(_, mj))| mi & mj == 0)
                    .map(|(ip_pos, &(j, _))| {
                        let w = reach_ip[j] / cf_i;
                        let s = &strats_ip[ip_pos].1;
                        child_vals
                            .iter()
                            .enumerate()
                            .map(|(a, cv)| w * s[a] * cv[i])
                            .sum::<f64>()
                    })
                    .sum();
                (i, val)
            })
            .collect();
        let mut oop_val = vec![0.0f64; NUM_COMBOS];
        for (i, v) in oop_val_vec {
            oop_val[i] = v;
        }

        // 4. IP の counterfactual 価値 (per-action)
        let ip_cf_vals: Vec<(usize, f64, Vec<f64>)> = self
            .active_ip
            .par_iter()
            .map(|&(j, mj)| {
                let mut cf_j = 0.0f64;
                let mut action_sums = vec![0.0f64; na];
                for &(i, mi) in &self.active_oop {
                    if mi & mj == 0 {
                        cf_j += reach_oop[i];
                        for (a, cv) in child_vals.iter().enumerate() {
                            action_sums[a] -= reach_oop[i] * cv[i];
                        }
                    }
                }
                if cf_j > 0.0 {
                    for a in 0..na {
                        action_sums[a] /= cf_j;
                    }
                }
                (j, cf_j, action_sums)
            })
            .collect();

        let mut cf_reach_j = vec![0.0f64; NUM_COMBOS];
        let mut ip_action_vals: Vec<Vec<f64>> = vec![vec![0.0; NUM_COMBOS]; na];
        for (j, cf_j, action_sums) in ip_cf_vals {
            cf_reach_j[j] = cf_j;
            for (a, v) in action_sums.into_iter().enumerate() {
                ip_action_vals[a][j] = v;
            }
        }

        // 5. DCFR 更新 (IP 側)
        {
            let node = self.nodes_ip.get_mut(&key).unwrap();
            for &(j, ref s) in &strats_ip {
                let ip_node_val: f64 = (0..na).map(|a| s[a] * ip_action_vals[a][j]).sum();
                for a in 0..na {
                    let slot = a * NUM_COMBOS + j;
                    let regret = cf_reach_j[j] * (ip_action_vals[a][j] - ip_node_val);
                    let r = node.regret_sum[slot];
                    let r = if r >= 0.0 { r * pos_factor } else { r * neg_factor };
                    node.regret_sum[slot] = r + regret;
                    node.strategy_sum[slot] =
                        node.strategy_sum[slot] * avg_discount + reach_ip[j] * s[a];
                }
            }
        }

        oop_val
    }

    /// ターミナルノードでの OOP 価値ベクトル (CFR+ 版と同じ計算)。
    fn terminal_values(&self, history: &[Action], reach_ip: &[f64]) -> Vec<f64> {
        let state = self.postflop.compute_state(history);
        let mut vals = vec![0.0f64; NUM_COMBOS];

        match state.fold_player {
            Some(0) => {
                let loss = -(state.committed[0] as f64);
                for &(i, _) in &self.active_oop {
                    vals[i] = loss;
                }
            }
            Some(1) => {
                let gain = (state.pot - state.committed[0]) as f64;
                for &(i, _) in &self.active_oop {
                    vals[i] = gain;
                }
            }
            _ => {
                let pot = state.pot as f64;
                let committed = state.committed[0] as f64;
                let showdown_vals: Vec<(usize, f64)> = self
                    .active_oop
                    .par_iter()
                    .filter_map(|&(i, mi)| {
                        let mut cf_i = 0.0f64;
                        let mut weighted_eq = 0.0f64;
                        for &(j, mj) in &self.active_ip {
                            if mi & mj != 0 {
                                continue;
                            }
                            let w = reach_ip[j];
                            if w <= 0.0 {
                                continue;
                            }
                            cf_i += w;
                            if let Some(&eq) = self.pair_equity.get(&(i, j)) {
                                weighted_eq += w * eq;
                            }
                        }
                        if cf_i > 0.0 {
                            let eq = weighted_eq / cf_i;
                            Some((i, eq * pot - committed))
                        } else {
                            None
                        }
                    })
                    .collect();
                for (i, v) in showdown_vals {
                    vals[i] = v;
                }
            }
        }
        vals
    }
}

// ─── Exploitability (NLHERangeDCFRTrainer 用) ──────────────────────────────
//
// `exploitability.rs` の `NLHERangeCFRTrainer` 向け実装と等価。
// 既存ファイルを触らない制約のため、本モジュール内に DCFR トレーナー専用の
// best-response DP を持つ。アルゴリズムは exploitability.rs と同じ:
// BR プレイヤーの combo を 1 つ固定し、決定木を降下しながら max/sum を取る。

/// `NLHERangeDCFRTrainer` の平均戦略 exploitability。
pub fn exploitability(trainer: &NLHERangeDCFRTrainer) -> f64 {
    let br0 = best_response_value(trainer, 0);
    let br1 = best_response_value(trainer, 1);
    (br0 + br1) / 2.0
}

fn best_response_value(trainer: &NLHERangeDCFRTrainer, best_responder: usize) -> f64 {
    assert!(best_responder < 2, "best_responder must be 0 or 1");

    let active_br: &[(usize, u64)] = if best_responder == 0 {
        trainer.active_oop_combos()
    } else {
        trainer.active_ip_combos()
    };
    let active_opp: &[(usize, u64)] = if best_responder == 0 {
        trainer.active_ip_combos()
    } else {
        trainer.active_oop_combos()
    };
    let init_reach_br: &[f64] = if best_responder == 0 {
        &trainer.init_reach_oop
    } else {
        &trainer.init_reach_ip
    };
    let init_reach_opp: &[f64] = if best_responder == 0 {
        &trainer.init_reach_ip
    } else {
        &trainer.init_reach_oop
    };

    active_br
        .par_iter()
        .map(|&(i, mi)| {
            if init_reach_br[i] == 0.0 {
                return 0.0;
            }
            let mut r_opp = vec![0.0f64; NUM_COMBOS];
            for &(j, mj) in active_opp {
                if mi & mj == 0 {
                    r_opp[j] = init_reach_opp[j];
                }
            }
            let v = br_recurse(trainer, best_responder, i, &[], &r_opp);
            init_reach_br[i] * v
        })
        .sum()
}

fn br_recurse(
    trainer: &NLHERangeDCFRTrainer,
    best_responder: usize,
    br_combo: usize,
    history: &[Action],
    r_opp: &[f64],
) -> f64 {
    if trainer.postflop.is_terminal(history) {
        return br_terminal(trainer, best_responder, br_combo, history, r_opp);
    }

    let player = trainer.postflop.current_player(history);
    let actions = trainer.postflop.legal_actions(history);
    let na = actions.len();

    if player == best_responder {
        let mut best = f64::NEG_INFINITY;
        for &a in &actions {
            let mut h = history.to_vec();
            h.push(a);
            let v = br_recurse(trainer, best_responder, br_combo, &h, r_opp);
            if v > best {
                best = v;
            }
        }
        best
    } else {
        let key = format!("{:?}", history);
        let opp_nodes = if best_responder == 0 {
            &trainer.nodes_ip
        } else {
            &trainer.nodes_oop
        };
        let active_opp = if best_responder == 0 {
            trainer.active_ip_combos()
        } else {
            trainer.active_oop_combos()
        };
        let opp_strategy: Vec<(usize, Vec<f64>)> = if let Some(node) = opp_nodes.get(&key) {
            active_opp
                .iter()
                .map(|&(j, _)| (j, node.avg_strategy(j)))
                .collect()
        } else {
            active_opp
                .iter()
                .map(|&(j, _)| (j, vec![1.0 / na as f64; na]))
                .collect()
        };

        let mut total = 0.0;
        for (a_idx, &a) in actions.iter().enumerate() {
            let mut r_new = r_opp.to_vec();
            for &(j, ref s) in &opp_strategy {
                r_new[j] *= s[a_idx];
            }
            let mut h = history.to_vec();
            h.push(a);
            total += br_recurse(trainer, best_responder, br_combo, &h, &r_new);
        }
        total
    }
}

fn br_terminal(
    trainer: &NLHERangeDCFRTrainer,
    best_responder: usize,
    br_combo: usize,
    history: &[Action],
    r_opp: &[f64],
) -> f64 {
    let state = trainer.postflop.compute_state(history);
    let pot = state.pot as f64;
    let committed_oop = state.committed[0] as f64;

    let active_br = if best_responder == 0 {
        trainer.active_oop_combos()
    } else {
        trainer.active_ip_combos()
    };
    let mi = active_br
        .iter()
        .find(|&&(c, _)| c == br_combo)
        .map(|&(_, m)| m)
        .expect("br_combo must be an active combo");

    let active_opp = if best_responder == 0 {
        trainer.active_ip_combos()
    } else {
        trainer.active_oop_combos()
    };

    let oop_payoff = match state.fold_player {
        Some(0) => {
            let loss = -committed_oop;
            let opp_total: f64 = active_opp
                .iter()
                .filter(|&&(_, mj)| mi & mj == 0)
                .map(|&(j, _)| r_opp[j])
                .sum();
            opp_total * loss
        }
        Some(1) => {
            let gain = pot - committed_oop;
            let opp_total: f64 = active_opp
                .iter()
                .filter(|&&(_, mj)| mi & mj == 0)
                .map(|&(j, _)| r_opp[j])
                .sum();
            opp_total * gain
        }
        _ => active_opp
            .iter()
            .filter(|&&(_, mj)| mi & mj == 0)
            .map(|&(j, _)| {
                let w = r_opp[j];
                if w == 0.0 {
                    return 0.0;
                }
                let (oi, ji) = if best_responder == 0 {
                    (br_combo, j)
                } else {
                    (j, br_combo)
                };
                let eq = trainer.pair_equity.get(&(oi, ji)).copied().unwrap_or(0.5);
                w * (eq * pot - committed_oop)
            })
            .sum::<f64>(),
    };

    if best_responder == 0 {
        oop_payoff
    } else {
        -oop_payoff
    }
}

// ─── Tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use game_nlhe::GameConfig;

    fn make_board(cards: &[&str]) -> Vec<Card> {
        cards.iter().map(|s| Card::parse(s).unwrap()).collect()
    }

    fn aa_vs_kk() -> NLHERangeDCFRTrainer {
        NLHERangeDCFRTrainer::new(
            PostflopGame::new(GameConfig::default()),
            Range::parse("AA").unwrap(),
            Range::parse("KK").unwrap(),
            make_board(&["2c", "7d", "8h"]),
        )
    }

    #[test]
    fn trains_without_panic() {
        let mut t = aa_vs_kk();
        t.train(200);
        assert!(!t.nodes_oop.is_empty());
        assert_eq!(t.iteration(), 200);
    }

    #[test]
    fn chunk_calls_continue_iteration_counter() {
        // train(100) を 2 回呼ぶと累積 t は 200 になる
        let mut t = aa_vs_kk();
        t.train(100);
        assert_eq!(t.iteration(), 100);
        t.train(100);
        assert_eq!(t.iteration(), 200);
    }
}
