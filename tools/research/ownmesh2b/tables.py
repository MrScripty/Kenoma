#!/usr/bin/env python3
"""Own-mesh stage 1b: which hand bones resolve, and the carpal joint spaces against Andreassen's three CT wrists
(standard library only).

    python3 -I tools/research/ownmesh2b/tables.py [--write]

Reads out/d<d>_hand.json, out/d<d>_spaces.json, out/andreassen_spaces.json, stage 1's donor metadata
(`../ownmesh1/out/d<d>_measure.json`), the joint fit's CT spaces (`../jr15/ct_relations.json`, `andreassen2026data`)
and joint round 19's CT bias (`../jr19/out_ct_bias.json`, its rules in `../jr19/ct_bias.py`, imported). Prints the
tables (out_tables.txt with --write) and, with --write, ownmesh2b_bones.csv and ownmesh2b_spaces.csv.

A bone is **resolved** in a donor (constructed rule) when all hold:
  - its registered prior fits the donor's bone surface (share of its outer surface within 1 mm >= 0.6);
  - at least 70 % of the registered prior's inside lies in the bone's label (the label is where the prior is);
  - its volume against the prior's, divided by the donor's median of that ratio over its 27 hand bones (the donor's
    size and the 200 HU edge's partial volume), lies in 0.67-1.5;
  - its label is one piece (the largest 6-connected piece holds 90 % or more).
A **space** is read in a donor when both bones are resolved and the two labels nowhere touch through voxels at or
above the level on both sides (`fused_mm2` 0); otherwise the CT does not resolve the joint at that level (fused).

The comparison with the joint fit's CT windows (like for like):
  A. raw: both are least distances between CT bone surfaces. Andreassen's are read on the authors' smoothed meshes
     vertex to vertex (`ct_relations.py`); `andreassen_spaces.py` re-reads them vertex to surface, as here;
  B. joint round 19's bias b (cartilage on both facing bones less the three wrists' mean space; or the
     intercarpal mean; or twice the radiocarpal per-surface bias) added to each MULTIS space, against the window
     joint round 20 builds from the same two files: the three wrists' range moved by b, its half-width widened in
     quadrature by b's uncertainty u (computed here from the merged inputs, the rule of `jr20/windows.py`);
  C. the same rules of `ct_bias.py` with the MULTIS spaces in place of the three wrists' (MULTIS's own bias), and
     the window that gives: the MULTIS range moved by its own bias, widened by its uncertainty.
"""
import csv
import json
import math
import os
import statistics as st
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
OUT = os.path.join(HERE, "out")
sys.path.insert(0, os.path.join(ROOT, "tools", "research", "jr19"))
import ct_bias as CB  # noqa: E402

DONORS = ("004", "005", "006", "007", "008", "009", "010", "011", "012")
CARPALS = ["Scaphoid", "Lunate", "Triquetrum", "Pisiform", "Trapezium", "Trapezoid", "Capitate", "Hamate"]
FIT_MIN, INSIDE_MIN, VOL_LO, VOL_HI, PIECE_MIN = 0.6, 0.7, 0.67, 1.5, 0.9
LEVEL = "half"


def load(name):
    with open(os.path.join(OUT, name)) as fh:
        return json.load(fh)


def resolved(hand):
    ratios = [e["segmentation"].get("volume_ratio") for e in hand["bones"].values()]
    med = st.median([r for r in ratios if r])
    out = {}
    for b, e in hand["bones"].items():
        s = e["segmentation"]
        why = []
        if not s.get("seed_voxels"):
            why.append("no seed")
        else:
            if s["fit_share_1mm"] < FIT_MIN:
                why.append("prior fit")
            if s.get("prior_inside_share", 0) < INSIDE_MIN:
                why.append("prior outside label")
            r = (s.get("volume_ratio") or 0) / med
            if not VOL_LO <= r <= VOL_HI:
                why.append(f"volume {r:.2f}")
            if s.get("largest_piece_share", 0) < PIECE_MIN:
                why.append("pieces")
        out[b] = why
    return out, med


def mean_sd(v):
    if not v:
        return None, None
    return st.mean(v), (st.stdev(v) if len(v) > 1 else None)


def fmt(x, nd=2):
    return "-" if x is None else f"{x:.{nd}f}"


def main():
    write = "--write" in sys.argv
    lines = []

    def say(s=""):
        lines.append(s)
        print(s)

    hands, spaces, meta, res = {}, {}, {}, {}
    for d in DONORS:
        if not os.path.exists(os.path.join(OUT, f"d{d}_hand.json")):
            continue
        hands[d] = load(f"d{d}_hand.json")
        spaces[d] = load(f"d{d}_spaces.json")
        with open(os.path.join(ROOT, "tools", "research", "ownmesh1", "out", f"d{d}_measure.json")) as fh:
            m = json.load(fh)
        meta[d] = {k: m[k] for k in ("sex", "age", "height_cm", "mass_kg")}
        res[d] = resolved(hands[d])
    ds = list(hands)
    say("## 1. Donors: metadata, CT spacing, the half-maximum level, the wrist's posture")
    say("donor | sex | age | height cm | slice x pixel mm | carpal edge / soft tissue HU | L_half HU | "
        "flexion deg | radial deviation deg | volume ratio median")
    for d in ds:
        s = spaces[d]
        p = s["posture"] or {}
        sp = s["spacing_zyx_mm"]
        say(f"{d} | {meta[d]['sex']} | {meta[d]['age']:.0f} | {meta[d]['height_cm']:.1f} | {sp[0]:.2f} x {sp[1]:.2f}"
            f" | {s['carpal_edge_hu']:.0f} / {s['soft_tissue_hu']:.0f} | {s['levels_hu']['half']:.0f} | "
            f"{fmt(p.get('flexion_deg'), 1)} | {fmt(p.get('radial_deviation_deg'), 1)} | {res[d][1]:.3f}")
    say()
    say("## 2. Hand bones resolved, by donor (rule in the docstring); failures with their reasons")
    bones = list(next(iter(hands.values()))["bones"])
    rows_b = []
    say("bone | resolved in | failed: donor (reason)")
    for b in bones:
        ok = [d for d in ds if not res[d][0][b]]
        bad = [f"{d} ({', '.join(res[d][0][b])})" for d in ds if res[d][0][b]]
        say(f"{b} | {len(ok)} of {len(ds)} | {'; '.join(bad) or '-'}")
        for d in ds:
            e = hands[d]["bones"][b]
            s = e["segmentation"]
            rows_b.append({"donor": d, "bone": b, "resolved": int(not res[d][0][b]), "why_not": ";".join(res[d][0][b]),
                           "participant": s.get("participant"), "fit_share_1mm": s.get("fit_share_1mm"),
                           "prior_inside_share": s.get("prior_inside_share"), "volume_ratio": s.get("volume_ratio"),
                           "largest_piece_share": s.get("largest_piece_share"),
                           "volume_mm3": e.get("volume_mm3"), "length_mm": e.get("length_mm"),
                           "head_radius_mm": e.get("head_radius_mm"),
                           "euler": (e.get("mesh") or {}).get("euler")})
    say()
    # spaces
    with open(os.path.join(ROOT, "tools", "research", "jr15", "ct_relations.json")) as fh:
        parts = json.load(fh)["participants"]
    with open(os.path.join(ROOT, "tools", "research", "jr19", "out_ct_bias.json")) as fh:
        bias = json.load(fh)["pairs"]
    andr = load("andreassen_spaces.json")["pairs"]
    pairs = list(parts["1"]["spaces"])
    vals, rows_s, status = {}, [], {}
    for pr in pairs:
        a, b = pr.split("-")
        vals[pr], status[pr] = {}, {}
        for d in ds:
            e = (spaces[d]["spaces"].get(pr) or {})
            bad = [x for x in (a, b) if x in res[d][0] and res[d][0][x]]
            for lev in ("half", "250", "400"):
                r = e.get(lev)
                st_ = "unresolved bone" if bad else ("fused" if r and r["fused_mm2"] > 0 else ("ok" if r else "none"))
                if lev == LEVEL:
                    status[pr][d] = st_ if st_ != "fused" else f"fused {r['fused_mm2']:.1f} mm2"
                    if st_ == "ok":
                        vals[pr][d] = r["space_mm"]
                rows_s.append({"donor": d, "pair": pr, "level": lev, "status": st_,
                               "space_mm": None if not r else r["space_mm"],
                               "vertex_space_mm": None if not r else r["vertex_space_mm"],
                               "fused_mm2": None if not r else r["fused_mm2"]})
    say(f"## 3. Joint spaces at L_half (mm; least surface distance): per donor, or why not read")
    say("pair | " + " | ".join(ds))
    for pr in pairs:
        say(f"{pr} | " + " | ".join(f"{vals[pr][d]:.2f}" if d in vals[pr] else status[pr][d] for d in ds))
    say()
    say("## 4. Like for like with the joint fit's three CT wrists")
    say("A raw | MULTIS n | MULTIS mean +/- SD (range) | fused in | Andreassen vertex rule (jr15) | Andreassen "
        "surface rule (this stage) | MULTIS mean in Andreassen's raw range")
    for pr in pairs:
        v = list(vals[pr].values())
        m, s = mean_sd(v)
        nf = sum(1 for x in status[pr].values() if x.startswith("fused"))
        aj = [parts[p]["spaces"][pr] for p in "123"]
        asu = [andr[pr][p]["surface_mm"] for p in "123"]
        inside = "-" if m is None else ("yes" if min(aj) <= m <= max(aj) else "no")
        rng = "" if not v else f" ({min(v):.2f}-{max(v):.2f})"
        say(f"{pr} | {len(v)} | {fmt(m)} +/- {fmt(s)}{rng} | {nf} | {min(aj):.2f}-{max(aj):.2f} (mean "
            f"{st.mean(aj):.2f}) | {min(asu):.2f}-{max(asu):.2f} (mean {st.mean(asu):.2f}) | {inside}")
    say()
    say("B jr19 bias added | MULTIS corrected mean +/- SD | joint round 20's corrected window (from the merged "
        "inputs) | MULTIS corrected values inside it")
    for pr in pairs:
        v = list(vals[pr].values())
        b_, u = bias[pr]["shift_mm"], bias[pr]["sd_mm"]
        aj = [parts[p]["spaces"][pr] for p in "123"]
        mid, half = 0.5 * (min(aj) + max(aj)) + b_, 0.5 * (max(aj) - min(aj))
        hc = math.sqrt(half * half + u * u)
        lo, hi = mid - hc, mid + hc
        m, s = mean_sd([x + b_ for x in v])
        n_in = sum(1 for x in v if lo <= x + b_ <= hi)
        say(f"{pr} | {fmt(m)} +/- {fmt(s)} (n {len(v)}) | {lo:.2f}-{hi:.2f} | {n_in} of {len(v)}")
    say()
    # C: MULTIS's own bias by ct_bias.py's rules
    own = {}
    for pr in pairs:
        if pr in CB.WIDE:
            continue
        a, b = pr.split("-")
        la, lb = CB.layer(a, b), CB.layer(b, a)
        v = list(vals[pr].values())
        if la is None or lb is None or len(v) < 2:
            continue
        m, s = st.mean(v), st.stdev(v)
        own[pr] = (la[0] + lb[0] - m, math.sqrt(CB.se(la) ** 2 + CB.se(lb) ** 2 + (s / math.sqrt(len(v))) ** 2))
    inter = [x[0] for k, x in own.items() if "Radius" not in k]
    halves = [own[k][0] / 2 for k in CB.RADIOCARPAL if k in own]
    say("C MULTIS's own bias (ct_bias.py's rules on the MULTIS spaces): " +
        f"intercarpal mean {fmt(st.mean(inter) if inter else None)} mm over {len(inter)} joints "
        f"(Andreassen {CB_json('intercarpal_bias_mm')}); radiocarpal per-surface "
        f"{fmt(st.mean(halves) if halves else None)} mm over {len(halves)} (Andreassen "
        f"{CB_json('per_surface_bias_mm')})")
    say("pair | rule | MULTIS bias (u) | Andreassen bias (u) | MULTIS window (range + own bias, widened) | "
        "jr20 window")
    for pr in pairs:
        v = list(vals[pr].values())
        if pr in own:
            b_, u, how = own[pr][0], own[pr][1], "1"
        elif pr in CB.WIDE and halves:
            b_, u, how = 2 * st.mean(halves), None, "3"
        elif inter and pr not in CB.WIDE:
            b_, u, how = st.mean(inter), (st.stdev(inter) if len(inter) > 1 else None), "2"
        else:
            b_, u, how = None, None, "-"
        ab, au = bias[pr]["shift_mm"], bias[pr]["sd_mm"]
        aj = [parts[p]["spaces"][pr] for p in "123"]
        mid, half = 0.5 * (min(aj) + max(aj)) + ab, 0.5 * (max(aj) - min(aj))
        hc = math.sqrt(half * half + au * au)
        if b_ is not None and v:
            hm = 0.5 * (max(v) - min(v))
            hw = math.sqrt(hm * hm + (u or 0) ** 2)
            mw = 0.5 * (max(v) + min(v)) + b_
            win = f"{mw - hw:.2f}-{mw + hw:.2f} (n {len(v)})"
        else:
            win = "no MULTIS reading"
        say(f"{pr} | {how} | {fmt(b_)} ({fmt(u)}) | {ab:+.2f} ({au:.2f}) | {win} | {mid - hc:.2f}-{mid + hc:.2f}")
    say()
    say("## 5. Sensitivity: spaces read at 250 and 400 HU (mean over the donors read at that level; fused count)")
    say("pair | 250 HU: n, mean, fused | L_half: n, mean, fused | 400 HU: n, mean, fused")
    for pr in pairs:
        cells = []
        for lev in ("250", "half", "400"):
            rr = [r for r in rows_s if r["pair"] == pr and r["level"] == lev]
            ok = [r["space_mm"] for r in rr if r["status"] == "ok"]
            nf = sum(1 for r in rr if r["status"] == "fused")
            cells.append(f"{len(ok)}, {fmt(st.mean(ok) if ok else None)}, {nf}")
        say(f"{pr} | " + " | ".join(cells))
    if write:
        with open(os.path.join(HERE, "out_tables.txt"), "w") as fh:
            fh.write("\n".join(lines) + "\n")
        for name, rows in (("ownmesh2b_bones.csv", rows_b), ("ownmesh2b_spaces.csv", rows_s)):
            with open(os.path.join(HERE, name), "w", newline="") as fh:
                w = csv.DictWriter(fh, fieldnames=list(rows[0]))
                w.writeheader()
                w.writerows(rows)


def CB_json(key):
    with open(os.path.join(ROOT, "tools", "research", "jr19", "out_ct_bias.json")) as fh:
        v = json.load(fh)[key]
    return f"{v['mean']:.2f} +/- {v['sd']:.2f}"


if __name__ == "__main__":
    main()
