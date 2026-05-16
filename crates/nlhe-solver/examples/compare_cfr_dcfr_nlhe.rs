//! NLHE フロップ単一スポット (Td9d6h, raise_cap=1) で CFR+ と DCFR の収束を比較する。
//!
//! - 両トレーナーを 1000 反復まで学習
//! - チェックポイント (100, 200, 500, 1000) で exploitability を計算
//! - 結果を `artifacts/compare_nlhe_dcfr.csv` に書き出し、標準出力に表で表示
//!
//! 使い方:
//! ```
//! cargo run --example compare_cfr_dcfr_nlhe -p nlhe-solver --release
//! ```

use std::fs::File;
use std::io::Write;
use std::time::Instant;

use eval::{Card, Range};
use game_nlhe::{GameConfig, PostflopGame};
use nlhe_solver::exploitability::exploitability as exploitability_cfr;
use nlhe_solver::range_cfr::NLHERangeCFRTrainer;
use nlhe_solver::range_dcfr::{exploitability as exploitability_dcfr, NLHERangeDCFRTrainer};

fn make_board(cards: &[&str]) -> Vec<Card> {
    cards.iter().map(|s| Card::parse(s).unwrap()).collect()
}

fn main() {
    let config = GameConfig {
        starting_pot: 10,
        effective_stack: 95,
        raise_cap: 1,
        ..GameConfig::default()
    };
    let board = make_board(&["Td", "9d", "6h"]);

    // convergence.rs と同じデフォルトレンジ
    let oop_range_str =
        "QQ-22,AQs-A2s,KTs-K9s,QTs-Q9s,JTs,T9s,98s,87s,76s,65s,AQo-ATo,KQo-KJo";
    let ip_range_str = "AA-TT,AKs-ATs,KQs-KJs,QJs,JTs,T9s,98s,87s,AKo-AJo,KQo";

    println!("=== CFR+ vs DCFR 比較 — ボード Td9d6h, raise_cap=1 ===");
    println!("OOP: {}", oop_range_str);
    println!("IP : {}", ip_range_str);
    println!();

    // ── トレーナー初期化 ────────────────────────────────────────────────────
    let mut cfr_trainer = NLHERangeCFRTrainer::new(
        PostflopGame::new(config.clone()),
        Range::parse(oop_range_str).unwrap(),
        Range::parse(ip_range_str).unwrap(),
        board.clone(),
    );
    // log 35 で Leduc 最良だった (α=1.5, β=1, γ=2)
    let mut dcfr_trainer = NLHERangeDCFRTrainer::with_params(
        PostflopGame::new(config.clone()),
        Range::parse(oop_range_str).unwrap(),
        Range::parse(ip_range_str).unwrap(),
        board.clone(),
        1.5,
        1.0,
        2.0,
    );

    let checkpoints = [100usize, 200, 500, 1000];

    // CSV 出力先
    let csv_path = "artifacts/compare_nlhe_dcfr.csv";
    let mut csv = File::create(csv_path).expect("artifacts/ ディレクトリが存在しません");
    writeln!(csv, "algorithm,iter,exploitability,elapsed_sec").unwrap();

    // ── CFR+ 走査 ──────────────────────────────────────────────────────────
    println!("[CFR+] training...");
    let mut cfr_results: Vec<(usize, f64, f64)> = Vec::new();
    let mut prev = 0usize;
    let start = Instant::now();
    for &cp in &checkpoints {
        let add = cp - prev;
        cfr_trainer.train(add);
        prev = cp;
        let elapsed = start.elapsed().as_secs_f64();
        let expl = exploitability_cfr(&cfr_trainer);
        println!("  iter={:>5}  expl={:>10.5}  elapsed={:>7.2}s", cp, expl, elapsed);
        cfr_results.push((cp, expl, elapsed));
        writeln!(csv, "cfr_plus,{},{:.6},{:.3}", cp, expl, elapsed).unwrap();
    }

    // ── DCFR 走査 ──────────────────────────────────────────────────────────
    println!();
    println!("[DCFR (α=1.5, β=1, γ=2)] training...");
    let mut dcfr_results: Vec<(usize, f64, f64)> = Vec::new();
    let mut prev = 0usize;
    let start = Instant::now();
    for &cp in &checkpoints {
        let add = cp - prev;
        dcfr_trainer.train(add);
        prev = cp;
        let elapsed = start.elapsed().as_secs_f64();
        let expl = exploitability_dcfr(&dcfr_trainer);
        println!("  iter={:>5}  expl={:>10.5}  elapsed={:>7.2}s", cp, expl, elapsed);
        dcfr_results.push((cp, expl, elapsed));
        writeln!(csv, "dcfr,{},{:.6},{:.3}", cp, expl, elapsed).unwrap();
    }

    // ── 比較表 ─────────────────────────────────────────────────────────────
    println!();
    println!("=== 比較表 (exploitability) ===");
    println!(
        "{:>6}  {:>14}  {:>14}  {:>10}",
        "iter", "CFR+", "DCFR(1.5,1,2)", "ratio(DCFR/CFR+)"
    );
    println!("{}", "-".repeat(56));
    for ((it_a, e_cfr, _), (_, e_dcfr, _)) in cfr_results.iter().zip(dcfr_results.iter()) {
        let ratio = if *e_cfr > 0.0 { e_dcfr / e_cfr } else { f64::NAN };
        println!(
            "{:>6}  {:>14.5}  {:>14.5}  {:>10.3}",
            it_a, e_cfr, e_dcfr, ratio
        );
    }
    println!();
    println!("CSV: {}", csv_path);
    println!("=== 完了 ===");
}
