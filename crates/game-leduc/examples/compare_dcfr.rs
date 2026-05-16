//! Vanilla CFR / CFR+ / DCFR の Leduc Hold'em における収束を比較する example。
//!
//! 各アルゴリズムを `--total` 反復まで `--chunk` ずつ学習し、チェックポイントごとに
//! exploitability と累積 wall-clock 時間を記録して CSV に書き出す。
//!
//! プロットは別途 `scripts/plot_dcfr_comparison.py` で生成する。
//!
//! 使い方:
//! ```
//! cargo run --example compare_dcfr -p game-leduc --release
//! ```

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use game_leduc::LeducPoker;
use solver_core::{
    average_strategies_from_nodes, exploitability, CFRPlusTrainer, CFRTrainer, DCFRTrainer,
};

const TOTAL: usize = 2_000;
const CHUNK: usize = 50;

#[derive(Debug, Clone)]
struct Trace {
    label: &'static str,
    iters: Vec<usize>,
    exps: Vec<f64>,
    elapsed: Vec<f64>,
}

/// Vanilla CFR の収束を記録。
fn trace_vanilla() -> Trace {
    let mut trainer = CFRTrainer::new(LeducPoker);
    let mut t = Trace { label: "vanilla", iters: vec![], exps: vec![], elapsed: vec![] };
    let mut done = 0usize;
    let mut total_elapsed = 0.0f64;
    while done < TOTAL {
        let step = CHUNK.min(TOTAL - done);
        let t0 = Instant::now();
        trainer.train(step);
        total_elapsed += t0.elapsed().as_secs_f64();
        done += step;
        let avg = average_strategies_from_nodes(&trainer.nodes);
        let exp = exploitability(&trainer.game, &avg);
        println!("[vanilla] iter={:>5} exp={:.5} time={:.1}s", done, exp, total_elapsed);
        t.iters.push(done);
        t.exps.push(exp);
        t.elapsed.push(total_elapsed);
    }
    t
}

/// CFR+ の収束を記録。
fn trace_cfr_plus() -> Trace {
    let mut trainer = CFRPlusTrainer::new(LeducPoker);
    let mut t = Trace { label: "cfr_plus", iters: vec![], exps: vec![], elapsed: vec![] };
    let mut done = 0usize;
    let mut total_elapsed = 0.0f64;
    while done < TOTAL {
        let step = CHUNK.min(TOTAL - done);
        let t0 = Instant::now();
        trainer.train(step);
        total_elapsed += t0.elapsed().as_secs_f64();
        done += step;
        let avg = average_strategies_from_nodes(&trainer.nodes);
        let exp = exploitability(&trainer.game, &avg);
        println!("[cfr_plus] iter={:>5} exp={:.5} time={:.1}s", done, exp, total_elapsed);
        t.iters.push(done);
        t.exps.push(exp);
        t.elapsed.push(total_elapsed);
    }
    t
}

/// DCFR の収束を記録 (標準パラメタ α=1.5, β=0, γ=2)。
fn trace_dcfr() -> Trace {
    let mut trainer = DCFRTrainer::new(LeducPoker);
    let mut t = Trace { label: "dcfr", iters: vec![], exps: vec![], elapsed: vec![] };
    let mut done = 0usize;
    let mut total_elapsed = 0.0f64;
    while done < TOTAL {
        let step = CHUNK.min(TOTAL - done);
        let t0 = Instant::now();
        trainer.train(step);
        total_elapsed += t0.elapsed().as_secs_f64();
        done += step;
        let avg = average_strategies_from_nodes(&trainer.nodes);
        let exp = exploitability(&trainer.game, &avg);
        println!("[dcfr] iter={:>5} exp={:.5} time={:.1}s", done, exp, total_elapsed);
        t.iters.push(done);
        t.exps.push(exp);
        t.elapsed.push(total_elapsed);
    }
    t
}

fn write_csv(traces: &[Trace], path: &PathBuf) {
    let mut f = File::create(path).unwrap();
    writeln!(f, "algorithm,iter,exploitability,elapsed_sec").unwrap();
    for tr in traces {
        for ((&i, &e), &t) in tr.iters.iter().zip(tr.exps.iter()).zip(tr.elapsed.iter()) {
            writeln!(f, "{},{},{},{}", tr.label, i, e, t).unwrap();
        }
    }
}

fn main() {
    println!("=== Vanilla CFR vs CFR+ vs DCFR on Leduc (total={} iter, chunk={}) ===\n", TOTAL, CHUNK);

    let v = trace_vanilla();
    println!();
    let p = trace_cfr_plus();
    println!();
    let d = trace_dcfr();

    let mut out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    out_path.push("../../artifacts/compare_dcfr_leduc.csv");
    write_csv(&[v.clone(), p.clone(), d.clone()], &out_path);
    println!("\nsaved: {}", out_path.display());

    // 最終 exploitability のサマリー
    let vfinal = v.exps.last().copied().unwrap_or(f64::NAN);
    let pfinal = p.exps.last().copied().unwrap_or(f64::NAN);
    let dfinal = d.exps.last().copied().unwrap_or(f64::NAN);
    println!(
        "\n最終 exploitability ({} 反復):\n  Vanilla CFR : {:.5}\n  CFR+        : {:.5}\n  DCFR        : {:.5}",
        TOTAL, vfinal, pfinal, dfinal
    );
}
