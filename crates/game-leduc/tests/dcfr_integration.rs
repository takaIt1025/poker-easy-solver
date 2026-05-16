//! Leduc Hold'em での Discounted CFR (Brown & Sandholm 2019) の収束テスト。
//!
//! Python / Rust の Vanilla CFR / CFR+ で確認済みの P0 EV ≈ -0.086 に
//! DCFR でも到達することを確認する。

use game_leduc::LeducPoker;
use solver_core::DCFRTrainer;

#[test]
fn dcfr_p0_ev_matches_known_equilibrium() {
    // Python の CFR+ 5000 反復および Rust の CFR / CFR+ で観測済みの
    // P0 EV ≈ -0.086 に DCFR が収束することを確認する。
    let mut trainer = DCFRTrainer::new(LeducPoker);
    trainer.train(1_000);
    let ev = trainer.expected_value();
    assert!(
        (ev - (-0.086)).abs() < 0.05,
        "P0 EV (Leduc DCFR) = {ev}, expected ≈ -0.086"
    );
}

#[test]
fn dcfr_visits_all_288_infosets() {
    // Leduc の情報集合数は 3×6 + 3×3×5×6 = 288 (CFR+ テストで確認済み)。
    // DCFR でも全 infoset を訪問することを確認する。
    let mut trainer = DCFRTrainer::new(LeducPoker);
    trainer.train(200);
    assert_eq!(
        trainer.nodes.len(),
        288,
        "Leduc は 288 infoset を持つはず"
    );
}
