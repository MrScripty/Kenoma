#!/usr/bin/env python3
"""Tissue round T28: the held samples of `solver_cost.rs` read back.

For each log: every held balance (`sample LABEL:` and `line LABEL:` lines)
with the bodies' moment, the line model's moment in the same state, their
difference, the activations and pulls; the scale at which the bodies give a
target moment (linear between the two scales around it); and the probes
(`probe BODY`), each body's change of moment per unit of activation against
its line muscle's.

Usage: samples_table.py TARGET_MOMENT LOG [LOG ...]
"""
import re
import sys

NAMES = ["biceps_long", "biceps_short", "brachialis", "brachioradialis",
         "pronator_teres", "ECRL", "triceps_long", "triceps_lateral",
         "triceps_medial", "ECRB"]

SAMPLE = re.compile(r"^sample (.+?): elbow ([\d.]+)°, bodies' moment ([-\d.]+) N·m, "
                    r"activations \[([^\]]*)\], pulls \[([^\]]*)\] N")
LINE = re.compile(r"^line (.+?): line muscles' moment ([-\d.]+) N·m .*line pulls \[([^\]]*)\] N")


def numbers(text):
    return [float(x) for x in text.split(",") if x.strip()]


def read(path):
    held = {}
    order = []
    for line in open(path, encoding="utf-8"):
        m = SAMPLE.match(line)
        if m:
            label = m.group(1)
            held[label] = {"angle": float(m.group(2)), "moment": float(m.group(3)),
                           "act": numbers(m.group(4)), "pull": numbers(m.group(5))}
            order.append(label)
            continue
        m = LINE.match(line)
        if m and m.group(1) in held:
            held[m.group(1)]["line"] = float(m.group(2))
            held[m.group(1)]["line_pull"] = numbers(m.group(3))
    return held, order


def main(target, paths):
    for path in paths:
        held, order = read(path)
        print(f"\n## {path}\n")
        print("| balance | elbow | bodies' moment | lines' moment | bodies less lines | "
              "brachialis act | pulls BL, BS, BA, BR, PT, ECRL, TLo, TLa, TM, ECRB (lines') |")
        print("|---|---|---|---|---|---|---|")
        for label in order:
            h = held[label]
            pulls = ", ".join(f"{p:.1f} ({q:.1f})" for p, q in zip(h["pull"], h.get("line_pull", [])))
            line = h.get("line", float("nan"))
            print(f"| {label} | {h['angle']:.2f}° | {h['moment']:.3f} | {line:.3f} | "
                  f"{h['moment'] - line:+.3f} | {h['act'][2]:.4f} | {pulls} |")
        scales = sorted((float(label[1:]), held[label]) for label in order
                        if re.fullmatch(r"x[\d.]+", label))
        for (s0, h0), (s1, h1) in zip(scales, scales[1:]):
            m0, m1 = h0["moment"], h1["moment"]
            if (m0 - target) * (m1 - target) <= 0 and m0 != m1:
                s = s0 + (target - m0) * (s1 - s0) / (m1 - m0)
                base = held["x1"]["act"]
                acts = ", ".join(f"{a * s:.3f}" for a in base[:4])
                print(f"\n{target} N·m at scale {s:.4f}: biceps long, short, brachialis, "
                      f"brachioradialis {acts}")
        probes = [label for label in order if label.startswith("probe ")]
        if probes and "x1" in held:
            base = held["x1"]
            print("\n| probe | Δ activation | Δ bodies' moment | Δ lines' moment | ratio |")
            print("|---|---|---|---|---|")
            for label in probes:
                h = held[label]
                da = max(a - b for a, b in zip(h["act"], base["act"]))
                dm = h["moment"] - base["moment"]
                dl = h["line"] - base["line"]
                ratio = dm / dl if dl else float("nan")
                print(f"| {label[6:]} | {da:.3f} | {dm:+.4f} | {dl:+.4f} | {ratio:.3f} |")


if __name__ == "__main__":
    main(float(sys.argv[1]), sys.argv[2:])
