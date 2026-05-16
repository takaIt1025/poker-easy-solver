//! Kuhn Poker での Discounted CFR (Brown & Sandholm 2019) の収束テスト。
//!
//! CFR / CFR+ と同じ均衡 (P0 EV = -1/18) に DCFR でも到達することを確認する。

use game_kuhn::KuhnPoker;
use solver_core::DCFRTrainer;

#[test]
fn dcfr_converges_to_minus_one_eighteenth() {
    // Kuhn Poker の理論上の P0 EV は -1/18 ≈ -0.0556。
    // DCFR(1.5, 0, 2) は CFR+ 同様、Vanilla より早期に収束する。
    let mut trainer = DCFRTrainer::new(KuhnPoker);
    trainer.train(1_000);
    let ev = trainer.expected_value();
    let target = -1.0 / 18.0;
    assert!(
        (ev - target).abs() < 0.01,
        "P0 EV (DCFR) = {ev}, expected ≈ {target}"
    );
}

#[test]
fn dcfr_equilibrium_strategies_match_known_properties() {
    // CFR+ テストと同じ均衡性質を DCFR でも確認する:
    // - Q を持つ P0 はほぼ常にチェック
    // - check-bet 後の J はほぼ常にフォールド
    // - P1 が J を持って P0 のチェック後にブラフする頻度 ≈ 1/3
    // - P1 が Q を持って P0 のベット後にコールする頻度 ≈ 1/3
    let mut trainer = DCFRTrainer::new(KuhnPoker);
    trainer.train(5_000);

    let q_root = trainer.nodes.get("Q:").expect("Q: visited");
    let s = q_root.average_strategy();
    // index 0 = Pass, 1 = Bet
    assert!(s[0] > 0.95, "Q: P0 checks ~always, got {s:?}");

    let j_pb = trainer.nodes.get("J:pb").expect("J:pb visited");
    let s = j_pb.average_strategy();
    assert!(s[0] > 0.95, "J:pb folds ~always, got {s:?}");

    let j_p = trainer.nodes.get("J:p").expect("J:p visited");
    let s = j_p.average_strategy();
    assert!(
        (s[1] - 1.0 / 3.0).abs() < 0.05,
        "P1 J bluff after check ≈ 1/3, got {}",
        s[1]
    );

    let q_b = trainer.nodes.get("Q:b").expect("Q:b visited");
    let s = q_b.average_strategy();
    assert!(
        (s[1] - 1.0 / 3.0).abs() < 0.05,
        "P1 Q call after bet ≈ 1/3, got {}",
        s[1]
    );
}

#[test]
fn dcfr_with_custom_params_also_converges() {
    // (α, β, γ) = (1, 1, 1) (= 線形重み + 1 次 discount) でも均衡値に到達する。
    let mut trainer = DCFRTrainer::with_params(KuhnPoker, 1.0, 1.0, 1.0);
    trainer.train(2_000);
    let ev = trainer.expected_value();
    let target = -1.0 / 18.0;
    assert!(
        (ev - target).abs() < 0.02,
        "P0 EV (DCFR(1,1,1)) = {ev}, expected ≈ {target}"
    );
}
