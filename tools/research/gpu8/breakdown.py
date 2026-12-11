#!/usr/bin/env python3
"""Lane GPU8: where a run's time goes, in GPU7 section 8's layout, from the
whole run's last work, kernel and host-phase lines and the utilisation
monitor's samples (`LABEL.csv` beside the log). Milliseconds per Newton
iteration are over the whole run's iterations.

Usage: breakdown.py LOG [LOG...]
"""
import csv
import os
import re
import sys


def last(pattern, text, cast=float, default=0.0):
    found = re.findall(pattern, text)
    return cast(found[-1]) if found else default


def run(path):
    text = open(path, errors="replace").read()
    iterations = sum(int(n) for n in re.findall(r"work: searches \d+, iterations (\d+)", text))
    kernels_line = [l for l in text.splitlines() if l.startswith("device kernels")]
    kernels = 0.0
    if kernels_line:
        kernels = sum(float(s) for s in re.findall(r" \d+ in ([0-9.]+) s", kernels_line[-1]))
    phases_line = [l for l in text.splitlines() if l.startswith("host phases")]
    phases = {}
    if phases_line:
        for name, seconds in re.findall(r"([a-z ]+) \d+ in ([0-9.]+) s", phases_line[-1]):
            phases[name.strip()] = float(seconds)
    busy = None
    sheet = path[: -len(".log")] + ".csv"
    if os.path.exists(sheet):
        rows = list(csv.DictReader(open(sheet)))
        values = [float(r["gpu_percent"]) for r in rows if r.get("gpu_percent")]
        busy = sum(values) / len(values) if values else None
    return {
        "whole": last(r"the whole run ([0-9.]+) s", text),
        "steps": last(r"12 steps in ([0-9.]+) s", text),
        "iterations": iterations,
        "kernels": kernels,
        "analyses": last(r"on the device: analyses \d+ in ([0-9.]+) s", text),
        "factorisations": last(r"on the device: analyses \d+ in [0-9.]+ s, factorisations \d+ in ([0-9.]+) s", text),
        "failed": last(r"\(not positive definite \d+ in ([0-9.]+) s\), solves", text),
        "solves": last(r"\), solves \d+ in ([0-9.]+) s", text),
        "planes": phases.get("planes", 0.0),
        "updates": phases.get("pressure updates", 0.0),
        "prepare": phases.get("device prepare", 0.0),
        "sums": phases.get("device sums", 0.0),
        "plans": phases.get("contact plans", 0.0),
        "busy": busy,
    }


ROWS = [
    ("Whole run", "whole"),
    ("All kernels on the card (device time)", "kernels"),
    ("cuDSS analyses", "analyses"),
    ("cuDSS factorisations", "factorisations"),
    ("— of them not positive definite", "failed"),
    ("cuDSS solves", "solves"),
    ("Host: held planes", "planes"),
    ("Host: pressure updates", "updates"),
    ("Host: the work before the responses", "prepare"),
    ("Host: the terms and sums", "sums"),
    ("Host: contact plans (overlapped with the kernels)", "plans"),
]


def main(paths):
    runs = [(os.path.basename(p)[: -len(".log")], run(p)) for p in paths]
    print("| Part | " + " | ".join(label for label, _ in runs) + " |")
    print("|---|" + "---|" * len(runs))
    print("| Newton iterations | " + " | ".join(str(r["iterations"]) for _, r in runs) + " |")
    print("| The 12 steps | " + " | ".join(f"{r['steps']:.1f} s" for _, r in runs) + " |")
    for name, key in ROWS:
        cells = []
        for _, r in runs:
            n = max(r["iterations"], 1)
            cells.append(f"{r[key]:.1f} s ({1000 * r[key] / n:.1f} ms)")
        print(f"| {name} | " + " | ".join(cells) + " |")
    print(
        "| Mean utilisation of the card | "
        + " | ".join("—" if r["busy"] is None else f"{r['busy']:.0f} %" for _, r in runs)
        + " |"
    )


if __name__ == "__main__":
    main(sys.argv[1:])
