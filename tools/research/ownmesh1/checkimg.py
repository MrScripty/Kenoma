#!/usr/bin/env python3
"""Own-mesh stage 1: check images of one donor's labels, for judging the segmentation by eye (written to local/).

    .tools/seg-env/bin/python -I tools/research/ownmesh1/checkimg.py <research-data dir> <donor> <png dir> [tag]
        [--region elbow|wrist|hand|all]

Writes d<d>_<region>_{cor,sag}.png: three coronal (x-z) and three sagittal (y-z) planes through the region, proximal
at the top, isotropic, each label tinted (humerus red, ulna green, radius blue, other groups by a fixed palette),
and d<d>_labels_mip.png: each label's projection along y, coloured the same way.
"""
import os
import sys

import nibabel as nib
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ctio  # noqa: E402

BASE = {1: (230, 60, 60), 2: (60, 210, 60), 3: (70, 110, 250)}


def colour(v):
    if v in BASE:
        return BASE[v]
    rng = np.random.default_rng(int(v) * 7919)
    return tuple(int(c) for c in rng.integers(60, 255, 3))


def tinted(ct2d, lab2d, alpha=0.5):
    g = (np.clip((ct2d.astype(np.float32) + 200) / 1500, 0, 1) * 255).astype(np.uint8)
    img = np.repeat(g[..., None], 3, 2).astype(np.float32)
    for v in np.unique(lab2d[lab2d > 0]):
        m = lab2d == v
        img[m] = img[m] * (1 - alpha) + np.array(colour(int(v))) * alpha
    return img.astype(np.uint8)


def iso(img, sp_z, sp_xy, scale=1.0):
    im = Image.fromarray(img[::-1])
    return im.resize((int(im.width * scale), int(im.height * sp_z / sp_xy * scale)), Image.NEAREST)


def mip_rgb(lab):
    """Label projection along y (coronal view), the first label met from y = 0 wins; label borders darkened."""
    proj = np.zeros((lab.shape[0], lab.shape[2]), np.uint8)
    for y in range(lab.shape[1]):
        s = lab[:, y, :]
        proj = np.where((proj == 0) & (s > 0), s, proj)
    rgb = np.zeros(proj.shape + (3,), np.uint8)
    for v in np.unique(proj[proj > 0]):
        rgb[proj == v] = colour(int(v))
    edge = np.zeros(proj.shape, bool)
    edge[1:] |= proj[1:] != proj[:-1]
    edge[:, 1:] |= proj[:, 1:] != proj[:, :-1]
    rgb[edge & (proj > 0)] //= 3
    return rgb


def load_labels(D, d, tag=""):
    im = nib.load(os.path.join(D, "ownmesh1", f"d{d}", f"labels{tag}.nii.gz"))
    return np.asarray(im.dataobj, dtype=np.uint8).T


def region_range(lab, region, sp):
    zs = {v: np.nonzero((lab == v).any(axis=(1, 2)))[0] for v in (1, 2, 3)}
    if region == "elbow":
        z0 = zs[1][0] - int(15 / sp[0])
        return max(z0, 0), z0 + int(110 / sp[0])
    if region == "wrist":
        z1 = min(zs[2][0], zs[3][0]) + int(45 / sp[0])
        return max(z1 - int(90 / sp[0]), 0), z1
    if region == "hand":
        firsts = [zs[v][0] for v in (2, 3) if len(zs[v])]
        return 0, min(firsts) + int(30 / sp[0])
    if region == "head":
        z1 = zs[1][-1] + 5
        return z1 - int(80 / sp[0]), min(z1, lab.shape[0])
    return 0, lab.shape[0]


def main():
    D, d, out = sys.argv[1], sys.argv[2], sys.argv[3]
    tag = sys.argv[4] if len(sys.argv) > 4 and not sys.argv[4].startswith("--") else ""
    regions = [sys.argv[sys.argv.index("--region") + 1]] if "--region" in sys.argv else ["elbow", "wrist", "hand", "head"]
    os.makedirs(out, exist_ok=True)
    vol, sp, _ = ctio.load(D, d)
    lab = load_labels(D, d, tag)
    for region in regions:
        z0, z1 = region_range(lab, region, sp)
        sub = lab[z0:z1]
        ys, xs = np.nonzero(sub.any(axis=0))
        y0, y1, x0, x1 = ys.min() - 10, ys.max() + 10, xs.min() - 10, xs.max() + 10
        for name, axis in (("cor", 1), ("sag", 2)):
            lo, hi = (y0, y1) if axis == 1 else (x0, x1)
            panels = []
            for f in (0.3, 0.45, 0.6, 0.75):
                k = int(lo + f * (hi - lo))
                if axis == 1:
                    ct2, lb2 = vol[z0:z1, k, x0:x1], lab[z0:z1, k, x0:x1]
                else:
                    ct2, lb2 = vol[z0:z1, y0:y1, k], lab[z0:z1, y0:y1, k]
                panels.append(iso(tinted(ct2, lb2), sp[0], sp[1]))
            W = sum(p.width for p in panels) + 4 * len(panels)
            canvas = Image.new("RGB", (W, panels[0].height), (255, 255, 255))
            x = 0
            for p in panels:
                canvas.paste(p, (x, 0))
                x += p.width + 4
            if canvas.height > 1400:
                canvas = canvas.resize((canvas.width * 1400 // canvas.height, 1400))
            canvas.save(os.path.join(out, f"d{d}{tag}_{region}_{name}.png"))
        rgb = mip_rgb(lab[z0:z1, :, x0:x1])
        iso(rgb, sp[0], sp[2], 1.5).save(os.path.join(out, f"d{d}{tag}_{region}_mip.png"))
    im = iso(mip_rgb(lab), sp[0], sp[2], 0.5)
    im.save(os.path.join(out, f"d{d}{tag}_labels_mip.png"))


if __name__ == "__main__":
    main()
