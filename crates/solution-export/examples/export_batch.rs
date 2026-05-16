//! 複数フロップを 1 つの `.bundle.pb` にまとめてエクスポートする example。
//!
//! Phase 4 (Flutter) の初期バンドル想定。3 ボード × 1000 反復で
//! 学習 → SpotBundle にまとめて `artifacts/spots_demo.bundle.pb` に書き出す。
//!
//! 実行:
//! ```
//! cargo run --example export_batch -p solution-export --release
//! ```

use std::path::PathBuf;
use std::time::Instant;

use eval::{Card, Range};
use game_nlhe::{GameConfig, PostflopGame};
use nlhe_solver::range_cfr::NLHERangeCFRTrainer;
use solution_export::{
    encode_bundle, encode_spot_solution, read_spot_bundle, write_spot_bundle, SpotExportParams,
};

fn make_board(cards: &[&str]) -> Vec<Card> {
    cards.iter().map(|s| Card::parse(s).unwrap()).collect()
}

fn solve_spot(
    spot_id: &str,
    board_cards: &[&str],
    iterations: usize,
) -> solution_export::SpotSolution {
    let cfg = GameConfig {
        starting_pot: 10,
        effective_stack: 95,
        raise_cap: 1,
        ..GameConfig::default()
    };
    let oop_range_str =
        "QQ-22,AQs-A2s,KTs-K9s,QTs-Q9s,JTs,T9s,98s,87s,76s,65s,AQo-ATo,KQo-KJo";
    let ip_range_str = "AA-TT,AKs-ATs,KQs-KJs,QJs,JTs,T9s,98s,87s,AKo-AJo,KQo";

    let mut trainer = NLHERangeCFRTrainer::new(
        PostflopGame::new(cfg),
        Range::parse(oop_range_str).unwrap(),
        Range::parse(ip_range_str).unwrap(),
        make_board(board_cards),
    );

    let t0 = Instant::now();
    trainer.train(iterations);
    let total_ev = trainer.expected_value() as f32;
    let elapsed = t0.elapsed().as_secs_f64();
    println!(
        "[{}] iter={} EV={:+.3} elapsed={:.1}s",
        spot_id, iterations, total_ev, elapsed
    );

    encode_spot_solution(
        &trainer,
        SpotExportParams {
            spot_id: spot_id.to_string(),
            oop_range_text: oop_range_str.to_string(),
            ip_range_text: ip_range_str.to_string(),
            iterations: iterations as u32,
            total_ev: Some(total_ev),
            ..Default::default()
        },
    )
}

fn main() {
    println!("=== バッチエクスポート (3 ボード) ===");

    let iterations = 1000;
    let spots = vec![
        solve_spot("td9d6h_btn_vs_bb_srp", &["Td", "9d", "6h"], iterations),
        solve_spot("ah7d2c_btn_vs_bb_srp", &["Ah", "7d", "2c"], iterations),
        solve_spot("ks8h3s_btn_vs_bb_srp", &["Ks", "8h", "3s"], iterations),
    ];

    let bundle = encode_bundle(spots);

    let mut out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    out_path.push("../../artifacts/spots_demo.bundle.pb");
    write_spot_bundle(&bundle, &out_path).expect("write failed");
    let size = std::fs::metadata(&out_path).unwrap().len();
    println!("\n書き出し: {} ({} bytes)", out_path.display(), size);

    let restored = read_spot_bundle(&out_path).expect("read failed");
    assert_eq!(restored.spots.len(), 3);
    for s in &restored.spots {
        let meta = s.meta.as_ref().unwrap();
        println!(
            "  spot={} infosets={} iter={} EV={:?}",
            meta.spot_id,
            s.strategies.len(),
            meta.iterations,
            meta.total_ev
        );
    }

    println!("\n=== 完了 ===");
}
