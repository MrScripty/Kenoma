"""R48a: depth profiles of the MULTIS cine frames, the fat band, and the echogenic lines inside it.

Run with the main checkout's seg-env Python (numpy, Pillow), isolated:
    PY -I tools/research/r48a/layers.py <selection.tsv> <cine dir> <local out dir> <table.csv>

For each trial in the selection, read two frames at the least load (the reading frames) and, for
an indentation trial, the frame at the peak force:
  1. Decode the frame, crop the image region, and keep the image's columns (the scanner's overlays
     at the region's edges are excluded).
  2. Find the skin surface: the first row, below the probe's near field, where the lateral median
     profile rises to half its range within the top 3 mm (the entry echo).
  3. Place MULTIS's own reader's boundaries (`neumann2018`'s manual thickness XML at that frame):
     skin bottom = surface + skin; deep fascia (fat bottom) = skin bottom + fat.
  4. Automatic reader ("reader A"): split the width into 24 column blocks; in each block take the
     median profile along depth (0.1 mm smoothing). Inside the fat band, excluding 0.4 mm next to
     each boundary, trace the brightest connected path across the blocks by dynamic programming
     (slope limit 0.25 mm per block, a near skin-parallel sheet); blank 0.4 mm round it and trace
     again, four times. For each path report its median depth, its contrast (the path's median
     grey level minus the band's median, in grey levels of the 8-bit log-compressed display and in
     band-MADs) and its continuity: the share of blocks where the path sits on a local maximum
     standing 1.5 band-MADs above the band's median. A "continuous line" has continuity >= 0.6.
  5. Two rules name the membranous layer among the continuous lines, because many frames hold more
     than one: S, the shallowest; B, the brightest (highest contrast).
  6. Write annotated PNGs (depth scale, MULTIS boundaries, reader A's paths) and unmarked band crops
     (for the visual reader, "reader B", who reads blind to reader A) into the local out dir. Those
     PNGs are scans: local/ only, never committed.

The table holds only derived numbers (depths in mm). Labels: the MULTIS boundaries are measured
(their readers); reader A's lines are derived; reader B's readings (in r48a_reader_b.csv) are judged.
"""
import csv
import glob
import importlib.util
import os
import re
import sys

import numpy as np
from PIL import Image, ImageDraw

_here = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("cine", os.path.join(_here, "cine.py"))
cine = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(cine)

NBLK = 24
MARGIN_MM = 0.4
SLOPE_MM = 0.25
X_MIN, X_MAX = 40, 850  # columns of the cropped region clear of the scanner's overlays
NLINES = 6
SUPPRESS_MM = 0.4
FASCIA_WINDOW_MM = 1.5  # the deep fascia line is sought within this distance of MULTIS's fat bottom
FASCIA_GAP_MM = 0.6  # a membranous-layer candidate lies at least this far above the fascia line
MIN_CONTINUITY = 0.6
MIN_CONTRAST_MAD = 1.5


def xml_frames(path):
    """{frame: (skin, fat, muscle, Fz)} from a MULTIS manual thickness XML, parsed by pattern."""
    txt = open(path, encoding="utf-8", errors="replace").read()
    out = {}
    for m in re.finditer(r'<Frame value="(\d+)">(.*?)</Frame>', txt, re.S):
        body = m.group(2)
        g = lambda tag: float(re.search(rf"<{tag}[^>]*>([-0-9.eE]+)</{tag}>", body).group(1))
        out[int(m.group(1))] = (g("Skin"), g("Fat"), g("Muscle"), g("Fz"))
    return out


def active_columns(a):
    col = a[40:].mean(axis=0)
    on = np.where(col > 8)[0]
    runs, start = [], on[0]
    for i in range(1, len(on)):
        if on[i] != on[i - 1] + 1:
            runs.append((start, on[i - 1]))
            start = on[i]
    runs.append((start, on[-1]))
    c0, c1 = max(runs, key=lambda r: r[1] - r[0])
    return max(c0 + 6, X_MIN), min(c1 - 6, X_MAX)


def smooth(p, n):
    if n < 2:
        return p
    return np.convolve(p, np.ones(n) / n, mode="same")


def surface_row(prof, dy):
    top, start = int(3.0 / dy), int(0.25 / dy)
    seg = prof[start:top]
    half = seg.min() + 0.5 * (seg.max() - seg.min())
    return start + int(np.where(seg >= half)[0][0])


def trace(blocks, lo, hi, dy):
    """Brightest connected path through the block profiles between rows lo and hi."""
    S = np.array([b[lo:hi] for b in blocks])
    n, R = S.shape
    step = max(1, int(round(SLOPE_MM / dy)))
    score = S[0].copy()
    back = np.zeros((n, R), dtype=int)
    for i in range(1, n):
        new = np.empty(R)
        for r in range(R):
            a, b = max(0, r - step), min(R, r + step + 1)
            j = a + int(np.argmax(score[a:b]))
            new[r] = score[j] + S[i, r]
            back[i, r] = j
        score = new
    path = [int(np.argmax(score))]
    for i in range(n - 1, 0, -1):
        path.append(back[i, path[-1]])
    return np.arange(lo, hi)[path[::-1]]


def analyse(img, dy, skin, fat):
    c0, c1 = active_columns(img)
    a = img[:, c0:c1].astype(float)
    s0 = surface_row(smooth(np.median(a, axis=1), 3), dy)
    sk = s0 + skin / dy
    fb = sk + fat / dy
    edges = np.linspace(0, a.shape[1], NBLK + 1).astype(int)
    nsm = max(1, int(round(0.1 / dy)))
    blocks = [smooth(np.median(a[:, edges[i]:edges[i + 1]], axis=1), nsm) for i in range(NBLK)]
    lo, hi = int(round(sk + MARGIN_MM / dy)), min(a.shape[0] - 1, int(round(fb + FASCIA_WINDOW_MM / dy)))
    res = {"c0": c0, "c1": c1, "surface_row": s0, "skin_row": sk, "fascia_row": fb, "edges": edges,
           "lines": [], "continuous": [], "fascia_line": None, "candidates": []}
    if hi - lo < 4:
        return res
    band = np.concatenate([b[lo:hi] for b in blocks])
    med = np.median(band)
    mad = np.median(np.abs(band - med)) * 1.4826 + 1e-6
    w = max(1, int(round(0.3 / dy)))
    sup = max(1, int(round(SUPPRESS_MM / dy)))
    work = [b.copy() for b in blocks]
    for _ in range(NLINES):
        path = trace(work, lo, hi, dy)
        on, vals = 0, []
        for b, r in zip(blocks, path):
            v = b[r]
            vals.append(v)
            if v >= b[max(lo, r - w):min(hi, r + w + 1)].max() - 1e-9 and v > med + MIN_CONTRAST_MAD * mad:
                on += 1
        res["lines"].append({
            "path": path,
            "row": float(np.median(path)),
            "below_skin_mm": float((np.median(path) - sk) * dy),
            "contrast_grey": float(np.median(vals) - med),
            "contrast_mad": float((np.median(vals) - med) / mad),
            "continuity": on / NBLK,
            "path_sd_mm": float(np.std(path) * dy),
        })
        for b, r in zip(work, path):
            b[max(0, r - sup):r + sup + 1] = med - 3 * mad
    res["continuous"] = sorted((l for l in res["lines"] if l["continuity"] >= MIN_CONTINUITY
                                and l["contrast_mad"] >= MIN_CONTRAST_MAD), key=lambda l: l["below_skin_mm"])
    # the deep fascia: the continuous line nearest MULTIS's fat bottom, within the window. Depths
    # inside the fat are then taken from it (DAT = fascia line - candidate; SAT = MULTIS fat - DAT),
    # which removes the surface registration's error (the probe's near-field lines, 0-0.7 mm).
    near = [l for l in res["continuous"] if abs(l["row"] - fb) * dy <= FASCIA_WINDOW_MM]
    if near:
        res["fascia_line"] = min(near, key=lambda l: abs(l["row"] - fb))
        f_row = res["fascia_line"]["row"]
    else:
        f_row = fb
    sk_reg = f_row - fat / dy
    res["fascia_ref_row"] = f_row
    res["registration_mm"] = float((f_row - fb) * dy)
    res["candidates"] = [l for l in res["continuous"]
                         if l is not res["fascia_line"]
                         and (l["row"] - sk_reg) * dy >= MARGIN_MM
                         and (f_row - l["row"]) * dy >= FASCIA_GAP_MM]
    for l in res["candidates"]:
        l["dat_mm"] = float((f_row - l["row"]) * dy)
        l["sat_mm"] = float(fat - l["dat_mm"])
    return res


def annotate(img, res, dy, out):
    im = Image.fromarray(img).convert("RGB")
    d = ImageDraw.Draw(im)
    c0, c1, s0 = res["c0"], res["c1"], res["surface_row"]
    for mm in range(0, int((img.shape[0] - s0) * dy) + 1):
        y = s0 + mm / dy
        d.line([(c0 - (12 if mm % 5 == 0 else 6) - 2, y), (c0 - 2, y)], fill=(255, 255, 0))
    for y, colr in ((s0, (0, 255, 255)), (res["skin_row"], (0, 255, 0)), (res["fascia_row"], (255, 0, 0))):
        d.line([(c1 + 2, y), (c1 + 14, y)], fill=colr, width=2)
    e = res["edges"]
    for l in res["lines"]:
        colr = (255, 0, 255) if any(l is c for c in res["continuous"]) else (90, 90, 255)
        for i, r in enumerate(l["path"]):
            x = c0 + (e[i] + e[i + 1]) / 2
            d.ellipse([x - 2, r - 2, x + 2, r + 2], outline=colr)
    im.save(out)


def band_crop(img, res, dy, out, vscale=3):
    """The fat band, stretched vertically, with a depth scale (mm below the surface) and MULTIS's
    boundaries at the right edge only; reader A's paths are not drawn."""
    c0, c1, s0 = res["c0"], res["c1"], res["surface_row"]
    r0 = max(0, int(s0 - 0.5 / dy))
    r1 = min(img.shape[0], int(res["fascia_row"] + 3.0 / dy))
    a = img[r0:r1, c0:c1]
    im = Image.fromarray(a).resize((a.shape[1], a.shape[0] * vscale), Image.BICUBIC).convert("RGB")
    pad = Image.new("RGB", (im.width + 80, im.height), (0, 0, 0))
    pad.paste(im, (40, 0))
    d = ImageDraw.Draw(pad)
    y_of = lambda row: (row - r0) * vscale
    mm = 0.0
    while s0 + mm / dy < r1:
        y = y_of(s0 + mm / dy)
        major = abs(mm - round(mm)) < 1e-6
        d.line([(40 - (14 if major else 6), y), (38, y)], fill=(255, 255, 0))
        if major:
            d.text((2, y - 5), f"{int(round(mm))}", fill=(255, 255, 0))
        mm += 0.5
    for row, colr in ((s0, (0, 255, 255)), (res["skin_row"], (0, 255, 0)), (res["fascia_row"], (255, 0, 0))):
        d.line([(pad.width - 38, y_of(row)), (pad.width - 4, y_of(row))], fill=colr, width=2)
    pad.save(out)


def main(selection, cine_dir, out_dir, table):
    os.makedirs(out_dir, exist_ok=True)
    sel = list(csv.DictReader(open(selection), delimiter="\t"))
    rows = []
    for s in sel:
        sid, trial = s["subject"], s["trial"]
        ima = glob.glob(os.path.join(cine_dir, sid, "Ultrasound", trial[:3] + "_*.IMA"))[0]
        xmls = sorted(glob.glob(os.path.join(cine_dir, sid, "TissueThickness", "UltrasoundManual", trial + "_manThick*.xml")))
        h = cine.header(ima)
        fr = cine.fragments(ima, h)
        _dx, dy = cine.mm_per_px(h)
        X = xml_frames(xmls[0])
        present = sorted(k for k in X if k < len(fr))
        if "_I-" in trial:
            # the first and third analysed frames (least load), and the peak-force frame
            frames = [(present[0], "rest1"), (present[2], "rest2"), (max(present, key=lambda k: X[k][3]), "peak")]
        else:
            # an unloaded trial: MULTIS read 3 frames anywhere in the loop. Read the analysed frames
            # inside the downloaded part; if fewer than two are, add frames 100 and 140 with the
            # mean of MULTIS's readings (the probe rests on the skin, so the layers barely change).
            frames = [(k, "rest1" if i == 0 else "rest2") for i, k in enumerate(present[:2])]
            mean = tuple(float(np.mean([v[j] for v in X.values()])) for j in range(4))
            for k in (100, 140):
                if len(frames) < 2 and k < len(fr) and k not in X:
                    X[k] = mean
                    frames.append((k, "rest1" if not frames else "rest2"))
        for k, role in frames:
            skin, fat, _muscle, fz = X[k]
            img = cine.crop(h, cine.decode(ima, fr[k]))
            res = analyse(img, dy, skin, fat)
            png = os.path.join(out_dir, f"{sid}_{s['site']}_f{k:03d}.png")
            annotate(img, res, dy, png)
            band_crop(img, res, dy, png.replace(".png", "_band.png"))
            cand = res["candidates"]
            fl = res["fascia_line"]
            row = {
                "subject": sid, "sex": s["sex"], "age": s["age"], "bmi": s["bmi"], "site": s["site"],
                "trial": trial, "probe": cine.S(h["transducer_data"]), "mm_per_px": round(dy, 4),
                "frame": k, "role": role, "Fz_N": round(fz, 2), "multis_skin_mm": round(skin, 2),
                "multis_fat_mm": round(fat, 2), "n_multis_readings": len(xmls),
                "A_fascia_line_found": int(fl is not None),
                "A_registration_mm": round(res["registration_mm"], 2),
                "A_n_candidates": len(cand),
                "A_candidates_dat_mm": " ".join(f"{l['dat_mm']:.2f}" for l in cand),
                "A_candidates_continuity": " ".join(f"{l['continuity']:.2f}" for l in cand),
                "A_candidates_contrast_mad": " ".join(f"{l['contrast_mad']:.1f}" for l in cand),
            }
            if cand:
                shallow = cand[0]
                bright = max(cand, key=lambda l: l["contrast_mad"])
                for tag, l in (("S", shallow), ("B", bright)):
                    row.update({
                        f"A_{tag}_sat_mm": round(l["sat_mm"], 2),
                        f"A_{tag}_dat_mm": round(l["dat_mm"], 2),
                        f"A_{tag}_fraction": round(l["sat_mm"] / fat, 3),
                    })
            rows.append(row)
            print(row, flush=True)
    keys = []
    for r in rows:
        for k in r:
            if k not in keys:
                keys.append(k)
    with open(table, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=keys)
        w.writeheader()
        w.writerows(rows)


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    main(*sys.argv[1:])
