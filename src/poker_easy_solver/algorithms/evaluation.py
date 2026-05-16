"""学習済み CFR 戦略の評価ユーティリティ。

- :func:`best_response_value` — 相手の戦略を平均戦略で固定したときの BR プレイヤーの期待利得
- :func:`exploitability` — 平均戦略がナッシュ均衡からどれだけ「搾取可能か」を定量化

2人ゼロ和ゲームでは exploitability は以下で定義される:

    exploitability(σ) = (BR_0(σ_1) + BR_1(σ_0)) / 2

ここで BR_i(σ_{-i}) は「相手が σ_{-i} を取るときのプレイヤー i のベスト応答の値」
(プレイヤー i 視点)。ナッシュ均衡では BR_0 + BR_1 = 0 (ゼロ和) となり exploitability = 0。

実装上の注意:

ベスト応答は「同じ情報集合に属する全状態で同じ行動を取らねばならない」という制約を
持つ。本実装は br_player の全情報集合に対する決定論的戦略 (2^n 通り) を全列挙し、
最大利得を返す。Kuhn (n=6) では十分高速だが、Leduc 以降では動的計画法に置き換える必要がある。
"""

from itertools import product

import numpy as np

from poker_easy_solver.algorithms.cfr import CFRTrainer


def _belongs_to(game, info_set_key: str, player: int) -> bool:
    _, _, history = info_set_key.partition(":")
    return game.current_player(history) == player


def _evaluate(trainer: CFRTrainer, br_player: int, br_strategy: dict[str, int]) -> float:
    """``br_strategy`` (br_player 用、決定論的) + 平均戦略 (相手) の下での br_player 視点期待利得。"""
    game = trainer.game
    uniform = np.full(len(game.ACTIONS), 1.0 / len(game.ACTIONS))

    def rec(state, history: str) -> float:
        if game.is_terminal(history):
            p0_util = game.payoff(state, history)
            return p0_util if br_player == 0 else -p0_util

        cur = game.current_player(history)
        avail = game.legal_actions(history)

        if cur == br_player:
            key = game.infoset_key(state, history)
            a_idx = br_strategy[key]
            return rec(state, history + avail[a_idx])

        # 相手は平均戦略
        key = game.infoset_key(state, history)
        node = trainer.nodes.get(key)
        strategy = uniform if node is None else node.average_strategy()
        return sum(float(strategy[i]) * rec(state, history + a) for i, a in enumerate(avail))

    total = 0.0
    for state, prob in game.chance_outcomes():
        total += prob * rec(state, "")
    return total


def best_response_value(trainer: CFRTrainer, br_player: int) -> float:
    """br_player のベスト応答の値を全決定論的戦略の列挙で求める。

    ベスト応答は同じ情報集合では同じ行動を取らねばならないので、情報集合数 ``n`` に対して
    ``|ACTIONS|^n`` 通りを列挙して最大値を返す。Kuhn (n=6, |A|=2) では 64 通り。

    Args:
        trainer: 学習済み CFRTrainer
        br_player: 0 か 1
    """
    game = trainer.game
    br_infosets = sorted(key for key in trainer.nodes if _belongs_to(game, key, br_player))
    num_actions = len(game.ACTIONS)

    best = -float("inf")
    for combo in product(range(num_actions), repeat=len(br_infosets)):
        strategy = dict(zip(br_infosets, combo))
        val = _evaluate(trainer, br_player, strategy)
        if val > best:
            best = val
    return best


def exploitability(trainer: CFRTrainer) -> float:
    """平均戦略の搾取可能性。2人ゼロ和なら (BR_0 + BR_1) / 2 で、均衡なら 0。"""
    br0 = best_response_value(trainer, 0)
    br1 = best_response_value(trainer, 1)
    return (br0 + br1) / 2
