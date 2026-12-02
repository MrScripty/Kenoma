#!/usr/bin/env python3
"""Own-mesh stage 8: the spread of the parts of the shoulder muscles the model draws in parts, from the Delft deposit's
own elements, against the atlas spacing that own-mesh stage 7's `group` keeps.

    .tools/seg-env/bin/python -I tools/research/ownmesh8/delft_parts.py <worktree root> <deposit dir>

Report: docs/plans/accurate-arm-baseline/reports/ownmesh-stage8.md, section 2.

<deposit dir> is the deposit `veeger2024-4tu` (CC0 1.0; Klein Breteler's cadaver as `kleinbreteler1996`) unpacked by
hand into a git-ignored directory, as R54a's (tools/research/r54a/delft_sites.py, whose parsers and frames are
used unchanged). Its files are untrusted data: read as text, parsed for numbers, never executed. Only the derived
offsets below are written.

Rule (constructed): in each specimen the muscle's elements are ordered by the height of their origins (the ISB
scapula frame's `up`, from AA), and split into thirds (top, middle, bottom; the middle takes the remainder), as the
model's parts are the upper, middle and lower thirds of each muscle's origin. Each third's attachment centroid is
read, as an offset from the whole muscle's centroid, in R54a's frames:
  * pectoralis major and latissimus dorsi, insertions, in the humeral frame from GH (proximal as a share of
    |GH - mid(EL, EM)|, anterior and lateral in mm): the model's parts clavicular / sternocostal / abdominal and
    superior / middle / inferior;
  * subscapularis, origins, in the ISB scapula frame from AA (forward and up in mm, lateral as a share of
    |AA - TS|): the model's parts superior / middle / inferior;
  * infraspinatus, origins, in halves (the model's two parts).
The sexes are weighted equally (the mean of the men's mean and the women's). The model's atlas spacing is read the
same way from models/arm/arm.json (the committed parts' attachments) with the atlas's landmarks.
"""
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "r54a"))
import delft_sites as r54a  # noqa: E402

PARTS = {
    "pectoralis_major": ("insertion", ["pectoralis_major_clavicular", "pectoralis_major_sternocostal",
                                       "pectoralis_major_abdominal"]),
    "latissimus_dorsi": ("insertion", ["latissimus_dorsi_superior", "latissimus_dorsi_middle",
                                       "latissimus_dorsi_inferior"]),
    "subscapularis": ("origin", ["subscapularis_superior", "subscapularis_middle", "subscapularis_inferior"]),
    "infraspinatus": ("origin", ["infraspinatus_superior", "infraspinatus_inferior"]),
}


def reading(point, lm, end):
    if end == "insertion":
        h = r54a.in_humerus(point, lm)
        return np.array([h["proximal_fraction"], h["anterior"], h["lateral"]])
    s = r54a.in_scapula(point, lm)
    return np.array([s["forward"], s["up"], s["lateral"] / s["scapula_width"]])


AXES = {"insertion": ("proximal share", "anterior mm", "lateral mm"),
        "origin": ("forward mm", "up mm", "lateral share")}


def split(n, k):
    """k groups of consecutive indices; the middle ones take the remainder."""
    base, extra = divmod(n, k)
    sizes = [base] * k
    for i in range(extra):
        sizes[k // 2 if k > 2 else i] += 1
    out, at = [], 0
    for s in sizes:
        out.append(list(range(at, at + s)))
        at += s
    return out


def specimens(dep):
    vlm = r54a.vu_landmarks(dep / "vu/VUstudy_landmarks.htm")
    vel = r54a.vu_elements([dep / "vu/VUstudy_propel1.htm", dep / "vu/VUstudy_propel2.htm"])
    llm, lel = r54a.leiden(dep / "leiden/l1091_2024.dsp")
    out = []
    for sp in sorted(vel):
        muscles = {}
        for name, items in vel[sp].items():
            for _, o, i in items:
                muscles.setdefault(name, []).append((o, i))
        out.append({"id": "VU-" + sp, "sex": r54a.VU_SEX[sp], "age": r54a.VU_AGE[sp], "lm": vlm[sp],
                    "muscles": muscles})
    muscles = {}
    for name, items in lel.items():
        key = "pectoralis_major" if name.startswith("pectoralis_major") else name
        for _, o, i, _, _ in items:
            muscles.setdefault(key, []).append((o, i))
    out.append({"id": "Leiden-l1091r", "sex": "M", "age": 56, "lm": llm, "muscles": muscles})
    return out


def model_offsets(root):
    arm = json.loads((root / "models/arm/arm.json").read_text())
    amap = json.loads((root / r54a.STAGE3 / "atlas_map.json").read_text())
    lm = {k: np.array(v["atlas"]) for b in amap["bones"].values() for k, v in b["landmarks_world_mm"].items()}
    lm.update({k: np.array(v) for k, v in r54a.ATLAS_SCAPULA.items()})
    pts = {m["name"]: m["points"] for m in arm["muscles"]}
    out = {}
    for muscle, (end, parts) in PARTS.items():
        reads = []
        for part in parts:
            p = pts[part][-1 if end == "insertion" else 0]["at"]
            reads.append(reading(1e3 * np.array(p), lm, end))
        reads = np.array(reads)
        out[muscle] = reads - reads.mean(0)
    return out


def main():
    root, dep = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    model = model_offsets(root)
    result = {"note": "Own-mesh stage 8 (reports/ownmesh-stage8.md section 2); delft_parts.py; derived offsets "
                      "of each part's attachment centroid from the whole muscle's, in R54a's frames",
              "muscles": {}}
    for muscle, (end, parts) in PARTS.items():
        rows = []
        for spc in specimens(dep):
            pairs = spc["muscles"].get(muscle)
            if not pairs or len(pairs) < len(parts):
                continue
            lm = spc["lm"]
            order = sorted(range(len(pairs)), key=lambda k: -r54a.in_scapula(pairs[k][0], lm)["up"])
            att = np.array([reading(pairs[k][1] if end == "insertion" else pairs[k][0], lm, end) for k in order])
            whole = att.mean(0)
            offsets = [att[idx].mean(0) - whole for idx in split(len(order), len(parts))]
            rows.append({"specimen": spc["id"], "sex": spc["sex"], "age": spc["age"], "elements": len(pairs),
                         "offsets": [o.tolist() for o in offsets]})
        men = np.array([r["offsets"] for r in rows if r["sex"] == "M"])
        women = np.array([r["offsets"] for r in rows if r["sex"] == "F"])
        equal = 0.5 * (men.mean(0) + women.mean(0)) if len(women) else men.mean(0)
        sd = np.array([r["offsets"] for r in rows]).std(0, ddof=1)
        result["muscles"][muscle] = {"end": end, "parts": parts, "axes": AXES[end], "specimens": rows,
                                     "sexes_equal": equal.tolist(), "sd": sd.tolist(),
                                     "model_atlas": model[muscle].tolist(),
                                     "n": {"M": int(len(men)), "F": int(len(women))}}
        print(f"\n{muscle} ({end}s; {AXES[end]}), n {len(men)} M {len(women)} F, offsets from the whole centroid:")
        for k, part in enumerate(parts):
            print(f"  {part:32s} deposit {np.array2string(equal[k], precision=3, suppress_small=True)} "
                  f"(SD {np.array2string(sd[k], precision=3, suppress_small=True)}); "
                  f"atlas {np.array2string(model[muscle][k], precision=3, suppress_small=True)}")
    (HERE / "out_delft_parts.json").write_text(json.dumps(result, indent=1) + "\n")


if __name__ == "__main__":
    main()
