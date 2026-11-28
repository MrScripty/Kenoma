#!/usr/bin/env python3
"""Joint round 16: one weighted fit of the forearm's fitted parameters against the measured elbow and forearm rigs.

    python3 -I tools/research/jr16/rig_fit.py scan            one parameter at a time, the readings printed
    python3 -I tools/research/jr16/rig_fit.py fit [--start P=V,...]   the weighted least-squares fit
    python3 -I tools/research/jr16/rig_fit.py once P=V,...    one evaluation, the residuals printed

Build first (the measure profile, as the long tests are run):

    cargo test --profile measure --features biomech/parallel -p biomech_arm --test real_elbow_round3 \\
        --test real_elbow_round4 --test real_elbow_round9 --no-run

Joint round 15 seated the ulnar head in the radius's sigmoid notch, which turned the forearm's rotation axis 0.7 deg
and moved the distal radio-ulnar pivot 2.5 mm. The lead's decision (2026-11-27): re-tune the parameters that were
fitted on the atlas's open joint, all at once against every measured rig, without loosening a measured band. Each
evaluation runs the rigs as the tests run them, through their environment switches (`ELBOW_VARIANT` for the play's
head, `FOREARM_PATHS` for the ring net; `crates/biomech_arm/tests/common/`), and reads their printed numbers.

Parameters (section 3 of reports/joint-round16.md):
  ring_a, ring_p, ring_l  the proximal radio-ulnar ring net of the forearm's fibres, N/mm (`RING_NET_PIVOT`; fitted
                          in joint round 13 to biewener2019 in the model's own rig, on the open joint);
  offset                  the radial head's centre off the forearm's axis, mm (derived in R17 from baeyens2006's
                          1.96 mm over matsuki2010's arc: 1.00; kim2011's static 1.17 mm gives 0.60), bounded 0.60-1.12
                          (kim2011's value to baeyens2006's mean + 1 SD);
  lateral_at              the rotation in which that centre lies straight lateral of the axis, deg (constructed 0 in
                          R17: no source gives it), bounded -90 to 90.
The oval head's long axis (`deschrijver2019`, 33.46 +/- 13.91 deg, 27 adults) is a measured mean and stays.
The defaults below are the adopted values (`RadialPlay::jr16`: offset 1.12, lateral_at -15; joint round 4's were
1.00 and 0). The adopted run: `grid` (offset x lateral_at) and a fine `once` scan of lateral_at at offset 1.12, the
ring held at its own rig's values (`fit --free offset,lateral_at` stalls on the film's discrete readings); outputs
`out_rig_grid.txt` and `out_rig_scan.txt` (`out_rig_fit5.txt`: the five-parameter `fit` on the same model). `grid`
takes `--start P=V,...` for the values it does not vary.

Residuals, each (model - measured mean) / measured SD, the like-for-like readings of the rigs (sources in RESIDUALS).
"""
import glob
import json
import math
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
DEPS = os.path.join(ROOT, "target", "measure", "deps")

# name: (default, low, high, finite-difference step)
PARAMS = {
    "ring_a": (25.6, 5.0, 60.0, 2.0),
    "ring_p": (24.0, 5.0, 60.0, 2.0),
    "ring_l": (55.6, 20.0, 120.0, 4.0),
    "offset": (1.12, 0.60, 1.12, 0.06),
    # joint round 17's adopted pose (`RadialPlay::jr17`; joint round 16's was -15)
    "lateral_at": (-25.0, -90.0, 90.0, 10.0),
}

# reading: (measured mean, SD, source and how)
RESIDUALS = {
    "T4h mean": (57.8, 13.0, "smithson2021 (full): 57.8 %, SE 4.6 over 8 limbs, SD 13.0"),
    **{f"T6h {f:.0f} {r:+.0f}": (77.0, 33.0, "smithson2021 (full): ulnotrochlear film area 77 +/- 33 mm2")
       for f in (0, 30, 60, 90) for r in (-45, 0, 45)},
    "T4k": (57.2, 18.2, "kahmann2023 (full): 57.2 +/- 18.2 % at 1,000 N, 8 elbows"),
    "Markolf varus": (18.3, 10.3, "markolf1998, shepard2001jbjs, markolf2000 (abstracts): means 7.0, 20.9, 27; their "
                      "mean and SD (constructed)"),
    "Markolf neutral": (75.0, 2.0, "pfaeffle2005 (abstract): 75 +/- 2 %"),
    "Markolf free": (90.0, 2.6, "markolf1998, shepard2001jbjs, markolf2000: means 88.2, 88.9, 93; their mean and SD "
                     "(constructed)"),
    "Roth intact secant": (1.335, 0.12, "roth2021 (full): two groups' torque at 5 deg / 5 deg, 1.25 and 1.42; their "
                           "mean and SD (constructed)"),
    "Roth released secant": (0.52, 0.20, "roth2021: 0.38 and 0.66; their mean and SD (constructed)"),
    "Roth intact slope": (2.225, 0.74, "roth2021: 2.29 +/- 0.57 and 2.16 +/- 0.88 (n 10 each), pooled"),
    "Roth released slope": (1.075, 0.52, "roth2021: 0.91 +/- 0.34 and 1.24 +/- 0.65 (n 10 each), pooled"),
    "Solitro intact slope": (1.52, 0.51, "solitro2021 (full): 1.52 +/- 0.51 N m/deg, 12"),
    "Solitro AOL slope": (1.26, 0.32, "solitro2021: 1.26 +/- 0.32"),
    "Solitro neutral zone": (3.69, 1.65, "solitro2021: +3.69 +/- 1.65 deg at 0.5 N m"),
    "Biewener anterior": (1.5, 1.08, "biewener2019 (full): 1.5 +/- 1.08 mm, 8"),
    "Biewener lateral": (0.7, 1.28, "biewener2019: 0.7 +/- 1.28 mm"),
    "Biewener posterior": (1.6, 1.57, "biewener2019: 1.6 +/- 1.57 mm"),
    "T5m 0 N": (1.17, 0.56, "kim2011 (abstract): 1.17 +/- 0.56 mm, 12 elbows, static CT"),
    "T5m 10 N": (1.17, 0.56, "kim2011, as above (joint round 5: 0 and 10 N decide)"),
}


def binary(test):
    found = [p for p in glob.glob(os.path.join(DEPS, f"{test}-*")) if not p.endswith(".d")]
    if not found:
        raise SystemExit(f"build {test} first (see the docstring)")
    return max(found, key=os.path.getmtime)


def environment(p):
    env = dict(os.environ)
    env["RADIAL_PLAY"] = "r17"
    env["RAYON_NUM_THREADS"] = env.get("RAYON_NUM_THREADS", "4")
    env["ELBOW_VARIANT"] = f"offset:{p['offset']:.4f}+lateral-at:{p['lateral_at']:.3f}"
    # Joint round 17: the default forearm has the distal radio-ulnar joint's contact.
    env["FOREARM_PATHS"] = f"pivoted-contact+ring-net:{p['ring_a']:.3f},{p['ring_p']:.3f},{p['ring_l']:.3f}"
    env["FOREARM_VARIANT"] = "9"  # round 9: the FOREARM_PATHS variant only
    return env


def run(test, filters, env):
    out = []
    for f in filters:
        r = subprocess.run(["nice", "-n", "10", binary(test), "--include-ignored", "--nocapture", "--test-threads", "1", f],
                           env=env, capture_output=True, text=True)
        out.append(r.stdout + r.stderr)
    return "\n".join(out)


NUM = r"([-+]?[0-9]*\.?[0-9]+)"
# The round-9 variant's label: `FOREARM_PATHS`, or the default's name when the asked paths are the default's (joint
# round 17: `pivoted-contact` is the default).
LABEL = r"(?:FOREARM_PATHS|pivoted, lax, with the distal joint's contact \(round 17, default\))"


def readings(p):
    env = environment(p)
    text9 = run("real_elbow_round9", ["t4h_hand_loaded_share_with_t2_and_t6_rejudged", "t4k_radial_share_in_kahmanns",
                                      "t4h_alignment_dependence_against_markolf"], env)
    text3 = run("real_elbow_round3", ["valgus_rigs_at_90_against_roth_and_solitro",
                                      "radial_head_under_40_n_against_biewener"], env)
    text4 = run("real_elbow_round4", ["t5_head_travel_with_the_muscles_acting"], env)
    r = {}
    m = re.search(r"T4h " + LABEL + r": mean radial share by film " + NUM, text9)
    r["T4h mean"] = float(m.group(1)) if m else float("nan")
    for f in (0, 30, 60, 90):
        for rot in (-45, 0, 45):
            m = re.search(rf"T4h {LABEL} +{f}° rot +{re.escape(f'{rot:+d}')}°: .*ulnotrochlear {NUM} mm²", text9)
            r[f"T6h {f} {rot:+d}"] = float(m.group(1)) if m else float("nan")
    m = re.search(r"T4h " + LABEL + r": mean .*T2h (pass|FAIL)", text9)
    r["T2h"] = m.group(1) if m else "?"
    m = re.search(r"T4k " + LABEL + r" pron \+60° +1000 N: radial share by film " + NUM, text9)
    r["T4k"] = float(m.group(1)) if m else float("nan")
    for key, label in (("varus", "varus, 2 mm gap"), ("neutral", "held at rest"), ("free", r"free \(valgus\)")):
        m = re.search(rf"Markolf {LABEL} {label}: proximal-radius share by axial component {NUM}", text9)
        r[f"Markolf {key}"] = float(m.group(1)) if m else float("nan")
    for state, key in (("intact", "intact"), ("AB released", "released")):
        m = re.search(rf"Roth \[none\] {state}, slides free: torque at 5° {NUM} N·m \([^)]*\); secant {NUM} N·m/° "
                      rf"\([^)]*\) \w+; slope 2.5-5° {NUM}", text3)
        r[f"Roth {key} secant"] = float(m.group(2)) if m else float("nan")
        r[f"Roth {key} slope"] = float(m.group(3)) if m else float("nan")
        m = re.search(rf"Roth \[none\] {state}, all held: torque at 5° {NUM} N·m \([^)]*\); secant {NUM}", text3)
        r[f"Roth {key} secant, all held"] = float(m.group(2)) if m else float("nan")
    m = re.search(rf"Solitro \[none\] capsule \+ LCL on: intact slope {NUM} N·m/° .*AOL cut slope {NUM} .*neutral zone "
                  rf"\+{NUM}° .*secant at 2 N·m {NUM}", text3)
    if m:
        r["Solitro intact slope"], r["Solitro AOL slope"] = float(m.group(1)), float(m.group(2))
        r["Solitro neutral zone"], r["Solitro secant"] = float(m.group(3)), float(m.group(4))
    for key in ("anterior", "lateral", "posterior"):
        m = re.search(rf"radial head, 40 N {key}: moves {NUM} mm", text3)
        r[f"Biewener {key}"] = float(m.group(1)) if m else float("nan")
    for load in (0, 10):
        m = re.search(rf"T5m default \(the definition's play\) +{load} N: travel supination to pronation {NUM} mm", text4)
        r[f"T5m {load} N"] = float(m.group(1)) if m else float("nan")
    return r


def residuals(r, p):
    z = []
    for key, (mean, sd, _) in RESIDUALS.items():
        v = r.get(key, float("nan"))
        z.append((v - mean) / sd if v == v else 10.0)  # a missing reading (no balance) costs 10 SD
    # one-sided: solitro2021's derived secant at 2 N m is at most 0.41 (R16 section 3)
    s = r.get("Solitro secant", float("nan"))
    z.append(max(0.0, (s - 0.41) / 0.05) if s == s else 10.0)
    return z


def verdicts(r):
    """The tests' own pass marks for the readings the lead named (bands as the tests hold them)."""
    t6 = sum(1 for k, v in r.items() if k.startswith("T6h ") and 44.0 <= v <= 110.0)
    return (f"T4h {r['T4h mean']:.1f} % (44.8-70.8) {'pass' if 44.8 <= r['T4h mean'] <= 70.8 else 'FAIL'}; "
            f"T6h {t6} of 12; T4k {r['T4k']:.1f} % (39.0-75.4); Roth released secant {r['Roth released secant']:.2f} "
            f"(0.38-0.66) {'pass' if 0.38 <= r['Roth released secant'] <= 0.66 else 'FAIL'}, intact "
            f"{r['Roth intact secant']:.2f} (1.25-1.42); T5m {r['T5m 0 N']:.2f} / {r['T5m 10 N']:.2f} mm (kim2011 "
            f"0.61-1.73); Biewener {r['Biewener anterior']:.2f} / {r['Biewener lateral']:.2f} / "
            f"{r['Biewener posterior']:.2f} (each +/- 0.15); Markolf {r['Markolf varus']:.1f} / "
            f"{r['Markolf neutral']:.1f} / {r['Markolf free']:.1f}")


def parse(text):
    p = {k: v[0] for k, v in PARAMS.items()}
    for part in filter(None, (text or "").split(",")):
        k, v = part.split("=")
        p[k] = float(v)
    return p


def show(p):
    return ", ".join(f"{k} {p[k]:.3f}" for k in PARAMS)


def cost_of(p, cache):
    key = tuple(round(p[k], 6) for k in PARAMS)
    if key not in cache:
        r = readings(p)
        z = residuals(r, p)
        cache[key] = (r, z, sum(x * x for x in z))
        print(f"   run {show(p)}: misfit {cache[key][2]:.2f}", flush=True)
    return cache[key]


def solve(A, b):
    n = len(b)
    M = [row[:] + [b[i]] for i, row in enumerate(A)]
    for i in range(n):
        piv = max(range(i, n), key=lambda r: abs(M[r][i]))
        M[i], M[piv] = M[piv], M[i]
        if abs(M[i][i]) < 1e-12:
            continue
        for r in range(n):
            if r != i:
                f = M[r][i] / M[i][i]
                M[r] = [a - f * c for a, c in zip(M[r], M[i])]
    return [M[i][n] / M[i][i] if abs(M[i][i]) > 1e-12 else 0.0 for i in range(n)]


def fit(start, free):
    cache = {}
    p = dict(start)
    r, z, cost = cost_of(p, cache)
    lam = 1e-2
    for it in range(12):
        # forward differences, each step towards the inside of the bounds
        cols = []
        for k in free:
            _, lo, hi, h = PARAMS[k]
            q = dict(p)
            q[k] = p[k] + h if p[k] + h <= hi else p[k] - h
            zq = cost_of(q, cache)[1]
            cols.append([(a - b) / (q[k] - p[k]) for a, b in zip(zq, z)])
        A = [[sum(ci[m] * cj[m] for m in range(len(z))) for cj in cols] for ci in cols]
        g = [sum(ci[m] * z[m] for m in range(len(z))) for ci in cols]
        improved = False
        for _ in range(6):
            Al = [[A[i][j] + (lam * (A[i][i] + 1e-9) if i == j else 0.0) for j in range(len(free))]
                  for i in range(len(free))]
            step = solve(Al, [-x for x in g])
            q = dict(p)
            for k, s in zip(free, step):
                _, lo, hi, _ = PARAMS[k]
                q[k] = min(hi, max(lo, p[k] + s))
            rq, zq, cq = cost_of(q, cache)
            if cq < cost - 1e-3:
                p, r, z, cost = q, rq, zq, cq
                lam = max(lam / 3, 1e-4)
                improved = True
                break
            lam *= 4
        print(f"## iteration {it + 1}: misfit {cost:.2f}; {show(p)}", flush=True)
        if not improved:
            break
    return p, r, z, cost


def report(label, p, r, z):
    print(f"\n## {label}: {show(p)}; misfit {sum(x * x for x in z):.2f}")
    print("reading | model | measured mean (SD) | residual (SD)")
    for (key, (mean, sd, _)), zi in zip(RESIDUALS.items(), z):
        print(f"{key} | {r.get(key, float('nan')):.3f} | {mean} ({sd}) | {zi:+.2f}")
    print(f"Solitro secant at 2 N m | {r.get('Solitro secant', float('nan')):.2f} | <= 0.41 | {z[-1]:+.2f}")
    print(f"Roth secants, all held | {r.get('Roth intact secant, all held', float('nan')):.2f} / "
          f"{r.get('Roth released secant, all held', float('nan')):.2f} | 1.25-1.42 / 0.38-0.66 | (not in the fit)")
    print("verdicts: " + verdicts(r))


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "once"
    if mode == "once":
        p = parse(sys.argv[2] if len(sys.argv) > 2 else "")
        r = readings(p)
        report("evaluation", p, r, residuals(r, p))
    elif mode == "scan":
        base = parse("")
        r = readings(base)
        report("defaults", base, r, residuals(r, base))
        for k, (v, lo, hi, h) in PARAMS.items():
            for value in sorted({max(lo, v - 3 * h), min(hi, v + 3 * h)}):
                q = dict(base)
                q[k] = value
                rq = readings(q)
                zq = residuals(rq, q)
                print(f"\n{k} = {value:.3f}: misfit {sum(x * x for x in zq):.2f}; " + verdicts(rq), flush=True)
    elif mode == "grid":
        # the play's head over its bounded ranges (the ring net at its start), misfit and verdicts
        base = parse(sys.argv[sys.argv.index("--start") + 1] if "--start" in sys.argv else "")
        rows = []
        for offset in (0.60, 0.70, 0.80, 0.90, 1.00, 1.12):
            for lateral in (-60.0, -45.0, -30.0, -15.0, 0.0, 15.0, 30.0, 45.0, 60.0):
                q = dict(base, offset=offset, lateral_at=lateral)
                rq = readings(q)
                zq = residuals(rq, q)
                rows.append((sum(x * x for x in zq), offset, lateral))
                print(f"offset {offset:.2f} lateral_at {lateral:+5.1f}: misfit {rows[-1][0]:.2f}; " + verdicts(rq),
                      flush=True)
        best = min(rows)
        print(f"least misfit {best[0]:.2f} at offset {best[1]:.2f} mm, lateral_at {best[2]:+.0f} deg")
    elif mode == "fit":
        start = parse(sys.argv[sys.argv.index("--start") + 1] if "--start" in sys.argv else "")
        free = [k for k in PARAMS if "--free" not in sys.argv
                or k in sys.argv[sys.argv.index("--free") + 1].split(",")]
        r0 = readings(start)
        report("start", start, r0, residuals(r0, start))
        p, r, z, cost = fit(start, free)
        report("fitted", p, r, z)
        out = {"generated_by": "tools/research/jr16/rig_fit.py", "report":
               "docs/plans/accurate-arm-baseline/reports/joint-round16.md", "free": free,
               "start": start, "fitted": p, "misfit": cost, "readings": r,
               "residuals": dict(zip(list(RESIDUALS) + ["Solitro secant (one-sided)"], z))}
        with open(os.path.join(HERE, "out_rig_fit.json"), "w") as fh:
            fh.write(json.dumps(out, indent=1) + "\n")


if __name__ == "__main__":
    main()
