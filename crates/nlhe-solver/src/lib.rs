//! NLHE ポストフロップ CFR ソルバー。
//!
//! `game-nlhe` (アクション木) と `eval` (equity 計算) を `solver-core` の CFR トレーナーに
//! 接続する。
//!
//! ## 設計
//!
//! 配牌を「チャンスノード」として扱い、全 (OOP combo, IP combo) ペアを列挙して
//! `solver-core::CFRTrainer` の `chance_outcomes` に渡す。
//!
//! - infoset キー: `"<history>|oop:<combo_idx>"` (OOP のノード) /
//!                 `"<history>|ip:<combo_idx>"` (IP のノード)
//! - per-pair equity: 事前に `eval::EquityCalc` で列挙・キャッシュ
//! - payoff: フォールドは即決、ショーダウンはキャッシュ済み equity を参照

use std::collections::HashMap;

use eval::{Card, EquityCalc, Range};
use eval::range::combo_index;
use game_nlhe::{Action, PostflopGame};
use solver_core::{CFRTrainer, Game};

// ─── 内部ユーティリティ ─────────────────────────────────────────────────────

fn cards_conflict(c1a: Card, c1b: Card, c2a: Card, c2b: Card) -> bool {
    c1a.0 == c2a.0 || c1a.0 == c2b.0 || c1b.0 == c2a.0 || c1b.0 == c2b.0
}

/// フロップ固定で combo_a vs combo_b の per-pair equity を完全列挙で計算。
fn pair_equity(c1a: Card, c1b: Card, c2a: Card, c2b: Card, board: &[Card], calc: &EquityCalc) -> f64 {
    let mut ra = Range::empty();
    let mut rb = Range::empty();
    let ia = combo_index(c1a, c1b);
    let ib = combo_index(c2a, c2b);
    ra.combos[ia] = true;
    ra.weights[ia] = 1.0;
    rb.combos[ib] = true;
    rb.weights[ib] = 1.0;
    let result = calc.exact(&ra, &rb, board);
    result.equity_a[ia]
}

fn history_str(history: &[Action]) -> String {
    format!("{:?}", history)
}

// ─── NLHEPostflopGame ──────────────────────────────────────────────────────

/// `solver-core::Game` トレイトを実装した NLHE ポストフロップゲーム。
///
/// チャンスノード = (OOP combo idx, IP combo idx) の全有効ペア。
pub struct NLHEPostflopGame {
    postflop: PostflopGame,
    range_oop: Range,
    range_ip: Range,
    /// pair_equity_cache[(i,j)] = OOP combo i vs IP combo j の equity (0.0〜1.0)
    pair_equity_cache: HashMap<(usize, usize), f64>,
    /// chance_outcomes: (State, 確率) のリスト (合計 1.0)
    pairs: Vec<((usize, usize), f64)>,
}

impl NLHEPostflopGame {
    /// コンストラクタ。ボードブロッカー除去 + per-pair equity の事前計算を行う。
    pub fn new(
        postflop: PostflopGame,
        mut range_oop: Range,
        mut range_ip: Range,
        board: Vec<Card>,
    ) -> Self {
        range_oop.remove_blockers(&board);
        range_ip.remove_blockers(&board);

        let calc = EquityCalc::new();
        let mut cache: HashMap<(usize, usize), f64> = HashMap::new();
        let mut raw: Vec<((usize, usize), f64)> = Vec::new();

        let active_oop: Vec<(usize, Card, Card)> = range_oop.active_combos().collect();
        let active_ip: Vec<(usize, Card, Card)> = range_ip.active_combos().collect();

        for &(i, c1a, c1b) in &active_oop {
            for &(j, c2a, c2b) in &active_ip {
                if cards_conflict(c1a, c1b, c2a, c2b) {
                    continue;
                }
                let eq = *cache
                    .entry((i, j))
                    .or_insert_with(|| pair_equity(c1a, c1b, c2a, c2b, &board, &calc));
                let _ = eq;
                let prob =
                    range_oop.weights[i] as f64 * range_ip.weights[j] as f64;
                raw.push(((i, j), prob));
            }
        }

        // 確率を正規化
        let total: f64 = raw.iter().map(|(_, p)| p).sum();
        let pairs = raw.into_iter().map(|(k, p)| (k, p / total)).collect();

        NLHEPostflopGame {
            postflop,
            range_oop,
            range_ip,
            pair_equity_cache: cache,
            pairs,
        }
    }

    /// OOP の各アクティブ combo について、ノード `history` での平均戦略を返す。
    ///
    /// 戻り値: `(combo_idx, action_probs)` のベクタ。
    pub fn oop_avg_strategy(
        &self,
        history: &[Action],
        trainer: &CFRTrainer<Self>,
    ) -> Vec<(usize, Vec<f64>)> {
        self.range_oop
            .active_combos()
            .filter_map(|(i, _, _)| {
                let key = format!("{}|oop:{}", history_str(history), i);
                trainer.nodes.get(&key).map(|n| (i, n.average_strategy()))
            })
            .collect()
    }

    /// IP の各アクティブ combo について、ノード `history` での平均戦略を返す。
    pub fn ip_avg_strategy(
        &self,
        history: &[Action],
        trainer: &CFRTrainer<Self>,
    ) -> Vec<(usize, Vec<f64>)> {
        self.range_ip
            .active_combos()
            .filter_map(|(j, _, _)| {
                let key = format!("{}|ip:{}", history_str(history), j);
                trainer.nodes.get(&key).map(|n| (n.average_strategy()).into_iter().collect::<Vec<_>>()).map(|s| (j, s))
            })
            .collect()
    }

    /// 有効なチャンスペア数。
    pub fn num_pairs(&self) -> usize {
        self.pairs.len()
    }
}

impl Game for NLHEPostflopGame {
    type State = (usize, usize);
    type Action = Action;

    fn chance_outcomes(&self) -> Vec<(Self::State, f64)> {
        self.pairs.clone()
    }

    fn is_terminal(&self, history: &[Action]) -> bool {
        self.postflop.is_terminal(history)
    }

    fn current_player(&self, history: &[Action]) -> usize {
        self.postflop.current_player(history)
    }

    fn legal_actions(&self, history: &[Action]) -> Vec<Action> {
        self.postflop.legal_actions(history)
    }

    fn payoff(&self, state: &(usize, usize), history: &[Action]) -> f64 {
        let &(combo_oop, combo_ip) = state;
        let eq = self.pair_equity_cache.get(&(combo_oop, combo_ip)).copied();
        self.postflop.payoff_oop(history, eq)
    }

    fn infoset_key(&self, state: &(usize, usize), history: &[Action]) -> String {
        let player = self.postflop.current_player(history);
        let &(combo_oop, combo_ip) = state;
        let h = history_str(history);
        if player == 0 {
            format!("{}|oop:{}", h, combo_oop)
        } else {
            format!("{}|ip:{}", h, combo_ip)
        }
    }
}

// ─── 便利関数 ───────────────────────────────────────────────────────────────

/// 標準的なトレーニング: `iterations` 回 CFR を回し、トレーナーを返す。
pub fn train(game: NLHEPostflopGame, iterations: usize) -> CFRTrainer<NLHEPostflopGame> {
    let mut trainer = CFRTrainer::new(game);
    trainer.train(iterations);
    trainer
}

// ─── Tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use eval::card::Card;
    use game_nlhe::{BetSize, GameConfig};

    fn make_board_3cards(s: &[&str]) -> Vec<Card> {
        s.iter().map(|c| Card::parse(c).unwrap()).collect()
    }

    /// AA vs KK on 2c7d8h — AA が有利なはず
    fn aa_vs_kk_game() -> NLHEPostflopGame {
        let config = GameConfig {
            starting_pot: 10,
            effective_stack: 95,
            ..GameConfig::default()
        };
        let board = make_board_3cards(&["2c", "7d", "8h"]);
        let range_oop = Range::parse("AA").unwrap();
        let range_ip = Range::parse("KK").unwrap();
        NLHEPostflopGame::new(PostflopGame::new(config), range_oop, range_ip, board)
    }

    #[test]
    fn pair_count_aa_vs_kk() {
        let g = aa_vs_kk_game();
        // AA: 6 combos, KK: 6 combos, no shared cards → 36 pairs
        assert_eq!(g.num_pairs(), 36);
    }

    #[test]
    fn chance_probs_sum_to_one() {
        let g = aa_vs_kk_game();
        let total: f64 = g.chance_outcomes().iter().map(|(_, p)| p).sum();
        assert!((total - 1.0).abs() < 1e-9);
    }

    #[test]
    fn aa_equity_vs_kk_is_high() {
        let g = aa_vs_kk_game();
        // AA vs KK on dry board: AA equity should be > 80%
        let eq_values: Vec<f64> = g.pair_equity_cache.values().copied().collect();
        let avg_eq: f64 = eq_values.iter().sum::<f64>() / eq_values.len() as f64;
        assert!(avg_eq > 0.80, "AA equity vs KK should be > 80%, got {:.3}", avg_eq);
    }

    #[test]
    fn payoff_fold_oop() {
        let g = aa_vs_kk_game();
        // OOP AA checks, IP KK bets, OOP folds → OOP loses 0 (committed nothing)
        let h = &[Action::Check, Action::Bet(BetSize::Pot75), Action::Fold];
        let state = (g.pairs[0].0.0, g.pairs[0].0.1); // any valid pair
        let pf = g.payoff(&state, h);
        assert_eq!(pf, 0.0);
    }

    #[test]
    fn payoff_fold_ip() {
        let g = aa_vs_kk_game();
        // OOP AA bets, IP KK folds → OOP wins starting_pot (10)
        let h = &[Action::Bet(BetSize::Pot75), Action::Fold];
        let state = (g.pairs[0].0.0, g.pairs[0].0.1);
        let pf = g.payoff(&state, h);
        // OOP bet 75% of 10 = 8, IP folds → OOP wins pot (18) - committed (8) = 10
        assert!((pf - 10.0).abs() < 1e-9);
    }

    #[test]
    fn cfr_trains_without_panic() {
        let g = aa_vs_kk_game();
        let trainer = train(g, 100);
        // 訓練後にノードが存在する
        assert!(!trainer.nodes.is_empty());
    }

    #[test]
    fn cfr_oop_ev_positive_with_aa() {
        let g = aa_vs_kk_game();
        let trainer = train(g, 500);
        // AA vs KK: OOP (AA) のEVは正のはず
        let ev = trainer.expected_value();
        assert!(ev > 0.0, "AA vs KK on dry board: OOP EV should be positive, got {:.3}", ev);
    }

    #[test]
    fn oop_bets_frequently_with_nuts() {
        let g = aa_vs_kk_game();
        // legal_actions は train に渡す前に取得
        let actions = g.postflop.legal_actions(&[]);
        let trainer = train(g, 1000);
        let strategies = trainer.game.oop_avg_strategy(&[], &trainer);

        // action indices: Check=0, Bet33=1, Bet75=2, AllIn=3 (OOP用)
        let check_idx = actions.iter().position(|&a| a == Action::Check).unwrap();
        let bet_indices: Vec<usize> = actions
            .iter()
            .enumerate()
            .filter(|(_, &a)| matches!(a, Action::Bet(_) | Action::AllIn))
            .map(|(i, _)| i)
            .collect();

        // 全 combo の平均戦略を集計
        let num_combos = strategies.len();
        if num_combos == 0 {
            return; // ノードが存在しない場合はスキップ
        }
        let avg_check: f64 = strategies.iter().map(|(_, s)| s[check_idx]).sum::<f64>() / num_combos as f64;
        let avg_bet: f64 = strategies
            .iter()
            .map(|(_, s)| bet_indices.iter().map(|&bi| s[bi]).sum::<f64>())
            .sum::<f64>()
            / num_combos as f64;

        assert!(
            avg_bet > avg_check,
            "With AA vs KK, OOP should bet more than check. bet={:.3}, check={:.3}",
            avg_bet,
            avg_check
        );
    }
}
