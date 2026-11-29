#!/usr/bin/env python3
"""Round P20: the default 2 kg curl's reproducibility band, and the verdict on
a change of the solver's path judged against it.

Report: docs/plans/accurate-arm-baseline/reports/p20-solver-band.md. This file
is where the path-change criterion lives, replacing issue I46's fixed
tolerances of 0.13 deg, 1.1 % and 4.6 N (tissue round 9), which the default
itself no longer meets under negligible perturbations (round P20: up to
0.57 deg, 1.1 N m and 38 N between default runs).

STATUS (round P20 stopped early, 2026-11-28): the band is derived from four
default runs of the merged base `af85a62f` (shift lm = 100, 100.001, 99.999,
100.0001; recordings and logs in the main checkout's local/p20-records/), but
MARGIN is not yet calibrated: with four runs no margin up to 6 passes the
leave-one-out test (23 frame-quantities still outside at 6), so the band
under-states the default's spread. At least the fifth run (estop=1.00001e-6)
and more are needed before the criterion can be applied; until then no path
change is adopted under it.

The criterion (round P20, the lead's decision under the owner's rule that
regression windows pinning the model's own values may be re-pinned with a
comment). A change of the solver's path is accepted on the curl when

  (a) its transient lies within the band of the default's own runs: at every
      recorded frame, for the elbow angle, the tissue's joint moment and each
      body's pull and activation, within centre +- (1 + MARGIN) * half, where
      the centre and half-width come from the smallest and largest value of
      the default's runs with negligible perturbations (the half-width taken
      as the largest over the frame and its neighbours, DILATE, since the runs
      differ in the settling's phase as well as its size); and never
      narrower than the centre +- the floor, the floors being I46's
      tolerances (0.13 deg; 1.1 % of the curl's peak joint moment; 4.6 N; for
      an activation, 4.6 N at the largest pull per unit activation at the end
      of the reference), so that where the default is reproducible to better
      than I46 the old tolerance still holds;
  (b) the claim and the contact checks of the curl are met (read from the
      curl's log by the caller: MET; deepest into bone and between paired
      muscles under 1 mm); and
  (c) the end of the hold (the mean over the frames at or after END_FROM)
      lies within the end tolerance of the reference: for the angle and the
      joint moment, END_FACTOR times the largest departure of any of the
      default's runs from the runs' mean.

MARGIN is derived, not judged: the smallest of MARGINS under which every run of
the band lies within the band of the others (leave-one-out), so that a run
exchangeable with the default's own passes.

Commands (standard library only; recordings are `.kenrun` files,
crates/biomech_arm/src/tissue_recording.rs):

  curl_band.py derive OUT.json REF.kenrun RUN.kenrun ...   the band of the default's runs
  curl_band.py check BAND.json CANDIDATE.kenrun ...       the verdict on (a) and (c)
  curl_band.py diff A.kenrun B.kenrun ...                 largest differences of B from A
"""
import array
import json
import math
import struct
import sys

MARGINS = (0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0)
END_FROM = 1.5
END_FACTOR = 2.0
DILATE = 1
I46_ANGLE = 0.13
I46_MOMENT_SHARE = 0.011
I46_PULL = 4.6


def read(path):
    """The header and the frames of a recording."""
    data = open(path, "rb").read()
    if data[:8] != b"KENRUN\0\0":
        raise ValueError(f"{path}: not a recording")
    _version, length = struct.unpack("<II", data[8:16])
    header = json.loads(data[16:16 + length])
    nc, nb = len(header["coordinates"]), len(header["bodies"])
    nv = sum(b["vertices"] for b in header["bodies"])
    floats = 1 + 3 * nc + 2 * nb
    offset = 16 + length
    frames = []
    for _ in range(header["frames"]):
        f = struct.unpack_from("<" + "f" * floats, data, offset)
        offset += 4 * floats
        points = array.array("H", data[offset:offset + 6 * nv])
        offset += 6 * nv
        frames.append(dict(t=f[0], q=f[1:1 + nc], force=f[1 + 2 * nc:1 + 3 * nc],
                           act=f[1 + 3 * nc:1 + 3 * nc + nb], pull=f[1 + 3 * nc + nb:],
                           points=points, origin=header["origin"], step=header["step"]))
    if offset != len(data):
        raise ValueError(f"{path}: {len(data) - offset} bytes after the last frame")
    return header, frames


def quantities(header, frames):
    """Each judged quantity's value at every frame: the elbow angle (deg), the
    tissue's joint moment (N m), each body's pull (N) and activation."""
    out = {"angle": [math.degrees(f["q"][0]) for f in frames],
           "moment": [f["force"][0] for f in frames]}
    for i, body in enumerate(header["bodies"]):
        out["pull:" + body["name"]] = [f["pull"][i] for f in frames]
        out["act:" + body["name"]] = [f["act"][i] for f in frames]
    return out


def surface_apart(fa, fb):
    """The largest distance between the same surface vertex in two frames, m."""
    pa, pb, oa, ob, sa, sb = fa["points"], fb["points"], fa["origin"], fb["origin"], fa["step"], fb["step"]
    best = 0.0
    for i in range(0, len(pa), 3):
        d = sum(((oa[k] + pa[i + k] * sa) - (ob[k] + pb[i + k] * sb)) ** 2 for k in range(3))
        best = max(best, d)
    return math.sqrt(best)


def floors(header, frames, values):
    peak = max(abs(v) for v in values["moment"])
    last = frames[-1]
    per_activation = max(p / a for p, a in zip(last["pull"], last["act"]) if a > 0.05)
    out = {"angle": I46_ANGLE, "moment": I46_MOMENT_SHARE * peak}
    for body in header["bodies"]:
        out["pull:" + body["name"]] = I46_PULL
        out["act:" + body["name"]] = I46_PULL / per_activation
    return out


def outside(x, lo, hi, margin, floor):
    """The frames where x leaves the widened band, with the excess. The band
    at frame k is its centre (lo + hi) / 2 plus or minus the larger of the
    floor and (1 + margin) times the half-width, the half-width being the
    largest of frames k - DILATE ... k + DILATE: the runs differ in the phase
    of the settling as well as in its size, so a frame where they happen to
    cross does not make the band vanish."""
    out = []
    n = len(x)
    for k, v in enumerate(x):
        half = max((hi[j] - lo[j]) / 2 for j in range(max(0, k - DILATE), min(n, k + DILATE + 1)))
        centre = (hi[k] + lo[k]) / 2
        reach = max((1 + margin) * half, floor)
        if abs(v - centre) > reach:
            out.append((k, v - centre - math.copysign(reach, v - centre)))
    return out


def envelope(runs, key):
    n = len(runs[0][key])
    return ([min(r[key][k] for r in runs) for k in range(n)],
            [max(r[key][k] for r in runs) for k in range(n)])


def end_values(times, values):
    picked = [k for k, t in enumerate(times) if t >= END_FROM - 1e-6]
    return {key: sum(series[k] for k in picked) / len(picked) for key, series in values.items()}


def derive(out_path, paths):
    header, ref_frames = read(paths[0])
    runs = [quantities(header, ref_frames)] + [quantities(*read(p)) for p in paths[1:]]
    times = [f["t"] for f in ref_frames]
    keys = list(runs[0])
    floor = floors(header, ref_frames, runs[0])
    # Leave-one-out: each run against the band of the others, with the
    # reference's floor taken about the others' first run.
    counts = {}
    margin = None
    for trial in MARGINS:
        bad = 0
        for j in range(len(runs)):
            others = runs[:j] + runs[j + 1:]
            for key in keys:
                lo, hi = envelope(others, key)
                bad += len(outside(runs[j][key], lo, hi, trial, floor[key]))
        counts[trial] = bad
        if bad == 0 and margin is None:
            margin = trial
    ends = [end_values(times, r) for r in runs]
    end_tolerance = {}
    for key in ("angle", "moment"):
        mean = sum(e[key] for e in ends) / len(ends)
        end_tolerance[key] = END_FACTOR * max(abs(e[key] - mean) for e in ends)
    band = dict(
        derived_from=paths, reference=paths[0], times=times, floors=floor,
        leave_one_out=counts, margin=margin, end_from=END_FROM, end_factor=END_FACTOR,
        end_tolerance=end_tolerance, end_reference=ends[0],
        lo={k: envelope(runs, k)[0] for k in keys}, hi={k: envelope(runs, k)[1] for k in keys},
        ref={k: runs[0][k] for k in keys})
    with open(out_path, "w") as f:
        json.dump(band, f, indent=1)
    print(f"band of {len(runs)} runs written to {out_path}")
    print("leave-one-out (frame-quantities outside the others' band) by margin:",
          ", ".join(f"{m}: {n}" for m, n in counts.items()))
    print(f"margin {margin}; end tolerance (mean of frames from {END_FROM} s): angle "
          f"{end_tolerance['angle']:.4f} deg, moment {end_tolerance['moment']:.4f} N m")
    print("width of the band (largest minus smallest) by frame: angle, moment, largest pull, largest activation")
    for k, t in enumerate(times):
        w = {key: band["hi"][key][k] - band["lo"][key][k] for key in keys}
        print(f"  {t:4.2f} s  {w['angle']:.3f} deg  {w['moment']:.3f} N m  "
              f"{max(w[x] for x in keys if x.startswith('pull:')):6.2f} N  "
              f"{max(w[x] for x in keys if x.startswith('act:')):.4f}")


def check(band_path, paths):
    band = json.load(open(band_path))
    margin = band["margin"] if band["margin"] is not None else MARGINS[-1]
    times = band["times"]
    ok_all = True
    for path in paths:
        header, frames = read(path)
        values = quantities(header, frames)
        bad = []
        for key in band["lo"]:
            for k, e in outside(values[key], band["lo"][key], band["hi"][key],
                                margin, band["floors"][key]):
                bad.append((key, times[k], e))
        end = end_values(times, values)
        end_bad = {key: end[key] - band["end_reference"][key] for key in band["end_tolerance"]
                   if abs(end[key] - band["end_reference"][key]) > band["end_tolerance"][key]}
        passed = not bad and not end_bad
        ok_all &= passed
        print(f"{path}: (a) {len(bad)} frame-quantities outside the band (margin {margin}); "
              f"(c) end {'within' if not end_bad else 'outside'} its tolerance "
              f"(angle {end['angle'] - band['end_reference']['angle']:+.4f} deg, moment "
              f"{end['moment'] - band['end_reference']['moment']:+.4f} N m); "
              f"{'PASS' if passed else 'FAIL'}")
        for key, t, e in bad[:int(__import__("os").environ.get("SHOW", "12"))]:
            print(f"   {key} at {t:.2f} s by {e:+.4f}")
    return ok_all


def diff(paths):
    _, a = read(paths[0])
    for path in paths[1:]:
        _, b = read(path)
        angle = max(abs(math.degrees(y["q"][0] - x["q"][0])) for x, y in zip(a, b))
        moment = max(abs(y["force"][0] - x["force"][0]) for x, y in zip(a, b))
        pull = max(abs(p - q) for x, y in zip(a, b) for p, q in zip(x["pull"], y["pull"]))
        act = max(abs(p - q) for x, y in zip(a, b) for p, q in zip(x["act"], y["act"]))
        surface = max(surface_apart(x, y) for x, y in zip(a, b))
        same = all(x["q"] == y["q"] and x["force"] == y["force"] and x["act"] == y["act"]
                   and x["pull"] == y["pull"] and x["points"] == y["points"] for x, y in zip(a, b))
        print(f"{path}: frames identical {same}; largest differences: angle {angle:.3f} deg, joint "
              f"moment {moment:.3f} N m, pull {pull:.2f} N, activation {act:.4f}, surface "
              f"{surface * 1e3:.1f} mm; at the end angle "
              f"{math.degrees(b[-1]['q'][0] - a[-1]['q'][0]):+.4f} deg")


if __name__ == "__main__":
    command, rest = sys.argv[1], sys.argv[2:]
    if command == "derive":
        derive(rest[0], rest[1:])
    elif command == "check":
        sys.exit(0 if check(rest[0], rest[1:]) else 1)
    elif command == "diff":
        diff(rest)
    else:
        sys.exit(__doc__)
