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
//! - infoset キー: `"<history>|oop:<combo_idx>"` / `"<history>|ip:<combo_idx>"`
//! - per-pair equity: バッチ runout 列挙で一括事前計算 (大レンジでも実用速度)
//! - payoff: フォールドは即決、ショーダウンはキャッシュ済み equity を参照

use std::collections::HashMap;

use eval::{Card, Range, evaluate_7card};
use rayon::prelude::*;

pub mod range_cfr;
pub mod range_dcfr;
pub mod exploitability;
use game_nlhe::{Action, PostflopGame};
use solver_core::{CFRTrainer, Game};

// ─── バッチ equity 計算 ─────────────────────────────────────────────────────

/// 残りデッキから `n` 枚の組合せを列挙し、`f` を呼び出す。
fn enumerate_combos(deck: &[Card], n: usize, depth: usize, start: usize, buf: &mut [Card], f: &mut impl FnMut(&[Card])) {
    if depth == n {
        f(buf);
        return;
    }
    for i in start..deck.len() {
        buf[depth] = deck[i];
        enumerate_combos(deck, n, depth + 1, i + 1, buf, f);
    }
}

/// ボード固定で全 OOP × IP ペアの equity を一括計算する。
///
/// 各ランアウトにつき全アクティブ combo のハンド強度を 1 回計算し、
/// ペア比較を行う。O(runouts × M_oop × M_ip) で per-pair 呼び出しより大幅に速い。
pub fn batch_pair_equity(
    active_oop: &[(usize, Card, Card)],
    active_ip: &[(usize, Card, Card)],
    board: &[Card],
) -> HashMap<(usize, usize), f64> {
    let board_mask: u64 = board.iter().fold(0u64, |m, c| m | (1u64 << c.0));
    let remaining: Vec<Card> = (0u8..52).map(Card).filter(|c| board_mask & (1u64 << c.0) == 0).collect();
    let runouts_needed = 5 - board.len();

    if runouts_needed == 0 {
        // ボードが 5 枚確定: ランアウトなし、直接比較
        let full_board: [Card; 5] = board.try_into().expect("board must be 5 cards");
        let full_mask = board_mask;

        let oop_s: Vec<(usize, u64, u32)> = active_oop.iter()
            .filter(|(_, c1, c2)| full_mask & ((1u64 << c1.0) | (1u64 << c2.0)) == 0)
            .map(|(idx, c1, c2)| {
                let mask = (1u64 << c1.0) | (1u64 << c2.0);
                let s = evaluate_7card(&[*c1, *c2, full_board[0], full_board[1], full_board[2], full_board[3], full_board[4]]);
                (*idx, mask, s)
            }).collect();

        let ip_s: Vec<(usize, u64, u32)> = active_ip.iter()
            .filter(|(_, c1, c2)| full_mask & ((1u64 << c1.0) | (1u64 << c2.0)) == 0)
            .map(|(idx, c1, c2)| {
                let mask = (1u64 << c1.0) | (1u64 << c2.0);
                let s = evaluate_7card(&[*c1, *c2, full_board[0], full_board[1], full_board[2], full_board[3], full_board[4]]);
                (*idx, mask, s)
            }).collect();

        let mut wins: HashMap<(usize, usize), f64> = HashMap::new();
        let mut counts: HashMap<(usize, usize), u64> = HashMap::new();
        for &(i, ma, sa) in &oop_s {
            for &(j, mb, sb) in &ip_s {
                if ma & mb != 0 { continue; }
                *counts.entry((i, j)).or_insert(0) += 1;
                let w = wins.entry((i, j)).or_insert(0.0);
                if sa > sb { *w += 1.0; } else if sa == sb { *w += 0.5; }
            }
        }
        wins.into_iter()
            .filter_map(|(k, w)| counts.get(&k).map(|&c| (k, w / c as f64)))
            .collect()
    } else {
        // ランアウトを事前収集してから par_iter で並列処理
        let mut all_runouts: Vec<Vec<Card>> = Vec::new();
        let mut runout_buf = vec![Card(0u8); runouts_needed];
        enumerate_combos(&remaining, runouts_needed, 0, 0, &mut runout_buf, &mut |runout| {
            all_runouts.push(runout.to_vec());
        });

        // 各ランアウトを並列処理し、局所的な (wins, counts) を返す
        let local_results: Vec<HashMap<(usize, usize), (f64, u64)>> = all_runouts
            .par_iter()
            .map(|runout| {
                let runout_mask: u64 = runout.iter().fold(0u64, |m, c| m | (1u64 << c.0));
                let full_mask = board_mask | runout_mask;

                let mut full_board = [Card(0u8); 5];
                for (k, &c) in board.iter().enumerate() { full_board[k] = c; }
                for (k, &c) in runout.iter().enumerate() { full_board[board.len() + k] = c; }

                let oop_s: Vec<(usize, u64, u32)> = active_oop.iter()
                    .filter(|(_, c1, c2)| full_mask & ((1u64 << c1.0) | (1u64 << c2.0)) == 0)
                    .map(|(idx, c1, c2)| {
                        let mask = (1u64 << c1.0) | (1u64 << c2.0);
                        let s = evaluate_7card(&[*c1, *c2, full_board[0], full_board[1], full_board[2], full_board[3], full_board[4]]);
                        (*idx, mask, s)
                    }).collect();

                let ip_s: Vec<(usize, u64, u32)> = active_ip.iter()
                    .filter(|(_, c1, c2)| full_mask & ((1u64 << c1.0) | (1u64 << c2.0)) == 0)
                    .map(|(idx, c1, c2)| {
                        let mask = (1u64 << c1.0) | (1u64 << c2.0);
                        let s = evaluate_7card(&[*c1, *c2, full_board[0], full_board[1], full_board[2], full_board[3], full_board[4]]);
                        (*idx, mask, s)
                    }).collect();

                let mut local: HashMap<(usize, usize), (f64, u64)> = HashMap::new();
                for &(i, ma, sa) in &oop_s {
                    for &(j, mb, sb) in &ip_s {
                        if ma & mb != 0 { continue; }
                        let e = local.entry((i, j)).or_insert((0.0, 0));
                        e.1 += 1;
                        if sa > sb { e.0 += 1.0; } else if sa == sb { e.0 += 0.5; }
                    }
                }
                local
            })
            .collect();

        // 結果をマージ
        let mut wins: HashMap<(usize, usize), f64> = HashMap::new();
        let mut counts: HashMap<(usize, usize), u64> = HashMap::new();
        for local in local_results {
            for ((i, j), (w, c)) in local {
                *wins.entry((i, j)).or_insert(0.0) += w;
                *counts.entry((i, j)).or_insert(0) += c;
            }
        }
        wins.into_iter()
            .filter_map(|(k, w)| counts.get(&k).map(|&c| (k, w / c as f64)))
            .collect()
    }
}

// ─── NLHEPostflopGame ──────────────────────────────────────────────────────

fn history_str(history: &[Action]) -> String {
    format!("{:?}", history)
}

/// `solver-core::Game` トレイトを実装した NLHE ポストフロップゲーム。
///
/// チャンスノード = (OOP combo idx, IP combo idx) の全有効ペア。
pub struct NLHEPostflopGame {
    pub postflop: PostflopGame,
    pub range_oop: Range,
    pub range_ip: Range,
    pair_equity_cache: HashMap<(usize, usize), f64>,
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

        let active_oop: Vec<(usize, Card, Card)> = range_oop.active_combos().collect();
        let active_ip: Vec<(usize, Card, Card)> = range_ip.active_combos().collect();

        // バッチ計算でペアエクイティを一括取得
        let pair_equity_cache = batch_pair_equity(&active_oop, &active_ip, &board);

        // チャンス確率を列挙・正規化
        let mut raw: Vec<((usize, usize), f64)> = Vec::new();
        for &(i, _, _) in &active_oop {
            for &(j, _, _) in &active_ip {
                if pair_equity_cache.contains_key(&(i, j)) {
                    let prob = range_oop.weights[i] as f64 * range_ip.weights[j] as f64;
                    raw.push(((i, j), prob));
                }
            }
        }
        let total: f64 = raw.iter().map(|(_, p)| p).sum();
        let pairs = raw.into_iter().map(|(k, p)| (k, p / total)).collect();

        NLHEPostflopGame {
            postflop,
            range_oop,
            range_ip,
            pair_equity_cache,
            pairs,
        }
    }

    /// 有効なチャンスペア数。
    pub fn num_pairs(&self) -> usize {
        self.pairs.len()
    }

    /// OOP の各アクティブ combo について、ノード `history` での平均戦略を返す。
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
                trainer.nodes.get(&key).map(|n| (j, n.average_strategy()))
            })
            .collect()
    }

    /// 平均戦略をアクション別頻度に集計する (全 combo の単純平均)。
    pub fn aggregate_strategy(strategies: &[(usize, Vec<f64>)]) -> Vec<f64> {
        if strategies.is_empty() {
            return vec![];
        }
        let n_actions = strategies[0].1.len();
        let mut sums = vec![0.0f64; n_actions];
        for (_, s) in strategies {
            for (a, &v) in s.iter().enumerate() {
                sums[a] += v;
            }
        }
        let n = strategies.len() as f64;
        sums.iter().map(|&v| v / n).collect()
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
    use game_nlhe::{BetSize, GameConfig};

    fn make_board(s: &[&str]) -> Vec<Card> {
        s.iter().map(|c| Card::parse(c).unwrap()).collect()
    }

    fn aa_vs_kk_game() -> NLHEPostflopGame {
        let config = GameConfig::default();
        let board = make_board(&["2c", "7d", "8h"]);
        NLHEPostflopGame::new(
            PostflopGame::new(config),
            Range::parse("AA").unwrap(),
            Range::parse("KK").unwrap(),
            board,
        )
    }

    #[test]
    fn pair_count_aa_vs_kk() {
        let g = aa_vs_kk_game();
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
        let avg_eq: f64 =
            g.pair_equity_cache.values().sum::<f64>() / g.pair_equity_cache.len() as f64;
        assert!(avg_eq > 0.80, "AA equity vs KK: {:.3}", avg_eq);
    }

    #[test]
    fn payoff_fold_oop() {
        let g = aa_vs_kk_game();
        let h = &[Action::Check, Action::Bet(BetSize::Pot75), Action::Fold];
        let state = g.pairs[0].0;
        assert_eq!(g.payoff(&state, h), 0.0);
    }

    #[test]
    fn payoff_fold_ip() {
        let g = aa_vs_kk_game();
        let h = &[Action::Bet(BetSize::Pot75), Action::Fold];
        let state = g.pairs[0].0;
        // OOP bet 75% of 10 = 8, pot = 18, IP folds → payoff = 18 - 8 = 10
        assert!((g.payoff(&state, h) - 10.0).abs() < 1e-9);
    }

    #[test]
    fn cfr_trains_without_panic() {
        let trainer = train(aa_vs_kk_game(), 100);
        assert!(!trainer.nodes.is_empty());
    }

    #[test]
    fn cfr_oop_ev_positive_with_aa() {
        let trainer = train(aa_vs_kk_game(), 500);
        let ev = trainer.expected_value();
        assert!(ev > 0.0, "AA vs KK: OOP EV = {:.3}", ev);
    }

    #[test]
    fn oop_bets_frequently_with_nuts() {
        let g = aa_vs_kk_game();
        let actions = g.postflop.legal_actions(&[]);
        let trainer = train(g, 1000);

        let check_idx = actions.iter().position(|&a| a == Action::Check).unwrap();
        let bet_indices: Vec<usize> = actions
            .iter()
            .enumerate()
            .filter(|(_, &a)| matches!(a, Action::Bet(_) | Action::AllIn))
            .map(|(i, _)| i)
            .collect();

        let strategies = trainer.game.oop_avg_strategy(&[], &trainer);
        let n = strategies.len() as f64;
        let avg_check: f64 = strategies.iter().map(|(_, s)| s[check_idx]).sum::<f64>() / n;
        let avg_bet: f64 = strategies
            .iter()
            .map(|(_, s)| bet_indices.iter().map(|&bi| s[bi]).sum::<f64>())
            .sum::<f64>()
            / n;

        assert!(avg_bet > avg_check, "AA should bet > check. bet={:.3}, check={:.3}", avg_bet, avg_check);
    }
}
