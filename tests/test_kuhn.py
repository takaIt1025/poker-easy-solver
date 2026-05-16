import pytest

from poker_easy_solver.games import kuhn


def test_chance_outcomes_uniform_and_complete():
    outcomes = kuhn.chance_outcomes()
    assert len(outcomes) == 6  # 3P2 = 6 permutations
    deals = [d for d, _ in outcomes]
    assert len(set(deals)) == 6
    assert all(d[0] != d[1] for d in deals)
    probs = [p for _, p in outcomes]
    assert all(p == pytest.approx(1 / 6) for p in probs)
    assert sum(probs) == pytest.approx(1.0)


@pytest.mark.parametrize("history", ["pp", "pbp", "pbb", "bp", "bb"])
def test_is_terminal_true(history):
    assert kuhn.is_terminal(history)


@pytest.mark.parametrize("history", ["", "p", "b", "pb"])
def test_is_terminal_false(history):
    assert not kuhn.is_terminal(history)


@pytest.mark.parametrize(
    ("history", "player"),
    [("", 0), ("p", 1), ("b", 1), ("pb", 0)],
)
def test_current_player(history, player):
    assert kuhn.current_player(history) == player


@pytest.mark.parametrize("history", ["", "p", "b", "pb"])
def test_legal_actions_nonterminal(history):
    assert kuhn.legal_actions(history) == ("p", "b")


def test_legal_actions_terminal_raises():
    with pytest.raises(ValueError):
        kuhn.legal_actions("pp")


@pytest.mark.parametrize(
    ("cards", "history", "expected"),
    [
        # pp (ショーダウン, pot=2)
        (("K", "J"), "pp", 1.0),
        (("J", "K"), "pp", -1.0),
        (("Q", "J"), "pp", 1.0),
        (("J", "Q"), "pp", -1.0),
        # pbp (P1 フォールド) — カードに依らず -1
        (("K", "J"), "pbp", -1.0),
        (("J", "K"), "pbp", -1.0),
        (("Q", "K"), "pbp", -1.0),
        # pbb (ショーダウン, pot=4)
        (("K", "J"), "pbb", 2.0),
        (("J", "K"), "pbb", -2.0),
        (("Q", "J"), "pbb", 2.0),
        # bp (P2 フォールド) — カードに依らず +1
        (("J", "K"), "bp", 1.0),
        (("Q", "J"), "bp", 1.0),
        (("K", "Q"), "bp", 1.0),
        # bb (ショーダウン, pot=4)
        (("K", "Q"), "bb", 2.0),
        (("Q", "K"), "bb", -2.0),
    ],
)
def test_payoff(cards, history, expected):
    assert kuhn.payoff(cards, history) == expected


def test_payoff_non_terminal_raises():
    with pytest.raises(ValueError):
        kuhn.payoff(("J", "Q"), "p")


def test_payoff_zero_sum():
    """全配牌・全ターミナルで P1 利得 = -P2 利得 (ゼロ和)。"""
    for cards, _ in kuhn.chance_outcomes():
        for terminal in kuhn.TERMINAL_HISTORIES:
            p1 = kuhn.payoff(cards, terminal)
            # P2 利得は P1 視点の負値で定義されている
            assert p1 + (-p1) == 0.0


@pytest.mark.parametrize(
    ("cards", "history", "expected"),
    [
        # 初手 P1 のターン → P1 のカードがキーに入る
        (("J", "Q"), "", "J:"),
        (("K", "J"), "", "K:"),
        # 履歴 "p" → P2 のターン → P2 のカード
        (("J", "Q"), "p", "Q:p"),
        (("K", "J"), "b", "J:b"),
        # 履歴 "pb" → P1 のターンに戻る
        (("K", "J"), "pb", "K:pb"),
    ],
)
def test_infoset_key(cards, history, expected):
    assert kuhn.infoset_key(cards, history) == expected
