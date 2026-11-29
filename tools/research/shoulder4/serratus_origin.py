#!/usr/bin/env python3
"""Shoulder round 4: the lower serratus anterior's rib attachment, from Klein Breteler's cadaver.

Report: docs/plans/accurate-arm-baseline/reports/shoulder-round4.md, section 1.

Klein Breteler's cadaver l1091r (kleinbreteler1996, cited through the CC0 deposit veeger2024-4tu,
doi 10.4121/61a954ad-43ff-4736-996f-b2dc23683d8f.v1) is described by the Delft model's parameter
file l1091_2024.dsp in Leiden.zip. Its frame: origin at the incisura jugularis, x right, y up,
z backward, centimetres. Its thorax is an ellipsoid fitted to the ribs (ELLIPSO 1), as the
atlas's scapulothoracic gliding surface is an ellipsoid fitted to the atlas ribs
(crates/arm_builder/src/scapulothoracic.rs; arm.json girdle.scapulothoracic).

The map: a point of the cadaver's thorax goes to the point of the atlas thorax with the same
coordinates relative to its ellipsoid, axis by axis (centre to centre, each semi-axis to the
matching one: right to right, up to up, back to back). A point on the cadaver's ellipsoid lands
on the atlas's. This is chosen: the dsp holds no thorax landmarks besides the sternoclavicular
joint, so the landmark map R21a proposed (IJ, PX, C7, T8) cannot be built from it. The
scapula's landmarks AI and TS, mapped the same way, check it.

The lower serratus's attachment is the PCSA-weighted centre of parts 1-3's rib nodes (the dsp's
MUSPAR PCSA), mapped. Inputs are read in memory (zipfile), never extracted.

    .tools/opensim-env/bin/python -I tools/research/shoulder4/serratus_origin.py   # numpy

Prints the measures beside the report's values; exits 1 on a mismatch.
"""
import hashlib
import io
import json
import math
import os
import sys
import zipfile

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
MAIN = os.environ.get("KENOMA_MAIN", ROOT)
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
from arith import check, note, summary  # noqa: E402

LEIDEN_SHA = "7fe845849ba58b35dbcd947b0a4c087d7d5126c2855deacdb32813346f3bc292"
CANDIDATES = [os.path.join(d, "local", "research-data", "delft-shoulder-4tu", "Leiden.zip") for d in (ROOT, MAIN)]

# Values printed in the report (section 1).
PRINTED = {
    "scale": "0.902", "rms": "11.8", "turn": "12.3", "cad_len": "15.54",
    "origin": ("144.6", "1172.3", "139.6"), "straight": "153.8", "ins_gap": "16.1",
    "radius": "1.02", "bearing": "72.1", "alt": "58.9", "alt_ai": "33.9",
}


def read_dsp():
    path = next((p for p in CANDIDATES if os.path.exists(p)), None)
    if path is None:
        raise SystemExit("Leiden.zip is missing: fetch veeger2024-4tu into local/research-data/delft-shoulder-4tu/")
    raw = open(path, "rb").read()
    if hashlib.sha256(raw).hexdigest() != LEIDEN_SHA:
        raise SystemExit(f"{path}: sha256 differs")
    text = zipfile.ZipFile(io.BytesIO(raw)).read("Leiden/l1091_2024.dsp").decode("utf-8", "replace").replace("\r", "")
    nodes, curves, muspar, ellipsoid, section = {}, {}, {}, None, None
    for line in text.split("\n"):
        p = line.split()
        if not p:
            continue
        if p[0] == "REM" and "M. Serratus anterior" in line:
            section = "serratus"
        elif p[0] == "REM" and "-- M." in line:
            section = None
        if p[0] == "X":
            nodes[int(p[1])] = tuple(float(v) for v in p[2:5])
        elif p[0] == "CURVE" and section == "serratus":
            curves[int(p[1])] = (int(p[2]), int(p[3]))
        elif p[0] == "MUSPAR" and section == "serratus":
            muspar[int(p[1])] = tuple(float(v) for v in p[2:7])
        elif p[0] == "ELLIPSO" and p[1] == "1":
            ellipsoid = (tuple(float(v) for v in p[2:5]), tuple(float(v) for v in p[5:8]))
    return nodes, curves, muspar, ellipsoid


def atlas_ij():
    """The incisura jugularis by the builder's rule (girdle.rs): the highest vertex of the
    manubrium FJ3290 within 3 mm of the midline, world frame, metres."""
    with open(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "manifest.json")) as fh:
        m = json.load(fh)
    entry = next(e for e in m["elements"] if e["file_id"] == "FJ3290" and e.get("release") == "release4.0_isa_obj99")
    path = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "original", "release4.0_isa_obj99", "FJ3290.obj")
    raw = open(path, "rb").read()
    if hashlib.sha256(raw).hexdigest() != entry["sha256"]:
        raise SystemExit(f"{path}: sha256 differs from the manifest")
    best = None
    for line in raw.decode().split("\n"):
        if line.startswith("v "):
            x, y, z = (float(t) * 1e-3 for t in line.split()[1:4])
            w = (-y, z, -x)
            if abs(w[2]) <= 0.003 and (best is None or w[1] > best[1]):
                best = w
    return np.array(best)


def similarity(src, dst):
    """Umeyama: s, R, t minimising |s R src + t - dst|^2."""
    ms, md = src.mean(axis=0), dst.mean(axis=0)
    a, b = src - ms, dst - md
    u, d, vt = np.linalg.svd(b.T @ a / len(src))
    e = np.eye(3)
    if np.linalg.det(u) * np.linalg.det(vt) < 0:
        e[2, 2] = -1
    r = u @ e @ vt
    s = np.trace(np.diag(d) @ e) / ((a * a).sum() / len(src))
    return s, r, md - s * r @ ms


def main():
    nodes, curves, muspar, (kc, kr) = read_dsp()
    arm = json.load(open(os.path.join(ROOT, "models", "arm", "arm.json")))
    g = arm["girdle"]
    st = g["scapulothoracic"]
    # cadaver (cm; x right, y up, z back) to world-like axes (m; forward, up, right)
    def cad(p):
        return np.array([-p[2], p[1], p[0]]) * 1e-2

    # 1. Landmark similarity: the landmarks the dsp holds with the atlas's by the builder's rules
    names = ["IJ", "SC", "AC", "GH", "AA", "TS", "AI"]
    kb = np.array([cad(nodes[k]) for k in (31, 32, 33, 35, 46, 47, 48)])
    a_ai, a_ts = st["scapula_points"]
    aa = np.array([0.0356, 1.3335, 0.1618])  # build report, ISB landmark AA of the atlas scapula (mm -> m)
    at = np.array([atlas_ij(), g["sternoclavicular_centre"], g["acromioclavicular_centre"],
                   arm["landmarks"][0]["at"], aa, a_ts, a_ai])
    s, r, t = similarity(kb, at)
    mapped = (s * (r @ kb.T)).T + t
    res = np.linalg.norm(mapped - at, axis=1) * 1e3
    for n_, e in zip(names, res):
        note(f"landmark {n_}: mapped {np.round(mapped[names.index(n_)] * 1e3, 1)} mm, {e:.1f} mm from the atlas's")
    check("landmark map: scale (atlas over cadaver)", s, PRINTED["scale"])
    check("landmark map: RMS residual over 7 landmarks (mm)", float(np.sqrt((res ** 2).mean())), PRINTED["rms"])
    turn = np.degrees(np.arccos((np.trace(r) - 1) / 2))
    check("landmark map: rotation (deg)", turn, PRINTED["turn"])

    elements = sorted(curves)
    lower = elements[:3]
    w = np.array([muspar[e][0] for e in lower])
    ribs = np.array([cad(nodes[curves[e][1]]) for e in lower])
    scaps = np.array([cad(nodes[curves[e][0]]) for e in lower])
    for k, e in enumerate(lower):
        note(f"part {k + 1}: rib node {curves[e][1]}, PCSA {muspar[e][0]} cm2, "
             f"straight to its scapular node {np.linalg.norm(ribs[k] - scaps[k]) * 100:.2f} cm")
    rib = (w[:, None] * ribs).sum(axis=0) / w.sum()
    scap = (w[:, None] * scaps).sum(axis=0) / w.sum()
    check("cadaver: straight, PCSA-weighted rib centre to scapular centre (cm)", np.linalg.norm(rib - scap) * 100, PRINTED["cad_len"])
    origin = s * r @ rib + t
    for i, axis in enumerate(("forward", "up", "right")):
        check(f"lower serratus rib attachment, mapped, world {axis} (mm)", origin[i] * 1e3, PRINTED["origin"][i])
    ins = np.array(next(m for m in g["muscles"] if m["name"] == "serratus_anterior_inferior")["points"][1]["at"])
    check("straight from it to the model's insertion (mm)", np.linalg.norm(origin - ins) * 1e3, PRINTED["straight"])
    mscap = s * r @ scap + t
    check("mapped scapular end of the cadaver's parts 1-3, from the model's insertion (mm)",
          np.linalg.norm(mscap - ins) * 1e3, PRINTED["ins_gap"])
    # where it lies against the atlas gliding surface (elliptic radius in its horizontal section)
    c, ax, rad = np.array(st["centre"]), np.array(st["axes"]), np.array(st["radii"])
    u = ax @ (origin - c) / rad
    check("its elliptic radius on the atlas gliding surface", float(np.linalg.norm(u)), PRINTED["radius"])
    bearing = np.degrees(np.arctan2(ax[2] @ (origin - c), ax[0] @ (origin - c)))
    check("its bearing from forward about the gliding surface's axis (deg)", bearing, PRINTED["bearing"])

    # 2. The check map: ellipsoid to ellipsoid, axis by axis
    def to_atlas(p):
        q = cad(p)
        kcw = cad(kc)
        krw = np.array([kr[2], kr[1], kr[0]]) * 1e-2
        return c + ax.T @ ((q - kcw) / krw * rad)
    e_origin = (w[:, None] * np.array([to_atlas(nodes[curves[e][1]]) for e in lower])).sum(axis=0) / w.sum()
    check("ellipsoid map instead: its distance from the landmark map's (mm)", np.linalg.norm(e_origin - origin) * 1e3, PRINTED["alt"])
    check("ellipsoid map: AI mapped, from the atlas AI (mm)", np.linalg.norm(to_atlas(nodes[48]) - np.array(a_ai)) * 1e3, PRINTED["alt_ai"])
    print("origin for spec.toml (world m):", [round(float(x), 4) for x in origin])
    summary()


if __name__ == "__main__":
    main()
