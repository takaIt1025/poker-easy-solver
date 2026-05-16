//! ゲームを CFR から扱うための抽象化。
//!
//! Python 側の "純関数群" (chance_outcomes / is_terminal / current_player /
//! legal_actions / payoff / infoset_key) をトレイトメソッドとしてまとめたもの。

use std::fmt::Debug;
use std::hash::Hash;

/// CFR から扱える 2 人ゼロ和不完備情報ゲームの抽象。
///
/// - チャンスはルートのみで処理 (内部チャンスノードなし)。
/// - 履歴は `Vec<Self::Action>` で表現し、`is_terminal` / `current_player` /
///   `legal_actions` はそれだけから決定可能とする。
/// - `payoff` はプレイヤー 0 視点 (P1 の利得はその負値)。
pub trait Game {
    /// チャンス outcome の状態 (例: 配られた札の組合せ)。
    type State: Clone + Send + Sync;

    /// 1 つのアクション。
    type Action: Copy + Clone + Send + Sync + Eq + Hash + Debug;

    /// プレイヤー数。デフォルト 2。
    fn num_players(&self) -> usize {
        2
    }

    /// 全 chance outcome と確率 (合計 1.0)。
    fn chance_outcomes(&self) -> Vec<(Self::State, f64)>;

    /// 履歴が終端ノードか?
    fn is_terminal(&self, history: &[Self::Action]) -> bool;

    /// 行動するプレイヤー番号 (0 or 1)。
    fn current_player(&self, history: &[Self::Action]) -> usize;

    /// 合法アクションのリスト (履歴のみで決定可能と仮定)。
    fn legal_actions(&self, history: &[Self::Action]) -> Vec<Self::Action>;

    /// プレイヤー 0 視点の利得 (終端ノードでのみ呼ぶ)。
    fn payoff(&self, state: &Self::State, history: &[Self::Action]) -> f64;

    /// 行動するプレイヤー視点の情報集合キー。
    fn infoset_key(&self, state: &Self::State, history: &[Self::Action]) -> String;
}
