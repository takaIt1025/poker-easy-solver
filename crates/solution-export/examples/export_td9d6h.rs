//! BTN vs BB SRP フロップ (Td9d6h) を学習し、`SpotSolution.pb` として
//! `artifacts/td9d6h.pb` に書き出す。
//!
//! 実行:
//! ```
//! cargo run --example export_td9d6h -p solution-export --release
//! ```

use std::path::PathBuf;

use eval::{Card, Range};
use game_nlhe::{GameConfig, PostflopGame};
use nlhe_solver::range_cfr::NLHERangeCFRTrainer;
use solution_export::{
    encode_spot_solution, read_spot_solution, verify_checksum, write_spot_solution,
    SpotExportParams,
};

fn main() {
    let cfg = GameConfig {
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

    println!("=== Td9d6h SRP フロップ エクスポート ===");
    let mut trainer = NLHERangeCFRTrainer::new(
        PostflopGame::new(cfg),
        Range::parse(oop_range_str).unwrap(),
        Range::parse(ip_range_str).unwrap(),
        board,
    );

    let iterations = 1000;
    println!("学習中 ({} 反復)...", iterations);
    trainer.train(iterations);
    println!("EV (OOP) = {:.3} chips", trainer.expected_value());

    let total_ev = trainer.expected_value() as f32;
    let params = SpotExportParams {
        spot_id: "td9d6h_btn_vs_bb_srp".to_string(),
        oop_range_text: oop_range_str.to_string(),
        ip_range_text: ip_range_str.to_string(),
        iterations: iterations as u32,
        total_ev: Some(total_ev),
        ..Default::default()
    };

    let solution = encode_spot_solution(&trainer, params);
    let meta = solution.meta.as_ref().unwrap();
    println!(
        "infoset 数: {}, action_labels: {:?}",
        solution.strategies.len(),
        meta.action_labels
    );

    let mut out_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    out_path.push("../../artifacts/td9d6h.pb");

    write_spot_solution(&solution, &out_path).expect("write failed");
    let size = std::fs::metadata(&out_path).unwrap().len();
    println!("書き出し: {} ({} bytes)", out_path.display(), size);

    // 読み戻し検証
    let restored = read_spot_solution(&out_path).expect("read failed");
    assert!(verify_checksum(&restored), "checksum 検証失敗");
    assert_eq!(solution, restored, "round-trip 同値性失敗");
    println!("読み戻し + checksum 検証: OK");

    println!("\n=== 完了 ===");
}
