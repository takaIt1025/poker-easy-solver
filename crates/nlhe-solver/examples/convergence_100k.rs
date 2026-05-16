//! 10 万反復の収束実験。
//!
//! 既存 `convergence.rs` (5000 反復) を 100k まで拡張。
//! チェックポイントごとに EV / 戦略 / Δstrat を出力し、
//! 最終結果を artifacts/convergence_100k.txt に保存する。
//!
//! 使い方:
//! ```
//! cargo run --example convergence_100k -p nlhe-solver --release
//! ```

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use eval::{Card, Range};
use game_nlhe::{Action, BetSize, GameConfig, PostflopGame};
use nlhe_solver::range_cfr::NLHERangeCFRTrainer;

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

fn max_strategy_delta(
    prev: &[(usize, Vec<f64>)],
    curr: &[(usize, Vec<f64>)],
) -> f64 {
    if prev.is_empty() || curr.is_empty() {
        return f64::NAN;
    }
    prev.iter()
        .zip(curr.iter())
        .flat_map(|((_, sp), (_, sc))| sp.iter().zip(sc.iter()).map(|(a, b)| (a - b).abs()))
        .fold(0.0f64, f64::max)
}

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

    let header = format!(
        "=== 10万反復収束実験: BTN (IP) vs BB (OOP) — ボード Td9d6h ===\nOOP (BB): {}\nIP (BTN): {}\n",
        oop_range_str, ip_range_str
    );
    println!("{}", header);

    let mut trainer = NLHERangeCFRTrainer::new(
        PostflopGame::new(config),
        Range::parse(oop_range_str).unwrap(),
        Range::parse(ip_range_str).unwrap(),
        board,
    );

    let oop_actions_root = trainer.postflop.legal_actions(&[]);
    let ip_actions_after_check = trainer.postflop.legal_actions(&[Action::Check]);
    let ip_actions_after_bet75 =
        trainer.postflop.legal_actions(&[Action::Bet(BetSize::Pot75)]);

    // 100k までのチェックポイント (時間計測のためログ密度は対数的に)
    let checkpoints: Vec<usize> = vec![
        100, 200, 500, 1000, 2000, 5000, 10_000, 20_000, 50_000, 100_000,
    ];

    let mut log_lines: Vec<String> = Vec::new();
    log_lines.push(header.clone());
    log_lines.push(format!(
        "OOP root actions: {}",
        oop_actions_root
            .iter()
            .map(action_name)
            .collect::<Vec<_>>()
            .join(", ")
    ));
    log_lines.push(format!(
        "IP actions (vs Check): {}",
        ip_actions_after_check
            .iter()
            .map(action_name)
            .collect::<Vec<_>>()
            .join(", ")
    ));
    log_lines.push(String::new());
    log_lines.push(format!(
        "{:<10}  {:>10}  {:>10}  {:>10}",
        "iter", "EV(chips)", "Δstrat", "elapsed(s)"
    ));

    let mut prev_oop_strats: Option<Vec<(usize, Vec<f64>)>> = None;
    let mut prev_iters = 0usize;

    let start = Instant::now();

    for &checkpoint in &checkpoints {
        let additional = checkpoint - prev_iters;
        trainer.train(additional);
        prev_iters = checkpoint;

        let ev = trainer.expected_value();
        let oop_strats = trainer.oop_strategy(&[]);
        let oop_agg = aggregate(&oop_strats);

        let delta = if let Some(ref prev) = prev_oop_strats {
            max_strategy_delta(prev, &oop_strats)
        } else {
            f64::NAN
        };

        let elapsed = start.elapsed().as_secs_f64();
        let delta_str = if delta.is_nan() {
            "  --  ".to_string()
        } else {
            format!("{:.4}", delta)
        };
        let line = format!(
            "iter={:>6}: EV={:+.3}  Δstrat={}  elapsed={:.1}s  OOP=[{}]",
            checkpoint,
            ev,
            delta_str,
            elapsed,
            oop_actions_root
                .iter()
                .zip(oop_agg.iter())
                .map(|(a, &f)| format!("{}={:.1}%", action_name(a), f * 100.0))
                .collect::<Vec<_>>()
                .join(" ")
        );
        println!("{}", line);
        log_lines.push(line);

        prev_oop_strats = Some(oop_strats);
    }

    // 最終戦略の詳細
    log_lines.push(String::new());
    log_lines.push(format!("=== 最終戦略 (iter=100000) ==="));
    let final_oop = trainer.oop_strategy(&[]);
    let final_oop_agg = aggregate(&final_oop);
    log_lines.push(format!("OOP ルート ({} コンボ):", final_oop.len()));
    for (a, &f) in oop_actions_root.iter().zip(final_oop_agg.iter()) {
        log_lines.push(format!("  {:>8}: {:5.2}%", action_name(a), f * 100.0));
    }

    let final_ip = trainer.ip_strategy(&[Action::Check]);
    let final_ip_agg = aggregate(&final_ip);
    log_lines.push(String::new());
    log_lines.push(format!("IP (vs OOP Check) ({} コンボ):", final_ip.len()));
    for (a, &f) in ip_actions_after_check.iter().zip(final_ip_agg.iter()) {
        log_lines.push(format!("  {:>8}: {:5.2}%", action_name(a), f * 100.0));
    }

    let final_ip_vbet75 = trainer.ip_strategy(&[Action::Bet(BetSize::Pot75)]);
    let final_ip_vbet75_agg = aggregate(&final_ip_vbet75);
    log_lines.push(String::new());
    log_lines.push(format!("IP (vs OOP Bet75%) ({} コンボ):", final_ip_vbet75.len()));
    for (a, &f) in ip_actions_after_bet75.iter().zip(final_ip_vbet75_agg.iter()) {
        log_lines.push(format!("  {:>8}: {:5.2}%", action_name(a), f * 100.0));
    }

    let total_elapsed = start.elapsed().as_secs_f64();
    log_lines.push(String::new());
    log_lines.push(format!("総実行時間: {:.1} 秒", total_elapsed));
    println!("\n総実行時間: {:.1} 秒", total_elapsed);

    // artifacts に保存
    let mut out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    out_path.push("../../artifacts/convergence_100k.txt");
    let canonical = out_path.canonicalize().unwrap_or(out_path.clone());
    let mut f = File::create(&canonical).unwrap_or_else(|_| File::create(&out_path).unwrap());
    f.write_all(log_lines.join("\n").as_bytes()).unwrap();
    println!("結果を保存: {}", canonical.display());
}
