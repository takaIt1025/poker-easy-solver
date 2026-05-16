"""Vanilla CFR と CFR+ の Leduc Hold'em における収束を比較する片対数プロット。

横軸: 反復回数 (片対数)
縦軸: exploitability (片対数)
2 本の曲線 (Vanilla / CFR+) を同一プロットに描画。

実行:
    python scripts/plot_cfr_vs_cfr_plus.py
    python scripts/plot_cfr_vs_cfr_plus.py --total 5000 --chunk 100
"""

import argparse
from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np

from poker_easy_solver.algorithms.cfr import CFRTrainer
from poker_easy_solver.algorithms.cfr_plus import CFRPlusTrainer
from poker_easy_solver.algorithms.evaluation import exploitability
from poker_easy_solver.games import leduc


def _trace(trainer, total: int, chunk: int, label: str) -> tuple[list[int], list[float]]:
    """``chunk`` ずつ学習しながら exploitability を記録する。"""
    iters: list[int] = []
    exps: list[float] = []
    done = 0
    while done < total:
        step = min(chunk, total - done)
        trainer.train(iterations=step)
        done += step
        exp = exploitability(trainer)
        iters.append(done)
        exps.append(exp)
        if done % (chunk * 5) == 0 or done == total:
            print(f"[{label}] iter={done:>5}, exploitability={exp:.6f}")
    return iters, exps


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--total", type=int, default=3_000, help="総反復回数")
    parser.add_argument("--chunk", type=int, default=50, help="exploitability 測定間隔")
    parser.add_argument(
        "--output",
        type=str,
        default="artifacts/leduc_cfr_vs_cfr_plus.png",
        help="出力 PNG パス",
    )
    args = parser.parse_args()

    print(f"Vanilla CFR を {args.total} 反復学習...")
    vanilla_iters, vanilla_exps = _trace(
        CFRTrainer(leduc), args.total, args.chunk, "Vanilla"
    )

    print(f"\nCFR+ を {args.total} 反復学習...")
    plus_iters, plus_exps = _trace(
        CFRPlusTrainer(leduc), args.total, args.chunk, "CFR+"
    )

    out = Path(args.output)
    out.parent.mkdir(parents=True, exist_ok=True)

    plt.figure(figsize=(9, 5.5))
    plt.loglog(vanilla_iters, vanilla_exps, marker="o", markersize=3, linewidth=1, label="Vanilla CFR")
    plt.loglog(plus_iters, plus_exps, marker="s", markersize=3, linewidth=1, label="CFR+")

    # O(1/√T) 参照線 (Vanilla の初期値を基準)
    iters_arr = np.array(vanilla_iters)
    ref_sqrt = vanilla_exps[0] * np.sqrt(vanilla_iters[0]) / np.sqrt(iters_arr)
    plt.loglog(iters_arr, ref_sqrt, "--", alpha=0.4, color="gray", label=r"$O(1/\sqrt{T})$")

    # O(1/T) 参照線 (CFR+ の初期値を基準)
    iters_arr2 = np.array(plus_iters)
    ref_lin = plus_exps[0] * plus_iters[0] / iters_arr2
    plt.loglog(iters_arr2, ref_lin, ":", alpha=0.4, color="gray", label=r"$O(1/T)$")

    plt.xlabel("Iterations (T)")
    plt.ylabel("Exploitability")
    plt.title("Vanilla CFR vs CFR+ convergence on Leduc Hold'em")
    plt.legend()
    plt.grid(True, which="both", alpha=0.3)
    plt.tight_layout()
    plt.savefig(out, dpi=150)
    print(f"\nsaved: {out}")


if __name__ == "__main__":
    main()
