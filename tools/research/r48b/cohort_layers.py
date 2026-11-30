"""R48b: run R48a's reader A on the cohort's rest and peak frames (fetched by fetch_frames.py).

Run with the main checkout's seg-env Python (numpy, Pillow), isolated:
    PY -I tools/research/r48b/cohort_layers.py run <selection.tsv> <frames dir> <r25b in vivo dir> <out/r48b_auto.csv>
    PY -I tools/research/r48b/cohort_layers.py crops <selection.tsv> <frames dir> <r25b in vivo dir> <local png dir> <trial> [<trial> ...]

`run`: for each trial and each of its frames (rest1, rest2, peak), decode the JPEG frame, crop the
ultrasound region given by the cine's DICOM header, and call R48a's `layers.analyse` unchanged
(`tools/research/r48a/layers.py`: 24 column blocks, six traced paths, continuity >= 0.6 at 1.5
band-MADs, candidates >= 0.4 mm below the skin and >= 0.6 mm above the deep-fascia line; depths taken
from the fascia line). MULTIS's own skin and fat thickness at that frame (the trial's manual XML,
`neumann2018`; measured) place the band. Writes one row per frame with derived numbers only.

`crops`: writes R48a's unmarked band crops (the visual reader's view, no reader-A marks) of the
rest1 frame of the named trials into a local, git-ignored directory. Those PNGs are scans: never
committed.
"""
import csv
import importlib.util
import os
import sys

_here = os.path.dirname(os.path.abspath(__file__))


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


layers = _load("layers", os.path.join(_here, "..", "r48a", "layers.py"))
cine = layers.cine
ff = _load("fetch_frames", os.path.join(_here, "fetch_frames.py"))


def frame_img(frames_dir, s, k):
    d = os.path.join(frames_dir, s["subject"], s["trial"])
    h = cine.header(os.path.join(d, "header.bin"))
    p = os.path.join(d, f"{k:03d}.jpg")
    img = cine.crop(h, cine.decode(p, (0, os.path.getsize(p))))
    return h, img


def run(sel_tsv, frames_dir, invivo, out_csv):
    sel = list(csv.DictReader(open(sel_tsv), delimiter="\t"))
    rows = []
    for i, s in enumerate(sel):
        X = {x[0]: x for x in ff.xml_frames(os.path.join(invivo, s["xml"]))}
        F0 = X[int(s["rest1"])][2]
        for role in ("rest1", "rest2", "peak"):
            k = int(s[role])
            row = {kk: s[kk] for kk in ("subject", "sex", "age", "bmi", "site", "trial", "probe")}
            row.update({"frame": k, "role": role})
            try:
                h, img = frame_img(frames_dir, s, k)
            except (OSError, ValueError, KeyError) as e:
                row["error"] = type(e).__name__
                rows.append(row)
                continue
            _dx, dy = cine.mm_per_px(h)
            _f, _t, F, skin, fat, _mus = X[k]
            res = layers.analyse(img, dy, skin, fat)
            cand = res["candidates"]
            fl = res["fascia_line"]
            row.update({
                "mm_per_px": round(dy, 4), "F_N": round(sum((a - b) ** 2 for a, b in zip(F, F0)) ** 0.5, 3),
                "multis_skin_mm": round(skin, 3), "multis_fat_mm": round(fat, 3),
                "A_fascia_line_found": int(fl is not None),
                "A_registration_mm": round(res.get("registration_mm", float("nan")), 3),
                "A_n_candidates": len(cand),
                "A_candidates_dat_mm": " ".join(f"{l['dat_mm']:.3f}" for l in cand),
                "A_candidates_continuity": " ".join(f"{l['continuity']:.2f}" for l in cand),
                "A_candidates_contrast_mad": " ".join(f"{l['contrast_mad']:.2f}" for l in cand),
                "error": "",
            })
            rows.append(row)
        if i % 25 == 0:
            print(f"{i + 1}/{len(sel)} {s['trial']}", flush=True)
    keys = []
    for r in rows:
        for k in r:
            if k not in keys:
                keys.append(k)
    with open(out_csv, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows(rows)
    print(len(rows), "frames ->", out_csv)


def crops(sel_tsv, frames_dir, invivo, out_dir, trials):
    os.makedirs(out_dir, exist_ok=True)
    sel = {s["trial"]: s for s in csv.DictReader(open(sel_tsv), delimiter="\t")}
    for t in trials:
        s = sel[t]
        X = {x[0]: x for x in ff.xml_frames(os.path.join(invivo, s["xml"]))}
        k = int(s["rest1"])
        h, img = frame_img(frames_dir, s, k)
        _dx, dy = cine.mm_per_px(h)
        res = layers.analyse(img, dy, X[k][3], X[k][4])
        out = os.path.join(out_dir, f"{t}_f{k:03d}_band.png")
        layers.band_crop(img, res, dy, out)
        print(out)


if __name__ == "__main__":
    if len(sys.argv) == 6 and sys.argv[1] == "run":
        run(*sys.argv[2:])
    elif len(sys.argv) >= 7 and sys.argv[1] == "crops":
        crops(*sys.argv[2:6], sys.argv[6:])
    else:
        sys.exit(__doc__)
