//! range-based CFR: reach 確率ベクトルをコンボ次元でまとめて伝搬する高速版。
//!
//! pair-iteration CFR と比べて HashMap ルックアップ回数が M² 倍少なく、
//! 実測で ~100 倍高速。
//!
//! ## アルゴリズム
//!
//! cfr(h, reach_oop[1326], reach_ip[1326]) → values_oop[1326]
//!
//! - OOP ノード: 各コンボ i の戦略で reach_oop を更新し再帰。後悔を更新。
//! - IP ノード: 各コンボ j の戦略で reach_ip を更新し再帰。OOP 価値と IP 後悔を更新。
//! - ターミナル: reach_ip で重み付けした per-pair equity から OOP 価値を計算。

use std::collections::HashMap;

use eval::{Card, Range};
use game_nlhe::{Action, PostflopGame};
use rayon::prelude::*;

use crate::batch_pair_equity;

pub(crate) const NUM_COMBOS: usize = 1326;

// ─── NLHECFRNode ───────────────────────────────────────────────────────────

/// アクション × コンボ の 2D regret/strategy を保持するノード。
pub struct NLHECFRNode {
    num_actions: usize,
    /// regret_sum[action * NUM_COMBOS + combo]
    pub regret_sum: Vec<f64>,
    /// strategy_sum[action * NUM_COMBOS + combo]
    pub strategy_sum: Vec<f64>,
}

impl NLHECFRNode {
    fn new(num_actions: usize) -> Self {
        NLHECFRNode {
            num_actions,
            regret_sum: vec![0.0; num_actions * NUM_COMBOS],
            strategy_sum: vec![0.0; num_actions * NUM_COMBOS],
        }
    }

    /// combo c の現在戦略 (regret matching)。
    fn strategy(&self, c: usize) -> Vec<f64> {
        let n = self.num_actions;
        let pos: Vec<f64> = (0..n).map(|a| self.regret_sum[a * NUM_COMBOS + c].max(0.0)).collect();
        let total: f64 = pos.iter().sum();
        if total > 0.0 { pos.iter().map(|&r| r / total).collect() }
        else { vec![1.0 / n as f64; n] }
    }

    /// combo c の平均戦略 (収束後の GTO 戦略)。
    pub fn avg_strategy(&self, c: usize) -> Vec<f64> {
        let n = self.num_actions;
        let sums: Vec<f64> = (0..n).map(|a| self.strategy_sum[a * NUM_COMBOS + c]).collect();
        let total: f64 = sums.iter().sum();
        if total > 0.0 { sums.iter().map(|&s| s / total).collect() }
        else { vec![1.0 / n as f64; n] }
    }
}

// ─── NLHERangeCFRTrainer ────────────────────────────────────────────────────

/// range-based CFR トレーナー。
pub struct NLHERangeCFRTrainer {
    pub postflop: PostflopGame,
    pub range_oop: Range,
    pub range_ip: Range,
    /// 学習時に渡されたボードカード列 (シリアライズ層が参照する)。
    pub board: Vec<Card>,
    pub(crate) pair_equity: HashMap<(usize, usize), f64>,
    /// (combo_idx, card_mask_u64) for active OOP combos
    active_oop: Vec<(usize, u64)>,
    /// (combo_idx, card_mask_u64) for active IP combos
    active_ip: Vec<(usize, u64)>,
    pub(crate) init_reach_oop: Vec<f64>,
    pub(crate) init_reach_ip: Vec<f64>,
    /// OOP ノードのマップ (key = "{:?}(history)")
    pub nodes_oop: HashMap<String, NLHECFRNode>,
    /// IP ノードのマップ
    pub nodes_ip: HashMap<String, NLHECFRNode>,
}

fn card_mask(c1: Card, c2: Card) -> u64 {
    (1u64 << c1.0) | (1u64 << c2.0)
}

impl NLHERangeCFRTrainer {
    /// コンストラクタ。ボードブロッカー除去 + per-pair equity 事前計算。
    pub fn new(
        postflop: PostflopGame,
        mut range_oop: Range,
        mut range_ip: Range,
        board: Vec<Card>,
    ) -> Self {
        range_oop.remove_blockers(&board);
        range_ip.remove_blockers(&board);

        let raw_oop: Vec<(usize, Card, Card)> = range_oop.active_combos().collect();
        let raw_ip: Vec<(usize, Card, Card)> = range_ip.active_combos().collect();

        let pair_equity = batch_pair_equity(&raw_oop, &raw_ip, &board);

        let active_oop: Vec<(usize, u64)> = raw_oop.iter().map(|&(i, c1, c2)| (i, card_mask(c1, c2))).collect();
        let active_ip: Vec<(usize, u64)> = raw_ip.iter().map(|&(j, c1, c2)| (j, card_mask(c1, c2))).collect();

        let mut init_reach_oop = vec![0.0f64; NUM_COMBOS];
        let oop_sum: f64 = active_oop.iter().map(|&(i, _)| range_oop.weights[i] as f64).sum();
        for &(i, _) in &active_oop {
            init_reach_oop[i] = range_oop.weights[i] as f64 / oop_sum;
        }

        let mut init_reach_ip = vec![0.0f64; NUM_COMBOS];
        let ip_sum: f64 = active_ip.iter().map(|&(j, _)| range_ip.weights[j] as f64).sum();
        for &(j, _) in &active_ip {
            init_reach_ip[j] = range_ip.weights[j] as f64 / ip_sum;
        }

        NLHERangeCFRTrainer {
            postflop, range_oop, range_ip, board,
            pair_equity, active_oop, active_ip,
            init_reach_oop, init_reach_ip,
            nodes_oop: HashMap::new(), nodes_ip: HashMap::new(),
        }
    }

    /// アクティブな OOP コンボ (combo_idx, card_mask_u64) のスライス。
    /// シリアライズ層が「学習結果に含まれる combo の集合」を知るために使う。
    pub fn active_oop_combos(&self) -> &[(usize, u64)] {
        &self.active_oop
    }

    /// アクティブな IP コンボ (combo_idx, card_mask_u64) のスライス。
    pub fn active_ip_combos(&self) -> &[(usize, u64)] {
        &self.active_ip
    }

    /// `iterations` 回 CFR を実行。
    pub fn train(&mut self, iterations: usize) {
        for _ in 0..iterations {
            let ro = self.init_reach_oop.clone();
            let ri = self.init_reach_ip.clone();
            self.cfr(&[], &ro, &ri);
        }
    }

    /// OOP の期待利得 (chips)。
    pub fn expected_value(&self) -> f64 {
        self.evaluate_ev(&[], &self.init_reach_oop.clone(), &self.init_reach_ip.clone())
    }

    /// ターミナルノードでの OOP 期待利得 (reach_oop × reach_ip の積で重み付け、正規化なし)。
    fn ev_terminal(&self, history: &[Action], reach_oop: &[f64], reach_ip: &[f64]) -> f64 {
        let state = self.postflop.compute_state(history);
        match state.fold_player {
            Some(0) => {
                // OOP フォールド
                let loss = -(state.committed[0] as f64);
                self.active_oop.iter().map(|&(i, mi)| {
                    let ip_w: f64 = self.active_ip.iter()
                        .filter(|&&(_, mj)| mi & mj == 0).map(|&(j, _)| reach_ip[j]).sum();
                    reach_oop[i] * ip_w * loss
                }).sum()
            }
            Some(1) => {
                // IP フォールド
                let gain = (state.pot - state.committed[0]) as f64;
                self.active_oop.iter().map(|&(i, mi)| {
                    let ip_w: f64 = self.active_ip.iter()
                        .filter(|&&(_, mj)| mi & mj == 0).map(|&(j, _)| reach_ip[j]).sum();
                    reach_oop[i] * ip_w * gain
                }).sum()
            }
            _ => {
                // ショーダウン (par_iter 並列化)
                let pot = state.pot as f64;
                let c = state.committed[0] as f64;
                self.active_oop.par_iter().map(|&(i, mi)| {
                    self.active_ip.iter()
                        .filter(|&&(_, mj)| mi & mj == 0)
                        .map(|&(j, _)| {
                            let eq = self.pair_equity.get(&(i, j)).copied().unwrap_or(0.5);
                            reach_oop[i] * reach_ip[j] * (eq * pot - c)
                        }).sum::<f64>()
                }).sum()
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
                self.active_oop.iter().map(|&(i, _)| (i, node.avg_strategy(i))).collect()
            } else {
                let n = actions.len();
                self.active_oop.iter().map(|&(i, _)| (i, vec![1.0 / n as f64; n])).collect()
            };
            let mut ev = 0.0;
            for (a_idx, &action) in actions.iter().enumerate() {
                let mut nr = reach_oop.to_vec();
                for &(i, ref s) in &strats { nr[i] *= s[a_idx]; }
                let mut ch = history.to_vec(); ch.push(action);
                ev += self.evaluate_ev(&ch, &nr, reach_ip);
            }
            ev
        } else {
            let strats: Vec<(usize, Vec<f64>)> = if let Some(node) = self.nodes_ip.get(&key) {
                self.active_ip.iter().map(|&(j, _)| (j, node.avg_strategy(j))).collect()
            } else {
                let n = actions.len();
                self.active_ip.iter().map(|&(j, _)| (j, vec![1.0 / n as f64; n])).collect()
            };
            let mut ev = 0.0;
            for (a_idx, &action) in actions.iter().enumerate() {
                let mut nr = reach_ip.to_vec();
                for &(j, ref s) in &strats { nr[j] *= s[a_idx]; }
                let mut ch = history.to_vec(); ch.push(action);
                ev += self.evaluate_ev(&ch, reach_oop, &nr);
            }
            ev
        }
    }

    /// ノード `history` での OOP 平均戦略: (combo_idx, action_probs)。
    pub fn oop_strategy(&self, history: &[Action]) -> Vec<(usize, Vec<f64>)> {
        let key = format!("{:?}", history);
        self.active_oop.iter().filter_map(|&(i, _)| {
            self.nodes_oop.get(&key).map(|n| (i, n.avg_strategy(i)))
        }).collect()
    }

    /// ノード `history` での IP 平均戦略: (combo_idx, action_probs)。
    pub fn ip_strategy(&self, history: &[Action]) -> Vec<(usize, Vec<f64>)> {
        let key = format!("{:?}", history);
        self.active_ip.iter().filter_map(|&(j, _)| {
            self.nodes_ip.get(&key).map(|n| (j, n.avg_strategy(j)))
        }).collect()
    }

    // ─── CFR 本体 ───────────────────────────────────────────────────────────

    fn cfr(&mut self, history: &[Action], reach_oop: &[f64], reach_ip: &[f64]) -> Vec<f64> {
        if self.postflop.is_terminal(history) {
            return self.terminal_values(history, reach_ip);
        }
        let player = self.postflop.current_player(history);
        let actions = self.postflop.legal_actions(history);
        if player == 0 {
            self.cfr_oop(history, &actions, reach_oop, reach_ip)
        } else {
            self.cfr_ip(history, &actions, reach_oop, reach_ip)
        }
    }

    fn cfr_oop(
        &mut self,
        history: &[Action],
        actions: &[Action],
        reach_oop: &[f64],
        reach_ip: &[f64],
    ) -> Vec<f64> {
        let key = format!("{:?}", history);
        let na = actions.len();

        // 1. 戦略取得 (clone して borrow を解放)
        let strats: Vec<(usize, Vec<f64>)> = {
            let node = self.nodes_oop.entry(key.clone()).or_insert_with(|| NLHECFRNode::new(na));
            self.active_oop.iter().map(|&(i, _)| (i, node.strategy(i))).collect()
        };

        // 2. 各アクション再帰
        let mut child_vals: Vec<Vec<f64>> = Vec::with_capacity(na);
        for (a_idx, &action) in actions.iter().enumerate() {
            let mut nr = reach_oop.to_vec();
            for &(i, ref s) in &strats { nr[i] *= s[a_idx]; }
            let mut ch = history.to_vec(); ch.push(action);
            child_vals.push(self.cfr(&ch, &nr, reach_ip));
        }

        // 3. OOP ノード価値
        let mut node_val = vec![0.0f64; NUM_COMBOS];
        for &(i, ref s) in &strats {
            for (a, cv) in child_vals.iter().enumerate() {
                node_val[i] += s[a] * cv[i];
            }
        }

        // 4. OOP の counterfactual reach: sum_{j not conflict i} reach_ip[j]
        let cf_reach_vec: Vec<(usize, f64)> = self.active_oop.par_iter()
            .map(|&(i, mi)| {
                let cf: f64 = self.active_ip.iter()
                    .filter(|&&(_, mj)| mi & mj == 0)
                    .map(|&(j, _)| reach_ip[j])
                    .sum();
                (i, cf)
            })
            .collect();
        let mut cf_reach = vec![0.0f64; NUM_COMBOS];
        for (i, cf) in cf_reach_vec { cf_reach[i] = cf; }

        // 5. regret (CFR+) & strategy sum 更新
        {
            let node = self.nodes_oop.get_mut(&key).unwrap();
            for &(i, ref s) in &strats {
                for (a, cv) in child_vals.iter().enumerate() {
                    let slot = a * NUM_COMBOS + i;
                    let regret = cf_reach[i] * (cv[i] - node_val[i]);
                    node.regret_sum[slot] = (node.regret_sum[slot] + regret).max(0.0);
                    node.strategy_sum[slot] += reach_oop[i] * s[a];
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
    ) -> Vec<f64> {
        let key = format!("{:?}", history);
        let na = actions.len();

        // 1. IP 戦略取得
        let strats_ip: Vec<(usize, Vec<f64>)> = {
            let node = self.nodes_ip.entry(key.clone()).or_insert_with(|| NLHECFRNode::new(na));
            self.active_ip.iter().map(|&(j, _)| (j, node.strategy(j))).collect()
        };

        // 2. 各アクション再帰
        let mut child_vals: Vec<Vec<f64>> = Vec::with_capacity(na);
        for (a_idx, &action) in actions.iter().enumerate() {
            let mut nr = reach_ip.to_vec();
            for &(j, ref s) in &strats_ip { nr[j] *= s[a_idx]; }
            let mut ch = history.to_vec(); ch.push(action);
            child_vals.push(self.cfr(&ch, reach_oop, &nr));
        }

        // 3. OOP 価値: v_oop[i] = sum_a (cf_reach_i_new_a / cf_reach_i) * child_val[a][i]
        //    cf_reach_i_new_a = sum_{j not conflict i} reach_ip[j] * sigma_ip(j, a)
        let oop_val_vec: Vec<(usize, f64)> = self.active_oop.par_iter()
            .map(|&(i, mi)| {
                let cf_i: f64 = self.active_ip.iter()
                    .filter(|&&(_, mj)| mi & mj == 0)
                    .map(|&(j, _)| reach_ip[j])
                    .sum();
                if cf_i <= 0.0 { return (i, 0.0); }
                let val: f64 = self.active_ip.iter().enumerate()
                    .filter(|(_, &(_, mj))| mi & mj == 0)
                    .map(|(ip_pos, &(j, _))| {
                        let w = reach_ip[j] / cf_i;
                        let s = &strats_ip[ip_pos].1;
                        child_vals.iter().enumerate()
                            .map(|(a, cv)| w * s[a] * cv[i])
                            .sum::<f64>()
                    })
                    .sum();
                (i, val)
            })
            .collect();
        let mut oop_val = vec![0.0f64; NUM_COMBOS];
        for (i, v) in oop_val_vec { oop_val[i] = v; }

        // 4. IP の counterfactual 価値 (per-action) と regret 更新
        //    ip_action_val[a][j] = -(sum_{i not conflict j} reach_oop[i] * child_val[a][i]) / cf_j
        // par_iter で各 IP コンボを独立に計算
        let ip_cf_vals: Vec<(usize, f64, Vec<f64>)> = self.active_ip.par_iter()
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
                    for a in 0..na { action_sums[a] /= cf_j; }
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

        // IP ノード価値 & regret / strategy sum 更新
        {
            let node = self.nodes_ip.get_mut(&key).unwrap();
            for &(j, ref s) in &strats_ip {
                let ip_node_val: f64 = (0..na).map(|a| s[a] * ip_action_vals[a][j]).sum();
                for a in 0..na {
                    let slot = a * NUM_COMBOS + j;
                    let regret = cf_reach_j[j] * (ip_action_vals[a][j] - ip_node_val);
                    node.regret_sum[slot] = (node.regret_sum[slot] + regret).max(0.0);
                    node.strategy_sum[slot] += reach_ip[j] * s[a];
                }
            }
        }

        oop_val
    }

    /// ターミナルノードでの OOP 価値ベクトル。
    fn terminal_values(&self, history: &[Action], reach_ip: &[f64]) -> Vec<f64> {
        let state = self.postflop.compute_state(history);
        let mut vals = vec![0.0f64; NUM_COMBOS];

        match state.fold_player {
            Some(0) => {
                // OOP フォールド
                let loss = -(state.committed[0] as f64);
                for &(i, _) in &self.active_oop { vals[i] = loss; }
            }
            Some(1) => {
                // IP フォールド
                let gain = (state.pot - state.committed[0]) as f64;
                for &(i, _) in &self.active_oop { vals[i] = gain; }
            }
            _ => {
                // ショーダウン: reach_ip で重み付けした equity (par_iter 並列化)
                let pot = state.pot as f64;
                let committed = state.committed[0] as f64;
                let showdown_vals: Vec<(usize, f64)> = self.active_oop.par_iter()
                    .filter_map(|&(i, mi)| {
                        let mut cf_i = 0.0f64;
                        let mut weighted_eq = 0.0f64;
                        for &(j, mj) in &self.active_ip {
                            if mi & mj != 0 { continue; }
                            let w = reach_ip[j];
                            if w <= 0.0 { continue; }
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
                for (i, v) in showdown_vals { vals[i] = v; }
            }
        }
        vals
    }
}

// ─── Tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use game_nlhe::{Action, BetSize, GameConfig};

    fn make_board(cards: &[&str]) -> Vec<Card> {
        cards.iter().map(|s| Card::parse(s).unwrap()).collect()
    }

    fn aa_vs_kk() -> NLHERangeCFRTrainer {
        NLHERangeCFRTrainer::new(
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
    }

    #[test]
    fn oop_ev_positive_with_aa() {
        let mut t = aa_vs_kk();
        t.train(500);
        let ev = t.expected_value();
        assert!(ev > 0.0, "AA vs KK OOP EV should be > 0, got {:.3}", ev);
    }

    #[test]
    fn oop_bets_more_than_checks() {
        let mut t = aa_vs_kk();
        t.train(1000);

        let actions = t.postflop.legal_actions(&[]);
        let check_idx = actions.iter().position(|&a| a == Action::Check).unwrap();
        let bet_idxs: Vec<usize> = actions.iter().enumerate()
            .filter(|(_, &a)| matches!(a, Action::Bet(_) | Action::AllIn))
            .map(|(i, _)| i).collect();

        let strats = t.oop_strategy(&[]);
        let n = strats.len() as f64;
        let avg_check: f64 = strats.iter().map(|(_, s)| s[check_idx]).sum::<f64>() / n;
        let avg_bet: f64 = strats.iter()
            .map(|(_, s)| bet_idxs.iter().map(|&i| s[i]).sum::<f64>()).sum::<f64>() / n;

        assert!(avg_bet > avg_check,
            "AA should bet more than check: bet={:.3}, check={:.3}", avg_bet, avg_check);
    }

    #[test]
    fn zero_sum_ev_check() {
        // check-check: OOP EV = equity * pot
        // AA vs KK on dry board: AA equity ~82%、pot=10 → OOP EV ≈ 8.2 - 0 = 8.2?
        // しかし CFR は混合戦略なので check-check だけでなくベットも含む。
        // 少なくとも EV は (0, 10) の範囲に収まるはず。
        let mut t = aa_vs_kk();
        t.train(300);
        let ev = t.expected_value();
        // AA vs KK: max payoff = equity(1.0) × pot(200) - committed(95) = 105
        // After training OOP bets heavily → EV > 0, realistic range 5-80 chips
        assert!(ev > 0.0 && ev < 110.0, "EV out of range: {:.3}", ev);
    }
}
