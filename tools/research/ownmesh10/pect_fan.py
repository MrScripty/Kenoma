#!/usr/bin/env python3
"""Own-mesh stage 10: pectoralis major's trunk origins and the spread of its fibres, from the Delft deposit's own
elements, in the thorax frame the deposit gives them in.

    .tools/seg-env/bin/python -I tools/research/ownmesh10/pect_fan.py <worktree root> <deposit dir>

Report: docs/plans/accurate-arm-baseline/reports/ownmesh-stage10.md, section 2.

<deposit dir> is the deposit `veeger2024-4tu` (CC0 1.0) unpacked by hand into a git-ignored directory, as R54a's
(tools/research/r54a/delft_sites.py, whose parsers are used unchanged). Its files are untrusted data: read as text,
parsed for numbers, never executed. Only the derived values below are written.

Specimens: the VU study's right shoulders with element data, K1, K2, K6, K7 (men) and K4, K5 (women), 74-90 y,
embalmed, palpator digitiser (SD 0.96 mm a coordinate). Each muscle is a set of "proportional elements" whose ends
the dissectors spread over the attachment (the deposit's introduction). Klein Breteler's l1091r is not used here:
its file's thorax origin is not the jugular notch (its sternoclavicular joint lies 1.4 mm from the origin's
sagittal plane), so its trunk points are not in the VU frame.

Frame (the deposit's, VUstudy_intro.htm): "a global coordinate system ... with its origin in the Incisura
Jugularis, the Y-axis directed cranially, the Z-axis in the sagittal plane towards the back and the X-axis along the
frontal plane towards the right shoulder", set in the intact, upright specimen. Offsets are given here as shares of
the specimen's |IJ - AC| (the deposit's acromioclavicular landmark), so that a thorax of another breadth takes them
in proportion (constructed). Two frames (constructed), both from the notch:
  * thorax (the sternocostal and abdominal parts): the deposit's own axes, right, up and back. The builder lays
    them on the atlas from its jugular notch with the world's axes (right = +z, up = +y, back = -x; the atlas
    stands upright, as the specimens did when the frame was set; judged);
  * clavicle (the clavicular part): along the line from the notch to AC; up, the thorax's up made square to it;
    back, square to both. The specimens' shoulders sit higher than the atlas's (AC 0.24-0.52 of |IJ - AC| above
    the notch, the atlas's 0.15), so the clavicle's own line carries its origins onto the atlas clavicle (2.7-5.8 mm
    from its nearest vertex, against 6-18 mm in the thorax frame; own-mesh stage 10's trial).

Parts (constructed rule, from each element's origin):
  * clavicular: above the notch (up > 5 mm) and right of the midline (right > 0): the notch is the top of the
    manubrium, so an origin above it lies on the clavicle;
  * abdominal (ackland2008's "lower-costal fibers"): lateral of the sternum's edge (right >= 30 mm) and low
    (up <= -100 mm), on the lower costal cartilages and the sheath of the abdominal muscles;
  * sternocostal: the rest (the manubrium, the sternum's body and the cartilages beside it).
Lines (the fibres' spread; constructed): in each specimen a part's elements are ordered along their attachment
(clavicular from medial to lateral, by `right`; sternocostal from the top down, by `up`; abdominal from medial to
lateral) and cut into bands of consecutive elements, three for the clavicular and sternocostal parts and two for the
abdominal (the most every specimen can fill: two specimens have two abdominal elements); each band's origin
centroid is one line's origin, and the lines share the part's force equally (the deposit's elements are spread in
proportion over the attachment, so equal counts stand for equal shares of it; judged). The sexes are weighted
equally (the mean of the men's mean and the women's); the SD is between specimens.

Writes tools/research/ownmesh10/out_pect_fan.json and prints the table.
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r54a"))
import delft_sites as r54a  # noqa: E402

# (part, lines, the axis its elements are ordered along, that axis's sense, frame)
PARTS = [("pectoralis_major_clavicular", 3, 0, +1, "clavicle"), ("pectoralis_major_sternocostal", 3, 1, -1, "thorax"),
         ("pectoralis_major_abdominal", 2, 0, +1, "thorax")]


def in_frame(point, ac, frame):
    """`point` (the deposit's X right, Y up, Z back, from the notch; mm) in `frame`: thorax [right, up, back];
    clavicle [along the notch to AC, up made square to it, back square to both]."""
    p = np.asarray(point, dtype=float)
    if frame == "thorax":
        return p
    a = ac / np.linalg.norm(ac)
    up = np.array([0.0, 1.0, 0.0])
    u = up - (up @ a) * a
    u /= np.linalg.norm(u)
    # Back square to both: the deposit's Z made square to a and u (the same direction as a x u, since X right x
    # Y up = Z back; the builder takes a x u in the world's axes).
    back = np.array([0.0, 0.0, 1.0])
    b = back - (back @ a) * a - (back @ u) * u
    b /= np.linalg.norm(b)
    return np.array([p @ a, p @ u, p @ b])


def part_of(origin):
    right, up, _ = origin
    if up > 5.0 and right > 0.0:
        return "pectoralis_major_clavicular"
    if right >= 30.0 and up <= -100.0:
        return "pectoralis_major_abdominal"
    return "pectoralis_major_sternocostal"


def bands(n, k):
    """k bands of consecutive indices; the middle ones take the remainder."""
    base, extra = divmod(n, k)
    sizes = [base] * k
    for i in range(extra):
        sizes[(k // 2 + i) % k if k > 2 else i] += 1
    out, at = [], 0
    for s in sizes:
        out.append(list(range(at, at + s)))
        at += s
    return out


def main():
    root, dep = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    del root
    vlm = r54a.vu_landmarks(dep / "vu/VUstudy_landmarks.htm")
    vel = r54a.vu_elements([dep / "vu/VUstudy_propel1.htm", dep / "vu/VUstudy_propel2.htm"])
    rows = []
    for sp in sorted(vel):
        items = vel[sp].get("pectoralis_major", [])
        if not items:
            continue
        # [right, up, back] in mm from the notch; |IJ - AC| the specimen's breadth.
        breadth = float(np.linalg.norm(vlm[sp]["AC"]))
        groups = {}
        for _, origin, _ in items:
            groups.setdefault(part_of(origin), []).append(np.asarray(origin, dtype=float))
        lines = {}
        ac = np.asarray(vlm[sp]["AC"], dtype=float)
        for name, k, axis, sense, frame in PARTS:
            pts = sorted(groups.get(name, []), key=lambda p: sense * p[axis])
            if len(pts) < k:
                raise SystemExit(f"{sp}: {len(pts)} elements of {name}, fewer than {k} bands")
            lines[name] = [(in_frame(np.mean([pts[i] for i in idx], axis=0), ac, frame) / breadth).tolist()
                           for idx in bands(len(pts), k)]
        rows.append({"specimen": "VU-" + sp, "sex": r54a.VU_SEX[sp], "age": r54a.VU_AGE[sp],
                     "breadth_ij_ac_mm": round(breadth, 1), "elements": {n: len(groups.get(n, [])) for n, *_ in PARTS},
                     "lines": lines})
    out = {"note": "Own-mesh stage 10 (reports/ownmesh-stage10.md section 2); pect_fan.py; derived. Each line's origin "
                   "as shares of |IJ - AC| from the jugular notch: thorax frame [right, up, back], clavicle frame "
                   "[along the notch to AC, up, back].",
           "source": "veeger2024-4tu", "specimens": rows, "parts": {}}
    men = [r for r in rows if r["sex"] == "M"]
    women = [r for r in rows if r["sex"] == "F"]
    breadth = {"M": float(np.mean([r["breadth_ij_ac_mm"] for r in men])),
               "F": float(np.mean([r["breadth_ij_ac_mm"] for r in women]))}
    out["breadth_ij_ac_mm"] = {"M": round(breadth["M"], 1), "F": round(breadth["F"], 1),
                               "sexes_equal": round(0.5 * (breadth["M"] + breadth["F"]), 1)}
    print(f"|IJ - AC|: men {breadth['M']:.1f} mm (n {len(men)}), women {breadth['F']:.1f} (n {len(women)})")
    for name, k, _, _, frame in PARTS:
        m = np.array([r["lines"][name] for r in men])
        f = np.array([r["lines"][name] for r in women])
        equal = 0.5 * (m.mean(0) + f.mean(0))
        sd = np.array([r["lines"][name] for r in rows]).std(0, ddof=1)
        out["parts"][name] = {"frame": frame, "lines": [[round(v, 4) for v in line] for line in equal.tolist()],
                              "sd": [[round(v, 4) for v in line] for line in sd.tolist()],
                              "men": [[round(v, 4) for v in line] for line in m.mean(0).tolist()],
                              "women": [[round(v, 4) for v in line] for line in f.mean(0).tolist()],
                              "n": {"M": len(m), "F": len(f)},
                              "elements": {r["specimen"]: r["elements"][name] for r in rows}}
        print(f"\n{name}: {k} lines ({frame} frame, shares of |IJ - AC|; SD between specimens)")
        for j in range(k):
            print(f"  line {j + 1}: {np.array2string(equal[j], precision=3)}  SD {np.array2string(sd[j], precision=3)}"
                  f"  ({np.array2string(equal[j] * 0.5 * (breadth['M'] + breadth['F']), precision=1)} mm at the "
                  f"specimens' mean breadth)")
    (HERE / "out_pect_fan.json").write_text(json.dumps(out, indent=1) + "\n")


if __name__ == "__main__":
    main()
