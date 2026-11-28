#!/usr/bin/env python3
"""Joint round 17: the measured elbow and forearm rigs with and without the distal radio-ulnar joint's contact.

    python3 -I tools/research/jr17/rigs.py [contact|lax|PATHS]

Runs joint round 16's rig readings (`../jr16/rig_fit.py`: T4h, T6h, T2h, T4k, Markolf, Roth, Solitro, Biewener,
T5m; the tests' own binaries in the `measure` profile, built first as that script says) with the model's adopted
play (`RadialPlay::jr16`) and the forearm's paths `pivoted-contact` (joint round 17's default, the contact on) or
`pivoted-lax` (joint round 16's, no contact), or any `FOREARM_PATHS` text, and prints the readings, residuals and
verdicts. The olecranon's stop is in every run (`ElbowOptions::olecranon_stop`, on by default since joint round 17).

The outputs: `out_rigs_base.txt` (joint round 16's model, before this round), `out_rigs_contact.txt` (the contact on
joint round 16's axis, no clearance), `out_rigs_contact_clear149.txt` (the same with a 1.49 mm clearance, a
sensitivity), `out_rigs_axis.txt` / `out_rigs_axis_contact.txt` (the re-fitted axis without and with the contact and
its derived clearance, before the olecranon's stop), `out_rigs_final.txt` (the adopted model).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr16"))
import rig_fit as R  # noqa: E402


def main():
    which = sys.argv[1] if len(sys.argv) > 1 else "contact"
    paths = {"contact": "pivoted-contact", "lax": "pivoted-lax"}.get(which, which)
    environment = R.environment

    def with_paths(p):
        env = environment(p)
        env["FOREARM_PATHS"] = env["FOREARM_PATHS"].replace("pivoted-contact", paths, 1)
        return env

    R.environment = with_paths
    p = R.parse("")
    r = R.readings(p)
    R.report(f"FOREARM_PATHS {paths} (+ the ring net)", p, r, R.residuals(r, p))


if __name__ == "__main__":
    main()
