//! BTN open vs BB call の SRP フロップ CFR ソルバー例。
//!
//! ボード: Td 9d 6h (コネクテッド、ダイヤモンドフラッシュドロー)
//!
//! 使い方:
//! ```
//! cargo run --example srp_flop -p nlhe-solver --release
//! ```

use std::time::Instant;

use eval::{Card, Range};
use game_nlhe::{Action, BetSize, GameConfig, PostflopGame};
use nlhe_solver::{NLHEPostflopGame, train};

fn main() {
    // ── ゲーム設定 ─────────────────────────────────────────────────────────
    // BTN 2.5x open (5BB), BB call → pot ≈ 10.5 BB, stacks ≈ 95 BB
    // 整数近似: pot=10, stack=95
    let config = GameConfig {
        starting_pot: 10,
        effective_stack: 95,
        raise_cap: 1,
        ..GameConfig::default()
    };

    // ── ボード ─────────────────────────────────────────────────────────────
    let board: Vec<Card> = ["Td", "9d", "6h"]
        .iter()
        .map(|s| Card::parse(s).unwrap())
        .collect();

    println!("=== BTN (IP) vs BB (OOP) SRP — フロップ {} ===", "Td9d6h");
    println!("ポット: {}, 実効スタック: {}", config.starting_pot, config.effective_stack);

    // ── レンジ定義 ─────────────────────────────────────────────────────────
    // BB (OOP) 3bet コール相当の想定レンジ (SRP BB calling range vs BTN 2.5x)
    let oop_range_str = "QQ-22,AQs-A2s,KTs-K9s,QTs-Q9s,JTs,T9s,98s,87s,76s,65s,AQo-ATo,KQo-KJo";
    // BTN (IP) 2.5x オープンレンジ (簡略版)
    let ip_range_str = "AA-TT,AKs-ATs,KQs-KJs,QJs,JTs,T9s,98s,87s,AKo-AJo,KQo";

    let range_oop = Range::parse(oop_range_str).unwrap();
    let range_ip = Range::parse(ip_range_str).unwrap();

    println!("\nOOP (BB) レンジ: {}", oop_range_str);
    println!("IP  (BTN) レンジ: {}", ip_range_str);

    // ── ゲーム構築 ─────────────────────────────────────────────────────────
    println!("\n[1] equity 事前計算中...");
    let t0 = Instant::now();
    let game = NLHEPostflopGame::new(
        PostflopGame::new(config),
        range_oop,
        range_ip,
        board,
    );
    println!(
        "    → ペア数: {}, 計算時間: {:.2}s",
        game.num_pairs(),
        t0.elapsed().as_secs_f64()
    );

    // アクション一覧を train 前に取得
    let oop_actions = game.postflop.legal_actions(&[]);
    let ip_actions_after_oop_check = game.postflop.legal_actions(&[Action::Check]);

    // ── CFR トレーニング ────────────────────────────────────────────────────
    let iterations = 1_000;
    println!("\n[2] CFR トレーニング ({} 反復)...", iterations);
    let t1 = Instant::now();
    let trainer = train(game, iterations);
    println!("    → 訓練時間: {:.2}s", t1.elapsed().as_secs_f64());
    println!("    → ノード数: {}", trainer.nodes.len());

    // ── 期待値 ─────────────────────────────────────────────────────────────
    println!("\n[3] 期待値");
    let ev_oop = trainer.expected_value();
    println!("    OOP (BB)  EV: {:+.3} chips", ev_oop);
    println!(
        "    IP  (BTN) EV: {:+.3} chips  (定和ゲームのため概算)",
        -(ev_oop - trainer.game.postflop.config.starting_pot as f64 / 2.0)
    );

    // ── OOP ルート戦略 ──────────────────────────────────────────────────────
    println!("\n[4] OOP ルートノード戦略 (全 combo 単純平均)");
    let oop_root_strategies = trainer.game.oop_avg_strategy(&[], &trainer);
    let agg = NLHEPostflopGame::aggregate_strategy(&oop_root_strategies);
    print_action_freq(&oop_actions, &agg, "  OOP root");

    // ── IP ルート戦略 (OOP Check 後) ───────────────────────────────────────
    println!("\n[5] IP ルートノード戦略 (OOP Check 後、全 combo 単純平均)");
    let ip_after_check = trainer.game.ip_avg_strategy(&[Action::Check], &trainer);
    if ip_after_check.is_empty() {
        println!("  → ノードなし (OOP が常にベットしている可能性)");
    } else {
        let agg_ip = NLHEPostflopGame::aggregate_strategy(&ip_after_check);
        print_action_freq(&ip_actions_after_oop_check, &agg_ip, "  IP (after check)");
    }

    // ── OOP ベット後 IP 戦略 ────────────────────────────────────────────────
    println!("\n[6] IP 戦略 (OOP Bet75% 後)");
    let h_bet75 = &[Action::Bet(BetSize::Pot75)];
    let ip_actions_after_bet = trainer.game.postflop.legal_actions(h_bet75);
    let ip_after_bet75 = trainer.game.ip_avg_strategy(h_bet75, &trainer);
    if ip_after_bet75.is_empty() {
        println!("  → ノードなし");
    } else {
        let agg = NLHEPostflopGame::aggregate_strategy(&ip_after_bet75);
        print_action_freq(&ip_actions_after_bet, &agg, "  IP (vs OOP Bet75%)");
    }

    // ── OOP Bet33% 後 IP 戦略 ─────────────────────────────────────────────
    println!("\n[7] IP 戦略 (OOP Bet33% 後)");
    let h_bet33 = &[Action::Bet(BetSize::Pot33)];
    let ip_actions_after_bet33 = trainer.game.postflop.legal_actions(h_bet33);
    let ip_after_bet33 = trainer.game.ip_avg_strategy(h_bet33, &trainer);
    if ip_after_bet33.is_empty() {
        println!("  → ノードなし");
    } else {
        let agg = NLHEPostflopGame::aggregate_strategy(&ip_after_bet33);
        print_action_freq(&ip_actions_after_bet33, &agg, "  IP (vs OOP Bet33%)");
    }

    println!("\n=== 完了 ===");
}

fn print_action_freq(actions: &[Action], freqs: &[f64], label: &str) {
    println!("  {}", label);
    for (a, &f) in actions.iter().zip(freqs.iter()) {
        let label = match a {
            Action::Check => "Check     ".to_string(),
            Action::Fold => "Fold      ".to_string(),
            Action::Call => "Call      ".to_string(),
            Action::Bet(s) => format!("Bet {:3.0}%  ", s.fraction() * 100.0),
            Action::Raise => "Raise     ".to_string(),
            Action::AllIn => "AllIn     ".to_string(),
        };
        let bar_len = (f * 40.0) as usize;
        let bar = "#".repeat(bar_len);
        println!("    {}: {:5.1}%  |{:<40}|", label, f * 100.0, bar);
    }
}
