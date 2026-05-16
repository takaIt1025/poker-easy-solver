"""Phase 1 学習スクリプト: Kuhn Poker を Vanilla CFR で解いて平均戦略を表示する。

実行:
    python scripts/train_kuhn.py
    python scripts/train_kuhn.py --iterations 50000
"""

import argparse

from poker_easy_solver.algorithms.cfr import CFRTrainer
from poker_easy_solver.games import kuhn


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--iterations", type=int, default=10_000)
    args = parser.parse_args()

    trainer = CFRTrainer(kuhn)
    trainer.train(iterations=args.iterations)
    ev = trainer.expected_value()

    theoretical = -1 / 18
    print(f"反復回数:      {args.iterations}")
    print(f"P1 期待利得:   {ev:+.6f}  (理論均衡 = {theoretical:+.6f}, 誤差 = {ev - theoretical:+.6f})")
    print()
    print("平均戦略 (情報集合 = 'カード:行動履歴'):")
    print(f"  {'infoset':<10} {'pass':>10} {'bet':>10}")
    print("  " + "-" * 32)

    decision_points = ("", "p", "b", "pb")
    for history in decision_points:
        actor = "P1" if len(history) % 2 == 0 else "P2"
        suffix = f"  ({actor})"
        for card in kuhn.CARDS:
            key = f"{card}:{history}"
            s = trainer.nodes[key].average_strategy()
            print(f"  {key:<10} {s[0]:>10.4f} {s[1]:>10.4f}{suffix if card == 'J' else ''}")
        print()


if __name__ == "__main__":
    main()
