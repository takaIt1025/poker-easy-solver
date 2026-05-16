"""CFR+ (Tammelin 2014) — Vanilla CFR の実用的改良版。

Vanilla CFR (``algorithms.cfr``) からの差分は以下の 3 点のみ:

1. **Regret Matching+**: 累積後悔そのものを毎反復で ``max(0, ·)`` にクリップする
   (Vanilla CFR は戦略生成時のみクリップ)。過去の悪い経験を引きずらない
2. **交互更新 (Alternating updates)**: 1反復で片方のプレイヤーの後悔だけ更新する。
   両プレイヤーを次の反復で交互に更新する
3. **線形重み付き平均 (Linear averaging)**: 反復 ``t`` の戦略に重み ``t`` を付けて平均を取る
   (Vanilla CFR は等重み)。後半の精緻化された戦略を重視できる

理論バウンド O(1/√T) は Vanilla CFR と同じだが、実測上は劇的に速い (しばしば O(1/T))。
Bowling et al. (2015) Science の Heads-up Limit Hold'em 完全解はこれが基盤。

詳細: ``docs/papers/tammelin-2014-cfrplus.md``
"""

import numpy as np

from poker_easy_solver.algorithms.cfr import CFRTrainer


class CFRPlusTrainer(CFRTrainer):
    """CFR+ で学習する Trainer。

    ``CFRTrainer`` を継承し、``_cfr`` (再帰本体) と ``train`` を override する。
    ノード構造 (``CFRNode``) や評価系 (``_evaluate``, ``expected_value``) は共通。
    """

    def _cfr(  # type: ignore[override]
        self,
        state,
        history: str,
        p0: float,
        p1: float,
        training_player: int,
        iteration: int,
    ) -> float:
        """CFR+ の再帰本体。プレイヤー 0 視点の期待利得を返す。

        Args:
            training_player: 0 か 1。この反復で後悔・戦略累積を更新するプレイヤー
            iteration: 1-indexed のイテレーション番号。線形重み付き平均で係数として使う
        """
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
                action_utils[i] = self._cfr(
                    state, new_history, p0 * strategy[i], p1,
                    training_player=training_player, iteration=iteration,
                )
            else:
                action_utils[i] = self._cfr(
                    state, new_history, p0, p1 * strategy[i],
                    training_player=training_player, iteration=iteration,
                )
            node_util += strategy[i] * action_utils[i]

        # 交互更新: 現手番が training_player のときだけ更新
        if player == training_player:
            if player == 0:
                counterfactual_reach = p1
                own_reach = p0
                regrets = action_utils - node_util
            else:
                counterfactual_reach = p0
                own_reach = p1
                regrets = -(action_utils - node_util)

            # Regret Matching+: 累積後悔そのものを 0 にクリップ
            node.regret_sum = np.maximum(0.0, node.regret_sum + counterfactual_reach * regrets)

            # 線形重み付き平均: 反復 t に重み t を付ける
            node.strategy_sum += iteration * own_reach * strategy

        return node_util

    def train(self, iterations: int) -> dict[str, np.ndarray]:  # type: ignore[override]
        """全配牌でフルツリー走査を ``iterations`` 回。各反復で両プレイヤーを交互に更新。

        Returns:
            情報集合キー → 平均戦略 (numpy array)

        chance prob を初期 reach に乗じる扱いは Vanilla CFR と同じ
        (``CFRTrainer.train`` のドキュメント参照)。
        """
        outcomes = self.game.chance_outcomes()
        num_players = self.game.NUM_PLAYERS
        for t in range(1, iterations + 1):
            for training_player in range(num_players):
                for state, prob in outcomes:
                    self._cfr(
                        state, "", prob, prob,
                        training_player=training_player, iteration=t,
                    )
        return {key: node.average_strategy() for key, node in self.nodes.items()}
