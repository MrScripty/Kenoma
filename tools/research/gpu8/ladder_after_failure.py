#!/usr/bin/env python3
"""Lane GPU8: from a shift-ladder trace (`ladder_trace.py`'s input), how
many failed factorisations after a ladder's first failure the longer
estimate would have ruled out: the saving of further bound steps taken
only once a rung has failed.

Usage: ladder_after_failure.py TRACE
"""
import sys

sys.path.insert(0, __import__("os").path.dirname(__file__))
from ladder_trace import GROWTH, RUNGS, number, ruled  # noqa: E402


def main(path):
    with_failure = 0
    later_failures = 0
    later_saved = 0
    first_saved = 0
    for line in open(path):
        words = line.split()
        if not words or words[0] != "ladder":
            continue
        f = {words[i]: words[i + 1] for i in range(1, len(words) - 1, 2)}
        failed = int(f["failed"])
        if failed == 0:
            continue
        with_failure += 1
        sizes = [float(f["first_rung"]) * GROWTH**i for i in range(RUNGS)]
        first = int(f["ruled"])
        diagonal = number(f["diagonal"]) or 0.0
        values = [v for v in (number(f["longer"]), number(f["random"])) if v is not None]
        best = min(values) if values else None
        could = ruled(sizes, best, diagonal)
        rung = RUNGS if f["rung"] == "none" else int(f["rung"])
        could = min(could, rung)
        # The first failed rung is `first`; the later ones first+1 ...
        later_failures += failed - 1
        later_saved += max(0, could - (first + 1))
        first_saved += 1 if could > first else 0
    print(
        f"ladders with a failure {with_failure}; failures after the first {later_failures}, "
        f"of them ruled out by the longer estimates {later_saved}; first failures it rules "
        f"out {first_saved}"
    )


if __name__ == "__main__":
    main(sys.argv[1])
