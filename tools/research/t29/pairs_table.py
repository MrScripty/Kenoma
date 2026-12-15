#!/usr/bin/env python3
"""Tissue round T29 (F1's, from T27's): the interleaved pairs of `pairs.sh` as tables: each run's
load, counts of the 12 steps (iterations, line-search trials, assemblies,
factorisations, shifted tried and failed), times, and step 12; then each
pair's after/before ratios and their medians.

Usage: pairs_table.py cpu|cuda PAIRS
"""
import os
import re
import statistics
import sys

HERE = os.path.join(os.path.dirname(__file__), "..", "..", "..", "target", "t29")


def number(pattern, text, default=float("nan")):
    match = re.search(pattern, text)
    return float(match.group(1).replace(",", "")) if match else default


def run(label):
    text = open(os.path.join(HERE, label + ".log")).read()
    works = [line for line in text.splitlines() if line.startswith("work:")]
    steps_work = works[2] if len(works) > 2 else ""
    load = [line.split("load average:")[1].split(",")[0].strip()
            for line in open(os.path.join(HERE, label + ".load")).read().splitlines()]
    step12 = re.search(r"step 12: ([0-9.]+)°, moment ([0-9.]+) N·m", text)
    return {
        "load": "–".join(load),
        "iterations": number(r"iterations (\d+)", steps_work),
        "trials": number(r"line-search trials (\d+)", steps_work),
        "assemblies": number(r"assemblies (\d+)", steps_work),
        "factorisations": number(r"factorisations (\d+)", steps_work),
        "tried": number(r"shifted tried (\d+)", steps_work),
        "failed": number(r"shifted tried \d+ \(failed (\d+)", steps_work),
        "steps": number(r"12 steps in ([0-9.]+) s", text),
        "whole": number(r"the whole run ([0-9.]+) s", text),
        "angle": step12.group(1) if step12 else "–",
        "moment": step12.group(2) if step12 else "–",
    }


def main(solver, pairs):
    rows = []
    print("| Run | Load | Iterations | Trials | Assemblies | Factorisations | Shifted tried / failed | 12 steps | Whole run | Step 12 |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for n in range(1, pairs + 1):
        pair = []
        for side in "BA":
            label = f"pair-{solver}-{n}{side}"
            r = run(label)
            pair.append(r)
            print(f"| {n}{side} | {r['load']} | {r['iterations']:.0f} | {r['trials']:.0f} | "
                  f"{r['assemblies']:.0f} | {r['factorisations']:.0f} | {r['tried']:.0f} / {r['failed']:.0f} | "
                  f"{r['steps']:.1f} s | {r['whole']:.1f} s | {r['angle']}°, {r['moment']} N·m |")
        rows.append(pair)
    print()
    print("| Pair | Iterations A/B | Trials A/B | Factorisations A/B | 12 steps A/B | Whole run A/B |")
    print("|---|---|---|---|---|---|")
    ratios = {key: [] for key in ("iterations", "trials", "factorisations", "steps", "whole")}
    for n, (b, a) in enumerate(rows, 1):
        cells = []
        for key in ratios:
            value = a[key] / b[key]
            ratios[key].append(value)
            cells.append(f"{value:.3f}")
        print(f"| {n} | " + " | ".join(cells) + " |")
    print("| median | " + " | ".join(f"{statistics.median(v):.3f}" for v in ratios.values()) + " |")


if __name__ == "__main__":
    main(sys.argv[1], int(sys.argv[2]))
