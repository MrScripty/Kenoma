"""R24b: the nine MULTIS in vitro donors, where their CT slabs lie, and the segmentation of the elbow and the wrist.

numpy only. Every file read here is untrusted data (CC BY 4.0, `multis-simtk`, `schimmoeller2020`) and is only read as
arrays (`np.load` without pickles) or as raw int16. Paths are relative to the research-data directory, the main
checkout's git-ignored `local/research-data/`:

  multis-ct/d<d>_elbow.npy, d<d>_labels.npz   005-007: joint round 6's elbow slabs and labels (checked by eye in R24a)
  multis-ct-jr12/d<d>_wrist.npy               005-007: joint round 12's wrist slabs
  multis-ct-r24b-d<d>/d<d>_{elbow,wrist}.npy  004, 008-012: this round's slabs (`fetch_slabs.sh`, `manifest.json`)
  bone2-ct/d<d>_slices.i16, d<d>_meta.json    all nine: every 8th slice of the whole-arm CT and the donor's
                                              demographics from its Configuration XML (bone round 2)
  r24b-derived/                               this round's watershed regions (written here, cached)

Demographics (bone round 2's `multis_walls_sections.csv`, from each donor's Configuration XML): sex, age, height,
mass. All right arms, fresh-frozen, elbow straight in the fixture.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr6"))
import ctutil  # noqa: E402
import boneseg  # noqa: E402

PZ = 0.6
# donor: the elbow slab's and the wrist slab's first slice (005-007: joint rounds 6 and 12; the rest: fetch_slabs.sh);
# jr6_radius: joint round 6's radius labels (R24a's 005-007 elbow labels, kept for comparison)
DONORS = {
    "004": dict(ez=550, wz=260),
    "005": dict(ez=570, wz=240, jr6_radius=(2, 3)),
    "006": dict(ez=590, wz=275, jr6_radius=(2, 3)),
    "007": dict(ez=560, wz=265, jr6_radius=(2, 3)),
    "008": dict(ez=654, wz=276),
    "009": dict(ez=630, wz=252),
    "010": dict(ez=534, wz=252),
    "011": dict(ez=686, wz=308),
    "012": dict(ez=694, wz=300),
}
OLD = ("005", "006", "007")


def meta(D, d):
    with open(os.path.join(D, "bone2-ct", f"d{d}_meta.json")) as f:
        m = json.load(f)
    h = m["header"]
    assert h["scl_slope"] == 1.0 and h["scl_inter"] == 0.0 and h["nx"] == 512 and h["ny"] == 512
    p = m["demographics"]
    return dict(px=float(h["dx"]), z_every8=m["z"], sex=p["sex"][0], age=p["age_years"], height_cm=p["height_cm"],
                mass_kg=p["mass_kg"], text=f"{p['sex'][0]}, {p['age_years']:.0f} y, {p['height_cm']:.1f} cm")


def slab(D, d, which):
    sub = f"multis-ct-{'jr12' if which == 'wrist' else ''}".rstrip("-") if d in OLD else f"multis-ct-r24b-d{d}"
    p = os.path.join(D, sub, f"d{d}_{which}.npy")
    v = np.load(p, mmap_mode="r", allow_pickle=False)
    z = np.load(p + ".z.npy", allow_pickle=False)
    assert np.all(np.diff(z) == 1) and z[0] == DONORS[d]["ez" if which == "elbow" else "wz"], (d, which, z[0])
    return v, z


def every8(D, d):
    m = meta(D, d)
    raw = np.fromfile(os.path.join(D, "bone2-ct", f"d{d}_slices.i16"), dtype="<i2")
    return raw.reshape(len(m["z_every8"]), 512, 512), np.array(m["z_every8"])


def arm_mask(vol, seed_yx):
    """The arm's footprint in-plane: the 2-D piece of the slab's mean (> -500 HU) holding `seed_yx`, dilated 3 px.
    It keeps the calibration phantom, the fixture rods and the table out."""
    m = np.asarray(vol).mean(0) > -500
    lab, _ = ctutil.label(m)
    k = lab[int(seed_yx[0]), int(seed_yx[1])]
    assert k >= 0, "seed outside the arm"
    return ctutil.dilate(lab == k, 3)


def bone_seed(vol, index):
    """A point inside the arm: the centroid of the largest > 600 HU piece of slice `index` (a forearm shaft) that is
    a ring (holes inside), so that phantom rods (solid) are not picked."""
    s = np.asarray(vol[index]) > 600
    lab, cnt = ctutil.label(s)
    for k in np.argsort(-cnt):
        piece = lab == k
        filled = boneseg.fill_slices(piece[None])[0]
        if filled.sum() > 1.15 * piece.sum():
            yy, xx = np.nonzero(piece)
            return yy.mean(), xx.mean()
    raise RuntimeError("no shaft ring")


def crop_box(mask, margin=4):
    yy, xx = np.nonzero(mask)
    return max(yy.min() - margin, 0), yy.max() + margin + 1, max(xx.min() - margin, 0), xx.max() + margin + 1


def masked_crop(vol, mask):
    y0, y1, x0, x1 = crop_box(mask)
    crop = np.asarray(vol[:, y0:y1, x0:x1]).copy()
    crop[:, ~mask[y0:y1, x0:x1]] = -1000
    return crop, np.array([0, y0, x0])


def regions(D, d, which, out_dir, stop=boneseg.STOP):
    """The watershed regions of a slab's masked crop and their passes (cached in out_dir): (labels, crop offset in
    whole-volume voxels, crop, {(i, j): pass})."""
    cfg = DONORS[d]
    vol, _ = slab(D, d, which)
    mask = arm_mask(vol, bone_seed(vol, 5 if which == "elbow" else -5))
    crop, off = masked_crop(vol, mask)
    cache = os.path.join(out_dir, f"d{d}_{which}_regions_s{int(stop)}.npz")
    if not os.path.exists(cache):
        lab, pas = boneseg.regions(crop, stop=stop)
        keys = sorted(pas)
        np.savez_compressed(cache, labels=lab, pairs=np.array(keys, dtype=np.int64).reshape(-1, 2),
                            values=np.array([pas[k] for k in keys]))
    c = np.load(cache, allow_pickle=False)
    pas = {(int(a), int(b)): float(v) for (a, b), v in zip(c["pairs"], c["values"])}
    z0 = cfg["ez"] if which == "elbow" else cfg["wz"]
    return c["labels"], off + np.array([z0, 0, 0]), crop, pas


def elbow_bones(D, d, out_dir, merge_hu=boneseg.MERGE, stop=boneseg.STOP):
    """{humerus, ulna, radius: filled mask}, crop offset, {bone: regions joined}, {bone: anchor}. The humerus is the
    largest region in the slab's most proximal slice; the ulna and the radius the two largest in its most distal; of
    those two the ulna is the one whose merged bone reaches further proximally (the olecranon)."""
    lab, off, crop, pas = regions(D, d, "elbow", out_dir, stop)
    hum = boneseg.anchors_in(lab, -1, 1)
    fore = boneseg.anchors_in(lab, 0, 2)
    masks, joined = boneseg.bones(crop, lab, pas, [hum, fore], merge_hu, split={1: (0, 1)}, three=False)
    top = {a: int(np.nonzero(masks[a].any(axis=(1, 2)))[0].max()) for a in fore}
    uln = max(fore, key=lambda a: top[a])
    rad = [a for a in fore if a != uln][0]
    names = {"humerus": hum[0], "ulna": uln, "radius": rad}
    return ({b: masks[a] for b, a in names.items()}, off, {b: joined[a] for b, a in names.items()}, names)


def wrist_bones(D, d, out_dir, radius_yx, merge_hu=boneseg.MERGE, stop=boneseg.STOP):
    """{radius, ulna: filled mask}, crop offset, {bone: regions joined}. The two largest regions in the slab's most
    proximal slice are the shafts; the radius is the one nearer `radius_yx` (the radius tracked down the forearm
    from the elbow, whole-volume voxels)."""
    lab, off, crop, pas = regions(D, d, "wrist", out_dir, stop)
    sh = boneseg.anchors_in(lab, -1, 2)
    masks, joined = boneseg.bones(crop, lab, pas, [sh], merge_hu, split={0: (lab.shape[0] - 1, -1)})
    cen = {a: np.argwhere(masks[a][-1]).mean(0) + off[1:] for a in sh}
    rad = min(sh, key=lambda a: np.linalg.norm(cen[a] - radius_yx))
    uln = [a for a in sh if a != rad][0]
    return {"radius": masks[rad], "ulna": masks[uln]}, off, {"radius": joined[rad], "ulna": joined[uln]}


def jr6_labels(D, d):
    """Joint round 6's elbow labels for 005-007 (R24a's), as filled masks: for comparison only."""
    cfg = DONORS[d]
    lab = np.load(os.path.join(D, "multis-ct", f"d{d}_labels.npz"), allow_pickle=False)
    L = lab["labels"]
    return ({"humerus": L == 0, "ulna": L == 1, "radius": np.isin(L, cfg["jr6_radius"])},
            lab["offset"] + np.array([cfg["ez"], 0, 0]))
