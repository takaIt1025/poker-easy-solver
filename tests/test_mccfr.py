"""External Sampling MCCFR の収束性検証。

サンプリング由来の分散があるため、CFR+ より多めの反復回数を要する。
Kuhn では既知均衡 (P1 EV = -1/18) に十分な精度で収束、Leduc では
exploitability が反復で単調に下がる傾向を確認する。
"""

import pytest

from poker_easy_solver.algorithms.evaluation import exploitability
from poker_easy_solver.algorithms.mccfr import MCCFRTrainer
from poker_easy_solver.games import kuhn, leduc

# サンプリング由来の分散があるため、再現性のためにシードを固定する
SEED = 42


@pytest.fixture(scope="module")
def kuhn_trainer() -> MCCFRTrainer:
    trainer = MCCFRTrainer(kuhn, seed=SEED)
    trainer.train(iterations=20_000)
    return trainer


@pytest.fixture(scope="module")
def leduc_trainer() -> MCCFRTrainer:
    trainer = MCCFRTrainer(leduc, seed=SEED)
    trainer.train(iterations=20_000)
    return trainer


# ---------------------------------------------------------------------------
# Kuhn
# ---------------------------------------------------------------------------


def test_kuhn_p1_ev_converges_to_minus_one_eighteenth(kuhn_trainer):
    """MCCFR でも Kuhn の P1 期待利得は -1/18 に近づく (サンプリング分散考慮で広めの誤差)。"""
    ev = kuhn_trainer.expected_value()
    assert ev == pytest.approx(-1 / 18, abs=0.02)


def test_kuhn_all_12_infosets_visited(kuhn_trainer):
    expected = {f"{c}:{h}" for c in kuhn.CARDS for h in ("", "p", "b", "pb")}
    assert expected == set(kuhn_trainer.nodes.keys())


def test_kuhn_exploitability_reasonable(kuhn_trainer):
    """20000 反復後の exploitability は実用的な水準に収束する。"""
    assert exploitability(kuhn_trainer) < 0.05


def test_kuhn_p1_Q_almost_never_bets(kuhn_trainer):
    """Q を持つ P1 はほぼ常にチェック (Vanilla CFR と同じ均衡性質)。"""
    s = kuhn_trainer.nodes["Q:"].average_strategy()
    assert s[0] > 0.9


def test_kuhn_strategies_are_probability_distributions(kuhn_trainer):
    for key, node in kuhn_trainer.nodes.items():
        s = node.average_strategy()
        assert s.sum() == pytest.approx(1.0), f"{key}: {s}"
        assert (s >= 0).all()


# ---------------------------------------------------------------------------
# Leduc
# ---------------------------------------------------------------------------


def test_leduc_all_infoset_nodes_have_correct_action_count(leduc_trainer):
    """各 infoset のノードサイズが ``legal_actions`` の長さと一致 (可変アクション)。"""
    for key, node in leduc_trainer.nodes.items():
        history = key.partition(":")[2]
        expected = len(leduc.legal_actions(history))
        assert node.num_actions == expected


def test_leduc_average_strategies_are_probability_distributions(leduc_trainer):
    for key, node in leduc_trainer.nodes.items():
        s = node.average_strategy()
        assert s.sum() == pytest.approx(1.0), f"{key}: sum={s.sum()}"
        assert (s >= 0).all()


def test_leduc_exploitability_decreases_with_more_iterations():
    """MCCFR も反復で exploitability が減少する。"""
    short = MCCFRTrainer(leduc, seed=SEED)
    short.train(iterations=1_000)
    e_short = exploitability(short)

    long_ = MCCFRTrainer(leduc, seed=SEED)
    long_.train(iterations=10_000)
    e_long = exploitability(long_)

    assert e_long < e_short
