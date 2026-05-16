//! `NLHERangeCFRTrainer` の学習結果を `SpotSolution` protobuf に詰める。

use game_nlhe::{Action, BetSize};
use nlhe_solver::range_cfr::{NLHECFRNode, NLHERangeCFRTrainer};
use sha2::{Digest, Sha256};

use crate::proto::{
    ActionKind, ActionPath, InfosetStrategy, RangeVector, SpotBundle, SpotMeta, SpotSolution,
};
use crate::SCHEMA_VERSION;

/// エクスポート時に外部から指定するメタ情報。
pub struct SpotExportParams {
    pub spot_id: String,
    pub oop_range_text: String,
    pub ip_range_text: String,
    /// 学習時の反復回数 (品質指標として meta に載せる)。
    pub iterations: u32,
    /// 任意: スポット全体の OOP EV (chips)。`trainer.expected_value()` を呼ぶと取れる。
    pub total_ev: Option<f32>,
    /// 任意: exploitability (BR ベース均衡品質)。NLHE 用関数が用意できたら埋める。
    pub exploitability: Option<f32>,
}

impl Default for SpotExportParams {
    fn default() -> Self {
        Self {
            spot_id: String::new(),
            oop_range_text: String::new(),
            ip_range_text: String::new(),
            iterations: 0,
            total_ev: None,
            exploitability: None,
        }
    }
}

/// `Action` を `SpotMeta.action_labels` で使う短い文字列に変換する。
pub fn action_label(a: &Action) -> String {
    match a {
        Action::Check => "Check".to_string(),
        Action::Fold => "Fold".to_string(),
        Action::Call => "Call".to_string(),
        Action::Bet(BetSize::Pot33) => "Bet33".to_string(),
        Action::Bet(BetSize::Pot75) => "Bet75".to_string(),
        Action::Bet(BetSize::Pot150) => "Bet150".to_string(),
        Action::Raise => "Raise".to_string(),
        Action::AllIn => "AllIn".to_string(),
    }
}

/// `Action` を protobuf の `ActionKind` enum に変換する。
pub fn action_to_kind(a: &Action) -> ActionKind {
    match a {
        Action::Check => ActionKind::ActionCheck,
        Action::Fold => ActionKind::ActionFold,
        Action::Call => ActionKind::ActionCall,
        Action::Bet(BetSize::Pot33) => ActionKind::ActionBet33,
        Action::Bet(BetSize::Pot75) => ActionKind::ActionBet75,
        Action::Bet(BetSize::Pot150) => ActionKind::ActionBet150,
        Action::Raise => ActionKind::ActionRaise,
        Action::AllIn => ActionKind::ActionAllin,
    }
}

/// Rust `format!("{:?}", &Vec<Action>)` の出力を Action 列に逆パースする。
///
/// 入力例:
/// - `"[]"` → `[]`
/// - `"[Check]"` → `[Check]`
/// - `"[Check, Bet(Pot75)]"` → `[Check, Bet(Pot75)]`
///
/// このフォーマットは `range_cfr.rs` 内のノードキー化と一致している (`format!("{:?}", history)`)。
/// schema が `Vec<Action>::fmt::Debug` の出力に依存している点に注意。
pub fn parse_history_string(s: &str) -> Vec<Action> {
    let trimmed = s.trim_start_matches('[').trim_end_matches(']').trim();
    if trimmed.is_empty() {
        return vec![];
    }
    trimmed
        .split(", ")
        .map(|tok| match tok {
            "Check" => Action::Check,
            "Fold" => Action::Fold,
            "Call" => Action::Call,
            "Bet(Pot33)" => Action::Bet(BetSize::Pot33),
            "Bet(Pot75)" => Action::Bet(BetSize::Pot75),
            "Bet(Pot150)" => Action::Bet(BetSize::Pot150),
            "Raise" => Action::Raise,
            "AllIn" => Action::AllIn,
            other => panic!("unknown action token in history: {other:?}"),
        })
        .collect()
}

/// ルート (history=[]) の合法アクションを使い、SpotMeta に載せるラベル列を構築する。
/// ノードごとに legal_actions が異なるので、各 InfosetStrategy の probs 長は
/// `action_path` 由来の legal_actions で再導出する設計。
fn root_action_labels(trainer: &NLHERangeCFRTrainer) -> Vec<String> {
    trainer
        .postflop
        .legal_actions(&[])
        .iter()
        .map(action_label)
        .collect()
}

/// ある history のノードから 1 行ずつ `InfosetStrategy` を取り出す。
fn extract_infoset_strategies(
    player_label: &str,
    history_key: &str,
    node: &NLHECFRNode,
    active: &[(usize, u64)],
) -> Vec<InfosetStrategy> {
    let parsed = parse_history_string(history_key);
    let action_path = ActionPath {
        actions: parsed.iter().map(|a| action_to_kind(a) as i32).collect(),
    };

    active
        .iter()
        .map(|&(combo_idx, _)| {
            let probs: Vec<f32> = node
                .avg_strategy(combo_idx)
                .into_iter()
                .map(|p| p as f32)
                .collect();
            InfosetStrategy {
                player: player_label.to_string(),
                history: history_key.to_string(),
                combo_idx: combo_idx as u32,
                probs,
                action_path: Some(action_path.clone()),
                ev: None,
            }
        })
        .collect()
}

/// `NLHERangeCFRTrainer` 全体を `SpotSolution` にエンコードする。
pub fn encode_spot_solution(
    trainer: &NLHERangeCFRTrainer,
    params: SpotExportParams,
) -> SpotSolution {
    let action_labels = root_action_labels(trainer);

    let active_oop = trainer.active_oop_combos().to_vec();
    let active_ip = trainer.active_ip_combos().to_vec();

    let mut strategies: Vec<InfosetStrategy> = Vec::new();

    let mut oop_keys: Vec<&String> = trainer.nodes_oop.keys().collect();
    oop_keys.sort();
    for key in oop_keys {
        let node = &trainer.nodes_oop[key];
        strategies.extend(extract_infoset_strategies("oop", key, node, &active_oop));
    }

    let mut ip_keys: Vec<&String> = trainer.nodes_ip.keys().collect();
    ip_keys.sort();
    for key in ip_keys {
        let node = &trainer.nodes_ip[key];
        strategies.extend(extract_infoset_strategies("ip", key, node, &active_ip));
    }

    let oop_weights: Vec<f32> = trainer
        .range_oop
        .weights
        .iter()
        .map(|&w| w as f32)
        .collect();
    let ip_weights: Vec<f32> = trainer
        .range_ip
        .weights
        .iter()
        .map(|&w| w as f32)
        .collect();

    let checksum = strategies_checksum(&strategies);

    let board: Vec<u32> = trainer.board.iter().map(|c| c.0 as u32).collect();
    let cfg = &trainer.postflop.config;

    let meta = SpotMeta {
        spot_id: params.spot_id,
        board,
        pot: cfg.starting_pot as f32,
        ip_stack: cfg.effective_stack as f32,
        oop_stack: cfg.effective_stack as f32,
        action_labels,
        oop_range_text: params.oop_range_text,
        ip_range_text: params.ip_range_text,
        schema_version: SCHEMA_VERSION,
        checksum,
        iterations: params.iterations,
        total_ev: params.total_ev,
        exploitability: params.exploitability,
    };

    SpotSolution {
        meta: Some(meta),
        oop_range: Some(RangeVector {
            weights: oop_weights,
        }),
        ip_range: Some(RangeVector {
            weights: ip_weights,
        }),
        strategies,
    }
}

/// 複数の `SpotSolution` を 1 つの `SpotBundle` にまとめる。
/// Phase 4 の初期バンドル (20-30 スポット) を 1 ファイルで配布する想定。
pub fn encode_bundle(spots: Vec<SpotSolution>) -> SpotBundle {
    SpotBundle {
        schema_version: SCHEMA_VERSION,
        spots,
    }
}

/// 戦略配列の SHA256 (player + history + combo_idx + probs を順に hasher に流す)。
/// action_path や ev は checksum 対象に含めない (副次情報のため)。
pub fn strategies_checksum(strategies: &[InfosetStrategy]) -> Vec<u8> {
    let mut hasher = Sha256::new();
    for s in strategies {
        hasher.update(s.player.as_bytes());
        hasher.update(b"\0");
        hasher.update(s.history.as_bytes());
        hasher.update(b"\0");
        hasher.update(s.combo_idx.to_le_bytes());
        for p in &s.probs {
            hasher.update(p.to_le_bytes());
        }
        hasher.update(b"\n");
    }
    hasher.finalize().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_empty_history() {
        assert_eq!(parse_history_string("[]"), vec![]);
    }

    #[test]
    fn parse_single_action() {
        assert_eq!(parse_history_string("[Check]"), vec![Action::Check]);
    }

    #[test]
    fn parse_multi_action_with_bet() {
        let parsed = parse_history_string("[Check, Bet(Pot75), AllIn]");
        assert_eq!(
            parsed,
            vec![Action::Check, Action::Bet(BetSize::Pot75), Action::AllIn]
        );
    }

    #[test]
    fn action_to_kind_roundtrip_basic() {
        assert_eq!(action_to_kind(&Action::Check), ActionKind::ActionCheck);
        assert_eq!(
            action_to_kind(&Action::Bet(BetSize::Pot150)),
            ActionKind::ActionBet150
        );
        assert_eq!(action_to_kind(&Action::AllIn), ActionKind::ActionAllin);
    }
}
