//! `NLHERangeCFRTrainer` の学習結果を `SpotSolution` protobuf に詰める。

use game_nlhe::{Action, BetSize};
use nlhe_solver::range_cfr::{NLHERangeCFRTrainer, NLHECFRNode};
use sha2::{Digest, Sha256};

use crate::proto::{InfosetStrategy, RangeVector, SpotMeta, SpotSolution};
use crate::SCHEMA_VERSION;

/// エクスポート時に外部から指定するメタ情報。
pub struct SpotExportParams {
    pub spot_id: String,
    pub oop_range_text: String,
    pub ip_range_text: String,
}

/// `Action` を `SpotMeta.action_labels` で使う短い文字列に変換する。
/// `range_cfr.rs` 内部のキー化と整合する形にする。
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

/// ルート (history=[]) の合法アクションを使い、SpotMeta に載せるラベル列を構築する。
/// Phase 3 段階ではアクション集合がノード間で変わるため、**現状はルートのラベルだけ**
/// メタに記録する (Flutter 側で各ノードの history からアクション列を再導出する設計)。
///
/// 将来的に「ノードごとに異なるアクション集合」を保持したくなったら、
/// InfosetStrategy に `action_labels` を per-row で持たせる拡張を検討する。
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

    // OOP / IP の全ノードを history キー順で並べてフラット化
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

    // 戦略バイト列の SHA256 を計算 (改竄/破損検出用)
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

/// 戦略配列の SHA256 (player + history + combo_idx + probs を順に hasher に流す)。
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
