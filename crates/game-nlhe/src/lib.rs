//! NLHE ポストフロップ単一ストリートのゲーム木。
//!
//! ヘッズアップ・ノーリミット・ホールデムのフロップ 1 ストリートを対象とする。
//! OOP (player 0) が先行し、IP (player 1) が後行する。
//!
//! ## アクション
//!
//! - `Check`    : ベットなし、次プレイヤーへ
//! - `Bet(size)`: ポット比ベット (33% / 75% / 150%)
//! - `Raise`    : 直前ベット額の 2.5 倍にコミット
//! - `AllIn`    : 残スタック全額コミット (ベット・レイズ・コール兼用)
//! - `Call`     : 直前ベットに合わせる → ターミナル
//! - `Fold`     : 放棄 → ターミナル
//!
//! ## 用語
//!
//! - OOP (out of position): ポストフロップで先行するプレイヤー (player 0)
//! - IP  (in position)    : ポストフロップで後行するプレイヤー (player 1)
//! - committed            : 当ストリートに投入済みのチップ合計

// ─── BetSize ───────────────────────────────────────────────────────────────

/// ポットに対するベットサイズ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BetSize {
    /// 33% of pot
    Pot33,
    /// 75% of pot
    Pot75,
    /// 150% of pot (IP のみ推奨)
    Pot150,
}

impl BetSize {
    pub fn fraction(self) -> f64 {
        match self {
            BetSize::Pot33 => 0.33,
            BetSize::Pot75 => 0.75,
            BetSize::Pot150 => 1.50,
        }
    }

    /// ポット `pot` に対するベット額 (四捨五入)。
    pub fn to_amount(self, pot: i32) -> i32 {
        (pot as f64 * self.fraction()).round() as i32
    }
}

// ─── Action ────────────────────────────────────────────────────────────────

/// NLHE ポストフロップのアクション。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Fold,
    Check,
    Call,
    Bet(BetSize),
    /// 直前ベット額の 2.5 倍を合計コミット額として設定するレイズ。
    Raise,
    /// 残スタック全額コミット。ベット / レイズ / コールを兼ねる。
    AllIn,
}

// ─── GameConfig ────────────────────────────────────────────────────────────

/// ストリート開始時のゲーム設定。
#[derive(Debug, Clone)]
pub struct GameConfig {
    /// ストリート開始時のポット (チップ単位)
    pub starting_pot: i32,
    /// 実効スタック (両者共通、チップ単位)
    pub effective_stack: i32,
    /// 1 ストリートあたりのレイズ上限 (デフォルト 1 = ベット→レイズまで)
    pub raise_cap: u32,
    /// IP が使用できるベットサイズ
    pub ip_bet_sizes: Vec<BetSize>,
    /// OOP が使用できるベットサイズ
    pub oop_bet_sizes: Vec<BetSize>,
}

impl Default for GameConfig {
    fn default() -> Self {
        GameConfig {
            starting_pot: 10,
            effective_stack: 95,
            raise_cap: 1,
            ip_bet_sizes: vec![BetSize::Pot33, BetSize::Pot75, BetSize::Pot150],
            oop_bet_sizes: vec![BetSize::Pot33, BetSize::Pot75, BetSize::Pot150],
        }
    }
}

// ─── GameState ─────────────────────────────────────────────────────────────

/// ヒストリから計算されるゲーム状態。
#[derive(Debug, Clone)]
pub struct GameState {
    /// ストリート開始ポット + 両者コミット合計
    pub pot: i32,
    /// 各プレイヤーが当ストリートにコミットした合計 (0=OOP, 1=IP)
    pub committed: [i32; 2],
    /// 現在のプレイヤーがコールするために追加する必要があるチップ
    pub facing_bet: i32,
    /// 直前の攻撃的アクション (Bet/Raise/AllIn) でコミットした合計額 (Raise 計算用)
    pub last_bet_amount: i32,
    /// 当ストリートに発生した Raise 回数
    pub num_raises: u32,
    /// 次に行動するプレイヤー番号 (0=OOP, 1=IP)
    pub current_player: usize,
    /// ターミナルノードか
    pub is_terminal: bool,
    /// フォールドしたプレイヤー (フォールドによるターミナルの場合)
    pub fold_player: Option<usize>,
}

// ─── PostflopGame ──────────────────────────────────────────────────────────

/// NLHE ポストフロップ単一ストリートのゲーム木。
pub struct PostflopGame {
    pub config: GameConfig,
}

impl PostflopGame {
    pub fn new(config: GameConfig) -> Self {
        PostflopGame { config }
    }

    /// ヒストリからゲーム状態を計算する。
    ///
    /// ヒストリは合法なアクション列であることを前提とする。
    pub fn compute_state(&self, history: &[Action]) -> GameState {
        let cfg = &self.config;
        let mut committed = [0i32; 2];
        let mut current_player = 0usize; // OOP 先行
        let mut num_raises = 0u32;
        let mut last_bet_amount = 0i32;
        let mut is_terminal = false;
        let mut fold_player = None;
        let mut prev_was_check = false;

        for &action in history {
            let total_pot = cfg.starting_pot + committed[0] + committed[1];
            let opp = 1 - current_player;
            let facing = (committed[opp] - committed[current_player]).max(0);
            let stack = cfg.effective_stack - committed[current_player];

            match action {
                Action::Fold => {
                    is_terminal = true;
                    fold_player = Some(current_player);
                    prev_was_check = false;
                }
                Action::Check => {
                    if prev_was_check {
                        // 両者チェック → ターミナル
                        is_terminal = true;
                    }
                    prev_was_check = true;
                }
                Action::Call => {
                    let call = facing.min(stack);
                    committed[current_player] += call;
                    is_terminal = true;
                    prev_was_check = false;
                }
                Action::Bet(size) => {
                    let amount = size.to_amount(total_pot).max(1).min(stack);
                    committed[current_player] += amount;
                    last_bet_amount = committed[current_player];
                    prev_was_check = false;
                }
                Action::Raise => {
                    // 直前ベット額の 2.5 倍を合計コミット額として設定
                    let new_total = (last_bet_amount as f64 * 2.5).round() as i32;
                    let new_total = new_total.min(cfg.effective_stack);
                    committed[current_player] = new_total;
                    last_bet_amount = new_total;
                    num_raises += 1;
                    prev_was_check = false;
                }
                Action::AllIn => {
                    let opp_committed = committed[opp];
                    committed[current_player] = cfg.effective_stack;
                    last_bet_amount = cfg.effective_stack;
                    prev_was_check = false;
                    // AllIn が相手のコミット額以下ならコール扱い → ターミナル
                    if cfg.effective_stack <= opp_committed {
                        is_terminal = true;
                    } else {
                        // ベット / レイズ: Raise としてカウント (facing_bet があった場合)
                        if facing > 0 {
                            num_raises += 1;
                        }
                    }
                }
            }

            if !is_terminal {
                current_player = 1 - current_player;
            }
        }

        let total_pot = cfg.starting_pot + committed[0] + committed[1];
        let facing = (committed[1 - current_player] - committed[current_player]).max(0);

        GameState {
            pot: total_pot,
            committed,
            facing_bet: facing,
            last_bet_amount,
            num_raises,
            current_player,
            is_terminal,
            fold_player,
        }
    }

    /// 現在の合法アクションを返す。
    pub fn legal_actions(&self, history: &[Action]) -> Vec<Action> {
        let cfg = &self.config;
        let state = self.compute_state(history);

        if state.is_terminal {
            return vec![];
        }

        let player = state.current_player;
        let stack = cfg.effective_stack - state.committed[player];
        let is_ip = player == 1;
        let mut actions = Vec::new();

        if state.facing_bet == 0 {
            // ─── ベットなし: Check または Bet ───────────────────────────────
            actions.push(Action::Check);

            let bet_sizes: &[BetSize] = if is_ip { &cfg.ip_bet_sizes } else { &cfg.oop_bet_sizes };
            let mut allin_added = false;

            for &size in bet_sizes {
                let amount = size.to_amount(state.pot);
                if amount >= stack {
                    // ベット額がスタック以上 → AllIn に統合
                    if !allin_added {
                        actions.push(Action::AllIn);
                        allin_added = true;
                    }
                } else {
                    actions.push(Action::Bet(size));
                }
            }

            if !allin_added && stack > 0 {
                actions.push(Action::AllIn);
            }
        } else {
            // ─── ベットあり: Fold / Call / Raise(省略可) ────────────────────
            actions.push(Action::Fold);

            if state.facing_bet >= stack {
                // コール額がスタック以上 → AllIn のみ (コール相当)
                actions.push(Action::AllIn);
            } else {
                actions.push(Action::Call);

                if state.num_raises < cfg.raise_cap {
                    let raise_total = (state.last_bet_amount as f64 * 2.5).round() as i32;
                    if raise_total >= cfg.effective_stack {
                        // レイズするとオールイン
                        actions.push(Action::AllIn);
                    } else {
                        actions.push(Action::Raise);
                        // オールインは常に追加 (超過ベット)
                        actions.push(Action::AllIn);
                    }
                } else {
                    // レイズ上限到達: オールインのみ追加
                    actions.push(Action::AllIn);
                }
            }
        }

        actions
    }

    /// 現在のプレイヤー番号 (0=OOP, 1=IP)。
    pub fn current_player(&self, history: &[Action]) -> usize {
        self.compute_state(history).current_player
    }

    /// ターミナルノードか判定。
    pub fn is_terminal(&self, history: &[Action]) -> bool {
        self.compute_state(history).is_terminal
    }

    /// OOP (player 0) 視点の利得。
    ///
    /// `oop_equity`: ショーダウン時の OOP の勝率 (0.0〜1.0)。フォールドの場合は `None` でよい。
    pub fn payoff_oop(&self, history: &[Action], oop_equity: Option<f64>) -> f64 {
        let state = self.compute_state(history);
        assert!(state.is_terminal, "payoff called on non-terminal node");

        match state.fold_player {
            Some(0) => {
                // OOP フォールド: OOP はコミット額を失う
                -(state.committed[0] as f64)
            }
            Some(1) => {
                // IP フォールド: OOP は総ポットを獲得
                (state.pot - state.committed[0]) as f64
            }
            _ => {
                // ショーダウン
                let eq = oop_equity.unwrap_or(0.5);
                eq * state.pot as f64 - state.committed[0] as f64
            }
        }
    }
}

// ─── NLHEGame trait ────────────────────────────────────────────────────────

/// NLHE ゲーム木の抽象インターフェイス (CFR 統合用)。
pub trait NLHEGame: Send + Sync {
    fn legal_actions(&self, history: &[Action]) -> Vec<Action>;
    fn current_player(&self, history: &[Action]) -> usize;
    fn is_terminal(&self, history: &[Action]) -> bool;
}

impl NLHEGame for PostflopGame {
    fn legal_actions(&self, history: &[Action]) -> Vec<Action> {
        PostflopGame::legal_actions(self, history)
    }

    fn current_player(&self, history: &[Action]) -> usize {
        PostflopGame::current_player(self, history)
    }

    fn is_terminal(&self, history: &[Action]) -> bool {
        PostflopGame::is_terminal(self, history)
    }
}

// ─── Tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn default_game() -> PostflopGame {
        PostflopGame::new(GameConfig::default())
    }

    // ── ターミナル判定 ────────────────────────────────────────────────────

    #[test]
    fn empty_history_is_not_terminal() {
        let g = default_game();
        assert!(!g.is_terminal(&[]));
        assert_eq!(g.current_player(&[]), 0); // OOP 先行
    }

    #[test]
    fn check_check_is_terminal() {
        let g = default_game();
        assert!(!g.is_terminal(&[Action::Check]));
        assert!(g.is_terminal(&[Action::Check, Action::Check]));
    }

    #[test]
    fn bet_fold_is_terminal() {
        let g = default_game();
        let h = &[Action::Bet(BetSize::Pot33), Action::Fold];
        assert!(g.is_terminal(h));
    }

    #[test]
    fn bet_call_is_terminal() {
        let g = default_game();
        let h = &[Action::Bet(BetSize::Pot33), Action::Call];
        assert!(g.is_terminal(h));
    }

    #[test]
    fn bet_raise_call_is_terminal() {
        let g = default_game();
        let h = &[Action::Bet(BetSize::Pot75), Action::Raise, Action::Call];
        assert!(g.is_terminal(h));
    }

    #[test]
    fn allin_allin_is_terminal() {
        let g = default_game();
        let h = &[Action::AllIn, Action::AllIn];
        assert!(g.is_terminal(h));
    }

    // ── ポット計算 ────────────────────────────────────────────────────────

    #[test]
    fn pot_after_check_check() {
        let g = default_game();
        let s = g.compute_state(&[Action::Check, Action::Check]);
        // チェックチェックはチップ移動なし
        assert_eq!(s.pot, 10);
        assert_eq!(s.committed, [0, 0]);
    }

    #[test]
    fn pot_after_oop_bet33() {
        let g = default_game();
        // OOP が 33% ベット: 10 × 0.33 = 3.3 → 3
        let s = g.compute_state(&[Action::Bet(BetSize::Pot33)]);
        assert_eq!(s.committed[0], 3);
        assert_eq!(s.pot, 13);
        assert_eq!(s.facing_bet, 3);
        assert_eq!(s.current_player, 1); // IP のターン
    }

    #[test]
    fn pot_after_oop_bet75() {
        let g = default_game();
        // OOP が 75% ベット: 10 × 0.75 = 7.5 → 8
        let s = g.compute_state(&[Action::Bet(BetSize::Pot75)]);
        assert_eq!(s.committed[0], 8);
        assert_eq!(s.pot, 18);
        assert_eq!(s.facing_bet, 8);
    }

    #[test]
    fn pot_after_bet_call() {
        let g = default_game();
        let h = &[Action::Bet(BetSize::Pot33), Action::Call];
        let s = g.compute_state(h);
        // OOP bet 3, IP call 3
        assert_eq!(s.committed, [3, 3]);
        assert_eq!(s.pot, 16);
        assert!(s.is_terminal);
    }

    #[test]
    fn pot_after_bet_raise_call() {
        let g = default_game();
        // OOP bet 33%=3, IP raise 2.5×3=7.5→8, OOP call (8-3=5)
        let h = &[Action::Bet(BetSize::Pot33), Action::Raise, Action::Call];
        let s = g.compute_state(h);
        assert_eq!(s.committed[0], 8); // OOP: 3 (bet) + 5 (call) = 8
        assert_eq!(s.committed[1], 8); // IP: 8 (raise total)
        assert_eq!(s.pot, 26);         // 10 + 8 + 8
        assert!(s.is_terminal);
    }

    #[test]
    fn pot_after_check_bet_call() {
        let g = default_game();
        // OOP check, IP bet 75%=8 (pot=10), OOP call 8
        let h = &[Action::Check, Action::Bet(BetSize::Pot75), Action::Call];
        let s = g.compute_state(h);
        assert_eq!(s.committed[0], 8); // OOP call
        assert_eq!(s.committed[1], 8); // IP bet
        assert_eq!(s.pot, 26);
    }

    // ── 合法アクション ────────────────────────────────────────────────────

    #[test]
    fn legal_actions_initial_oop() {
        let g = default_game();
        let actions = g.legal_actions(&[]);
        // OOP: Check, Bet33, Bet75, Bet150, AllIn
        assert!(actions.contains(&Action::Check));
        assert!(actions.contains(&Action::Bet(BetSize::Pot33)));
        assert!(actions.contains(&Action::Bet(BetSize::Pot75)));
        assert!(actions.contains(&Action::Bet(BetSize::Pot150))); // デフォルト設定に追加
        assert!(actions.contains(&Action::AllIn));
        assert!(!actions.contains(&Action::Fold));
        assert!(!actions.contains(&Action::Call));
    }

    #[test]
    fn legal_actions_after_oop_check_ip_turn() {
        let g = default_game();
        let actions = g.legal_actions(&[Action::Check]);
        // IP: Check, Bet33, Bet75, Bet150, AllIn
        assert!(actions.contains(&Action::Check));
        assert!(actions.contains(&Action::Bet(BetSize::Pot33)));
        assert!(actions.contains(&Action::Bet(BetSize::Pot75)));
        assert!(actions.contains(&Action::Bet(BetSize::Pot150))); // IP は 150% あり
        assert!(actions.contains(&Action::AllIn));
    }

    #[test]
    fn legal_actions_facing_bet() {
        let g = default_game();
        // OOP がベット後、IP のターン
        let actions = g.legal_actions(&[Action::Bet(BetSize::Pot33)]);
        assert!(actions.contains(&Action::Fold));
        assert!(actions.contains(&Action::Call));
        assert!(actions.contains(&Action::Raise));
        assert!(actions.contains(&Action::AllIn));
        assert!(!actions.contains(&Action::Check));
    }

    #[test]
    fn legal_actions_after_raise_no_reraise() {
        let g = default_game(); // raise_cap = 1
        // OOP bet, IP raise → OOP のターン、レイズ上限到達
        let h = &[Action::Bet(BetSize::Pot33), Action::Raise];
        let actions = g.legal_actions(h);
        assert!(actions.contains(&Action::Fold));
        assert!(actions.contains(&Action::Call));
        assert!(actions.contains(&Action::AllIn));
        assert!(!actions.contains(&Action::Raise)); // 再レイズ不可
    }

    #[test]
    fn legal_actions_empty_after_terminal() {
        let g = default_game();
        let h = &[Action::Check, Action::Check];
        assert!(g.legal_actions(h).is_empty());
    }

    // ── 利得計算 ──────────────────────────────────────────────────────────

    #[test]
    fn payoff_ip_folds_to_oop_bet() {
        let g = default_game();
        // OOP bet 3, IP fold → OOP は pot (13) を獲得 → 利得 = 13 - 3 = 10
        let h = &[Action::Bet(BetSize::Pot33), Action::Fold];
        let payoff = g.payoff_oop(h, None);
        assert_eq!(payoff, 10.0);
    }

    #[test]
    fn payoff_oop_folds_to_ip_bet() {
        let g = default_game();
        // OOP check, IP bet, OOP fold → OOP は committed[0]=0 を失う → 利得 = 0
        let h = &[Action::Check, Action::Bet(BetSize::Pot75), Action::Fold];
        let payoff = g.payoff_oop(h, None);
        assert_eq!(payoff, 0.0); // OOP はチェックのみで何もコミットしていない
    }

    #[test]
    fn payoff_showdown_equity_half() {
        let g = default_game();
        // Check-Check: ポット=10、equity=0.5 → 利得 = 0.5×10 - 0 = 5
        let h = &[Action::Check, Action::Check];
        let payoff = g.payoff_oop(h, Some(0.5));
        assert!((payoff - 5.0).abs() < 1e-9);
    }

    #[test]
    fn payoff_showdown_oop_wins() {
        let g = default_game();
        // OOP bet 3, IP call 3: ポット=16、OOP equity=1.0 → 利得 = 16 - 3 = 13
        let h = &[Action::Bet(BetSize::Pot33), Action::Call];
        let payoff = g.payoff_oop(h, Some(1.0));
        assert!((payoff - 13.0).abs() < 1e-9);
    }

    #[test]
    fn payoff_showdown_oop_loses() {
        let g = default_game();
        // OOP bet 3, IP call 3: ポット=16、OOP equity=0.0 → 利得 = -3
        let h = &[Action::Bet(BetSize::Pot33), Action::Call];
        let payoff = g.payoff_oop(h, Some(0.0));
        assert!((payoff - (-3.0)).abs() < 1e-9);
    }

    // ── AllIn シナリオ ────────────────────────────────────────────────────

    #[test]
    fn allin_allin_pot() {
        let g = default_game(); // effective_stack = 95
        let h = &[Action::AllIn, Action::AllIn];
        let s = g.compute_state(h);
        assert_eq!(s.committed, [95, 95]);
        assert_eq!(s.pot, 10 + 95 + 95); // 200
        assert!(s.is_terminal);
    }

    #[test]
    fn allin_fold_payoff() {
        let g = default_game();
        // OOP AllIn, IP fold → OOP は pot を獲得 → 利得 = pot - committed[0]
        let h = &[Action::AllIn, Action::Fold];
        let s = g.compute_state(h);
        let payoff = g.payoff_oop(h, None);
        // pot = 10 + 95 = 105, committed[0] = 95 → 利得 = 10
        assert_eq!(payoff, (s.pot - s.committed[0]) as f64);
        assert_eq!(payoff, 10.0);
    }

    // ── raise_cap > 1 のシナリオ ──────────────────────────────────────────

    #[test]
    fn raise_cap_2_allows_reraise() {
        let g = PostflopGame::new(GameConfig {
            raise_cap: 2,
            ..GameConfig::default()
        });
        // OOP bet, IP raise, OOP の番 → raise_cap=2 なので Raise が合法
        let h = &[Action::Bet(BetSize::Pot33), Action::Raise];
        let actions = g.legal_actions(h);
        assert!(actions.contains(&Action::Raise));
    }

    // ── プレイヤー交替 ────────────────────────────────────────────────────

    #[test]
    fn player_alternates_correctly() {
        let g = default_game();
        assert_eq!(g.current_player(&[]), 0); // OOP
        assert_eq!(g.current_player(&[Action::Check]), 1); // IP
        assert_eq!(g.current_player(&[Action::Bet(BetSize::Pot33)]), 1); // IP
        // OOP bet, IP raise → OOP のターン
        assert_eq!(
            g.current_player(&[Action::Bet(BetSize::Pot33), Action::Raise]),
            0
        );
    }
}
