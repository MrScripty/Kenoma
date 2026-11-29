#!/usr/bin/env python3
"""Step 6. Pairwise interpenetration of neighbouring elements in the atlas pose.

For every ordered pair (A, B) of selected elements whose bounding boxes
overlap, sample points on A (its welded vertices plus its triangle centroids)
are tested against B with the generalised winding number (inside if > 0.5).
For the points found inside, the exact distance to B's surface is the
penetration depth. Both directions are tested because a coarse mesh can cut
through another without any of its own vertices lying inside.

The overlap volume of the deepest pairs is then estimated by uniform random
sampling of the two bounding boxes' intersection (fixed seed).

Output: bodyparts3d/interpenetration_<release>.csv, one row per unordered pair
that interpenetrates, sorted by depth. For release 3.0, which is never
committed (issue I48), the meshes are read from and both outputs written to
the git-ignored local copy (bp3d_common.RELEASE3_*); without it the script
says so and does nothing.

Run:  .venv/bin/python -I -B scripts/analyze_overlap.py --release 4 --jobs 8
      .venv/bin/python -I -B scripts/analyze_overlap.py --release 3 --jobs 8 --max-samples 1500
(--max-samples caps the sample points per ordered pair; counts are then scaled
estimates. The release-4.0 table was produced with no cap.)
"""
import argparse
import csv
import json
import multiprocessing
import pathlib
import sys
import time

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402
import mesh_tools as mt  # noqa: E402

RELEASES = {'4': ('release4.0_isa_obj99', 'release4_file_id'),
            '3': ('release3.0_obj95', 'release3_file_id')}
DEPTH_FLOOR_MM = 0.05      # ignore numerically coincident surfaces


def pair_kind(a, b):
    kinds = sorted([a['group'], b['group']])
    return '-'.join(kinds)


MESHES = []          # filled in main(); read by forked workers
OPTIONS = {}


def test_pair(pair):
    """One ordered pair (i, j): samples of element i tested inside element j."""
    i, j = pair
    a, b = MESHES[i], MESHES[j]
    pts = a['samples']
    inside_box = np.all((pts >= b['lo']) & (pts <= b['hi']), axis=1)
    cand = pts[inside_box]
    if not len(cand):
        return i, j, None
    tested = len(cand)
    scale = 1.0
    cap = OPTIONS['max_samples']
    if cap and len(cand) > cap:
        rng = np.random.default_rng([20261113, i, j])
        pick = rng.choice(len(cand), cap, replace=False)
        scale = len(cand) / cap
        cand = cand[pick]
    chunk = max(1, 1_500_000 // len(b['f']))
    wn = mt.winding_number(cand, b['v'], b['f'], chunk=chunk)
    inner = cand[wn > 0.5]
    if not len(inner):
        return i, j, None
    depth = mt.point_triangle_distance(inner, b['v'], b['f'],
                                       chunk=max(1, 1_000_000 // len(b['f'])))
    deep = depth > DEPTH_FLOOR_MM
    if not deep.any():
        return i, j, None
    return i, j, {
        'samples_of_a': len(pts),
        'samples_tested': tested,
        'inside_count_estimate': float(deep.sum() * scale),
        'inside_fraction_of_a': float(deep.sum() * scale / len(pts)),
        'max_depth_mm': float(depth.max()),
        'mean_depth_mm': float(depth[deep].mean()),
        'p95_depth_mm': float(np.percentile(depth[deep], 95)),
        'deeper_than_1mm_estimate': float((depth > 1.0).sum() * scale),
        'deepest_point_mm': [float(x) for x in inner[int(np.argmax(depth))]],
    }


def overlap_volume(job):
    """Monte-Carlo overlap volume of one pair inside the boxes' intersection."""
    index, i, j = job
    a, b = MESHES[i], MESHES[j]
    lo, hi = np.maximum(a['lo'], b['lo']), np.minimum(a['hi'], b['hi'])
    if np.any(hi <= lo):
        return index, None
    rng = np.random.default_rng(977 + index)
    box = float(np.prod(hi - lo))
    pts = lo + rng.random((OPTIONS['volume_samples'], 3)) * (hi - lo)
    small, big = (a, b) if len(a['f']) <= len(b['f']) else (b, a)
    in_small = mt.winding_number(pts, small['v'], small['f'],
                                 chunk=max(1, 1_500_000 // len(small['f']))) > 0.5
    hit = np.zeros(len(pts), dtype=bool)
    if in_small.any():
        hit[in_small] = mt.winding_number(pts[in_small], big['v'], big['f'],
                                          chunk=max(1, 1_500_000 // len(big['f']))) > 0.5
    p = float(hit.mean())
    return index, (p * box, box * float(np.sqrt(max(p * (1 - p), 0.0) / len(pts))))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--release', choices=sorted(RELEASES), required=True)
    parser.add_argument('--max-samples', type=int, default=0,
                        help='cap on sample points per ordered pair (0 = all)')
    parser.add_argument('--volume-pairs', type=int, default=60)
    parser.add_argument('--volume-samples', type=int, default=20000)
    parser.add_argument('--jobs', type=int, default=1, help='worker processes')
    parser.add_argument('--skip-subgroup', action='append', default=[],
                        help='leave out a selection subgroup, e.g. "axial origins"')
    args = parser.parse_args()
    label, id_field = RELEASES[args.release]
    release3 = label == c.RELEASE3_LABEL
    if release3 and not c.release3_present('interpenetration', c.RELEASE3_ORIGINAL):
        return 0
    selection = json.loads((c.DATA / 'selection.json').read_text())
    meshes = []
    for element in selection['elements']:
        file_id = element[id_field]
        if not file_id or element['subgroup'] in args.skip_subgroup:
            continue
        path = c.original_folder(label) / (file_id + '.obj')
        if not path.exists():
            continue
        v, f, _info = mt.load_obj(path)
        vw, fw = mt.oriented_outward(v, f)
        samples = np.vstack([vw, vw[fw].mean(axis=1)])
        meshes.append({'id': file_id, 'structure': element['structure'],
                       'group': element['group'], 'requirement': element['requirement'],
                       'v': vw, 'f': fw, 'samples': samples,
                       'lo': vw.min(axis=0), 'hi': vw.max(axis=0)})
    print('meshes', len(meshes), flush=True)
    started = time.time()
    MESHES.extend(meshes)
    OPTIONS.update({'max_samples': args.max_samples, 'volume_samples': args.volume_samples})
    directed = {}
    ordered = [(i, j) for i, a in enumerate(meshes) for j, b in enumerate(meshes)
               if i != j and not (np.any(a['lo'] > b['hi']) or np.any(b['lo'] > a['hi']))]
    # Largest jobs first so the pool stays busy to the end.
    ordered.sort(key=lambda p: -len(meshes[p[0]]['samples']) * len(meshes[p[1]]['f']))
    context = multiprocessing.get_context('fork')
    with context.Pool(max(1, args.jobs)) as pool:
        done = 0
        for i, j, d in pool.imap_unordered(test_pair, ordered, chunksize=4):
            if d is not None:
                directed[(i, j)] = d
            done += 1
            if done % 250 == 0:
                print('  ordered pairs done', done, '/', len(ordered),
                      'elapsed %.0f s' % (time.time() - started), flush=True)
    pairs = {}
    for (i, j), d in directed.items():
        key = (min(i, j), max(i, j))
        pairs.setdefault(key, {})['a_in_b' if i < j else 'b_in_a'] = d
    rows = []
    for (i, j), d in pairs.items():
        a, b = meshes[i], meshes[j]
        ab, ba = d.get('a_in_b'), d.get('b_in_a')
        depth = max(ab['max_depth_mm'] if ab else 0.0, ba['max_depth_mm'] if ba else 0.0)
        deepest = (ab if ab and (not ba or ab['max_depth_mm'] >= ba['max_depth_mm']) else ba)
        rows.append({
            'release': label,
            'a_file_id': a['id'], 'a_structure': a['structure'],
            'b_file_id': b['id'], 'b_structure': b['structure'],
            'pair_kind': pair_kind(a, b),
            'both_required': a['requirement'] == 'required' and b['requirement'] == 'required',
            'max_penetration_depth_m': depth * 1e-3,
            'a_samples_inside_b': round(ab['inside_count_estimate']) if ab else 0,
            'a_fraction_inside_b': round(ab['inside_fraction_of_a'], 5) if ab else 0.0,
            'a_max_depth_in_b_m': (ab['max_depth_mm'] * 1e-3) if ab else 0.0,
            'b_samples_inside_a': round(ba['inside_count_estimate']) if ba else 0,
            'b_fraction_inside_a': round(ba['inside_fraction_of_a'], 5) if ba else 0.0,
            'b_max_depth_in_a_m': (ba['max_depth_mm'] * 1e-3) if ba else 0.0,
            'deepest_point_x_m': deepest['deepest_point_mm'][0] * 1e-3,
            'deepest_point_y_m': deepest['deepest_point_mm'][1] * 1e-3,
            'deepest_point_z_m': deepest['deepest_point_mm'][2] * 1e-3,
            'overlap_volume_m3': '',
            'overlap_volume_standard_error_m3': '',
            'overlap_fraction_of_smaller_volume': '',
            '_i': i, '_j': j,
        })
    rows.sort(key=lambda r: -r['max_penetration_depth_m'])
    # ---- overlap volume for the deepest pairs ----
    volumes = {}
    for m in meshes:
        centre = m['v'].mean(axis=0)
        q0, q1, q2 = (m['v'][m['f'][:, k]] - centre for k in range(3))
        volumes[m['id']] = abs(float(np.einsum('ij,ij->i', q0, np.cross(q1, q2)).sum() / 6.0))
    jobs = [(k, row['_i'], row['_j']) for k, row in enumerate(rows[:args.volume_pairs])]
    with context.Pool(max(1, args.jobs)) as pool:
        for index, result in pool.imap_unordered(overlap_volume, jobs):
            if result is None:
                continue
            vol, se = result
            row = rows[index]
            row['overlap_volume_m3'] = vol * 1e-9
            row['overlap_volume_standard_error_m3'] = se * 1e-9
            smaller = min(volumes[meshes[row['_i']]['id']], volumes[meshes[row['_j']]['id']])
            row['overlap_fraction_of_smaller_volume'] = round(vol / smaller, 4) if smaller else ''
    fields = [k for k in rows[0] if not k.startswith('_')] if rows else []
    out = (c.RELEASE3_DATA if release3 else c.DATA) / ('interpenetration_%s.csv' % label)
    with out.open('w', newline='') as handle:
        writer = csv.DictWriter(handle, fieldnames=fields, extrasaction='ignore')
        writer.writeheader()
        for row in rows:
            writer.writerow(row)
    by_kind = {}
    for row in rows:
        k = by_kind.setdefault(row['pair_kind'], {'pairs': 0, 'deeper_than_1mm': 0,
                                                  'deeper_than_5mm': 0})
        k['pairs'] += 1
        k['deeper_than_1mm'] += row['max_penetration_depth_m'] > 1e-3
        k['deeper_than_5mm'] += row['max_penetration_depth_m'] > 5e-3
    summary = {'release': label, 'elements': len(meshes),
               'pairs_with_bounding_box_overlap_tested': len(
                   {(min(i, j), max(i, j)) for i in range(len(meshes))
                    for j in range(len(meshes)) if i != j
                    and not (np.any(meshes[i]['lo'] > meshes[j]['hi'])
                             or np.any(meshes[j]['lo'] > meshes[i]['hi']))}),
               'interpenetrating_pairs': len(rows), 'by_kind': by_kind,
               'depth_floor_m': DEPTH_FLOOR_MM * 1e-3,
               'max_samples_per_ordered_pair': args.max_samples or None,
               'skipped_subgroups': args.skip_subgroup,
               'volume_samples': args.volume_samples,
               'seconds': round(time.time() - started, 1)}
    ((c.RELEASE3_AUDIT if release3 else c.AUDIT)
     / ('interpenetration_%s_summary.json' % label)).write_text(
        json.dumps(summary, indent=1) + '\n')
    print(json.dumps(summary, indent=1))


if __name__ == '__main__':
    raise SystemExit(main())
