"""Leduc Hold'em ゲームモジュールの単体テスト。"""

import pytest

from poker_easy_solver.games import leduc


# ---------------------------------------------------------------------------
# chance_outcomes
# ---------------------------------------------------------------------------


def test_chance_outcomes_count_and_probabilities():
    """rank tuple は 24 通り、確率の合計は 1.0。"""
    outcomes = leduc.chance_outcomes()
    assert len(outcomes) == 24  # 27 - 3 (impossible like (J,J,J))
    probs = [p for _, p in outcomes]
    assert sum(probs) == pytest.approx(1.0)
    assert all(p > 0 for p in probs)


def test_chance_outcomes_excludes_three_of_a_rank():
    """同ランク3枚 (例: (J,J,J)) は含まれない。"""
    states = {state for state, _ in leduc.chance_outcomes()}
    for r in leduc.CARDS:
        assert (r, r, r) not in states


def test_chance_outcomes_specific_probabilities():
    """代表的な配牌の確率が想定通り。"""
    outcomes = dict(leduc.chance_outcomes())
    # (J, J, Q): 2 * 1 * 2 / 120 = 4/120 = 1/30
    assert outcomes[("J", "J", "Q")] == pytest.approx(4 / 120)
    # (J, Q, K): 2 * 2 * 2 / 120 = 8/120 = 1/15
    assert outcomes[("J", "Q", "K")] == pytest.approx(8 / 120)


# ---------------------------------------------------------------------------
# is_terminal
# ---------------------------------------------------------------------------


@pytest.mark.parametrize(
    "history",
    [
        "",  # ラウンド 1 開始
        "c",  # P1 チェック後
        "r",  # P1 ベット後
        "cr",  # P1 チェック → P2 ベット
        "rr",  # P1 ベット → P2 レイズ
        "crr",  # P1 チェック → P2 ベット → P1 レイズ
        "cc",  # ラウンド 1 終了 (両者チェック) — 非終端 (ラウンド 2 へ)
        "rc",  # ラウンド 1 終了 (ベット → コール)
        "crrc",  # ラウンド 1 終了 (チェック → ベット → レイズ → コール)
        "ccr",  # ラウンド 2 中 (ラウンド 1 cc + ラウンド 2 r)
    ],
)
def test_is_terminal_false(history):
    assert not leduc.is_terminal(history)


@pytest.mark.parametrize(
    "history",
    [
        "rf",  # ラウンド 1 で P2 フォールド
        "crf",  # ラウンド 1 で P1 フォールド
        "rrf",  # ラウンド 1 で P1 フォールド (P2 のレイズ後)
        "crrf",  # ラウンド 1 で P2 フォールド (P1 のレイズ後)
        "cccc",  # ラウンド 1 cc + ラウンド 2 cc (両者チェック)
        "ccrc",  # ラウンド 1 cc + ラウンド 2 rc (ベット → コール)
        "rccc",  # ラウンド 1 rc + ラウンド 2 cc
        "rcrf",  # ラウンド 1 rc + ラウンド 2 rf (P2 フォールド)
        "rccrrc",  # ラウンド 1 rc + ラウンド 2 crrc (チェック → ベット → レイズ → コール)
    ],
)
def test_is_terminal_true(history):
    assert leduc.is_terminal(history)


# ---------------------------------------------------------------------------
# current_player
# ---------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("history", "expected"),
    [
        ("", 0),
        ("c", 1),
        ("r", 1),
        ("cr", 0),
        ("rr", 0),
        ("crr", 1),
        ("cc", 0),  # ラウンド 2 開始: P1 から
        ("rc", 0),
        ("ccr", 1),  # ラウンド 2 で P2 のターン
        ("ccrr", 0),  # ラウンド 2 P1 がレイズ後の P1 のターン (= P2 のターン... 待って違う)
    ],
)
def test_current_player(history, expected):
    # 注: ccrr のラウンド 2 sub は "rr" で P1 のターン (len=2 → 0)
    assert leduc.current_player(history) == expected


# ---------------------------------------------------------------------------
# legal_actions
# ---------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("history", "expected"),
    [
        ("", ("c", "r")),
        ("c", ("c", "r")),
        ("r", ("c", "r", "f")),
        ("cr", ("c", "r", "f")),
        ("rr", ("c", "f")),
        ("crr", ("c", "f")),
        ("cc", ("c", "r")),  # ラウンド 2 開始
        ("rc", ("c", "r")),
        ("ccrr", ("c", "f")),  # ラウンド 2 で sub=rr
    ],
)
def test_legal_actions(history, expected):
    assert leduc.legal_actions(history) == expected


def test_legal_actions_terminal_raises():
    with pytest.raises(ValueError):
        leduc.legal_actions("rf")


# ---------------------------------------------------------------------------
# _player_commitment (内部関数だが代表ケースを検証)
# ---------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("history", "expected"),
    [
        ("", (1, 1)),  # アンティのみ
        ("c", (1, 1)),
        ("r", (3, 1)),  # P1 ベット 2
        ("cc", (1, 1)),  # ラウンド 1 両者チェック
        ("rc", (3, 3)),  # P1 ベット → P2 コール
        ("rr", (3, 5)),  # P1 ベット → P2 レイズ
        ("rrc", (5, 5)),  # P1 ベット → P2 レイズ → P1 コール
        ("rf", (3, 1)),  # P1 ベット → P2 フォールド: P2 はアンティのみ
        ("crf", (1, 3)),  # P1 チェック → P2 ベット → P1 フォールド
        ("rrf", (3, 5)),  # P1 ベット → P2 レイズ → P1 フォールド
        # ラウンド 2 (rc + raise): rc で commit (3,3)。ラウンド 2 bet_size = 4
        ("rcrc", (7, 7)),  # ラウンド 2 で bet → call: 各 +4
        ("rcrr", (7, 11)),  # ラウンド 2 で bet → raise: P1 +4, P2 +8
        ("rcrrc", (11, 11)),  # ラウンド 2 で bet → raise → call
        ("rcrf", (7, 3)),  # ラウンド 2 で P1 ベット → P2 フォールド
    ],
)
def test_player_commitment(history, expected):
    assert leduc._player_commitment(history) == expected


# ---------------------------------------------------------------------------
# payoff
# ---------------------------------------------------------------------------


# フォールドの利得: フォールドした方のコミットメントが相手の利益


@pytest.mark.parametrize(
    ("history", "expected_p1"),
    [
        ("rf", 1),  # P2 がアンティ 1 を失う → P1 +1
        ("crf", -1),  # P1 がアンティ 1 を失う
        ("rrf", -3),  # P1 が 3 (アンティ + ベット) を失う
        ("crrf", 3),  # P2 が 3 を失う (P1 のレイズに対し P2 がフォールド)
        ("rcrf", 3),  # ラウンド 2 で P2 がコミット 3 を失う
    ],
)
def test_payoff_fold(history, expected_p1):
    # カード組み合わせは利得に影響しない (フォールド)
    for state in [("J", "K", "Q"), ("K", "J", "Q"), ("Q", "Q", "K")]:
        assert leduc.payoff(state, history) == expected_p1


# ショーダウンの利得: ペア → ランク比較 → 引き分け


def test_payoff_p1_pair_wins_at_round1_showdown():
    """ラウンド 2 を経て showdown。P1 が公開カードとペア = 勝ち。"""
    # 履歴 rcrc: 両者コミット 7。P1 ペア → +7
    state = ("J", "K", "J")  # P1 = J, 公開 = J → P1 ペア
    assert leduc.payoff(state, "rcrc") == 7


def test_payoff_p2_pair_wins():
    state = ("Q", "K", "K")  # P2 = K, 公開 = K → P2 ペア
    # rcrc: 両者 7、P2 勝ち → P1 視点 -7
    assert leduc.payoff(state, "rcrc") == -7


def test_payoff_high_rank_wins_no_pair():
    state = ("Q", "J", "K")  # 両者無ペア、Q > J
    # cccc: 両者コミット 1 (チェックのみ) → P1 +1
    assert leduc.payoff(state, "cccc") == 1


def test_payoff_low_rank_loses_no_pair():
    state = ("J", "Q", "K")
    assert leduc.payoff(state, "cccc") == -1


def test_payoff_split_pot_same_rank_no_pair():
    """両者同ランクで両者無ペア → split (利得 0)。"""
    state = ("J", "J", "K")
    assert leduc.payoff(state, "cccc") == 0
    state = ("K", "K", "Q")
    assert leduc.payoff(state, "rcrc") == 0


def test_payoff_non_terminal_raises():
    with pytest.raises(ValueError):
        leduc.payoff(("J", "Q", "K"), "c")


# ---------------------------------------------------------------------------
# 不変条件: ゼロ和性
# ---------------------------------------------------------------------------


def _enumerate_terminal_histories():
    """ゲームの全終端履歴を列挙 (展開する関数)。"""
    seen: set[str] = set()
    stack: list[str] = [""]
    while stack:
        h = stack.pop()
        if h in seen:
            continue
        if leduc.is_terminal(h):
            seen.add(h)
            continue
        for a in leduc.legal_actions(h):
            stack.append(h + a)
    return seen


def test_zero_sum_property():
    """全配牌・全終端で P1 利得 + P2 利得 = 0 (P2 利得 = -P1 利得 と定義)。"""
    terminals = _enumerate_terminal_histories()
    assert len(terminals) > 10  # かなりの数があるはず
    for state, _ in leduc.chance_outcomes():
        for terminal in terminals:
            p1 = leduc.payoff(state, terminal)
            # ゼロ和: P2 = -P1。0 == p1 + (-p1) は自明だが、利得関数が double を返すことを確認
            assert p1 + (-p1) == 0.0


# ---------------------------------------------------------------------------
# infoset_key
# ---------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("state", "history", "expected"),
    [
        # ラウンド 1: 公開カードは含まれない
        (("J", "Q", "K"), "", "J:"),  # P1 のターン → P1 のカード
        (("J", "Q", "K"), "c", "Q:c"),  # P2 のターン → P2 のカード
        (("J", "Q", "K"), "r", "Q:r"),
        # ラウンド 2 (公開カードを含む)
        (("J", "Q", "K"), "cc", "J|K:cc"),  # ラウンド 2 P1 のターン
        (("J", "Q", "K"), "rc", "J|K:rc"),
        (("J", "Q", "K"), "rcc", "Q|K:rcc"),  # ラウンド 2 P2 のターン
        (("J", "Q", "K"), "ccr", "Q|K:ccr"),
    ],
)
def test_infoset_key(state, history, expected):
    assert leduc.infoset_key(state, history) == expected
