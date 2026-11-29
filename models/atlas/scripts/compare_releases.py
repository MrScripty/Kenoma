#!/usr/bin/env python3
"""Step 7. How do the release-3.0 (95 %) meshes sit relative to release 4.0?

Release 4.0's note says the skeleton was altered and many parts shifted. For
every element present in both downloads this script fits the rigid transform
(rotation + translation, no scale) that carries the release-4.0 vertices onto
the release-3.0 surface by iterative closest point, and reports the residual.
A small residual means the two files are the same shape at different
resolution, and the transform (inverted) places the high-detail release-3.0
mesh in release-4.0 coordinates.

Release 3.0 is never committed (issue I48): its meshes are read from, and
the output is written to, the git-ignored local copy (bp3d_common.RELEASE3_*).
Without that copy the script says so and does nothing.

Output: <local copy>/.../bodyparts3d/release3_to_release4_registration.json

Run:  .venv/bin/python -I -B scripts/compare_releases.py
"""
import json
import pathlib
import sys

import numpy as np
from scipy.spatial import cKDTree

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402
import mesh_tools as mt  # noqa: E402


def kabsch(source, target):
    """Least-squares rotation R and translation t with target ~ source @ R.T + t."""
    cs, ct = source.mean(axis=0), target.mean(axis=0)
    h = (source - cs).T @ (target - ct)
    u, _s, vt = np.linalg.svd(h)
    d = np.sign(np.linalg.det(vt.T @ u.T))
    rot = vt.T @ np.diag([1.0, 1.0, d]) @ u.T
    return rot, ct - rot @ cs


def icp(source, target_v, target_f, iterations=40):
    """Rigid ICP of source points onto a target mesh (dense sample of it)."""
    # Dense target sample: vertices + centroids + edge midpoints.
    tri = target_v[target_f]
    dense = np.vstack([target_v, tri.mean(axis=1),
                       0.5 * (tri[:, 0] + tri[:, 1]), 0.5 * (tri[:, 1] + tri[:, 2]),
                       0.5 * (tri[:, 2] + tri[:, 0])])
    tree = cKDTree(dense)
    rot = np.eye(3)
    trans = dense.mean(axis=0) - source.mean(axis=0)
    for _ in range(iterations):
        moved = source @ rot.T + trans
        dist, idx = tree.query(moved)
        # Trim the worst 5 % so local remodelling does not drag the fit.
        keep = dist <= np.percentile(dist, 95)
        r_new, t_new = kabsch(source[keep], dense[idx[keep]])
        if np.allclose(r_new, rot, atol=1e-10) and np.allclose(t_new, trans, atol=1e-9):
            rot, trans = r_new, t_new
            break
        rot, trans = r_new, t_new
    return rot, trans


def main():
    if not c.release3_present('registration against release 4.0', c.RELEASE3_ORIGINAL):
        return 0
    selection = json.loads((c.DATA / 'selection.json').read_text())
    results = []
    for row in selection['elements']:
        r4, r3 = row['release4_file_id'], row['release3_file_id']
        if not (r4 and r3):
            continue
        p4 = c.ORIGINAL / 'release4.0_isa_obj99' / (r4 + '.obj')
        p3 = c.RELEASE3_ORIGINAL / (r3 + '.obj')
        if not (p4.exists() and p3.exists()):
            continue
        v4, f4, _ = mt.load_obj(p4)
        v3, f3, _ = mt.load_obj(p3)
        v4w, f4w = mt.weld(v4, f4)
        v3w, f3w = mt.weld(v3, f3)
        keep3 = ~((f3w[:, 0] == f3w[:, 1]) | (f3w[:, 1] == f3w[:, 2]) | (f3w[:, 0] == f3w[:, 2]))
        f3w = f3w[keep3]
        rot, trans = icp(v4w, v3w, f3w)
        moved = v4w @ rot.T + trans
        # Exact residual on a bounded subsample (distance to release-3.0 surface).
        rng = np.random.default_rng(7)
        pick = rng.choice(len(moved), min(len(moved), 1500), replace=False)
        chunk = max(1, 1_000_000 // len(f3w))
        resid = mt.point_triangle_distance(moved[pick], v3w, f3w, chunk=chunk)
        # Translation-only comparison for reference.
        t_only = v3w.mean(axis=0) - v4w.mean(axis=0)
        angle = float(np.degrees(np.arccos(np.clip((np.trace(rot) - 1) / 2, -1, 1))))
        ext4 = v4w.max(axis=0) - v4w.min(axis=0)
        ext3 = v3w.max(axis=0) - v3w.min(axis=0)
        # Displacement of the element centre from release 3.0 to release 4.0.
        centre4 = 0.5 * (v4w.max(axis=0) + v4w.min(axis=0))
        centre_in_3 = rot @ centre4 + trans
        results.append({
            'structure': row['structure'], 'group': row['group'],
            'subgroup': row['subgroup'],
            'release4_file_id': r4, 'release3_file_id': r3,
            'release4_triangles': int(len(f4w)), 'release3_triangles': int(len(f3w)),
            'triangle_ratio': round(len(f3w) / max(1, len(f4w)), 2),
            'rotation_deg': round(angle, 4),
            'rotation_matrix_r4_to_r3': [[round(float(x), 9) for x in r] for r in rot],
            'translation_mm_r4_to_r3': [round(float(x), 4) for x in trans],
            'centre_displacement_mm_r3_to_r4': [round(float(x), 3)
                                                 for x in (centre4 - centre_in_3)],
            'residual_rms_mm': round(float(np.sqrt((resid ** 2).mean())), 4),
            'residual_p95_mm': round(float(np.percentile(resid, 95)), 4),
            'residual_max_mm': round(float(resid.max()), 4),
            'centroid_offset_mm_r4_to_r3': [round(float(x), 3) for x in t_only],
            'extent_mm_release4': [round(float(x), 2) for x in ext4],
            'extent_mm_release3': [round(float(x), 2) for x in ext3],
            'same_shape': bool(np.sqrt((resid ** 2).mean()) < 0.5
                               and np.percentile(resid, 95) < 1.0),
        })
        print(row['structure'], 'rot %.3f deg' % angle,
              'shift', results[-1]['centre_displacement_mm_r3_to_r4'],
              'rms %.3f p95 %.3f max %.3f' % (results[-1]['residual_rms_mm'],
                                               results[-1]['residual_p95_mm'],
                                               results[-1]['residual_max_mm']), flush=True)
    out = {
        'description': 'Rigid transform taking release-4.0 (99 %) vertices onto the '
                       'release-3.0 (95 %) surface, per element; x3 = R @ x4 + t (mm). '
                       'To place a release-3.0 mesh in release-4.0 coordinates use '
                       'x4 = R.T @ (x3 - t).',
        'same_shape_rule': 'residual RMS < 0.5 mm and 95th percentile < 1.0 mm',
        'elements': results,
        'same_shape_count': sum(r['same_shape'] for r in results),
        'compared': len(results),
    }
    c.RELEASE3_REGISTRATION.write_text(json.dumps(out, indent=1) + '\n')
    print('compared', len(results), 'same shape', out['same_shape_count'])


if __name__ == '__main__':
    raise SystemExit(main())
