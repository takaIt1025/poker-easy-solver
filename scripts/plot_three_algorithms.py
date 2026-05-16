"""Vanilla CFR / CFR+ / MCCFR の Leduc Hold'em における収束を比較する片対数プロット。

- 反復回数の意味は各アルゴリズムで異なる:
  - Vanilla CFR: 1 反復 = 全 chance × 全 tree 走査 (両プレイヤー同時更新)
  - CFR+: 1 反復 = 全 chance × 全 tree 走査 × 2 (交互更新)
  - MCCFR (External Sampling): 1 反復 = 1 サンプル chance × tree 走査 × 2 (交互更新)
- そのため反復回数 vs exploitability では MCCFR が桁違いに多く反復することになる
- 同時に wall-clock 時間 vs exploitability の比較も併記する

実行:
    python scripts/plot_three_algorithms.py
    python scripts/plot_three_algorithms.py --cfr-total 3000 --mccfr-total 30000
"""

import argparse
import time
from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np

from poker_easy_solver.algorithms.cfr import CFRTrainer
from poker_easy_solver.algorithms.cfr_plus import CFRPlusTrainer
from poker_easy_solver.algorithms.evaluation import exploitability
from poker_easy_solver.algorithms.mccfr import MCCFRTrainer
from poker_easy_solver.games import leduc


def _trace(trainer, total: int, chunk: int, label: str) -> tuple[list[int], list[float], list[float]]:
    """``chunk`` ずつ学習しながら exploitability と累積 wall-clock を記録する。"""
    iters: list[int] = []
    exps: list[float] = []
    elapsed: list[float] = []
    total_elapsed = 0.0
    done = 0
    while done < total:
        step = min(chunk, total - done)
        t0 = time.time()
        trainer.train(iterations=step)
        total_elapsed += time.time() - t0
        done += step
        exp = exploitability(trainer)
        iters.append(done)
        exps.append(exp)
        elapsed.append(total_elapsed)
        if done % (chunk * 5) == 0 or done == total:
            print(f"[{label}] iter={done:>6}, exp={exp:.5f}, time={total_elapsed:.1f}s")
    return iters, exps, elapsed


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--cfr-total", type=int, default=2_000)
    parser.add_argument("--cfr-chunk", type=int, default=50)
    parser.add_argument("--mccfr-total", type=int, default=30_000)
    parser.add_argument("--mccfr-chunk", type=int, default=1_000)
    parser.add_argument("--seed", type=int, default=42, help="MCCFR の再現性用 RNG シード")
    parser.add_argument(
        "--output",
        type=str,
        default="artifacts/leduc_three_algorithms.png",
        help="出力 PNG パス",
    )
    args = parser.parse_args()

    print(f"Vanilla CFR を {args.cfr_total} 反復学習...")
    cfr_i, cfr_e, cfr_t = _trace(
        CFRTrainer(leduc), args.cfr_total, args.cfr_chunk, "Vanilla"
    )

    print(f"\nCFR+ を {args.cfr_total} 反復学習...")
    plus_i, plus_e, plus_t = _trace(
        CFRPlusTrainer(leduc), args.cfr_total, args.cfr_chunk, "CFR+"
    )

    print(f"\nMCCFR を {args.mccfr_total} 反復学習...")
    mccfr_i, mccfr_e, mccfr_t = _trace(
        MCCFRTrainer(leduc, seed=args.seed),
        args.mccfr_total,
        args.mccfr_chunk,
        "MCCFR",
    )

    out = Path(args.output)
    out.parent.mkdir(parents=True, exist_ok=True)

    # 2 つのプロット (iter, wall-clock)
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(14, 5.5))

    # --- 左: exploitability vs iterations ---
    ax1.loglog(cfr_i, cfr_e, marker="o", markersize=3, linewidth=1, label="Vanilla CFR")
    ax1.loglog(plus_i, plus_e, marker="s", markersize=3, linewidth=1, label="CFR+")
    ax1.loglog(mccfr_i, mccfr_e, marker="^", markersize=3, linewidth=1, label="MCCFR (ES)")
    ax1.set_xlabel("Iterations")
    ax1.set_ylabel("Exploitability")
    ax1.set_title("Convergence per iteration\n(NOTE: 1 iter != equal work across algorithms)")
    ax1.legend()
    ax1.grid(True, which="both", alpha=0.3)

    # --- 右: exploitability vs wall-clock time ---
    ax2.loglog(cfr_t, cfr_e, marker="o", markersize=3, linewidth=1, label="Vanilla CFR")
    ax2.loglog(plus_t, plus_e, marker="s", markersize=3, linewidth=1, label="CFR+")
    ax2.loglog(mccfr_t, mccfr_e, marker="^", markersize=3, linewidth=1, label="MCCFR (ES)")
    ax2.set_xlabel("Wall-clock time (s)")
    ax2.set_ylabel("Exploitability")
    ax2.set_title("Convergence per wall-clock time (practical comparison)")
    ax2.legend()
    ax2.grid(True, which="both", alpha=0.3)

    fig.suptitle("Vanilla CFR vs CFR+ vs MCCFR on Leduc Hold'em")
    fig.tight_layout()
    fig.savefig(out, dpi=150)
    print(f"\nsaved: {out}")


if __name__ == "__main__":
    main()
