"""Vanilla CFR (Counterfactual Regret Minimization).

Zinkevich et al. (2007) のアルゴリズムを 2人ゼロ和不完備情報ゲームに適用する実装。
ゲーム木を毎反復で完全走査する "Vanilla" 版 (MC サンプリングなし)。

ゲームモジュールは以下を公開している必要がある:

- ``ACTIONS``: 全行動 (tuple)
- ``NUM_PLAYERS = 2``
- ``chance_outcomes() -> [(state, prob), ...]``
- ``is_terminal(history) -> bool``
- ``current_player(history) -> int``  (0 か 1)
- ``legal_actions(history) -> tuple[str, ...]``
- ``payoff(state, history) -> float``  (プレイヤー 0 視点)
- ``infoset_key(state, history) -> str``

論文との対応:

- ``regret_sum``  ⇔  累積反実仮想後悔 R^T(I, a)
- ``strategy_sum``  ⇔  平均戦略の分子 Σ π_i^{σ^t}(I) σ^t(I, a)
- ``current_strategy()``  ⇔  Regret Matching σ^{T+1}(I, ·)
- ``average_strategy()``  ⇔  ナッシュ均衡に収束する σ̄^T(I, ·)
"""

import numpy as np

_Strategy = np.ndarray


class CFRNode:
    """1つの情報集合での累積後悔と累積戦略を保持する。"""

    __slots__ = ("regret_sum", "strategy_sum", "num_actions")

    def __init__(self, num_actions: int) -> None:
        self.regret_sum: _Strategy = np.zeros(num_actions)
        self.strategy_sum: _Strategy = np.zeros(num_actions)
        self.num_actions: int = num_actions

    def current_strategy(self) -> _Strategy:
        """正の累積後悔に比例した混合戦略を返す (Regret Matching)。

        全行動の正後悔が 0 の場合は一様分布にフォールバックする。
        """
        positive = np.maximum(self.regret_sum, 0.0)
        total = positive.sum()
        if total > 0.0:
            return positive / total
        return np.full(self.num_actions, 1.0 / self.num_actions)

    def average_strategy(self) -> _Strategy:
        """累積戦略を正規化した平均戦略 (収束対象)。"""
        total = self.strategy_sum.sum()
        if total > 0.0:
            return self.strategy_sum / total
        return np.full(self.num_actions, 1.0 / self.num_actions)


class CFRTrainer:
    """ゲームモジュールを受け取り、Vanilla CFR で均衡を学習する。

    使用例:
        trainer = CFRTrainer(kuhn)
        trainer.train(iterations=10000)
        print(trainer.expected_value())
    """

    def __init__(self, game) -> None:
        self.game = game
        self.nodes: dict[str, CFRNode] = {}

    # ------------------------------------------------------------------
    # 内部ヘルパ
    # ------------------------------------------------------------------

    def _get_node(self, key: str, num_actions: int) -> CFRNode:
        node = self.nodes.get(key)
        if node is None:
            node = CFRNode(num_actions)
            self.nodes[key] = node
        return node

    def _cfr(self, state, history: str, p0: float, p1: float) -> float:
        """1配牌に対する CFR の再帰本体。プレイヤー 0 視点の期待利得を返す。"""
        if self.game.is_terminal(history):
            return self.game.payoff(state, history)

        player = self.game.current_player(history)
        actions = self.game.legal_actions(history)
        key = self.game.infoset_key(state, history)
        node = self._get_node(key, len(actions))
        strategy = node.current_strategy()

        action_utils = np.zeros(len(actions))
        node_util = 0.0

        for i, a in enumerate(actions):
            new_history = history + a
            if player == 0:
                action_utils[i] = self._cfr(state, new_history, p0 * strategy[i], p1)
            else:
                action_utils[i] = self._cfr(state, new_history, p0, p1 * strategy[i])
            node_util += strategy[i] * action_utils[i]

        # 後悔と平均戦略の更新 (現在の行動プレイヤー視点)
        if player == 0:
            counterfactual_reach = p1
            own_reach = p0
            regrets = action_utils - node_util
        else:
            counterfactual_reach = p0
            own_reach = p1
            # P1 は P0 視点の利得を最小化したい → 符号反転
            regrets = -(action_utils - node_util)

        node.regret_sum += counterfactual_reach * regrets
        node.strategy_sum += own_reach * strategy

        return node_util

    def _evaluate(self, state, history: str) -> float:
        """学習済み平均戦略下でのプレイヤー 0 期待利得 (更新なし)。"""
        if self.game.is_terminal(history):
            return self.game.payoff(state, history)

        actions = self.game.legal_actions(history)
        key = self.game.infoset_key(state, history)
        node = self.nodes.get(key)
        if node is None:
            strategy = np.full(len(actions), 1.0 / len(actions))
        else:
            strategy = node.average_strategy()

        value = 0.0
        for i, a in enumerate(actions):
            value += float(strategy[i]) * self._evaluate(state, history + a)
        return value

    # ------------------------------------------------------------------
    # 公開 API
    # ------------------------------------------------------------------

    def train(self, iterations: int) -> dict[str, _Strategy]:
        """全配牌でフルツリー走査を ``iterations`` 回繰り返す。

        Returns:
            情報集合キー → 平均戦略 (numpy array)

        注意: 各 chance outcome の確率を初期 reach 確率 ``(p0, p1)`` に乗じて渡す。
        これにより counterfactual reach ``π_{-i}`` が chance prob を含む正しい値となり、
        確率の異なる chance outcome (Leduc 等) を持つゲームで正しく学習できる。
        Kuhn のように chance が一様な場合は定数倍になるだけで Regret Matching の
        正規化で打ち消されるため挙動は変わらない。
        """
        outcomes = self.game.chance_outcomes()
        for _ in range(iterations):
            for state, prob in outcomes:
                self._cfr(state, "", prob, prob)
        return {key: node.average_strategy() for key, node in self.nodes.items()}

    def expected_value(self) -> float:
        """学習済み平均戦略下でのプレイヤー 0 期待利得 (チャンス確率込み)。"""
        total = 0.0
        for state, prob in self.game.chance_outcomes():
            total += prob * self._evaluate(state, "")
        return total
