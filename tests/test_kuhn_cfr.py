"""Vanilla CFR を Kuhn Poker に適用した時の収束性テスト。

Kuhn のナッシュ均衡は α ∈ [0, 1/3] でパラメータ化される一族で表されるが、
- P1 期待利得 = -1/18
- Q は P1 が決してベットしない
- K の bet 頻度は J (ブラフ) の 3 倍
- P2 の J ブラフ頻度・Q コール頻度はそれぞれ 1/3
など α に依存しない性質を検証する。
"""

import numpy as np
import pytest

from poker_easy_solver.algorithms.cfr import CFRTrainer
from poker_easy_solver.games import kuhn

ITERATIONS = 10_000

# ACTIONS = ("p", "b"): index 0 = pass, index 1 = bet
PASS, BET = 0, 1


@pytest.fixture(scope="module")
def trained() -> CFRTrainer:
    trainer = CFRTrainer(kuhn)
    trainer.train(iterations=ITERATIONS)
    return trainer


def _strategy(trainer: CFRTrainer, key: str) -> np.ndarray:
    return trainer.nodes[key].average_strategy()


def test_p1_expected_value_converges_to_minus_one_eighteenth(trained):
    """P1 期待利得は -1/18 ≈ -0.0556 に収束する。"""
    ev = trained.expected_value()
    assert ev == pytest.approx(-1 / 18, abs=0.01)


def test_all_12_infosets_visited(trained):
    """全 12 情報集合 (3 cards × 4 decision points) が訪問されている。"""
    expected = {f"{c}:{h}" for c in kuhn.CARDS for h in ("", "p", "b", "pb")}
    assert expected == set(trained.nodes.keys())


def test_p1_with_Q_never_bets_at_root(trained):
    """P1 が Q を持ったときの最初の手番では常にチェック。"""
    s = _strategy(trained, "Q:")
    assert s[PASS] > 0.95


def test_p1_K_bet_is_three_times_J_bluff(trained):
    """P1 の K bet 頻度 = J (ブラフ) bet 頻度 × 3。"""
    j_bet = _strategy(trained, "J:")[BET]
    k_bet = _strategy(trained, "K:")[BET]
    # J がほぼベットしない (α が 0 近傍に収束) 場合は比率テストが不安定なのでスキップ
    if j_bet > 0.02:
        assert k_bet / j_bet == pytest.approx(3.0, rel=0.25)


def test_p1_K_at_root_bets_more_than_J(trained):
    """K のベット頻度は J を上回る (バリュー > ブラフ頻度)。"""
    j_bet = _strategy(trained, "J:")[BET]
    k_bet = _strategy(trained, "K:")[BET]
    assert k_bet >= j_bet


def test_p1_J_folds_after_check_bet(trained):
    """check-bet 系列で J を持つ P1 はほぼ常にフォールド。"""
    s = _strategy(trained, "J:pb")
    assert s[PASS] > 0.95


def test_p1_K_calls_after_check_bet(trained):
    """check-bet 系列で K を持つ P1 はほぼ常にコール。"""
    s = _strategy(trained, "K:pb")
    assert s[BET] > 0.95


def test_p2_K_bets_after_check(trained):
    """P2 が K を持ったときの P1 のチェック後はほぼ常にベット (バリュー)。"""
    s = _strategy(trained, "K:p")
    assert s[BET] > 0.95


def test_p2_J_bluffs_one_third_after_check(trained):
    """P2 が J を持ったときの P1 のチェック後、1/3 でブラフベット。"""
    s = _strategy(trained, "J:p")
    assert s[BET] == pytest.approx(1 / 3, abs=0.05)


def test_p2_Q_always_checks_back(trained):
    """P2 が Q を持ったときの P1 のチェック後は常にチェック (薄いミドル)。"""
    s = _strategy(trained, "Q:p")
    assert s[PASS] > 0.95


def test_p2_J_folds_after_bet(trained):
    """P2 が J を持ったときの P1 のベット後はほぼ常にフォールド。"""
    s = _strategy(trained, "J:b")
    assert s[PASS] > 0.95


def test_p2_K_calls_after_bet(trained):
    """P2 が K を持ったときの P1 のベット後はほぼ常にコール。"""
    s = _strategy(trained, "K:b")
    assert s[BET] > 0.95


def test_p2_Q_calls_one_third_after_bet(trained):
    """P2 が Q を持ったときの P1 のベット後、1/3 でコール。"""
    s = _strategy(trained, "Q:b")
    assert s[BET] == pytest.approx(1 / 3, abs=0.05)


def test_strategies_sum_to_one(trained):
    """全ノードの平均戦略は確率分布 (合計 1.0)。"""
    for key, node in trained.nodes.items():
        s = node.average_strategy()
        assert s.sum() == pytest.approx(1.0), f"{key}: {s}"
        assert (s >= 0).all(), f"{key}: {s}"
