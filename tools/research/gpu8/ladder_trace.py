#!/usr/bin/env python3
"""Lane GPU8: reads a shift-ladder trace (`KENOMA_SHIFT_TRACE`) and says
where the failed shifted factorisations fall, and how many a better lowest
eigenvalue bound would have ruled out.

Each trace line is one ladder search: the first rung's shift (N/m; the
others are 4, 16 and 64 times it), the bound the search used (`bound`, the
Rayleigh quotient after at most four LOBPCG steps), the steps it took, the
stiffness's largest diagonal entry (only when the bound was negative), the
rungs ruled out, the failed factorisations, the rung taken (`none`: the
positive stiffness), and two longer estimates made for the trace alone (40
steps from the same start, `longer`, and from a fixed pseudo-random start,
`random`).

Usage: ladder_trace.py TRACE
"""
import sys

GROWTH = 4.0
RUNGS = 4
RELATIVE_MARGIN = 1e-3
ABSOLUTE_MARGIN = 1e-10


def number(text):
    return None if text == "none" else float(text)


def ruled(sizes, bound, diagonal):
    """Rungs a bound rules out, as `shift_ladder::search` does."""
    if bound is None or bound >= 0.0 or diagonal is None:
        return 0
    count = 0
    for size in sizes:
        if size + bound <= -(RELATIVE_MARGIN * size + ABSOLUTE_MARGIN * diagonal):
            count += 1
        else:
            break
    return count


def main(path):
    rows = []
    with open(path) as trace:
        for line in trace:
            words = line.split()
            if not words or words[0] != "ladder":
                continue
            field = {words[i]: words[i + 1] for i in range(1, len(words) - 1, 2)}
            first = float(field["first_rung"])
            rows.append(
                {
                    "sizes": [first * GROWTH**i for i in range(RUNGS)],
                    "bound": number(field["bound"]),
                    "steps": int(field["steps"]),
                    "diagonal": number(field["diagonal"]),
                    "ruled": int(field["ruled"]),
                    "failed": int(field["failed"]),
                    "rung": None if field["rung"] == "none" else int(field["rung"]),
                    "longer": number(field["longer"]),
                    "random": number(field["random"]),
                }
            )
    n = len(rows)
    failed = sum(r["failed"] for r in rows)
    ruled_total = sum(r["ruled"] for r in rows)
    none = [r for r in rows if r["rung"] is None]
    print(f"ladders {n}; rungs ruled out {ruled_total}; failed factorisations {failed}")
    print(
        f"ladders ending with no rung (the positive stiffness): {len(none)}, "
        f"their failures {sum(r['failed'] for r in none)}"
    )
    found = [r for r in rows if r["rung"] is not None]
    print(
        f"ladders ending on a rung: {len(found)}, their failures "
        f"{sum(r['failed'] for r in found)}; rung taken "
        + ", ".join(f"{k}: {sum(1 for r in found if r['rung'] == k)}" for k in range(RUNGS))
    )
    steps = {}
    for r in rows:
        steps[r["steps"]] = steps.get(r["steps"], 0) + 1
    print("bound's steps: " + ", ".join(f"{k}: {v}" for k, v in sorted(steps.items())))
    # How many rungs could each estimate have ruled out (needs the diagonal,
    # which is only recorded when the plain bound was negative).
    for name in ("longer", "random", "best"):
        saved = 0
        wrong = 0
        for r in rows:
            if name == "best":
                values = [v for v in (r["bound"], r["longer"], r["random"]) if v is not None]
                value = min(values) if values else None
            else:
                value = r[name]
            diagonal = r["diagonal"]
            if diagonal is None:
                # The plain bound was not negative: the diagonal was not
                # read; estimate the margin from the sizes alone.
                diagonal = 0.0
            could = ruled(r["sizes"], value, diagonal)
            taken = r["rung"] if r["rung"] is not None else RUNGS
            # Ruling out past the rung taken would be wrong (a bound is an
            # upper bound, so it cannot happen but for rounding).
            if could > taken:
                wrong += 1
                could = taken
            saved += max(0, could - r["ruled"])
        print(f"with the {name} estimate: {saved} more rungs ruled out ({wrong} beyond the rung taken)")
    # Where the plain bound stood against the failed rungs.
    ratios = []
    for r in rows:
        if r["failed"] == 0:
            continue
        bound = r["bound"]
        for i in range(r["ruled"], r["ruled"] + r["failed"]):
            size = r["sizes"][i]
            ratios.append((-bound / size) if bound is not None else float("nan"))
    ratios.sort()
    if ratios:
        q = lambda f: ratios[min(len(ratios) - 1, int(f * (len(ratios) - 1)))]
        print(
            "failed rungs: (−bound) / shift, quantiles 10/50/90 %: "
            f"{q(0.1):.3g} {q(0.5):.3g} {q(0.9):.3g} (below 1: the bound did not reach the rung)"
        )


if __name__ == "__main__":
    main(sys.argv[1])
