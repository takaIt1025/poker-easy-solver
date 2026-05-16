"""Kuhn Poker: 2人・3カード・1ベットラウンドの最小ポーカー。

ルール:
- デッキは {J, Q, K} の3枚。各プレイヤーは 1 アンティし、1 枚配られる。
- P1 が先手で pass (チェック) か bet を選ぶ。
- P1 が pass した場合: P2 は pass (ショーダウン) か bet。P2 が bet した場合は P1 が pass (フォールド) か bet (コール)。
- P1 が bet した場合: P2 は pass (フォールド) か bet (コール)。

履歴は ``{'p', 'b'}`` の文字列で表す:
- ``'p'`` = pass (文脈により check または fold)
- ``'b'`` = bet (文脈により bet または call)

ターミナル履歴と P1 視点の利得:
- ``"pp"``  : ショーダウン (pot=2)、勝者 +1
- ``"pbp"`` : P1 フォールド、P1 は -1
- ``"pbb"`` : ショーダウン (pot=4)、勝者 +2
- ``"bp"``  : P2 フォールド、P1 は +1
- ``"bb"``  : ショーダウン (pot=4)、勝者 +2
"""

from itertools import permutations

CARDS: tuple[str, ...] = ("J", "Q", "K")
_RANK = {c: i for i, c in enumerate(CARDS)}
NUM_PLAYERS = 2
TERMINAL_HISTORIES: frozenset[str] = frozenset({"pp", "pbp", "pbb", "bp", "bb"})
ACTIONS: tuple[str, ...] = ("p", "b")


def chance_outcomes() -> list[tuple[tuple[str, str], float]]:
    """全ての (P1のカード, P2のカード) 配牌と一様確率を列挙する。"""
    deals = list(permutations(CARDS, 2))
    prob = 1.0 / len(deals)
    return [(deal, prob) for deal in deals]


def is_terminal(history: str) -> bool:
    return history in TERMINAL_HISTORIES


def current_player(history: str) -> int:
    """次に行動するプレイヤー番号 (0=P1, 1=P2)。ターミナルでは未定義。"""
    return len(history) % 2


def legal_actions(history: str) -> tuple[str, ...]:
    if is_terminal(history):
        raise ValueError(f"terminal history has no legal actions: {history!r}")
    return ACTIONS


def payoff(cards: tuple[str, str], history: str) -> float:
    """P1 視点の利得。P2 の利得はこの負値。"""
    if not is_terminal(history):
        raise ValueError(f"non-terminal history: {history!r}")

    p1_higher = _RANK[cards[0]] > _RANK[cards[1]]

    match history:
        case "pp":
            return 1.0 if p1_higher else -1.0
        case "pbp":
            return -1.0
        case "pbb" | "bb":
            return 2.0 if p1_higher else -2.0
        case "bp":
            return 1.0
        case _:
            raise AssertionError(f"unhandled terminal history: {history!r}")


def infoset_key(cards: tuple[str, str], history: str) -> str:
    """行動するプレイヤー視点の情報集合キー。自分のカードと公開された行動列のみで構成。"""
    player = current_player(history)
    return f"{cards[player]}:{history}"
