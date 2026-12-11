#!/usr/bin/env python3
"""Lane GPU8: one line of counts and times from each setup-and-12-steps log
(`run_cost.sh`), from its last work line (the whole run's).

Usage: summary.py LOG...
"""
import re
import sys


def grab(pattern, text, cast=float, default=None):
    found = re.findall(pattern, text)
    return cast(found[-1]) if found else default


def main(paths):
    print(
        "label | whole s | 12 steps s | iterations | shifted tried/failed | ruled out | "
        "bound solves/products | device fact. n (s) | not PD n (s) | device solves n (s) | "
        "planes s | updates s | dev. evals n (s)"
    )
    for path in paths:
        text = open(path).read()
        label = path.rsplit("/", 1)[-1].removesuffix(".log")
        iterations = sum(int(n) for n in re.findall(r"work: searches \d+, iterations (\d+)", text))
        print(
            " | ".join(
                str(v)
                for v in [
                    label,
                    grab(r"the whole run ([0-9.]+) s", text),
                    grab(r"12 steps in ([0-9.]+) s", text),
                    iterations,
                    "%s/%s"
                    % (
                        sum(int(n) for n in re.findall(r"shifted tried (\d+)", text)),
                        sum(int(n) for n in re.findall(r"shifted tried \d+ \(failed (\d+)", text)),
                    ),
                    sum(int(n) for n in re.findall(r"shifts ruled out without a factorisation (\d+)", text)),
                    "%s/%s"
                    % (
                        sum(int(n) for n in re.findall(r"bound solves (\d+)", text)),
                        sum(int(n) for n in re.findall(r"bound solves \d+, products (\d+)", text)),
                    ),
                    "%s (%s)"
                    % (
                        grab(r"on the device: analyses \d+ in [0-9.]+ s, factorisations (\d+)", text, int),
                        grab(r"factorisations \d+ in ([0-9.]+) s \(not positive", text),
                    ),
                    "%s (%s)"
                    % (
                        grab(r"not positive definite (\d+) in", text, int),
                        grab(r"not positive definite \d+ in ([0-9.]+) s", text),
                    ),
                    "%s (%s)"
                    % (
                        grab(r"solves (\d+) in [0-9.]+ s; single", text, int),
                        grab(r"solves \d+ in ([0-9.]+) s; single", text),
                    ),
                    grab(r"host phases: planes \d+ in ([0-9.]+) s", text),
                    grab(r"pressure updates \d+ in ([0-9.]+) s", text),
                    "%s (%s)"
                    % (
                        grab(r"device evaluations (\d+) in", text, int),
                        grab(r"device evaluations \d+ in ([0-9.]+) s", text),
                    ),
                ]
            )
        )


if __name__ == "__main__":
    main(sys.argv[1:])
