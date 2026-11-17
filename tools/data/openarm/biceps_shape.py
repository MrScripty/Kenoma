#!/usr/bin/env python3
"""Biceps shape by elbow angle and load, computed from the OpenArm 2.0 segmentations
(openarm_simtk; Nozik, Hallock et al. 2019), for the metrics of report R12d section 7.2.

    PY=.tools/opensim-env/bin/python3      # any Python 3 with numpy
    $PY -I tools/data/openarm/biceps_shape.py inventory local/openarm2/extracted
    $PY -I tools/data/openarm/biceps_shape.py scans     local/openarm2/extracted [--jobs 6]
    $PY -I tools/data/openarm/biceps_shape.py changes

The release is untrusted input. It is unpacked under the git-ignored `local/openarm2/` and read
only as bytes by `openarm_io.py`; nothing in it is run. Run this with `-I` from the repository
root, so that neither the data folder nor the current directory is on the import path.

`inventory` prints every file with its grid. `scans` reads each segmentation and writes

- reference/measurements/f_openarm2_biceps_scans.csv: one row per segmentation (grid, origin,
  biceps volume, length, axis, peak cross-section and where it is, mid-belly thickness and width);
- reference/measurements/f_openarm2_biceps_profiles.csv: cross-section area, thickness and width
  of the biceps at every 1 % of its segmented length, for each segmentation.

`changes` reads those two tables (not the raw data) and writes

- reference/measurements/f_openarm2_biceps_load_change.csv: for each subject and angle, each
  loaded scan against the fully supported scan at the same angle, and the mean over subjects.

Method (all "computed by us"):

1. Labels: 52 biceps brachii, 7 humerus (seg_labels.txt). The predicted segmentations store the
   label scaled to 0-255 (`openarm_io.read_labels`).
2. Stray voxels: the biceps label is reduced to its largest 6-connected component on a 1 mm
   grid (a 1 mm cell is in the mask if any of its eight 0.5 mm voxels is);
   the share of voxels dropped is reported (`dropped_fraction`).
3. Axis: the first principal axis of the kept biceps voxels, pointed proximally. In every scan
   the volume's +z is up and the arm hangs, so +z is proximal (checked on the images: the forearm
   leaves the volume at its low-z end at 90 degrees); a scan whose axis is more than 30 degrees
   from z is flagged.
4. Sections: 1 mm slabs square to the axis. Cross-section area = voxels in the slab x voxel volume
   / slab thickness. The segmented muscle is taken to run between the most distal and most
   proximal slabs whose area is at least 5 % of the largest slab area (5 mm moving mean), so that
   isolated specks do not set its length; `length_mm` is that distance and `percent` in the
   profiles is measured from its proximal end, as Kobayashi 2026 and Hallock 2018 do.
   The segmentations stop where the scan's frame stops (readme), so this is the length of the
   segmented muscle, not of the anatomical muscle.
5. Thickness and width: within the 1 mm slab at each percent, the extent of the biceps voxels
   (plus one voxel) along the section's own minor and major principal directions. The biceps
   section is wider medio-laterally than it is deep, so the minor extent stands for the
   antero-posterior thickness; a direction taken from the humerus was tried first and rejected,
   because the hand-cleaned and predicted humerus labels differ enough to swap the two.
6. Peak: the largest area of the 5 mm moving mean, and its place.
7. Volume: kept voxels x 0.125 mm^3.
"""

import argparse
import csv
import math
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import numpy as np  # noqa: E402

import openarm_io  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / "reference" / "measurements"
SCANS = OUT / "f_openarm2_biceps_scans.csv"
PROFILES = OUT / "f_openarm2_biceps_profiles.csv"
CHANGES = OUT / "f_openarm2_biceps_load_change.csv"
SUMMARY = OUT / "f_openarm2_biceps_summary.csv"
SOURCE = "openarm_simtk"
BICEPS, HUMERUS = 52, 7
END_FRACTION = 0.05
SMOOTH_MM = 5
BRIDGE_MM = 3
MIN_LENGTH_MM = 150
MIN_VOLUME_MM3 = 60000
GAP_WINDOW_MM = 11
LOADS = ("fs", "p0", "p1", "p3", "p5")
LOAD_TEXT = {"fs": "fully supported at the wrist", "p0": "unsupported, unweighted (0 % MVC)",
             "p1": "10 % MVC at the wrist", "p3": "30 % MVC at the wrist", "p5": "50 % MVC at the wrist"}
LOAD_MVC = {"fs": None, "p0": 0.0, "p1": 0.1, "p3": 0.3, "p5": 0.5}


def files(data):
    found = []
    for path in Path(data).rglob("*"):
        if path.suffix in (".nii", ".mha"):
            parsed = openarm_io.parse_name(path.name)
            if parsed:
                found.append((path, parsed))
    kinds = ("volume", "ground", "pred")
    return sorted(found, key=lambda f: (f[1][0], f[1][1], LOADS.index(f[1][2]), kinds.index(f[1][3])))


def inventory(data):
    print("subject,angle_deg,load,kind,dim,spacing_mm,origin_mm,file_mb")
    for path, (sub, angle, load, kind) in files(data):
        if kind == "volume":
            try:
                _, info = openarm_io.read_mha(path, header_only=True)
            except (ValueError, UnicodeDecodeError) as error:
                print(f"{sub},{angle},{load},{kind},unreadable,,{type(error).__name__},"
                      f"{path.stat().st_size / 1e6:.1f}")
                continue
            dim, spacing = info["dim"], info["spacing"]
            origin = info["origin"]
        else:
            header = openarm_io.nifti_header(path)
            dim, spacing = header["dim"], header["pixdim"]
            affine = openarm_io.nifti_affine(header)
            origin = (-affine[0, 3], -affine[1, 3], affine[2, 3])  # RAS to the volume's LPS
        print(f"{sub},{angle},{load},{kind},{'x'.join(map(str, dim))},"
              f"{'x'.join(f'{s:g}' for s in spacing)},{' '.join(f'{v:.3f}' for v in origin)},"
              f"{path.stat().st_size / 1e6:.1f}")


def segmented_max(lab, mask, axis):
    """Within each run of mask cells along `axis`, every cell takes the run's largest label."""
    moved = np.moveaxis(lab, axis, -1)
    m = np.moveaxis(mask, axis, -1)
    shape = moved.shape
    flat_m = m.reshape(-1, shape[-1])
    starts = flat_m.copy()
    starts[:, 1:] &= ~flat_m[:, :-1]
    run = np.cumsum(starts.ravel()).reshape(flat_m.shape) * flat_m
    best = np.zeros(int(run.max()) + 1, dtype=lab.dtype)
    np.maximum.at(best, run.ravel(), moved.reshape(-1, shape[-1]).ravel())
    out = best[run] * flat_m
    return np.moveaxis(out.reshape(shape), -1, axis)


def largest_component(mask):
    """The largest 6-connected component of a boolean array."""
    lab = (np.arange(mask.size, dtype=np.int64).reshape(mask.shape) + 1) * mask
    while True:
        before = lab
        for axis in range(3):
            lab = segmented_max(lab, mask, axis)
        if np.array_equal(lab, before):
            break
    ids, counts = np.unique(lab[mask], return_counts=True)
    return lab == ids[np.argmax(counts)]


def dilate(mask, reach):
    """Box dilation by `reach` cells along each axis (separable)."""
    out = mask.copy()
    for axis in range(3):
        grown = out.copy()
        for step in range(1, reach + 1):
            lead = [slice(None)] * 3
            trail = [slice(None)] * 3
            lead[axis], trail[axis] = slice(step, None), slice(None, -step)
            grown[tuple(lead)] |= out[tuple(trail)]
            grown[tuple(trail)] |= out[tuple(lead)]
        out = grown
    return out


def main_body(coarse, reach=BRIDGE_MM):
    """The cells of the largest body of the mask, where bodies closer than about 2 x `reach`
    cells count as one (the sweeps leave gaps of a few millimetres between slices)."""
    padded = np.pad(coarse, reach)
    body = largest_component(dilate(padded, reach))
    return (padded & body)[reach:-reach, reach:-reach, reach:-reach]


def moving_mean(values, width):
    if width <= 1:
        return values
    kernel = np.ones(width) / width
    padded = np.pad(values, width // 2, mode="edge")
    return np.convolve(padded, kernel, mode="valid")[: len(values)]


def analyse(job):
    path, (sub, angle, load, kind) = job
    labels, header = openarm_io.read_labels(path)
    spacing = float(header["pixdim"][0])
    if not np.allclose(header["pixdim"][:3], spacing):
        raise ValueError(f"{path}: anisotropic voxels")
    affine = openarm_io.nifti_affine(header)
    rotation = affine[:3, :3] / spacing
    flip = np.diag([-1.0, -1.0, 1.0])  # NIfTI RAS to the volume's LPS (ITK) axes
    frame = flip @ rotation
    if not np.allclose(np.abs(frame), np.eye(3), atol=1e-4):
        raise ValueError(f"{path}: voxel axes not aligned with the volume axes")
    biceps = labels == BICEPS
    total = int(biceps.sum())
    row = {"subject": sub, "angle": angle, "load": load, "kind": kind,
           "dim": "x".join(map(str, header["dim"])), "spacing": spacing,
           "origin": (-affine[0, 3], -affine[1, 3], affine[2, 3])}  # RAS to the volume's LPS
    humerus_idx = np.argwhere(labels == HUMERUS)
    del labels
    if total == 0:
        row.update(status="no biceps label")
        return row, None
    idx = np.argwhere(biceps)
    lo, hi = idx.min(0), idx.max(0) + 1
    lo -= lo % 2
    box = biceps[lo[0]:hi[0] + 2, lo[1]:hi[1] + 2, lo[2]:hi[2] + 2]
    box = box[: box.shape[0] // 2 * 2, : box.shape[1] // 2 * 2, : box.shape[2] // 2 * 2]
    coarse = box.reshape(box.shape[0] // 2, 2, box.shape[1] // 2, 2, box.shape[2] // 2, 2).any(axis=(1, 3, 5))
    keep = main_body(coarse)
    cell = (idx - lo) // 2
    inside = np.all(cell < keep.shape, axis=1)
    kept = np.zeros(len(idx), dtype=bool)
    kept[inside] = keep[tuple(cell[inside].T)]
    idx = idx[kept]
    # Positions in millimetres in the volume's own axes (x, y, z with +z up).
    pos = (idx * spacing) @ frame.T
    centre = pos.mean(0)
    sample = pos[:: max(1, len(pos) // 200000)] - centre
    _, _, vt = np.linalg.svd(sample, full_matrices=False)
    axis = vt[0] if vt[0][2] > 0 else -vt[0]
    s = (pos - centre) @ axis
    first = np.cross(axis, [1.0, 0.0, 0.0])
    first /= np.linalg.norm(first)
    second = np.cross(axis, first)
    plane = np.stack([(pos - centre) @ first, (pos - centre) @ second], axis=1)
    edges = np.arange(math.floor(s.min()), math.ceil(s.max()) + 1.0, 1.0)
    counts, _ = np.histogram(s, bins=edges)
    area = counts * spacing ** 3 / 1.0
    mids = (edges[:-1] + edges[1:]) / 2
    smooth = moving_mean(area, SMOOTH_MM)
    present = np.nonzero(smooth >= END_FRACTION * smooth.max())[0]
    s_dist, s_prox = mids[present[0]], mids[present[-1]]
    length = s_prox - s_dist
    half = GAP_WINDOW_MM // 2
    windows = np.lib.stride_tricks.sliding_window_view(np.pad(area, half, mode="edge"), GAP_WINDOW_MM)
    local = np.median(windows, axis=1)
    inner = slice(present[0], present[-1] + 1)
    gap_fraction = float(np.mean(area[inner] < 0.5 * local[inner]))
    peak = int(np.argmax(smooth))
    order = np.argsort(s)
    s_sorted = s[order]
    profile = []
    for pct in range(0, 101):
        sp = s_prox - pct / 100 * length
        a = float(np.interp(sp, mids, area))
        i0, i1 = np.searchsorted(s_sorted, [sp - 0.5, sp + 0.5])
        sel = order[i0:i1]
        if len(sel) >= 10:
            section = plane[sel] - plane[sel].mean(0)
            _, vectors = np.linalg.eigh(np.cov(section.T))
            minor, major = section @ vectors[:, 0], section @ vectors[:, 1]
            thick = float(minor.max() - minor.min() + spacing)
            wide = float(major.max() - major.min() + spacing)
        else:
            thick = wide = float("nan")
        profile.append((pct, a, thick, wide))
    mid = [p for p in profile if 40 <= p[0] <= 60]
    row.update(
        proximal_end_ratio=profile[3][1] / float(smooth[peak]),
        distal_end_ratio=profile[97][1] / float(smooth[peak]),
        status="ok",
        biceps_voxels=total,
        dropped_fraction=1 - len(idx) / total,
        gap_fraction=gap_fraction,
        volume_mm3=len(idx) * spacing ** 3,
        volume_all_mm3=total * spacing ** 3,
        raw_extent_mm=float(s.max() - s.min()),
        length_mm=float(length),
        axis=axis,
        axis_angle_to_z_deg=float(np.degrees(np.arccos(min(1.0, abs(axis[2]))))),
        peak_area_mm2=float(smooth[peak]),
        peak_percent=float((s_prox - mids[peak]) / length * 100),
        peak_from_proximal_mm=float(s_prox - mids[peak]),
        mid_thickness_mm=float(np.nanmean([p[2] for p in mid])),
        peak_thickness_mm=profile[int(round((s_prox - mids[peak]) / length * 100))][2],
        peak_width_mm=profile[int(round((s_prox - mids[peak]) / length * 100))][3],
        mid_width_mm=float(np.nanmean([p[3] for p in mid])),
        humerus_voxels=len(humerus_idx),
    )
    return row, profile


def dice(a_path, b_path):
    a, _ = openarm_io.read_labels(a_path)
    b, _ = openarm_io.read_labels(b_path)
    if a.shape != b.shape:
        return float("nan")
    a, b = a == BICEPS, b == BICEPS
    return 2 * np.logical_and(a, b).sum() / (a.sum() + b.sum())


def scans(data, jobs):
    todo = [(p, parsed) for p, parsed in files(data) if parsed[3] in ("pred", "ground")]
    if jobs > 1:
        import multiprocessing
        with multiprocessing.get_context("fork").Pool(jobs) as pool:
            results = pool.map(analyse, todo, chunksize=1)
    else:
        results = [analyse(job) for job in todo]
    ground = {(p[0], p[1], p[2]): path for path, p in todo if p[3] == "ground"}
    pred = {(p[0], p[1], p[2]): path for path, p in todo if p[3] == "pred"}
    dices = {key: dice(ground[key], pred[key]) for key in ground if key in pred}
    results.sort(key=lambda r: (r[0]["subject"], r[0]["angle"], LOADS.index(r[0]["load"]), r[0]["kind"]))
    with SCANS.open("w", newline="", encoding="utf-8") as handle:
        w = csv.writer(handle, lineterminator="\n")
        w.writerow(["source_id", "subject", "elbow_angle_deg", "load", "load_text", "segmentation",
                    "grid_voxels", "voxel_mm", "origin_x_mm", "origin_y_mm", "origin_z_mm",
                    "biceps_volume_mm3", "biceps_volume_all_voxels_mm3", "dropped_fraction",
                    "gap_fraction", "proximal_end_csa_ratio", "distal_end_csa_ratio",
                    "segmented_length_mm", "raw_extent_mm", "axis_angle_to_z_deg",
                    "peak_csa_mm2", "peak_location_percent_from_proximal",
                    "peak_location_from_proximal_mm", "peak_thickness_mm", "peak_width_mm",
                    "mid_belly_thickness_mm", "mid_belly_width_mm",
                    "dice_pred_vs_ground", "flag", "usable", "locator", "read_depth", "note"])
        for row, _ in results:
            if row["status"] != "ok":
                w.writerow([SOURCE, row["subject"], row["angle"], row["load"], LOAD_TEXT[row["load"]],
                            row["kind"], row["dim"], row["spacing"], *[f"{v:.3f}" for v in row["origin"]],
                            *[""] * 19, row["status"], "no", "OpenArm 2.0 release", "full",
                            "computed by us; no biceps voxels"])
                continue
            key = (row["subject"], row["angle"], row["load"])
            flag = []
            if row["axis_angle_to_z_deg"] > 30:
                flag.append("axis more than 30 deg from z")
            if row["dropped_fraction"] > 0.05:
                flag.append("more than 5 % of biceps voxels outside the main body")
            if row["gap_fraction"] > 0.05:
                flag.append("gaps in more than 5 % of sections")
            if row["proximal_end_ratio"] > 0.3:
                flag.append("proximal end cut off")
            if row["distal_end_ratio"] > 0.3:
                flag.append("distal end cut off")
            usable = (row["axis_angle_to_z_deg"] <= 30 and row["dropped_fraction"] <= 0.05
                      and row["gap_fraction"] <= 0.05 and row["length_mm"] >= MIN_LENGTH_MM
                      and row["volume_mm3"] >= MIN_VOLUME_MM3)
            w.writerow([
                SOURCE, row["subject"], row["angle"], row["load"], LOAD_TEXT[row["load"]], row["kind"],
                row["dim"], row["spacing"], *[f"{v:.3f}" for v in row["origin"]],
                f"{row['volume_mm3']:.0f}", f"{row['volume_all_mm3']:.0f}", f"{row['dropped_fraction']:.4f}",
                f"{row['gap_fraction']:.3f}", f"{row['proximal_end_ratio']:.2f}", f"{row['distal_end_ratio']:.2f}",
                f"{row['length_mm']:.1f}", f"{row['raw_extent_mm']:.1f}", f"{row['axis_angle_to_z_deg']:.1f}",
                f"{row['peak_area_mm2']:.1f}", f"{row['peak_percent']:.1f}", f"{row['peak_from_proximal_mm']:.1f}",
                f"{row['peak_thickness_mm']:.1f}", f"{row['peak_width_mm']:.1f}",
                f"{row['mid_thickness_mm']:.1f}", f"{row['mid_width_mm']:.1f}",
                f"{dices[key]:.4f}" if row["kind"] == "ground" and key in dices else "",
                "; ".join(flag), "yes" if usable else "no",
                f"Sub{row['subject']}/{'ground_segs' if row['kind'] == 'ground' else 'pred_segs'}/"
                f"sub{row['subject']}_{row['angle']}_{row['load']}_{'seg' if row['kind'] == 'ground' else 'pred_seg'}.nii",
                "full",
                "computed by us (tools/data/openarm/biceps_shape.py); segmented length, not anatomical "
                "length; thickness and width = minor and major extents of the section; mid-belly = mean "
                "over 40-60 % of length; usable = no axis, main-body or gap flag, segmented length >= "
                f"{MIN_LENGTH_MM} mm and volume >= {MIN_VOLUME_MM3} mm3 (end cut-offs allowed)"])
    with PROFILES.open("w", newline="", encoding="utf-8") as handle:
        w = csv.writer(handle, lineterminator="\n")
        w.writerow(["source_id", "subject", "elbow_angle_deg", "load", "segmentation",
                    "percent_from_proximal", "csa_mm2", "thickness_mm", "width_mm"])
        for row, profile in results:
            if profile is None:
                continue
            for pct, a, t, wd in profile:
                w.writerow([SOURCE, row["subject"], row["angle"], row["load"], row["kind"], pct,
                            f"{a:.1f}", "" if math.isnan(t) else f"{t:.1f}", "" if math.isnan(wd) else f"{wd:.1f}"])
    print(f"wrote {SCANS.relative_to(ROOT)} and {PROFILES.relative_to(ROOT)}: {len(results)} segmentations")


def read_rows(path):
    with path.open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle))


def mvc_newtons():
    """MVC (N) by subject, from the release's demographics as committed in f_openarm2_subjects.csv."""
    rows = read_rows(OUT / "f_openarm2_subjects.csv")
    return {int(r["subject"]): float(r["mvc_n"]) for r in rows}


def changes():
    scans_rows = [r for r in read_rows(SCANS) if r["segmentation"] == "pred" and r["biceps_volume_mm3"]]
    profiles = {}
    for r in read_rows(PROFILES):
        if r["segmentation"] != "pred":
            continue
        key = (int(r["subject"]), int(r["elbow_angle_deg"]), r["load"])
        profiles.setdefault(key, []).append((int(r["percent_from_proximal"]), float(r["csa_mm2"]),
                                             float(r["thickness_mm"] or "nan"), float(r["width_mm"] or "nan")))
    by_key = {(int(r["subject"]), int(r["elbow_angle_deg"]), r["load"]): r for r in scans_rows}
    mvc = mvc_newtons()
    out = []
    for (sub, angle, load), r in sorted(by_key.items()):
        if load == "fs" or (sub, angle, "fs") not in by_key:
            continue
        base = by_key[(sub, angle, "fs")]
        pa = np.array(profiles[(sub, angle, load)])
        pb = np.array(profiles[(sub, angle, "fs")])
        band = (pa[:, 0] >= 10) & (pa[:, 0] <= 90)
        d_area = pa[:, 1] - pb[:, 1]
        i_max = int(np.argmax(np.where(band, d_area, -np.inf)))
        i_min = int(np.argmin(np.where(band, d_area, np.inf)))
        mid = (pa[:, 0] >= 40) & (pa[:, 0] <= 60)
        f = lambda k: float(r[k])  # noqa: E731
        g = lambda k: float(base[k])  # noqa: E731
        out.append({
            "subject": sub, "angle": angle, "load": load,
            "load_n": "" if LOAD_MVC[load] is None else f"{LOAD_MVC[load] * mvc[sub]:.1f}",
            "volume_change_percent": (f("biceps_volume_mm3") / g("biceps_volume_mm3") - 1) * 100,
            "length_change_percent": (f("segmented_length_mm") / g("segmented_length_mm") - 1) * 100,
            "peak_csa_change_percent": (f("peak_csa_mm2") / g("peak_csa_mm2") - 1) * 100,
            "peak_csa_change_mm2": f("peak_csa_mm2") - g("peak_csa_mm2"),
            "peak_shift_percent": f("peak_location_percent_from_proximal") - g("peak_location_percent_from_proximal"),
            "max_delta_csa_mm2": float(d_area[i_max]),
            "max_delta_csa_percent_of_fs_peak": float(d_area[i_max] / g("peak_csa_mm2") * 100),
            "max_delta_csa_at_percent": int(pa[i_max, 0]),
            "min_delta_csa_mm2": float(d_area[i_min]),
            "min_delta_csa_at_percent": int(pa[i_min, 0]),
            "mid_csa_change_percent": float((np.nanmean(pa[mid, 1]) / np.nanmean(pb[mid, 1]) - 1) * 100),
            "mid_thickness_change_mm": float(np.nanmean(pa[mid, 2]) - np.nanmean(pb[mid, 2])),
            "mid_width_change_mm": float(np.nanmean(pa[mid, 3]) - np.nanmean(pb[mid, 3])),
            "peak_thickness_change_mm": f("peak_thickness_mm") - g("peak_thickness_mm"),
            "peak_width_change_mm": f("peak_width_mm") - g("peak_width_mm"),
            "usable": r["usable"] == "yes" and base["usable"] == "yes",
        })
    fields = ["volume_change_percent", "length_change_percent", "peak_csa_change_percent",
              "peak_csa_change_mm2", "peak_shift_percent", "max_delta_csa_mm2", "max_delta_csa_percent_of_fs_peak",
              "max_delta_csa_at_percent", "min_delta_csa_mm2", "min_delta_csa_at_percent",
              "mid_csa_change_percent", "mid_thickness_change_mm", "mid_width_change_mm",
              "peak_thickness_change_mm", "peak_width_change_mm"]
    with CHANGES.open("w", newline="", encoding="utf-8") as handle:
        w = csv.writer(handle, lineterminator="\n")
        w.writerow(["source_id", "subject", "elbow_angle_deg", "load", "load_text", "load_n", "statistic",
                    "n", "both_scans_usable", *fields, "locator", "read_depth", "note"])
        note = ("computed by us (tools/data/openarm/biceps_shape.py) from the predicted segmentations; "
                "change = loaded scan minus the fully supported scan at the same angle; profile changes "
                "compared at the same percent of each scan's own segmented length; max/min over 10-90 %; "
                "mid = 40-60 %")
        for o in out:
            w.writerow([SOURCE, o["subject"], o["angle"], o["load"], LOAD_TEXT[o["load"]], o["load_n"],
                        "subject value", 1, "yes" if o["usable"] else "no", *[fmt(o[k]) for k in fields],
                        "f_openarm2_biceps_scans.csv and f_openarm2_biceps_profiles.csv", "full", note])
        for angle in (0, 30, 60, 90):
            for load in LOADS[1:]:
                group = [o for o in out if o["angle"] == angle and o["load"] == load and o["usable"]]
                if not group:
                    continue
                for stat, fn in (("mean", np.mean), ("sd", lambda v: np.std(v, ddof=1) if len(v) > 1 else float("nan"))):
                    w.writerow([SOURCE, "usable subjects", angle, load, LOAD_TEXT[load], "", stat, len(group), "yes",
                                *[fmt(fn([o[k] for o in group])) for k in fields],
                                "subject rows above", "full", note + "; over the subjects whose two scans are both usable"])
        for load in LOADS[1:]:
            group = [o for o in out if o["load"] == load and o["usable"]]
            for stat, fn in (("mean", np.mean), ("sd", lambda v: np.std(v, ddof=1) if len(v) > 1 else float("nan"))):
                w.writerow([SOURCE, "usable subjects", "all", load, LOAD_TEXT[load], "", stat, len(group), "yes",
                            *[fmt(fn([o[k] for o in group])) for k in fields],
                            "subject rows above", "full", note + "; pooled over all angles, usable pairs only"])
    print(f"wrote {CHANGES.relative_to(ROOT)}: {len(out)} loaded scans")
    summary(scans_rows)
    slope(out)


def summary(scans_rows):
    """Mean and SD over the usable predicted scans of each angle and load."""
    fields = [("biceps_volume_mm3", "volume_mm3"), ("segmented_length_mm", "segmented_length_mm"),
              ("peak_csa_mm2", "peak_csa_mm2"), ("peak_location_percent_from_proximal", "peak_location_percent"),
              ("peak_location_from_proximal_mm", "peak_location_mm"), ("peak_thickness_mm", "peak_thickness_mm"),
              ("peak_width_mm", "peak_width_mm")]
    with SUMMARY.open("w", newline="", encoding="utf-8") as handle:
        w = csv.writer(handle, lineterminator="\n")
        w.writerow(["source_id", "elbow_angle_deg", "load", "load_text", "n_scans", "subjects",
                    *[f"{name}_{stat}" for _, name in fields for stat in ("mean", "sd")],
                    "locator", "read_depth", "note"])
        for angle in ("0", "30", "60", "90", "all"):
            for load in LOADS + ("all",):
                group = [r for r in scans_rows if r["usable"] == "yes"
                         and (angle == "all" or r["elbow_angle_deg"] == angle) and (load == "all" or r["load"] == load)]
                if not group or (angle == "all") != (load == "all") and angle == "all":
                    continue
                cells = []
                for key, _ in fields:
                    values = [float(r[key]) for r in group]
                    cells += [fmt(float(np.mean(values))), fmt(float(np.std(values, ddof=1))) if len(values) > 1 else ""]
                w.writerow([SOURCE, angle, load, LOAD_TEXT.get(load, "all loads"), len(group),
                            " ".join(sorted({r["subject"] for r in group}, key=int)), *cells,
                            "f_openarm2_biceps_scans.csv (usable predicted scans)", "full",
                            "computed by us (tools/data/openarm/biceps_shape.py); one scan per subject per cell, so "
                            "the SD mixes subjects with segmentation scatter; 'all' pools every usable scan"])
    print(f"wrote {SUMMARY.relative_to(ROOT)}")


def slope(out):
    """Least-squares slope of the change in peak cross-section, thickness and width against load
    (fraction of MVC), over the usable pairs; printed for the report, not written."""
    pairs = [o for o in out if o["usable"]]
    x = np.array([LOAD_MVC[o["load"]] for o in pairs])
    for key in ("peak_csa_change_percent", "peak_thickness_change_mm", "peak_width_change_mm", "volume_change_percent"):
        y = np.array([o[key] for o in pairs])
        design = np.stack([np.ones_like(x), x], axis=1)
        coef, res, *_ = np.linalg.lstsq(design, y, rcond=None)
        dof = len(y) - 2
        sigma2 = float(np.sum((y - design @ coef) ** 2) / dof)
        se = np.sqrt(np.diag(sigma2 * np.linalg.inv(design.T @ design)))
        print(f"{key}: intercept {coef[0]:.2f} +/- {se[0]:.2f}, slope per 100 % MVC {coef[1]:.2f} +/- {se[1]:.2f} (n {len(y)})")


def fmt(v):
    return "" if v is None or (isinstance(v, float) and math.isnan(v)) else (f"{v:.2f}" if isinstance(v, float) else str(v))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=("inventory", "scans", "changes"))
    parser.add_argument("data", nargs="?", help="the unpacked release (local/openarm2/extracted)")
    parser.add_argument("--jobs", type=int, default=min(6, os.cpu_count() or 1))
    args = parser.parse_args()
    if args.command == "inventory":
        inventory(args.data)
    elif args.command == "scans":
        scans(args.data, args.jobs)
    else:
        changes()


if __name__ == "__main__":
    main()
