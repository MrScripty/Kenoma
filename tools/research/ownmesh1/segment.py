#!/usr/bin/env python3
"""Own-mesh stage 1: every bone of one MULTIS whole-arm CT, by R24b's seeded watershed on intensity.

    .tools/seg-env/bin/python -I tools/research/ownmesh1/segment.py <research-data dir> <donor> [--stop HU] [--merge HU]

Writes <research-data>/ownmesh1/d<donor>/labels.nii.gz (uint8, the CT's own voxel grid and affine) and seg.json.
Label values: 1 humerus, 2 ulna, 3 radius, 10 and up the bone groups of the hand (carpals, metacarpals, phalanges,
sesamoids; unnamed, and where the CT does not resolve a joint, several bones in one group), by falling volume. The CT is untrusted data (CC BY 4.0, `multis-simtk`,
`schimmoeller2020`): it is parsed by nibabel as numbers only.

The rule is R24b's (`../r24b/boneseg.py` docstring: why a threshold fails on these osteopenic ends), applied to the
whole arm at once:
  1. the arm: the 3-D piece of the CT above -500 HU (on a 2x-subsampled grid) holding the most soft tissue (-200 to
     150 HU), dilated 4 voxels; the calibration phantom, the fixture rods and the table lie outside it;
  2. markers: the bone above CORE (550 HU) eroded once (6-neighbour cross), 6-connected pieces of at least 20 voxels;
  3. flood: scikit-image's watershed on -HU from those markers, inside the voxels at or above STOP (200 HU), with
     6-connectivity. It is the continuous form of R24b's flood (R24b lowered the level in 20 HU steps and grew by
     turns inside each step): every region grows into the brightest unlabelled voxel touching it, so two bones meet
     along the darkest surface between them;
  4. anchors: the humerus is the largest region in the slice 180 mm proximal of R24b's elbow slab's first slice
     (`../r24b/donors.py`, `ez`; the humeral shaft), the ulna and the radius the two largest in the slice midway
     between the wrist slab's top and the elbow slab's first slice (the forearm shafts);
  5. merge: touching regions are joined, strongest pass first, where the pass (the highest min(HU_a, HU_b) over the
     voxel pairs that join them) is at least MERGE (330 HU), never joining the humerus's group with the forearm's.
     Regions with no anchor merge with each other by the same rule: they become the carpal and hand bone groups;
  6. the radius and the ulna (one group if they merged, else their two groups together) are split slice by slice from their shafts' anchor slice proximally and
     distally (R24b's `split_by_slices`, with scikit-image's watershed in each slice), then the rest flooded in 3-D;
  7. holes: each bone's holes are filled slice by slice after a one-voxel in-plane closing (R24b's `fill_slices`), in
     the axial slices only at the elbow's humerus and ulna (so the olecranon fossa is not closed over the olecranon,
     nor the trochlear notch) and in all three orientations, twice, elsewhere (R24b's `fill`): the humerus proximal of
     its middle, the ulna distal of its middle, the whole radius (its osteopenic head left marrow tunnels with the
     axial fill alone), every hand bone. Gaps of up to four slices along z are then closed and the axial holes filled
     again. A filled voxel the watershed gave to another bone stays with that bone;
  8. a group with no anchor lying half or more inside a long bone's filled outline joins that bone (marrow and
     epiphysis pieces whose pass to the cortex stayed under MERGE); the groups left in the hand are numbered 10 up,
     by falling volume; groups whose centre lies more than 30 mm proximal of the forearm's distal end (the fixture
     and potting over the humeral head, skin markers) are dropped.
"""
import json
import os
import sys
import time

import nibabel as nib
import numpy as np
from scipy import ndimage as ndi
from skimage.segmentation import watershed

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "r24b"))
import ctio  # noqa: E402
from donors import DONORS as R24B  # noqa: E402

CORE, STOP, MERGE = 550.0, 200.0, 330.0
CROSS3 = ndi.generate_binary_structure(3, 1)
INPLANE = np.zeros((3, 3, 3), bool)
INPLANE[1] = ndi.generate_binary_structure(2, 1)
HUMERUS_ABOVE_EZ_MM = 180.0
LABELS = {"humerus": 1, "ulna": 2, "radius": 3}
HAND0 = 10
MIN_GROUP_MM3 = 8.0


def arm_mask(vol):
    sub = vol[::2, ::2, ::2]
    lab, n = ndi.label(sub > -500, structure=CROSS3)
    soft = (sub >= -200) & (sub <= 150)
    counts = np.bincount(lab[soft].ravel(), minlength=n + 1)
    counts[0] = 0
    k = int(np.argmax(counts))
    m = ndi.binary_dilation(lab == k, structure=CROSS3, iterations=2)
    full = np.repeat(np.repeat(np.repeat(m, 2, 0), 2, 1), 2, 2)[:vol.shape[0], :vol.shape[1], :vol.shape[2]]
    return full


def bbox(mask, margin=2):
    idx = [np.nonzero(mask.any(axis=tuple(a for a in range(3) if a != ax)))[0] for ax in range(3)]
    return tuple(slice(max(int(i[0]) - margin, 0), min(int(i[-1]) + margin + 1, s)) for i, s in zip(idx, mask.shape))


def passes(img, lab):
    """{(i, j): pass HU} over touching regions i < j (R24b's `passes`, vectorised the same way)."""
    keys, vals = [], []
    for ax in range(3):
        a = [slice(None)] * 3
        b = [slice(None)] * 3
        a[ax], b[ax] = slice(0, -1), slice(1, None)
        la, lb = lab[tuple(a)], lab[tuple(b)]
        m = (la > 0) & (lb > 0) & (la != lb)
        if not m.any():
            continue
        lo = np.minimum(la[m], lb[m]).astype(np.int64)
        hi = np.maximum(la[m], lb[m]).astype(np.int64)
        keys.append(lo * 1_000_000 + hi)
        vals.append(np.minimum(img[tuple(a)][m], img[tuple(b)][m]))
    key = np.concatenate(keys)
    val = np.concatenate(vals)
    order = np.lexsort((-val, key))
    key, val = key[order], val[order]
    first = np.r_[True, key[1:] != key[:-1]]
    return {(int(k) // 1_000_000, int(k) % 1_000_000): float(v) for k, v in zip(key[first], val[first])}


def merge(pas, groups, merge_hu):
    """R24b's union-find: strongest pass first, never joining regions held by different anchor groups."""
    parent = {}

    def find(i):
        while parent.get(i, i) != i:
            i = parent[i]
        return i
    held = {a: g for g, members in enumerate(groups) for a in members}
    taken = []
    for (i, j), v in sorted(pas.items(), key=lambda kv: (-kv[1], kv[0])):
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
        taken.append(((i, j), v))
    return find


def anchors_in(lab2d, n):
    t = lab2d[lab2d > 0]
    ids, area = np.unique(t, return_counts=True)
    order = np.lexsort((ids, -area))
    return [int(i) for i in ids[order][:n]]


def split_by_slices(img, group, seeds, start):
    """R24b's `split_by_slices` from slice `start` both ways (proximally, then distally), 2-D watershed per slice
    inside the group; voxels no slice reached are then flooded in 3-D inside the group. Returns 1, 2 per seed."""
    lab = np.zeros(img.shape, np.int32)
    neg = -img
    for i, m in enumerate(seeds):
        lab[start][m[start] & group[start]] = i + 1
    lab[start] = watershed(neg[start], lab[start], mask=group[start], connectivity=1)
    for step in (1, -1):
        z = start + step
        while 0 <= z < img.shape[0]:
            if group[z].any():
                seed = np.where(group[z], lab[z - step], 0).astype(np.int32)
                if seed.any():
                    lab[z] = watershed(neg[z], seed, mask=group[z], connectivity=1)
            z += step
    return watershed(neg, lab, mask=group, connectivity=1)


def fill_planes(mask):
    """Close by one voxel in-plane, then fill each axial slice's holes (R24b's `fill_slices`, in one call)."""
    p = np.pad(mask, ((0, 0), (2, 2), (2, 2)))
    closed = ndi.binary_closing(p, structure=INPLANE) | p
    return ndi.binary_fill_holes(closed, structure=INPLANE)[:, 2:-2, 2:-2]


def fill3(mask, rounds=2):
    out = mask
    for _ in range(rounds):
        out = fill_planes(out)
        out = np.moveaxis(fill_planes(np.moveaxis(out, 1, 0)), 0, 1)
        out = np.moveaxis(fill_planes(np.moveaxis(out, 2, 0)), 0, 2)
    return out


def filled(mask, mode):
    """mode: 'axial', 'all', or ('split', z, 'all_below'|'all_above'): all orientations on one side of slice z."""
    sl = bbox(mask, 3)
    m = mask[sl]
    if mode == "axial":
        f = fill_planes(m)
    elif mode == "all":
        f = fill3(m)
    else:
        _, z, side = mode
        zl = int(np.clip(z - sl[0].start, 0, m.shape[0]))
        ax, al = fill_planes(m), fill3(m)
        f = ax.copy()
        if side == "all_below":
            f[:zl] = al[:zl]
        else:
            f[zl:] = al[zl:]
    # thin gaps across the slices (a slice whose ring was open, seen as dark lines in the check images): closed along
    # z by up to two slices, then the axial holes filled again; the olecranon fossa is far wider than this
    zc = ndi.binary_closing(np.pad(f, ((3, 3), (0, 0), (0, 0))), structure=np.ones((3, 1, 1), bool), iterations=2)
    f = fill_planes(f | zc[3:-3])
    out = np.zeros_like(mask)
    out[sl] = f
    return out


def segment(D, d, stop=STOP, merge_hu=MERGE):
    t0 = time.time()
    vol, sp, aff = ctio.load(D, d)
    arm = arm_mask(vol)
    sl = bbox(arm & (vol >= stop), 6)
    img = vol[sl].astype(np.float32)
    img[~arm[sl]] = -1000.0
    off = np.array([s.start for s in sl])
    del vol
    seeds, n = ndi.label(ndi.binary_erosion(img > CORE, structure=CROSS3), structure=CROSS3)
    cnt = np.bincount(seeds.ravel())
    keep = np.nonzero(cnt >= 20)[0]
    keep = keep[keep > 0]
    lut = np.zeros(n + 1, np.int32)
    lut[keep] = np.arange(1, len(keep) + 1, dtype=np.int32)
    markers = lut[seeds]
    del seeds
    lab = watershed(-img, markers, mask=img >= stop, connectivity=1)
    del markers
    pas = passes(img, lab)
    cfg = R24B[d]
    zh = int(round(cfg["ez"] + HUMERUS_ABOVE_EZ_MM / sp[0])) - off[0]
    zf = int(round((cfg["wz"] + 110 + cfg["ez"]) / 2)) - off[0]
    hum = anchors_in(lab[zh], 1)
    fore = anchors_in(lab[zf], 2)
    find = merge(pas, [hum, fore], merge_hu)
    ids = np.unique(lab[lab > 0])
    root = np.zeros(int(ids.max()) + 1, np.int64)
    root[ids] = [find(int(i)) for i in ids]
    rl = root[lab]
    hroot = find(hum[0])
    froots = sorted({find(fore[0]), find(fore[1])})  # one root if the pair touched brightly enough to merge
    joined = {"humerus": int((root[ids] == hroot).sum()) - 1,
              "forearm_pair": int(np.isin(root[ids], froots).sum()) - 2, "forearm_pair_merged": len(froots) == 1}
    out = np.zeros(img.shape, np.uint8)
    # the forearm pair, split between its shafts
    group = np.isin(rl, froots)
    parts = split_by_slices(img, group, [lab == a for a in fore], zf)
    # the ulna: the shaft whose bone reaches further proximally (the olecranon), as R24b
    tops = [int(np.nonzero((parts == i + 1).any(axis=(1, 2)))[0].max()) for i in range(2)]
    ui = int(np.argmax(tops))
    masks = {"humerus": rl == hroot, "ulna": parts == ui + 1, "radius": parts == 2 - ui}
    del parts
    # the other groups (no anchor): hand bones, sesamoids, and whatever else lies in the arm
    others = sorted(set(int(r) for r in np.unique(rl[(rl > 0) & (rl != hroot) & ~np.isin(rl, froots)])))
    vox_mm3 = float(np.prod(sp))
    gvol = np.bincount(rl.ravel(), minlength=int(rl.max()) + 1)
    others = [r for r in others if gvol[r] * vox_mm3 >= MIN_GROUP_MM3]
    # only groups in the hand are bones (no anchor): their centre lies distal of the forearm pair's distal end plus
    # 30 mm; the rest (the fixture and its potting over the humeral head, skin markers) are dropped
    zf_end = int(np.nonzero(group.any(axis=(1, 2)))[0][0])
    zc = ndi.mean(np.broadcast_to(np.arange(img.shape[0])[:, None, None], img.shape), labels=rl, index=others)
    dropped = [r for r, z in zip(others, zc) if z > zf_end + 30.0 / sp[0]]
    others = [r for r, z in zip(others, zc) if z <= zf_end + 30.0 / sp[0]]
    others.sort(key=lambda r: (-gvol[r], r))
    del group
    # fill, priority to the watershed's own labels
    zmid = {b: int(np.mean(np.nonzero(m.any(axis=(1, 2)))[0][[0, -1]])) for b, m in masks.items()}
    modes = {"humerus": ("split", zmid["humerus"], "all_above"), "ulna": ("split", zmid["ulna"], "all_below"),
             "radius": "all"}
    fills = {b: filled(m, modes[b]) for b, m in masks.items()}
    # a group with no anchor lying mostly (half its voxels or more) inside a long bone's filled outline is a piece of
    # that bone's marrow or epiphysis whose pass to the cortex stayed under MERGE: it joins the bone
    absorbed = []
    hand = []
    for r in others:
        g = rl == r
        n = int(g.sum())
        host = [b for b in masks if int((fills[b] & g).sum()) >= 0.5 * n]
        if host:
            masks[host[0]] |= g
            absorbed.append([host[0], round(n * vox_mm3, 1)])
        else:
            hand.append(r)
    for b in {a[0] for a in absorbed}:
        fills[b] = filled(masks[b], modes[b])
    own = np.zeros(img.shape, np.uint8)
    for b, m in masks.items():
        own[m] = LABELS[b]
    hand_ids = {}
    for k, r in enumerate(hand):
        if HAND0 + k > 255:
            break
        own[rl == r] = HAND0 + k
        hand_ids[HAND0 + k] = r
    del rl
    for b in masks:
        out[fills[b] & ((own == 0) | (own == LABELS[b])) & (out == 0)] = LABELS[b]
    del fills
    for v in hand_ids:
        f = filled(own == v, "all")
        out[f & ((own == 0) | (own == v)) & (out == 0)] = v
    # contacts of every final label pair, from the final labels (touching voxels, the brighter min HU)
    contact = passes(img, out.astype(np.int32))
    info = {
        "donor": d, "spacing_zyx_mm": [float(v) for v in sp], "crop_offset_zyx": [int(v) for v in off],
        "crop_shape": [int(v) for v in img.shape], "core_hu": CORE, "stop_hu": stop, "merge_hu": merge_hu,
        "anchor_slices": {"humerus": int(zh + off[0]), "forearm": int(zf + off[0])},
        "regions": int(len(ids)), "regions_joined": joined,
        "absorbed_into_long_bones_mm3": absorbed,
        "dropped_groups_mm3": sorted(round(float(gvol[r] * vox_mm3), 1) for r in dropped),
        "volumes_mm3": {str(int(v)): float((out == v).sum() * vox_mm3) for v in np.unique(out[out > 0])},
        "contacts_hu": {f"{a}-{b}": round(v, 1) for (a, b), v in sorted(contact.items())},
        "seconds": round(time.time() - t0, 1),
    }
    full = np.zeros(arm.shape, np.uint8)
    full[sl] = out
    return full, aff, info


def main():
    D, d = sys.argv[1], sys.argv[2]
    stop = float(sys.argv[sys.argv.index("--stop") + 1]) if "--stop" in sys.argv else STOP
    mh = float(sys.argv[sys.argv.index("--merge") + 1]) if "--merge" in sys.argv else MERGE
    tag = "" if (stop, mh) == (STOP, MERGE) else f"_s{int(stop)}_m{int(mh)}"
    full, aff, info = segment(D, d, stop, mh)
    od = os.path.join(D, "ownmesh1", f"d{d}")
    os.makedirs(od, exist_ok=True)
    img = nib.Nifti1Image(np.ascontiguousarray(full.T), aff)
    img.header.set_data_dtype(np.uint8)
    img.header["descrip"] = b"Kenoma ownmesh1 bone labels; MULTIS CC BY 4.0"
    nib.save(img, os.path.join(od, f"labels{tag}.nii.gz"))
    import hashlib
    info["labels_sha256_raw"] = hashlib.sha256(np.ascontiguousarray(full).tobytes()).hexdigest()
    with open(os.path.join(od, f"seg{tag}.json"), "w") as fh:
        json.dump(info, fh, indent=1, sort_keys=True)
        fh.write("\n")
    print(d, info["seconds"], "s;", "volumes", {k: round(v) for k, v in list(info["volumes_mm3"].items())[:6]},
          "groups", len(info["volumes_mm3"]))


if __name__ == "__main__":
    main()
