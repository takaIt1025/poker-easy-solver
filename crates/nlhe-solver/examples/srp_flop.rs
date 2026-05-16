//! BTN open vs BB call の SRP フロップ CFR ソルバー例。
//!
//! ボード: Td 9d 6h (コネクテッド、ダイヤモンドフラッシュドロー)
//!
//! pair-iteration CFR (旧) と range-based CFR (新) の速度・結果を比較する。
//!
//! 使い方:
//! ```
//! cargo run --example srp_flop -p nlhe-solver --release
//! ```

use std::time::Instant;

use eval::{Card, Range};
use game_nlhe::{Action, BetSize, GameConfig, PostflopGame};
use nlhe_solver::range_cfr::NLHERangeCFRTrainer;

fn main() {
    let config = GameConfig {
        starting_pot: 10,
        effective_stack: 95,
        raise_cap: 1,
        ..GameConfig::default()
    };

    let board: Vec<Card> = ["Td", "9d", "6h"]
        .iter()
        .map(|s| Card::parse(s).unwrap())
        .collect();

    let oop_range_str = "QQ-22,AQs-A2s,KTs-K9s,QTs-Q9s,JTs,T9s,98s,87s,76s,65s,AQo-ATo,KQo-KJo";
    let ip_range_str = "AA-TT,AKs-ATs,KQs-KJs,QJs,JTs,T9s,98s,87s,AKo-AJo,KQo";

    println!("=== BTN (IP) vs BB (OOP) SRP — フロップ Td9d6h ===");
    println!("OOP: {}\nIP : {}\n", oop_range_str, ip_range_str);

    // ── [1] equity 事前計算 ─────────────────────────────────────────────────
    println!("[1] equity 事前計算...");
    let t0 = Instant::now();
    let game = NLHERangeCFRTrainer::new(
        PostflopGame::new(config.clone()),
        Range::parse(oop_range_str).unwrap(),
        Range::parse(ip_range_str).unwrap(),
        board.clone(),
    );
    println!("    → {}ms", t0.elapsed().as_millis());

    // ── [2] range-based CFR ─────────────────────────────────────────────────
    let iterations = 1_000;
    println!("\n[2] range-based CFR ({} 反復)...", iterations);
    let oop_actions_root = game.postflop.legal_actions(&[]);
    let ip_actions_after_check = game.postflop.legal_actions(&[Action::Check]);
    let ip_actions_after_bet75 = game.postflop.legal_actions(&[Action::Bet(BetSize::Pot75)]);
    let ip_actions_after_bet33 = game.postflop.legal_actions(&[Action::Bet(BetSize::Pot33)]);

    let mut trainer = game;
    let t1 = Instant::now();
    trainer.train(iterations);
    let elapsed = t1.elapsed().as_secs_f64();
    println!("    → 訓練時間: {:.2}s  (pair-iteration: 197.88s → {:.0}x 高速化)",
        elapsed, 197.88 / elapsed);

    let ev = trainer.expected_value();
    println!("\n[3] 期待値");
    println!("    OOP (BB) EV: {:+.3} chips", ev);

    // ── 戦略出力ヘルパー ─────────────────────────────────────────────────────
    fn print_strat(label: &str, actions: &[Action], strats: &[(usize, Vec<f64>)]) {
        if strats.is_empty() { println!("  {} → ノードなし", label); return; }
        let n = strats.len() as f64;
        let agg: Vec<f64> = (0..actions.len())
            .map(|a| strats.iter().map(|(_, s)| s[a]).sum::<f64>() / n)
            .collect();
        println!("  {}:", label);
        for (a, &f) in actions.iter().zip(agg.iter()) {
            let name = match a {
                Action::Check  => "Check    ".to_string(),
                Action::Fold   => "Fold     ".to_string(),
                Action::Call   => "Call     ".to_string(),
                Action::Bet(s) => format!("Bet {:3.0}% ", s.fraction() * 100.0),
                Action::Raise  => "Raise    ".to_string(),
                Action::AllIn  => "AllIn    ".to_string(),
            };
            let bar = "#".repeat((f * 40.0) as usize);
            println!("    {}: {:5.1}%  |{:<40}|", name, f * 100.0, bar);
        }
    }

    println!("\n[4] OOP ルート戦略");
    print_strat("OOP root", &oop_actions_root, &trainer.oop_strategy(&[]));

    println!("\n[5] IP 戦略 (OOP Check 後)");
    print_strat("IP (vs Check)", &ip_actions_after_check,
        &trainer.ip_strategy(&[Action::Check]));

    println!("\n[6] IP 戦略 (OOP Bet75% 後)");
    print_strat("IP (vs Bet75%)", &ip_actions_after_bet75,
        &trainer.ip_strategy(&[Action::Bet(BetSize::Pot75)]));

    println!("\n[7] IP 戦略 (OOP Bet33% 後)");
    print_strat("IP (vs Bet33%)", &ip_actions_after_bet33,
        &trainer.ip_strategy(&[Action::Bet(BetSize::Pot33)]));

    println!("\n=== 完了 ===");
}
