"""Kuhn Poker での Vanilla CFR の収束プロット。

反復回数 vs Exploitability を片対数でプロットし、O(1/√T) 参照線と比較する。

実行:
    python scripts/plot_kuhn_convergence.py
    python scripts/plot_kuhn_convergence.py --total 50000 --chunk 200
"""

import argparse
from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np

from poker_easy_solver.algorithms.cfr import CFRTrainer
from poker_easy_solver.algorithms.evaluation import exploitability
from poker_easy_solver.games import kuhn


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--total", type=int, default=5_000, help="総反復回数")
    parser.add_argument("--chunk", type=int, default=50, help="exploitability 測定間隔")
    parser.add_argument(
        "--output", type=str, default="artifacts/kuhn_convergence.png", help="出力 PNG パス"
    )
    args = parser.parse_args()

    trainer = CFRTrainer(kuhn)
    iters: list[int] = []
    exps: list[float] = []

    done = 0
    while done < args.total:
        step = min(args.chunk, args.total - done)
        trainer.train(iterations=step)
        done += step
        exp = exploitability(trainer)
        iters.append(done)
        exps.append(exp)
        if done % (args.chunk * 10) == 0 or done == args.total:
            print(f"iter={done:>6}, exploitability={exp:.6f}")

    out = Path(args.output)
    out.parent.mkdir(parents=True, exist_ok=True)

    plt.figure(figsize=(8, 5))
    plt.loglog(iters, exps, marker="o", markersize=3, linewidth=1, label="Exploitability")

    # O(1/√T) 参照線
    iters_arr = np.array(iters)
    ref = exps[0] * np.sqrt(iters[0]) / np.sqrt(iters_arr)
    plt.loglog(iters_arr, ref, "--", alpha=0.5, label=r"$O(1/\sqrt{T})$ reference")

    plt.xlabel("Iterations (T)")
    plt.ylabel("Exploitability")
    plt.title("Vanilla CFR convergence on Kuhn Poker")
    plt.legend()
    plt.grid(True, which="both", alpha=0.3)
    plt.tight_layout()
    plt.savefig(out, dpi=150)
    print(f"saved: {out}")


if __name__ == "__main__":
    main()
