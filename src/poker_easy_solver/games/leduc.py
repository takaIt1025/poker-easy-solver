"""Leduc Hold'em: 2人・6カード・2ストリート・公開カード1枚の小ポーカー。

Tammelin (2014) や Bowling et al. (2015 Science) で用いられた不完備情報ゲーム
研究の標準ベンチマーク。

ルール:
- デッキ: ``J, J, Q, Q, K, K`` の 6 枚 (ランク3種類 × 2枚ずつ。スーツは区別しない)
- 2 人。各 1 アンティし、1 枚配られる (ante = 1)
- 第1ラウンド (preflop): ベットサイズ 2。P1 から行動
- ラウンド終了後、公開カード1枚が出る (flop 相当)
- 第2ラウンド (flop): ベットサイズ 4。P1 から行動
- 1 ラウンドあたり最大 2 ベットレベル (initial bet + 1 raise) まで
- ショーダウン:
  - 自分のランクが公開カードと同じ → "ペア"。ペアは無ペアより常に強い
  - ペアでなければランクの高い方が勝つ (K > Q > J)
  - 両者同ランクで両者無ペア → 引き分け (split, 利得 0)
  - 両者ペアは構造上不可能 (同ランク3枚は存在しない)

アクション記号 (文脈で意味が決まる):
- ``'c'`` = check (no bet to face) または call (bet to face)
- ``'r'`` = bet (no bet to face) または raise (bet to face)
- ``'f'`` = fold (bet to face かつ legal な時のみ)

履歴記号:
- ラウンド 1 と 2 を1つの文字列に連結 (区切り文字なし)。 例: ``"rc"`` = ラウンド 1
  P1 bet, P2 call → ラウンド 2 へ。 ``"rcc"`` = さらにラウンド 2 で P1 が check。
- ラウンドの区切りは、ラウンド 1 の non-fold 終端パターン (`cc`, `crc`, `crrc`,
  `rc`, `rrc`) を文字列の prefix として認識することで判定する。これら5つのパターンは
  互いに prefix 関係になく、最大長は 4 文字なので一意に分離できる
"""

from collections.abc import Iterable

CARDS: tuple[str, ...] = ("J", "Q", "K")
_RANK_VAL = {c: i for i, c in enumerate(CARDS)}
NUM_PLAYERS = 2

# c = check/call、r = bet/raise、f = fold。infoset ごとに合法集合は変わる
ACTIONS: tuple[str, ...] = ("c", "r", "f")

ANTE = 1
ROUND_BET_SIZE: dict[int, int] = {1: 2, 2: 4}

# ラウンド non-fold 終端パターン。互いに prefix 関係になく、最大長 4
_ROUND_END_NONFOLD: frozenset[str] = frozenset({"cc", "crc", "crrc", "rc", "rrc"})


# ---------------------------------------------------------------------------
# 履歴のパース
# ---------------------------------------------------------------------------


def _split_rounds(history: str) -> tuple[str, str | None]:
    """履歴をラウンド 1 と 2 に分割する。

    ラウンド 1 の non-fold 終端が文字列 prefix にあればそこで分割。
    なければ ``(history, None)`` (まだラウンド 1 内 か ラウンド 1 でフォールド)。
    """
    for p in (2, 3, 4):
        if p > len(history):
            break
        if history[:p] in _ROUND_END_NONFOLD:
            return history[:p], history[p:]
    return history, None


def _current_round_and_sub(history: str) -> tuple[int, str]:
    """``(round_number, sub_history_within_round)`` を返す。"""
    r1, r2 = _split_rounds(history)
    if r2 is None:
        return 1, r1
    return 2, r2


# ---------------------------------------------------------------------------
# 公開 API
# ---------------------------------------------------------------------------


def chance_outcomes() -> list[tuple[tuple[str, str, str], float]]:
    """全配牌の ``(P1ランク, P2ランク, 公開ランク)`` と確率を列挙する。

    rank レベルで列挙し、各ランクのデッキ内枚数からカード数ベースの確率を求める。
    """
    deck = {r: 2 for r in CARDS}
    total = 6 * 5 * 4  # 6 から 3 枚を順序付きで取る場合の数
    outcomes: list[tuple[tuple[str, str, str], float]] = []
    for r1 in CARDS:
        d1 = deck[r1]
        if d1 == 0:
            continue
        for r2 in CARDS:
            d2 = deck[r2] - (1 if r2 == r1 else 0)
            if d2 == 0:
                continue
            for pub in CARDS:
                d3 = deck[pub] - (1 if pub == r1 else 0) - (1 if pub == r2 else 0)
                if d3 == 0:
                    continue
                count = d1 * d2 * d3
                outcomes.append(((r1, r2, pub), count / total))
    return outcomes


def is_terminal(history: str) -> bool:
    """ゲームが終端かどうか。フォールド済み or ラウンド 2 の non-fold 終端で True。"""
    r1, r2 = _split_rounds(history)
    if r2 is None:
        # ラウンド 1 のみ。フォールドが終わってない限り続行
        return r1.endswith("f")
    # ラウンド 2 内
    return r2.endswith("f") or r2 in _ROUND_END_NONFOLD


def current_player(history: str) -> int:
    """次に行動するプレイヤー番号 (0=P1, 1=P2)。各ラウンド共に P1 が先手。"""
    if is_terminal(history):
        raise ValueError(f"terminal history has no current player: {history!r}")
    _, sub = _current_round_and_sub(history)
    return len(sub) % 2


def legal_actions(history: str) -> tuple[str, ...]:
    if is_terminal(history):
        raise ValueError(f"terminal history has no legal actions: {history!r}")
    _, sub = _current_round_and_sub(history)
    match sub:
        case "":
            return ("c", "r")
        case "c":
            return ("c", "r")
        case "r":
            return ("c", "r", "f")
        case "cr":
            return ("c", "r", "f")
        case "rr":
            return ("c", "f")
        case "crr":
            return ("c", "f")
        case _:
            raise ValueError(f"unexpected sub-history: {sub!r} (in {history!r})")


def infoset_key(state: tuple[str, str, str], history: str) -> str:
    """行動するプレイヤー視点の情報集合キー。

    ラウンド 1 では自分のカードと履歴のみ (公開カードは未知)。
    ラウンド 2 では自分のカード+公開カード+履歴。

    キーフォーマット: ``"<own>:<history>"`` (ラウンド 1) または
    ``"<own>|<public>:<history>"`` (ラウンド 2)。

    パートナーモジュール (CFR / evaluation) は ``key.partition(":")[2]`` で
    history 部分を取り出すため、必ず ``:`` の右側に history を置く。
    """
    p1_card, p2_card, public = state
    player = current_player(history)
    own = p1_card if player == 0 else p2_card
    round_num, _ = _current_round_and_sub(history)
    if round_num == 1:
        return f"{own}:{history}"
    return f"{own}|{public}:{history}"


# ---------------------------------------------------------------------------
# 利得計算
# ---------------------------------------------------------------------------


def _apply_round(commit: list[int], sub: str, bet_size: int) -> None:
    """サブ履歴を順に適用して両プレイヤーの累積コミットを in-place 更新する。"""
    round_start = (commit[0], commit[1])
    levels = [0, 0]  # このラウンド内での「ラウンド開始からの追加額」

    for i, a in enumerate(sub):
        actor = i % 2
        if a == "f":
            break
        other = 1 - actor
        if a == "c":
            # 相手のレベルに合わせる (check は両方 0 のまま、call は match)
            levels[actor] = levels[other]
        elif a == "r":
            # 相手のレベル + bet_size まで上げる
            levels[actor] = levels[other] + bet_size
        else:
            raise ValueError(f"unexpected action {a!r} in sub {sub!r}")

    commit[0] = round_start[0] + levels[0]
    commit[1] = round_start[1] + levels[1]


def _player_commitment(history: str) -> tuple[int, int]:
    """履歴の時点で各プレイヤーが投入したチップ数を返す。"""
    commit = [ANTE, ANTE]
    r1, r2 = _split_rounds(history)
    _apply_round(commit, r1, ROUND_BET_SIZE[1])
    if r2 is not None:
        _apply_round(commit, r2, ROUND_BET_SIZE[2])
    return commit[0], commit[1]


def payoff(state: tuple[str, str, str], history: str) -> float:
    """P1 視点の利得。P2 の利得はこの負値。"""
    if not is_terminal(history):
        raise ValueError(f"non-terminal history: {history!r}")

    c1, c2 = _player_commitment(history)
    p1_card, p2_card, public = state

    if history.endswith("f"):
        # フォールドした方のコミットメントが相手の利得になる
        _, sub = _current_round_and_sub(history)
        folder = (len(sub) - 1) % 2
        if folder == 0:
            return -float(c1)
        return float(c2)

    # ショーダウン
    p1_paired = p1_card == public
    p2_paired = p2_card == public
    if p1_paired and p2_paired:
        # 構造的に発生しないが念のため
        return 0.0
    if p1_paired:
        return float(c2)
    if p2_paired:
        return -float(c1)
    # 両者無ペア
    if _RANK_VAL[p1_card] > _RANK_VAL[p2_card]:
        return float(c2)
    if _RANK_VAL[p1_card] < _RANK_VAL[p2_card]:
        return -float(c1)
    return 0.0  # 同ランク無ペア = split
