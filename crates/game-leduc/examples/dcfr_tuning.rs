//! DCFR のハイパーパラメタおよび実装オプションを Leduc Hold'em で比較する example。
//!
//! 論文標準 (1.5, 0, 2) で exploitability が CFR+ より悪い問題に対し、
//! 以下 3 軸でグリッド探索する:
//!
//! 1. `beta_clip_at_zero` — β=0 のとき負後悔を即 0 にクリップするか
//! 2. `simultaneous_updates` — 1 反復で両プレイヤーを同時更新するか
//! 3. (α, β, γ) のいくつかの代表的な組合せ
//!
//! 各設定で Leduc を 2000 反復学習し、最終 exploitability と所要時間を
//! `artifacts/dcfr_tuning_leduc.csv` に保存する。
//!
//! 参考値として同じ反復数の Vanilla CFR / CFR+ も同表に並べる。
//!
//! 使い方:
//! ```
//! cargo run --example dcfr_tuning -p game-leduc --release
//! ```

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use game_leduc::LeducPoker;
use solver_core::{
    average_strategies_from_nodes, exploitability, CFRPlusTrainer, CFRTrainer, DCFRTrainer,
};

/// 反復数 (compare_dcfr.rs と揃える)。
const ITERATIONS: usize = 2_000;

/// 1 行分のグリッド探索結果。
#[derive(Debug, Clone)]
struct Row {
    label: &'static str,
    alpha: f64,
    beta: f64,
    gamma: f64,
    beta_clip: bool,
    simultaneous: bool,
    exploitability: f64,
    elapsed_sec: f64,
}

/// DCFR を 1 設定だけ走らせて exploitability と所要時間を返す。
fn run_dcfr(
    label: &'static str,
    alpha: f64,
    beta: f64,
    gamma: f64,
    beta_clip: bool,
    simultaneous: bool,
) -> Row {
    let mut trainer = DCFRTrainer::with_params(LeducPoker, alpha, beta, gamma)
        .with_beta_clip_at_zero(beta_clip)
        .with_simultaneous_updates(simultaneous);
    let t0 = Instant::now();
    trainer.train(ITERATIONS);
    let elapsed = t0.elapsed().as_secs_f64();
    let avg = average_strategies_from_nodes(&trainer.nodes);
    let exp = exploitability(&trainer.game, &avg);
    println!(
        "[{label:<24}] α={alpha} β={beta} γ={gamma} clip={beta_clip} sim={simultaneous} \
         → exp={exp:.5} time={elapsed:.2}s"
    );
    Row {
        label,
        alpha,
        beta,
        gamma,
        beta_clip,
        simultaneous,
        exploitability: exp,
        elapsed_sec: elapsed,
    }
}

/// Vanilla CFR の参考値 (同じ反復数で測定)。
fn run_vanilla() -> Row {
    let mut trainer = CFRTrainer::new(LeducPoker);
    let t0 = Instant::now();
    trainer.train(ITERATIONS);
    let elapsed = t0.elapsed().as_secs_f64();
    let avg = average_strategies_from_nodes(&trainer.nodes);
    let exp = exploitability(&trainer.game, &avg);
    println!("[vanilla_cfr (ref)        ] exp={exp:.5} time={elapsed:.2}s");
    Row {
        label: "vanilla_cfr",
        alpha: f64::NAN,
        beta: f64::NAN,
        gamma: f64::NAN,
        beta_clip: false,
        simultaneous: false,
        exploitability: exp,
        elapsed_sec: elapsed,
    }
}

/// CFR+ の参考値。
fn run_cfr_plus() -> Row {
    let mut trainer = CFRPlusTrainer::new(LeducPoker);
    let t0 = Instant::now();
    trainer.train(ITERATIONS);
    let elapsed = t0.elapsed().as_secs_f64();
    let avg = average_strategies_from_nodes(&trainer.nodes);
    let exp = exploitability(&trainer.game, &avg);
    println!("[cfr_plus (ref)           ] exp={exp:.5} time={elapsed:.2}s");
    Row {
        label: "cfr_plus",
        alpha: f64::NAN,
        beta: f64::NAN,
        gamma: f64::NAN,
        beta_clip: false,
        simultaneous: false,
        exploitability: exp,
        elapsed_sec: elapsed,
    }
}

/// 結果を CSV に書き出す。
fn write_csv(rows: &[Row], path: &PathBuf) {
    let mut f = File::create(path).expect("create csv");
    writeln!(
        f,
        "label,alpha,beta,gamma,beta_clip,simultaneous,exploitability_2000iter,elapsed_sec"
    )
    .unwrap();
    for r in rows {
        // NaN は空欄として書き出す (参考値の α/β/γ は意味を持たないため)
        let fmt = |v: f64| {
            if v.is_nan() {
                String::new()
            } else {
                format!("{v}")
            }
        };
        writeln!(
            f,
            "{},{},{},{},{},{},{},{}",
            r.label,
            fmt(r.alpha),
            fmt(r.beta),
            fmt(r.gamma),
            r.beta_clip,
            r.simultaneous,
            r.exploitability,
            r.elapsed_sec
        )
        .unwrap();
    }
}

/// 標準出力に整形済みの表を出す。
fn print_table(rows: &[Row]) {
    println!();
    println!(
        "{:<28} {:>5} {:>5} {:>5} {:>10} {:>13} {:>16} {:>10}",
        "label", "alpha", "beta", "gamma", "beta_clip", "simultaneous", "exploitability", "time_sec"
    );
    println!("{}", "-".repeat(100));
    for r in rows {
        let a = if r.alpha.is_nan() { "-".to_string() } else { format!("{}", r.alpha) };
        let b = if r.beta.is_nan() { "-".to_string() } else { format!("{}", r.beta) };
        let g = if r.gamma.is_nan() { "-".to_string() } else { format!("{}", r.gamma) };
        println!(
            "{:<28} {:>5} {:>5} {:>5} {:>10} {:>13} {:>16.5} {:>10.2}",
            r.label, a, b, g, r.beta_clip, r.simultaneous, r.exploitability, r.elapsed_sec
        );
    }
    println!();
}

fn main() {
    println!(
        "=== DCFR チューニング (Leduc, {ITERATIONS} 反復) ===\n\
         各設定で fresh な trainer を学習し、最終 exploitability を比較する\n"
    );

    let mut rows: Vec<Row> = Vec::new();

    // 参考値 (Vanilla CFR / CFR+) を先に出しておく
    rows.push(run_vanilla());
    rows.push(run_cfr_plus());

    // DCFR グリッド (タスク仕様の 8 設定)
    // 形式: (label, alpha, beta, gamma, beta_clip, simultaneous)
    let grid: &[(&'static str, f64, f64, f64, bool, bool)] = &[
        ("dcfr_paper_default",       1.5, 0.0, 2.0, false, false),
        ("dcfr_paper_clip0",         1.5, 0.0, 2.0, true,  false),
        ("dcfr_paper_simultaneous",  1.5, 0.0, 2.0, false, true),
        ("dcfr_paper_clip0_sim",     1.5, 0.0, 2.0, true,  true),
        ("dcfr_cfrplus_like_beta1",  1.5, 1.0, 2.0, false, false),
        ("dcfr_alpha2",              2.0, 0.0, 2.0, false, false),
        ("dcfr_gamma1",              1.5, 0.0, 1.0, false, false),
        ("dcfr_gamma3",              1.5, 0.0, 3.0, false, false),
    ];

    for &(label, a, b, g, clip, sim) in grid {
        rows.push(run_dcfr(label, a, b, g, clip, sim));
    }

    // CSV を保存
    let mut out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    out_path.push("../../artifacts/dcfr_tuning_leduc.csv");
    write_csv(&rows, &out_path);
    println!("saved: {}", out_path.display());

    // 整形済みの表
    print_table(&rows);

    // 最良 DCFR 設定の特定 (参考値 vanilla_cfr / cfr_plus は除外)
    let best_dcfr = rows
        .iter()
        .filter(|r| r.label != "vanilla_cfr" && r.label != "cfr_plus")
        .min_by(|a, b| a.exploitability.partial_cmp(&b.exploitability).unwrap())
        .expect("少なくとも 1 設定はある");
    println!(
        "最良の DCFR 設定: {} (exploitability = {:.5})",
        best_dcfr.label, best_dcfr.exploitability
    );
}
