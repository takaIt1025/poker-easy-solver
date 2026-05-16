"""学習済み CFR 戦略の評価ユーティリティ。

- :func:`best_response_value` — 相手の戦略を平均戦略で固定したときの BR プレイヤーの期待利得
- :func:`exploitability` — 平均戦略がナッシュ均衡からどれだけ「搾取可能か」を定量化

2人ゼロ和ゲームでは exploitability は以下で定義される:

    exploitability(σ) = (BR_0(σ_1) + BR_1(σ_0)) / 2

ここで BR_i(σ_{-i}) は「相手が σ_{-i} を取るときのプレイヤー i のベスト応答の値」
(プレイヤー i 視点)。ナッシュ均衡では BR_0 + BR_1 = 0 (ゼロ和) となり exploitability = 0。

実装方針 (情報集合 DP):

1. **収集**: br_player の全情報集合を、そこへの相手 + チャンスの到達確率と共に列挙
2. **DP**: 情報集合を深さの降順に処理。各情報集合 ``I`` で
   ``q(I, a) = Σ_{h ∈ I} π_{-i}(h) · v(h · a)``
   を計算 (より深い br_action は既に確定済み) し argmax を BR の行動として保存
3. **評価**: 全 br_action を使って根からの期待利得を計算

br_player の情報集合数に対して線形オーダーで動作する (旧実装の 2^n 全列挙を解消)。
"""

from collections import defaultdict

import numpy as np

from poker_easy_solver.algorithms.cfr import CFRTrainer


def _depth(info_set_key: str) -> int:
    return len(info_set_key.partition(":")[2])


def best_response_value(trainer: CFRTrainer, br_player: int) -> float:
    """br_player のベスト応答の値を情報集合 DP で計算する。

    Args:
        trainer: 学習済み CFRTrainer (``nodes`` に平均戦略が入っていること)
        br_player: 0 または 1
    """
    game = trainer.game

    def _opponent_strategy(actions: tuple[str, ...], key: str) -> np.ndarray:
        node = trainer.nodes.get(key)
        if node is None:
            return np.full(len(actions), 1.0 / len(actions))
        return node.average_strategy()

    # Phase 1: br_player の情報集合と (state, history, opp_reach) を収集
    info_set_states: dict[str, list[tuple]] = defaultdict(list)

    def collect(state, history: str, opp_reach: float) -> None:
        if game.is_terminal(history):
            return
        player = game.current_player(history)
        actions = game.legal_actions(history)
        if player == br_player:
            key = game.infoset_key(state, history)
            info_set_states[key].append((state, history, opp_reach))
            for a in actions:
                collect(state, history + a, opp_reach)
        else:
            key = game.infoset_key(state, history)
            strat = _opponent_strategy(actions, key)
            for i, a in enumerate(actions):
                collect(state, history + a, opp_reach * float(strat[i]))

    for state, prob in game.chance_outcomes():
        collect(state, "", prob)

    # Phase 2: 深さ降順に DP で BR 行動を確定
    br_action: dict[str, int] = {}

    def value(state, history: str) -> float:
        if game.is_terminal(history):
            p0 = game.payoff(state, history)
            return p0 if br_player == 0 else -p0
        player = game.current_player(history)
        actions = game.legal_actions(history)
        if player == br_player:
            key = game.infoset_key(state, history)
            return value(state, history + actions[br_action[key]])
        key = game.infoset_key(state, history)
        strat = _opponent_strategy(actions, key)
        return sum(float(strat[i]) * value(state, history + a) for i, a in enumerate(actions))

    sorted_keys = sorted(info_set_states.keys(), key=lambda k: -_depth(k))
    for info_key in sorted_keys:
        states = info_set_states[info_key]
        sample_history = states[0][1]
        actions = game.legal_actions(sample_history)
        q = np.zeros(len(actions))
        for state, history, opp_reach in states:
            for a_idx in range(len(actions)):
                q[a_idx] += opp_reach * value(state, history + actions[a_idx])
        br_action[info_key] = int(np.argmax(q))

    # Phase 3: 全 br_action を使って根からの期待利得を計算
    total = 0.0
    for state, prob in game.chance_outcomes():
        total += prob * value(state, "")
    return total


def exploitability(trainer: CFRTrainer) -> float:
    """平均戦略の搾取可能性。2人ゼロ和なら ``(BR_0 + BR_1) / 2`` で、均衡なら 0。"""
    br0 = best_response_value(trainer, 0)
    br1 = best_response_value(trainer, 1)
    return (br0 + br1) / 2


# ---------------------------------------------------------------------------
# テスト用: 旧実装 (決定論的戦略全列挙、2^n)
# ---------------------------------------------------------------------------


def _best_response_value_brute_force(trainer: CFRTrainer, br_player: int) -> float:
    """br_player の決定論的戦略を全列挙する旧実装。テストでの相互検証用。

    br_player の情報集合数 ``n`` に対して ``|ACTIONS|^n`` 通りを試すので、Kuhn では
    十分高速 (64 通り) だが Leduc 以降では使用不可。本実装は DP 版との一致確認専用。
    """
    from itertools import product

    game = trainer.game

    br_infosets = sorted(
        key
        for key in trainer.nodes
        if game.current_player(key.partition(":")[2]) == br_player
    )

    def evaluate(br_strategy: dict[str, tuple[str, ...] | int]) -> float:
        def rec(state, history: str) -> float:
            if game.is_terminal(history):
                p0 = game.payoff(state, history)
                return p0 if br_player == 0 else -p0
            cur = game.current_player(history)
            avail = game.legal_actions(history)
            if cur == br_player:
                key = game.infoset_key(state, history)
                return rec(state, history + avail[br_strategy[key]])
            key = game.infoset_key(state, history)
            node = trainer.nodes.get(key)
            if node is None:
                strat = np.full(len(avail), 1.0 / len(avail))
            else:
                strat = node.average_strategy()
            return sum(float(strat[i]) * rec(state, history + a) for i, a in enumerate(avail))

        total = 0.0
        for state, prob in game.chance_outcomes():
            total += prob * rec(state, "")
        return total

    # 各 br_infoset は infoset ごとに合法アクション数が異なる可能性があるため
    # node.num_actions から得る (この時点で trainer.nodes に存在することを前提とする)
    legal_counts = [trainer.nodes[k].num_actions for k in br_infosets]

    best = -float("inf")
    # 各 infoset の合法アクション数に応じた range の直積を取る
    iters = [range(c) for c in legal_counts]
    for combo in product(*iters):
        strategy = dict(zip(br_infosets, combo))
        val = evaluate(strategy)
        if val > best:
            best = val
    return best
