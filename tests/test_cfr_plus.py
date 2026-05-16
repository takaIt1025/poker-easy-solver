"""CFR+ (Tammelin 2014) の収束性検証。

- Kuhn では既知均衡 P1 EV = -1/18 に収束
- Leduc では Vanilla CFR より少ない反復で同程度の exploitability を達成
"""

import pytest

from poker_easy_solver.algorithms.cfr import CFRTrainer
from poker_easy_solver.algorithms.cfr_plus import CFRPlusTrainer
from poker_easy_solver.algorithms.evaluation import exploitability
from poker_easy_solver.games import kuhn, leduc


# ---------------------------------------------------------------------------
# Kuhn: CFR+ は既知均衡に収束する
# ---------------------------------------------------------------------------


@pytest.fixture(scope="module")
def kuhn_cfr_plus() -> CFRPlusTrainer:
    trainer = CFRPlusTrainer(kuhn)
    trainer.train(iterations=2_000)  # Vanilla の 1/5 で同等以上の精度
    return trainer


def test_kuhn_p1_ev_converges_to_minus_one_eighteenth(kuhn_cfr_plus):
    """Kuhn の P1 期待利得は -1/18 ≈ -0.0556 に収束 (Vanilla CFR と同じ均衡)。"""
    ev = kuhn_cfr_plus.expected_value()
    assert ev == pytest.approx(-1 / 18, abs=0.005)


def test_kuhn_all_12_infosets_visited(kuhn_cfr_plus):
    expected = {f"{c}:{h}" for c in kuhn.CARDS for h in ("", "p", "b", "pb")}
    assert expected == set(kuhn_cfr_plus.nodes.keys())


def test_kuhn_exploitability_very_small(kuhn_cfr_plus):
    """CFR+ は Vanilla より高速収束。2000 反復で exploitability < 0.005 を期待。"""
    assert exploitability(kuhn_cfr_plus) < 0.005


def test_kuhn_p1_Q_almost_never_bets(kuhn_cfr_plus):
    """Q を持つ P1 は最初の手番でほぼ常にチェック (均衡性質)。"""
    s = kuhn_cfr_plus.nodes["Q:"].average_strategy()
    assert s[0] > 0.97  # pass


def test_kuhn_p2_J_bluffs_one_third(kuhn_cfr_plus):
    s = kuhn_cfr_plus.nodes["J:p"].average_strategy()
    assert s[1] == pytest.approx(1 / 3, abs=0.03)


def test_kuhn_p2_Q_calls_one_third(kuhn_cfr_plus):
    s = kuhn_cfr_plus.nodes["Q:b"].average_strategy()
    assert s[1] == pytest.approx(1 / 3, abs=0.03)


def test_kuhn_strategies_are_probability_distributions(kuhn_cfr_plus):
    for key, node in kuhn_cfr_plus.nodes.items():
        s = node.average_strategy()
        assert s.sum() == pytest.approx(1.0), f"{key}: {s}"
        assert (s >= 0).all()


# ---------------------------------------------------------------------------
# Leduc: CFR+ は Vanilla CFR より高速に収束する
# ---------------------------------------------------------------------------


@pytest.fixture(scope="module")
def leduc_cfr_plus_500() -> CFRPlusTrainer:
    trainer = CFRPlusTrainer(leduc)
    trainer.train(iterations=500)
    return trainer


def test_leduc_cfr_plus_all_infosets_have_correct_action_count(leduc_cfr_plus_500):
    """全 infoset のノードサイズが ``legal_actions`` の長さと一致 (可変アクション)。"""
    for key, node in leduc_cfr_plus_500.nodes.items():
        history = key.partition(":")[2]
        expected = len(leduc.legal_actions(history))
        assert node.num_actions == expected


def test_leduc_cfr_plus_average_strategies_are_probability_distributions(leduc_cfr_plus_500):
    for key, node in leduc_cfr_plus_500.nodes.items():
        s = node.average_strategy()
        assert s.sum() == pytest.approx(1.0), f"{key}: sum={s.sum()}"
        assert (s >= 0).all()


def test_leduc_cfr_plus_at_least_as_good_as_vanilla_at_2000_iterations():
    """十分な反復 (2000) では CFR+ の exploitability は Vanilla 以下。

    早期 (500 反復程度) では Leduc 規模だと有意な差が見えにくいが、2000 反復で
    CFR+ の優位が出てくることを保証する最小実証。CFR+ の真価が見える詳細な
    比較プロットは ``scripts/plot_cfr_vs_cfr_plus.py`` 側で。
    """
    vanilla = CFRTrainer(leduc)
    vanilla.train(iterations=2_000)
    e_vanilla = exploitability(vanilla)

    cfr_plus = CFRPlusTrainer(leduc)
    cfr_plus.train(iterations=2_000)
    e_plus = exploitability(cfr_plus)

    assert e_plus <= e_vanilla, f"CFR+ {e_plus} should be ≤ Vanilla {e_vanilla}"


def test_leduc_cfr_plus_exploitability_non_negative(leduc_cfr_plus_500):
    assert exploitability(leduc_cfr_plus_500) >= -1e-9
