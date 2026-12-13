#!/usr/bin/env python3
"""Tissue round T26: each body's activation and pull, and the tissue's joint
moment, at chosen times of two curl recordings side by side (the committed
recording against the re-recorded one).

Usage: curl_end.py BEFORE.kenrun AFTER.kenrun [TIME ...]
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "p20"))
import curl_band  # noqa: E402


def main(before, after, times):
    hb, fb = curl_band.read(before)
    ha, fa = curl_band.read(after)
    names = [b["name"] for b in hb["bodies"]]
    for t in times:
        pick = lambda frames: min(frames, key=lambda f: abs(f["t"] - t))
        b, a = pick(fb), pick(fa)
        print(f"\nt {b['t']:.2f} s: elbow {curl_band.math.degrees(b['q'][0]):.2f}° → "
              f"{curl_band.math.degrees(a['q'][0]):.2f}°; tissue joint moment {b['force'][0]:+.3f} → {a['force'][0]:+.3f} N·m")
        print("| body | activation before → after | pull before → after |")
        print("|---|---|---|")
        for i, name in enumerate(names):
            print(f"| {name} | {b['act'][i]:.3f} → {a['act'][i]:.3f} | {b['pull'][i]:.1f} → {a['pull'][i]:.1f} N |")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], [float(x) for x in sys.argv[3:]] or [1.0, 1.7])
