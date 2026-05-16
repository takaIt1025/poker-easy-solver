//! NLHERangeCFRTrainer の収束確認 example。
//!
//! ボード: Td 9d 6h (SRP フロップ) で 5000 反復まで学習し、
//! チェックポイントごとに EV・戦略・変化量を出力する。
//!
//! 使い方:
//! ```
//! cargo run --example convergence -p nlhe-solver --release
//! ```

use eval::{Card, Range};
use game_nlhe::{Action, BetSize, GameConfig, PostflopGame};
use nlhe_solver::range_cfr::NLHERangeCFRTrainer;

/// 全コンボの単純平均戦略 (action_idx → 平均頻度)。
fn aggregate(strats: &[(usize, Vec<f64>)]) -> Vec<f64> {
    if strats.is_empty() {
        return vec![];
    }
    let na = strats[0].1.len();
    let n = strats.len() as f64;
    let mut sums = vec![0.0f64; na];
    for (_, s) in strats {
        for (a, &v) in s.iter().enumerate() {
            sums[a] += v;
        }
    }
    sums.iter().map(|&s| s / n).collect()
}

/// 前後チェックポイント間の最大戦略変化量 (max over combos of max over actions of |s_new - s_old|)。
fn max_strategy_delta(
    prev: &[(usize, Vec<f64>)],
    curr: &[(usize, Vec<f64>)],
) -> f64 {
    if prev.is_empty() || curr.is_empty() {
        return f64::NAN;
    }
    prev.iter()
        .zip(curr.iter())
        .flat_map(|((_, sp), (_, sc))| {
            sp.iter().zip(sc.iter()).map(|(a, b)| (a - b).abs())
        })
        .fold(0.0f64, f64::max)
}

/// アクション名を短い文字列に変換。
fn action_name(a: &Action) -> String {
    match a {
        Action::Check => "Check".to_string(),
        Action::Fold => "Fold".to_string(),
        Action::Call => "Call".to_string(),
        Action::Bet(s) => format!("Bet{:.0}", s.fraction() * 100.0),
        Action::Raise => "Raise".to_string(),
        Action::AllIn => "AllIn".to_string(),
    }
}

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

    let oop_range_str =
        "QQ-22,AQs-A2s,KTs-K9s,QTs-Q9s,JTs,T9s,98s,87s,76s,65s,AQo-ATo,KQo-KJo";
    let ip_range_str = "AA-TT,AKs-ATs,KQs-KJs,QJs,JTs,T9s,98s,87s,AKo-AJo,KQo";

    println!("=== 収束確認: BTN (IP) vs BB (OOP) — ボード Td9d6h ===");
    println!("OOP (BB): {}", oop_range_str);
    println!("IP (BTN): {}", ip_range_str);
    println!();

    // ── トレーナー初期化 ────────────────────────────────────────────────────
    let mut trainer = NLHERangeCFRTrainer::new(
        PostflopGame::new(config),
        Range::parse(oop_range_str).unwrap(),
        Range::parse(ip_range_str).unwrap(),
        board,
    );

    // ── アクション一覧を事前取得 ──────────────────────────────────────────
    let oop_actions_root = trainer.postflop.legal_actions(&[]);
    let ip_actions_after_check = trainer.postflop.legal_actions(&[Action::Check]);

    println!(
        "OOP root actions: {}",
        oop_actions_root
            .iter()
            .map(action_name)
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "IP actions (vs Check): {}",
        ip_actions_after_check
            .iter()
            .map(action_name)
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!();

    // ── チェックポイント設定 ─────────────────────────────────────────────
    let checkpoints = [100usize, 200, 500, 1000, 2000, 5000];
    let convergence_threshold = 0.01f64;

    // ヘッダー行
    println!("{:<10}  {:>8}  {:>50}  {:>50}  {:>10}",
        "iter", "EV(chips)", "OOP root strategy", "IP (vs Check) strategy", "Δstrat");
    println!("{}", "-".repeat(140));

    let mut prev_oop_strats: Option<Vec<(usize, Vec<f64>)>> = None;
    let mut prev_iters = 0usize;
    let mut converged_at: Option<usize> = None;

    for &checkpoint in &checkpoints {
        let additional = checkpoint - prev_iters;
        trainer.train(additional);
        prev_iters = checkpoint;

        let ev = trainer.expected_value();

        // OOP ルートノード戦略
        let oop_strats = trainer.oop_strategy(&[]);
        let oop_agg = aggregate(&oop_strats);

        // IP (OOP Check 後) ノード戦略
        let ip_strats = trainer.ip_strategy(&[Action::Check]);
        let ip_agg = aggregate(&ip_strats);

        // 戦略変化量
        let delta = if let Some(ref prev) = prev_oop_strats {
            max_strategy_delta(prev, &oop_strats)
        } else {
            f64::NAN
        };

        // OOP 戦略文字列
        let oop_str = if oop_agg.is_empty() {
            "(no node)".to_string()
        } else {
            oop_actions_root
                .iter()
                .zip(oop_agg.iter())
                .map(|(a, &f)| format!("{}={:.1}%", action_name(a), f * 100.0))
                .collect::<Vec<_>>()
                .join(" ")
        };

        // IP 戦略文字列
        let ip_str = if ip_agg.is_empty() {
            "(no node)".to_string()
        } else {
            ip_actions_after_check
                .iter()
                .zip(ip_agg.iter())
                .map(|(a, &f)| format!("{}={:.1}%", action_name(a), f * 100.0))
                .collect::<Vec<_>>()
                .join(" ")
        };

        // Δstrat 表示
        let delta_str = if delta.is_nan() {
            "  --  ".to_string()
        } else {
            format!("{:.4}", delta)
        };

        println!(
            "iter={:>5}:  EV={:+.3}  OOP[{}]  IP_vsChk[{}]  Δstrat={}",
            checkpoint, ev, oop_str, ip_str, delta_str
        );

        // 収束判定
        if !delta.is_nan() && delta < convergence_threshold && converged_at.is_none() {
            converged_at = Some(checkpoint);
            println!("  *** 収束: iter={} で Δstrat={:.4} < {:.3} ***",
                checkpoint, delta, convergence_threshold);
        }

        prev_oop_strats = Some(oop_strats);
    }

    println!();
    println!("=== サマリー ===");
    match converged_at {
        Some(n) => println!("収束判定 (Δstrat < {}): {} 反復", convergence_threshold, n),
        None => println!(
            "収束未達 (Δstrat < {} に到達せず、最終 Δstrat を確認してください)",
            convergence_threshold
        ),
    }

    // 最終戦略の詳細表示
    println!();
    println!("=== 最終戦略 (iter={}) ===", checkpoints.last().unwrap());
    let final_oop = trainer.oop_strategy(&[]);
    let final_oop_agg = aggregate(&final_oop);
    println!("OOP ルートノード ({} コンボ):", final_oop.len());
    for (a, &f) in oop_actions_root.iter().zip(final_oop_agg.iter()) {
        let bar = "#".repeat((f * 40.0) as usize);
        println!("  {:>8}: {:5.1}%  |{:<40}|", action_name(a), f * 100.0, bar);
    }

    let final_ip = trainer.ip_strategy(&[Action::Check]);
    let final_ip_agg = aggregate(&final_ip);
    println!();
    println!("IP (vs OOP Check) ({} コンボ):", final_ip.len());
    for (a, &f) in ip_actions_after_check.iter().zip(final_ip_agg.iter()) {
        let bar = "#".repeat((f * 40.0) as usize);
        println!("  {:>8}: {:5.1}%  |{:<40}|", action_name(a), f * 100.0, bar);
    }

    // OOP Bet75 後の IP 戦略も表示
    let ip_actions_after_bet75 =
        trainer.postflop.legal_actions(&[Action::Bet(BetSize::Pot75)]);
    let final_ip_vbet75 = trainer.ip_strategy(&[Action::Bet(BetSize::Pot75)]);
    let final_ip_vbet75_agg = aggregate(&final_ip_vbet75);
    println!();
    println!("IP (vs OOP Bet75%) ({} コンボ):", final_ip_vbet75.len());
    for (a, &f) in ip_actions_after_bet75.iter().zip(final_ip_vbet75_agg.iter()) {
        let bar = "#".repeat((f * 40.0) as usize);
        println!("  {:>8}: {:5.1}%  |{:<40}|", action_name(a), f * 100.0, bar);
    }

    println!();
    println!("=== 完了 ===");
}
