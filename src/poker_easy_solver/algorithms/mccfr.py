"""External Sampling MCCFR (Lanctot et al. 2009).

Vanilla CFR がゲーム木全体を毎反復で完全走査するのに対し、MCCFR は
**chance と相手の行動をサンプリング** し、自分の行動だけ全列挙する。

利点: 1 反復あたりの計算量が O(|tree|) から O(|depth| × |own_actions|) に縮む。
代償: サンプリング分散により、同じ精度に達するのにより多くの反復が必要。
正味: 大規模ゲーム (HULHE 等) で Vanilla CFR を桁違いに上回る (Lanctot 2009)。

CFR+ との差分は以下:

- **chance の扱い**: train で chance prob を初期 reach に注入する代わりに、
  毎反復で 1 つの chance outcome を確率に従ってサンプル
- **相手の行動**: 全列挙する代わりに 1 つをサンプル
- **counterfactual reach の明示乗算**: 不要 (サンプル分布で自然に重み付け)
- **alternating updates**: CFR+ と同じく 1 反復で片方のプレイヤーのみ更新

詳細: ``docs/papers/lanctot-2009-mccfr.md``
"""

import numpy as np

from poker_easy_solver.algorithms.cfr import CFRTrainer


class MCCFRTrainer(CFRTrainer):
    """External Sampling MCCFR で学習する Trainer。

    ``CFRTrainer`` を継承して chance outcome のキャッシュと RNG を保持し、
    ``_es_cfr`` (再帰本体) と ``train`` を新たに定義する。
    """

    def __init__(self, game, seed: int | None = None) -> None:
        super().__init__(game)
        self.rng = np.random.default_rng(seed)
        outcomes = game.chance_outcomes()
        self._chance_states = [s for s, _ in outcomes]
        self._chance_probs = np.array([p for _, p in outcomes], dtype=np.float64)

    def _es_cfr(self, state, history: str, training_player: int) -> float:
        """External Sampling CFR の再帰本体。

        ``training_player`` 視点の利得を返す。
        """
        if self.game.is_terminal(history):
            p0_util = self.game.payoff(state, history)
            return p0_util if training_player == 0 else -p0_util

        actions = self.game.legal_actions(history)
        cur = self.game.current_player(history)
        key = self.game.infoset_key(state, history)
        node = self._get_node(key, len(actions))
        strategy = node.current_strategy()

        if cur == training_player:
            # 自分のノード: 全行動を再帰し、regret/strategy を更新
            v_actions = np.empty(len(actions))
            v_total = 0.0
            for i, a in enumerate(actions):
                v_actions[i] = self._es_cfr(state, history + a, training_player)
                v_total += float(strategy[i]) * v_actions[i]

            # counterfactual reach は不要 (サンプリングで実現)
            node.regret_sum += v_actions - v_total
            node.strategy_sum += strategy
            return v_total

        # 相手のターン: 戦略に従い 1 アクションをサンプル
        a_idx = int(self.rng.choice(len(actions), p=strategy))
        return self._es_cfr(state, history + actions[a_idx], training_player)

    def train(self, iterations: int) -> dict[str, np.ndarray]:  # type: ignore[override]
        """``iterations`` 回、両プレイヤーを交互に外部サンプリングで更新する。

        各反復・各プレイヤーごとに 1 つの chance outcome を確率に従ってサンプリングする。
        """
        num_outcomes = len(self._chance_states)
        num_players = self.game.NUM_PLAYERS
        for _ in range(iterations):
            for player in range(num_players):
                idx = int(self.rng.choice(num_outcomes, p=self._chance_probs))
                state = self._chance_states[idx]
                self._es_cfr(state, "", player)
        return {key: node.average_strategy() for key, node in self.nodes.items()}
