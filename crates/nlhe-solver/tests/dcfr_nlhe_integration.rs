//! `NLHERangeDCFRTrainer` の動作確認テスト。
//!
//! - train() が落ちずに走る
//! - 500 反復後の exploitability が一様ランダムより小さくなる
//! - chunk 呼び出し (train(100) ×5) と 単発呼び出し (train(500)) で
//!   exploitability が概ね一致する (= iteration カウンタが正しく累積される)

use eval::{Card, Range};
use game_nlhe::{GameConfig, PostflopGame};
use nlhe_solver::range_dcfr::{exploitability, NLHERangeDCFRTrainer};

fn make_board(cards: &[&str]) -> Vec<Card> {
    cards.iter().map(|s| Card::parse(s).unwrap()).collect()
}

/// AA (OOP) vs KK (IP) on dry board 2c 7d 8h、DCFR トレーナー初期状態。
fn aa_vs_kk() -> NLHERangeDCFRTrainer {
    NLHERangeDCFRTrainer::new(
        PostflopGame::new(GameConfig::default()),
        Range::parse("AA").unwrap(),
        Range::parse("KK").unwrap(),
        make_board(&["2c", "7d", "8h"]),
    )
}

#[test]
fn dcfr_trains_without_panic() {
    let mut t = aa_vs_kk();
    t.train(500);
    assert!(!t.nodes_oop.is_empty());
    assert_eq!(t.iteration(), 500);
}

#[test]
fn dcfr_trained_exploitability_smaller_than_uniform() {
    // 学習前 (一様ランダム) と 500 反復後で exploitability を比較。
    let uniform = aa_vs_kk();
    let expl_uniform = exploitability(&uniform);

    let mut trained = aa_vs_kk();
    trained.train(500);
    let expl_trained = exploitability(&trained);

    println!(
        "[DCFR] uniform expl = {:.4}, iter=500 expl = {:.4}",
        expl_uniform, expl_trained
    );
    assert!(
        expl_trained < expl_uniform,
        "trained DCFR expl ({}) should be < uniform ({})",
        expl_trained,
        expl_uniform
    );
}

#[test]
fn dcfr_chunked_matches_single_call() {
    // train(100) を 5 回呼ぶ chunked 版と、train(500) を 1 回呼ぶ単発版で
    // 学習後の exploitability がほぼ一致することを確認 (= iteration カウンタが累積される)。
    let mut chunked = aa_vs_kk();
    for _ in 0..5 {
        chunked.train(100);
    }
    let expl_chunked = exploitability(&chunked);

    let mut single = aa_vs_kk();
    single.train(500);
    let expl_single = exploitability(&single);

    println!(
        "[DCFR] chunked (100×5) expl = {:.4}, single (500) expl = {:.4}",
        expl_chunked, expl_single
    );

    assert_eq!(chunked.iteration(), 500);
    assert_eq!(single.iteration(), 500);

    // 累積カウンタが正しければ計算経路はビット単位で同一になるはずだが、
    // 浮動小数演算順序の差で誤差が乗りうる。許容: 5% 以内 (絶対値も小さければ通す)。
    let denom = expl_single.abs().max(1e-6);
    let rel_err = (expl_chunked - expl_single).abs() / denom;
    assert!(
        rel_err < 0.05,
        "chunked vs single exploitability mismatch: chunked={:.6}, single={:.6}, rel_err={:.4}",
        expl_chunked,
        expl_single,
        rel_err
    );
}
