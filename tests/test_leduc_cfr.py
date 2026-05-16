"""Leduc Hold'em に Vanilla CFR を適用したときの動作・収束検証。

Leduc は Kuhn より大きい (288 情報集合) ため厳密な均衡値ではなく:
- 全 infoset のノードサイズが合法アクション数と一致すること
- 全 infoset の平均戦略が確率分布 (合計 1.0、非負) であること
- 反復を増やすと exploitability が減少すること

を検証する。
"""

import pytest

from poker_easy_solver.algorithms.cfr import CFRTrainer
from poker_easy_solver.algorithms.evaluation import exploitability
from poker_easy_solver.games import leduc


@pytest.fixture(scope="module")
def trainer_short() -> CFRTrainer:
    t = CFRTrainer(leduc)
    t.train(iterations=200)
    return t


@pytest.fixture(scope="module")
def trainer_long() -> CFRTrainer:
    t = CFRTrainer(leduc)
    t.train(iterations=2_000)
    return t


def test_expected_infoset_count(trainer_short):
    """Leduc の情報集合数は 288 (= 3×6 + 3×3×5×6)。"""
    # Round 1: 3 (own) × 6 (decision points: "", c, r, cr, rr, crr) = 18
    # Round 2: 3 (own) × 3 (public) × 5 (R1 endings) × 6 (decision points) = 270
    assert len(trainer_short.nodes) == 288


def test_all_infoset_nodes_have_correct_action_count(trainer_short):
    """各ノードのアクション数が ``legal_actions(history)`` と一致する。"""
    for key, node in trainer_short.nodes.items():
        history = key.partition(":")[2]
        expected = len(leduc.legal_actions(history))
        assert node.num_actions == expected, (
            f"infoset {key!r}: node has {node.num_actions} actions, "
            f"but legal_actions returns {expected}"
        )


def test_average_strategies_are_probability_distributions(trainer_short):
    """全 infoset の平均戦略が確率分布。"""
    for key, node in trainer_short.nodes.items():
        s = node.average_strategy()
        assert s.sum() == pytest.approx(1.0), f"{key}: sum={s.sum()}, strat={s}"
        assert (s >= 0).all(), f"{key} has negative probability: {s}"


def test_exploitability_decreases_with_more_iterations(trainer_short, trainer_long):
    """反復回数を増やすと exploitability は減少傾向にある (200 vs 2000)。"""
    e_short = exploitability(trainer_short)
    e_long = exploitability(trainer_long)
    assert e_long < e_short


def test_exploitability_is_non_negative(trainer_long):
    """exploitability は理論上 0 以上 (浮動小数の誤差は許容)。"""
    assert exploitability(trainer_long) >= -1e-9


def test_exploitability_below_threshold_after_2000_iterations(trainer_long):
    """2000 反復後の exploitability は実用的な閾値以下。

    Leduc は Kuhn より大きく Vanilla CFR の収束は遅いが、2000 反復で 0.5 以下になる。
    CFR+ (Phase 2 Step 3) ではこれより遥かに速く下がるはず。
    """
    assert exploitability(trainer_long) < 0.5
