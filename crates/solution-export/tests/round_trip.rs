//! 書き出して読み戻す round-trip テスト。
//! 小規模スポット (AA vs KK on dry board) を 50 反復学習し、
//! - encode → write → read → 構造体同値性
//! - checksum 検証
//! - 戦略数の整合性

use eval::{Card, Range};
use game_nlhe::{GameConfig, PostflopGame};
use nlhe_solver::range_cfr::NLHERangeCFRTrainer;
use solution_export::{
    encode_spot_solution, read_spot_solution, verify_checksum, write_spot_solution,
    SpotExportParams, SCHEMA_VERSION,
};

fn make_trainer() -> NLHERangeCFRTrainer {
    let cfg = GameConfig {
        starting_pot: 10,
        effective_stack: 95,
        raise_cap: 1,
        ..GameConfig::default()
    };
    let board: Vec<Card> = ["2c", "7d", "8h"]
        .iter()
        .map(|s| Card::parse(s).unwrap())
        .collect();
    NLHERangeCFRTrainer::new(
        PostflopGame::new(cfg),
        Range::parse("AA").unwrap(),
        Range::parse("KK").unwrap(),
        board,
    )
}

fn export_params() -> SpotExportParams {
    SpotExportParams {
        spot_id: "test_aa_vs_kk".to_string(),
        oop_range_text: "AA".to_string(),
        ip_range_text: "KK".to_string(),
    }
}

#[test]
fn encode_produces_meta_and_strategies() {
    let mut trainer = make_trainer();
    trainer.train(50);

    let solution = encode_spot_solution(&trainer, export_params());
    let meta = solution.meta.as_ref().expect("meta should exist");

    assert_eq!(meta.schema_version, SCHEMA_VERSION);
    assert_eq!(meta.spot_id, "test_aa_vs_kk");
    assert_eq!(meta.board.len(), 3, "flop board has 3 cards");
    assert!(!meta.action_labels.is_empty());
    assert_eq!(meta.checksum.len(), 32, "SHA256 is 32 bytes");

    assert!(
        !solution.strategies.is_empty(),
        "trained trainer should produce at least one infoset strategy"
    );
    // probs の長さはノードごとに異なる (legal_actions が history 依存)。
    // ルートノード (history="[]") の戦略は action_labels と同じ長さを持つはず。
    let n_actions = meta.action_labels.len();
    let root = solution
        .strategies
        .iter()
        .find(|s| s.history == "[]")
        .expect("root strategy must exist");
    assert_eq!(root.probs.len(), n_actions, "root probs length must match root action_labels");

    // 全ての probs が非空かつ合計 ~1.0 であることだけ最低限確認する
    for s in &solution.strategies {
        assert!(!s.probs.is_empty(), "probs must be non-empty: {:?}", s);
        let sum: f32 = s.probs.iter().sum();
        assert!((sum - 1.0).abs() < 1e-3, "probs sum should be ~1.0: got {} for {:?}", sum, s);
    }
}

#[test]
fn round_trip_file_preserves_content() {
    let mut trainer = make_trainer();
    trainer.train(50);

    let original = encode_spot_solution(&trainer, export_params());

    let tmp = tempfile::NamedTempFile::new().unwrap();
    write_spot_solution(&original, tmp.path()).unwrap();

    let restored = read_spot_solution(tmp.path()).unwrap();

    // メタの同値性
    assert_eq!(original.meta, restored.meta);
    // レンジの同値性
    assert_eq!(original.oop_range, restored.oop_range);
    assert_eq!(original.ip_range, restored.ip_range);
    // 戦略の同値性 (順序依存)
    assert_eq!(original.strategies.len(), restored.strategies.len());
    for (a, b) in original.strategies.iter().zip(restored.strategies.iter()) {
        assert_eq!(a, b);
    }
}

#[test]
fn checksum_validates_after_roundtrip() {
    let mut trainer = make_trainer();
    trainer.train(50);

    let original = encode_spot_solution(&trainer, export_params());
    let tmp = tempfile::NamedTempFile::new().unwrap();
    write_spot_solution(&original, tmp.path()).unwrap();
    let restored = read_spot_solution(tmp.path()).unwrap();

    assert!(
        verify_checksum(&restored),
        "checksum should validate on freshly round-tripped solution"
    );
}

#[test]
fn checksum_fails_when_strategy_mutated() {
    let mut trainer = make_trainer();
    trainer.train(50);

    let mut solution = encode_spot_solution(&trainer, export_params());
    assert!(verify_checksum(&solution), "pristine solution validates");

    // 任意の strategy エントリを 1 つ書き換えて検証が落ちることを確認
    if let Some(s) = solution.strategies.first_mut() {
        s.probs[0] = (s.probs[0] + 0.5) % 1.0; // 値を変える
    }
    assert!(
        !verify_checksum(&solution),
        "mutation must invalidate checksum"
    );
}
