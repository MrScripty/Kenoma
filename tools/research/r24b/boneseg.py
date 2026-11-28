"""R24b: bones segmented from a MULTIS CT slab by a seeded watershed on intensity (numpy only).

Why R24a's wrist segmentation failed (checked here on donors 005-007 and seen again on the new donors): its seeds were
the bone above 550 HU eroded once, and every seed component was a bone of its own, carpals included. In these donors'
distal epiphyses (39-65 y) the bright bone is a thin cortex and subchondral plate round trabecular bone with fatty
marrow under 300 HU, so above 550 HU an epiphysis breaks into several pieces that do not touch the shaft's seed (005:
the radius's distal end in five pieces, the ulnar head in two). Each piece kept what it grew, as if it were a
carpal, so the radius and the ulna lost their styloids and parts of their heads; and the growth went by turns
(distance), not by intensity, so the boundaries did not follow the joint spaces. Joint round 6's elbow rule
(threshold, erode, components) fails the same way on the more osteopenic new elbows (008-010: the humerus and ulna
fused at 400 HU, the condyles in pieces at 450 HU with two erosions).

The rule here (constructed):
  1. markers: the bone above CORE HU eroded once, split into 6-connected 3-D components of at least 20 voxels;
  2. flood: from the brightest level down to STOP HU in 20 HU steps, every region grows into the unlabelled voxels at
     or above the level that touch it (the watershed's priority by intensity), so two bones meet along the darkest
     surface between them, the joint space;
  3. anchors: the bones' shafts, the largest regions in named slices (elbow: the humerus in the most proximal slice,
     the ulna and the radius in the most distal; wrist: the radius and the ulna in the most proximal);
  4. merge: touching regions are joined, strongest pass first, where the pass (the highest min(I_a, I_b) over the
     voxel pairs that join them) is at least MERGE HU, never joining two anchors; a piece of an epiphysis joins its
     shaft through the cortex, a carpal or the other bone across a joint space stays apart;
  5. a group holding two anchors (the radius and the ulna) is split between them slice by slice from their shafts
     (`split_by_slices`): at the radio-ulnar joints the DRUJ's or the PRUJ's contact can be as bright as the ulnar
     neck, so a pass alone put the ulnar head with the radius in 004 and 006;
  6. each bone's holes are filled, so its boundary voxels are its outer surface: at the wrist in all three slice
     orientations (`fill`; the epiphyses' thin cortex leaves axial rings open), at the elbow in the axial slices only
     (`fill_slices`; a coronal fill could close the olecranon fossa over the olecranon's tip).
MERGE is set from the passes seen on the nine donors (`out_passes.txt`): every pass across a joint space checked by
eye lay at or under 300 HU, every pass inside one bone at or over 350 HU (the report's section 2).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "jr6"))
import ctutil  # noqa: E402

CORE, STOP, MERGE, STEP = 550.0, 200.0, 330.0, 20.0


def shifted_pairs(ndim):
    for ax in range(ndim):
        a = [slice(None)] * ndim
        b = [slice(None)] * ndim
        a[ax], b[ax] = slice(0, -1), slice(1, None)
        yield tuple(a), tuple(b)


def flood(img, markers, stop=STOP, step=STEP):
    """Grow integer markers (-1 = none) into voxels >= the falling level, level by level."""
    lab = markers.copy()
    live = img >= stop
    levels = np.arange(np.floor(float(img.max()) / step) * step, stop - 1e-6, -step)
    for lev in levels:
        allowed = live & (img >= lev) & (lab < 0)
        while allowed.any():
            changed = 0
            for ax in range(img.ndim):
                for s in (1, -1):
                    cand = ctutil.shift(lab, ax, s, -1)
                    take = allowed & (cand >= 0)
                    n = int(take.sum())
                    if n:
                        lab[take] = cand[take]
                        allowed &= ~take
                        changed += n
            if not changed:
                break
    return lab


def passes(img, lab):
    """{(i, j): pass HU} over touching regions i < j."""
    best = {}
    for a, b in shifted_pairs(lab.ndim):
        la, lb = lab[a], lab[b]
        m = (la >= 0) & (lb >= 0) & (la != lb)
        if not m.any():
            continue
        lo, hi = np.minimum(la[m], lb[m]).astype(np.int64), np.maximum(la[m], lb[m]).astype(np.int64)
        v = np.minimum(img[a][m], img[b][m])
        key = lo * 100000 + hi
        order = np.lexsort((-v, key))
        first = np.r_[True, key[order][1:] != key[order][:-1]]
        for k, val in zip(key[order][first], v[order][first]):
            pair = (int(k) // 100000, int(k) % 100000)
            best[pair] = max(best.get(pair, -1e9), float(val))
    return best


def merge(pas, groups, merge_hu):
    """Union-find over the passes, strongest first, never joining two regions held by different anchor groups
    (`groups`: a list of lists of anchor regions; anchors of one group may join). Returns find()."""
    parent = {}

    def find(i):
        while parent.get(i, i) != i:
            i = parent[i]
        return i
    held = {a: g for g, members in enumerate(groups) for a in members}
    for (i, j), v in sorted(pas.items(), key=lambda kv: -kv[1]):
        if v < merge_hu:
            break
        ri, rj = find(i), find(j)
        if ri == rj:
            continue
        gi, gj = held.get(ri), held.get(rj)
        if gi is not None and gj is not None and gi != gj:
            continue
        if gi is None:
            ri, rj = rj, ri
        parent[rj] = ri
    return find


def split_by_slices(img, group, seeds, start, step):
    """Split a merged group mask between its anchor shafts slice by slice: in the slice `start` each anchor's voxels
    are its seed; each next slice (`step` -1: distally, +1: proximally) takes the labels of the slice before where
    they overlap it and floods them in-plane by intensity (the watershed's rule in 2-D), so that a joint between the
    two bones running along the slices (the radio-ulnar joints) divides them where the two shafts' continuations meet;
    voxels no slice reached (a piece starting below a gap) are then flooded in 3-D inside the group."""
    lab = np.full(img.shape, -1, np.int32)
    masked = np.where(group, img, -1e4).astype(np.float32)
    for i, m in enumerate(seeds):
        lab[start][m[start] & group[start]] = i
    lab[start] = flood(masked[start], lab[start], stop=-9e3)
    z = start + step
    while 0 <= z < img.shape[0]:
        seed = np.where(group[z] & (lab[z - step] >= 0), lab[z - step], -1).astype(np.int32)
        lab[z] = flood(masked[z], seed, stop=-9e3)
        z += step
    return flood(masked, lab, stop=-9e3)


def fill_slices(mask):
    """Close by one voxel in-plane, then fill each slice's holes (complement pieces not touching its border)."""
    out = mask.copy()
    for z in range(mask.shape[0]):
        m = mask[z]
        if not m.any():
            continue
        m = ctutil.erode(ctutil.dilate(m, 1), 1) | m
        lab, _ = ctutil.label(~m)
        border = np.unique(np.r_[lab[0], lab[-1], lab[:, 0], lab[:, -1]])
        out[z] = m | (~m & ~np.isin(lab, border))
    return out


def fill(mask, rounds=2):
    """Holes filled in all three slice orientations, twice: an axial ring left open by a gap in a thin epiphyseal
    cortex is usually closed in the coronal or the sagittal slices through it, so the boundary left is the bone's
    outer surface (one orientation alone left bands of marrow surface in the distal epiphyses)."""
    out = mask
    for _ in range(rounds):
        out = fill_slices(out)
        out = np.moveaxis(fill_slices(np.moveaxis(out, 1, 0)), 0, 1)
        out = np.moveaxis(fill_slices(np.moveaxis(out, 2, 0)), 0, 2)
    return out


def regions(crop, core=CORE, stop=STOP):
    """The flooded watershed regions of a crop (z, y, x) and their passes."""
    img = crop.astype(np.float32)
    seeds, cnt = ctutil.label(ctutil.erode(img > core, 1))
    big = np.nonzero(cnt >= 20)[0]
    lut = np.full(len(cnt) + 1, -1, np.int32)
    lut[big] = np.arange(len(big), dtype=np.int32)
    markers = np.where(seeds >= 0, lut[seeds], -1).astype(np.int32)
    lab = flood(img, markers, stop=stop)
    return lab, passes(img, lab)


def anchors_in(lab, index, n):
    """The n largest regions in slice `index`, largest first."""
    t = lab[index]
    ids, area = np.unique(t[t >= 0], return_counts=True)
    return [int(i) for i in ids[np.argsort(-area)][:n]]


def bones(img, lab, pas, groups, merge_hu=MERGE, split=None, three=True):
    """{anchor: filled boolean mask} after merging, and {anchor: number of regions joined to its group}.
    `groups`: lists of anchors that may merge with each other (e.g. [[humerus], [ulna, radius]]); a group of two is
    then split between its anchors by `split_by_slices`, starting at slice `split[g]` = (start, step)."""
    find = merge(pas, groups, merge_hu)
    ids = np.unique(lab[lab >= 0])
    root = np.array([find(int(i)) for i in ids])
    out, joined = {}, {}
    for g, members in enumerate(groups):
        regs = ids[np.isin(root, [find(a) for a in members])]
        group = np.isin(lab, regs)
        if len(members) == 1:
            out[members[0]] = fill(group) if three else fill_slices(group)
            joined[members[0]] = int(len(regs) - 1)
            continue
        start, step = split[g]
        parts = split_by_slices(img.astype(np.float32), group, [lab == a for a in members], start, step)
        for i, a in enumerate(members):
            out[a] = fill(parts == i) if three else fill_slices(parts == i)
            joined[a] = int(len(regs) - len(members))
    return out, joined
