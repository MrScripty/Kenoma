#!/usr/bin/env python3
"""Step 5. Per-element mesh quality numbers -> bodyparts3d/quality.csv.

Needs numpy and scipy (a throw-away virtual environment is enough):
    uv venv .venv && uv pip install --python .venv/bin/python numpy scipy
    .venv/bin/python -I -B scripts/analyze_quality.py

Everything topological is measured after merging bit-identical vertices
("welded"); see mesh_tools.py. Volumes and areas are converted from the
source millimetres to SI.

The tendon column is a JUDGEMENT from shape, not an atlas label: the atlas
does not mark tendon. Rule used, on the true cross-sectional area A(t) cut
perpendicular to the element's longest principal axis at 80 stations:
  tendon-like run  = longest contiguous stretch, within the origin half or the
                     insertion half of the element, where A < 10 % of peak A
  "yes"            = a tendon-like run of at least 20 mm in either half
  "short"          = longest run 8 to 20 mm
  "no"             = shorter than 8 mm in both halves
For forearm muscles the distance the mesh reaches beyond the radial styloid
tip (i.e. into the hand) is also reported, because the bellies of the
extrinsic finger and wrist muscles end proximal to the wrist.

Release 3.0 is never committed (issue I48); its meshes are read from the
git-ignored local copy (bp3d_common.RELEASE3_ORIGINAL). Without that copy the
release-3.0 rows are skipped with a message, and quality.csv then holds
release 4.0 only.
"""
import csv
import json
import pathlib
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402
import mesh_tools as mt  # noqa: E402

MM = 1e-3
RELEASES = {
    'release4.0_isa_obj99': 'release4_file_id',
    'release3.0_obj95': 'release3_file_id',
}
STATIONS = 80
THIN_FRACTION = 0.10


def csa_profile(v, f, axis, stations=STATIONS):
    """True cross-sectional area of a closed, outward-oriented mesh.

    Each triangle cut by the plane gives one segment; orienting the segment
    along (axis x normal) and summing axis . (p x q) / 2 gives the enclosed
    area, holes and separate loops included.
    """
    centre = v.mean(axis=0)
    p = v - centre
    t = p @ axis
    lo, hi = t.min(), t.max()
    width = (hi - lo) / stations
    levels = lo + (np.arange(stations) + 0.5) * width + 1.234567e-7
    tri_t = t[f]
    tmin, tmax = tri_t.min(axis=1), tri_t.max(axis=1)
    normals = np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]])
    areas = np.zeros(stations)
    for i, s in enumerate(levels):
        sel = np.nonzero((tmin < s) & (tmax > s))[0]
        if not len(sel):
            continue
        tri = f[sel]
        tt = tri_t[sel]
        pts = []
        crossing = []
        for a, b in ((0, 1), (1, 2), (2, 0)):
            ta, tb = tt[:, a], tt[:, b]
            cross = (ta - s) * (tb - s) < 0
            with np.errstate(divide='ignore', invalid='ignore'):
                u = np.where(cross, (s - ta) / (tb - ta), 0.0)
            pts.append(p[tri[:, a]] + u[:, None] * (p[tri[:, b]] - p[tri[:, a]]))
            crossing.append(cross)
        crossing = np.stack(crossing, axis=1)
        two = crossing.sum(axis=1) == 2
        if not two.any():
            continue
        pts = np.stack(pts, axis=1)[two]
        order = np.argsort(~crossing[two], axis=1, kind='stable')[:, :2]
        rows = np.arange(len(pts))
        pa, pb = pts[rows, order[:, 0]], pts[rows, order[:, 1]]
        direction = np.cross(axis[None], normals[sel][two])
        sign = np.sign(np.einsum('ij,ij->i', pb - pa, direction))
        areas[i] = 0.5 * np.sum(sign * (np.cross(pa, pb) @ axis))
    return levels - lo, areas, hi - lo


def tendon_judgement(v, f, quality):
    """Shape-based tendon judgement for one muscle mesh. Returns a dict."""
    vw, fw = mt.oriented_outward(v, f)
    centre, axes, extents = mt.principal_axes(vw)
    axis = axes[0].copy()
    # Point the axis from the proximal/medial end to the distal/lateral end.
    # Right limb: lateral is -x, distal is -z.
    if (-axis[2]) + (-axis[0]) < 0:
        axis = -axis
    pos, area, length = csa_profile(vw, fw, axis)
    area = np.abs(area)
    peak = float(area.max()) if len(area) else 0.0
    out = {
        'long_axis_length_mm': float(length),
        'second_axis_extent_mm': float(extents[1]),
        'third_axis_extent_mm': float(extents[2]),
        'peak_csa_mm2': peak,
        'profile_volume_mm3': float(area.sum() * length / len(area)) if len(area) else 0.0,
        'axis_unit': [float(x) for x in axis],
    }
    if peak <= 0 or not quality['closed'] or not quality['consistently_oriented']:
        out.update({'tendon_judgement': 'not assessable (surface open or inconsistently oriented)',
                    'thin_run_origin_end_mm': None, 'thin_run_insertion_end_mm': None,
                    'thin_length_fraction': None})
        return out
    thin = area < THIN_FRACTION * peak
    step = length / len(area)

    def longest_run(flags):
        best = run = 0
        for flag in flags:
            run = run + 1 if flag else 0
            best = max(best, run)
        return best

    half = len(thin) // 2
    # Longest contiguous tendon-like run in the origin half and in the
    # insertion half (a flare at the very end does not hide the run).
    origin_mm = longest_run(thin[:half]) * step
    insertion_mm = longest_run(thin[half:]) * step
    out['thin_run_origin_end_mm'] = float(origin_mm)
    out['thin_run_insertion_end_mm'] = float(insertion_mm)
    out['thin_length_fraction'] = float(thin.mean())
    longest = max(origin_mm, insertion_mm)
    # Sheet-like muscles: second extent comparable to the longest one.
    sheet = extents[1] > 0.6 * extents[0]
    if longest >= 20.0:
        verdict = 'yes'
    elif longest >= 8.0:
        verdict = 'short'
    else:
        verdict = 'no'
    if sheet:
        verdict += ' (sheet-shaped: aponeurosis cannot be judged from extents)'
    out['tendon_judgement'] = verdict
    return out


def main():
    selection = json.loads((c.DATA / 'selection.json').read_text())
    rows, details = [], {}
    styloid_z = None
    radius_path = c.ORIGINAL / 'release4.0_isa_obj99' / 'FJ3349.obj'
    if radius_path.exists():
        styloid_z = {'release4.0_isa_obj99': float(mt.load_obj(radius_path)[0][:, 2].min())}
        r3 = c.RELEASE3_ORIGINAL / 'FMA23464.obj'
        if r3.exists():
            styloid_z['release3.0_obj95'] = float(mt.load_obj(r3)[0][:, 2].min())
    for release, id_field in RELEASES.items():
        folder = c.original_folder(release)
        if release == c.RELEASE3_LABEL and not c.release3_present('mesh quality', folder):
            continue
        for element in selection['elements']:
            file_id = element[id_field]
            if not file_id:
                continue
            path = folder / (file_id + '.obj')
            if not path.exists():
                rows.append({'release': release, 'file_id': file_id,
                             'structure': element['structure'], 'status': 'MISSING'})
                continue
            v, f, info = mt.load_obj(path)
            q = mt.topology(v, f)
            row = {
                'release': release,
                'file_id': file_id,
                'structure': element['structure'],
                'group': element['group'],
                'requirement': element['requirement'],
                'subgroup': element['subgroup'],
                'status': 'ok',
                'vertex_count': q['vertex_count'],
                'unique_vertex_count': q['unique_vertex_count'],
                'triangle_count': q['triangle_count'],
                'closed_manifold': q['closed_manifold'],
                'boundary_edges': q['boundary_edges'],
                'nonmanifold_edges': q['nonmanifold_edges'],
                'nonmanifold_vertices': q['nonmanifold_vertices'],
                'duplicate_vertices': q['duplicate_vertices'],
                'degenerate_triangles': q['degenerate_triangles'],
                'duplicate_triangles': q['duplicate_triangles'],
                'connected_components': q['connected_components'],
                'largest_component_triangle_fraction':
                    round(q['largest_component_triangle_fraction'], 6),
                'consistent_orientation': q['consistently_oriented'],
                'inconsistently_oriented_edges': q['inconsistently_oriented_edges'],
                'components_with_negative_volume': q['components_with_negative_volume'],
                'euler_characteristic': q['euler_characteristic'],
                'enclosed_volume_m3': q['signed_volume'] * MM ** 3,
                'volume_meaningful': q['volume_is_meaningful'],
                'header_volume_m3': (float(info['header']['Volume(cm3)']) * 1e-6
                                     if info['header'].get('Volume(cm3)') else ''),
                'surface_area_m2': q['surface_area'] * MM ** 2,
                'edge_length_mean_m': q['edge_length_mean'] * MM,
                'edge_length_min_m': q['edge_length_min'] * MM,
                'edge_length_median_m': q['edge_length_median'] * MM,
                'edge_length_max_m': q['edge_length_max'] * MM,
                'raw_index_boundary_edges': q['raw_boundary_edges'],
                'sliver_triangles': q['sliver_triangles_height_below_1e-3_unit'],
                'polygons_over_3_corners': info['records']['polygons_over_3'],
            }
            detail = {'topology': q, 'records': info['records']}
            if element['group'] == 'muscle':
                tj = tendon_judgement(v, f, q)
                detail['tendon'] = tj
                row['long_axis_length_m'] = tj['long_axis_length_mm'] * MM
                row['peak_cross_section_m2'] = tj['peak_csa_mm2'] * MM ** 2
                row['thin_run_origin_end_m'] = ('' if tj['thin_run_origin_end_mm'] is None
                                                else tj['thin_run_origin_end_mm'] * MM)
                row['thin_run_insertion_end_m'] = ('' if tj['thin_run_insertion_end_mm'] is None
                                                   else tj['thin_run_insertion_end_mm'] * MM)
                row['thin_length_fraction'] = ('' if tj['thin_length_fraction'] is None
                                               else round(tj['thin_length_fraction'], 4))
                beyond = ''
                if element['subgroup'] == 'forearm' and styloid_z and release in styloid_z:
                    beyond = max(0.0, styloid_z[release] - float(v[:, 2].min())) * MM
                row['reach_beyond_radial_styloid_m'] = beyond
                verdict = tj['tendon_judgement']
                if beyond != '' and beyond > 0.02 and verdict.startswith(('no', 'short')):
                    verdict = 'yes (reaches %.0f mm past the wrist)' % (beyond * 1000)
                row['includes_tendon_judgement'] = verdict
            else:
                for key in ('long_axis_length_m', 'peak_cross_section_m2',
                            'thin_run_origin_end_m', 'thin_run_insertion_end_m',
                            'thin_length_fraction', 'reach_beyond_radial_styloid_m'):
                    row[key] = ''
                row['includes_tendon_judgement'] = 'n/a'
            rows.append(row)
            details[release + '/' + file_id] = detail
            print(release, file_id, element['structure'],
                  'closed' if q['closed_manifold'] else 'NOT-CLOSED-MANIFOLD',
                  q['connected_components'], 'components', flush=True)
    fields = []
    for row in rows:
        for key in row:
            if key not in fields:
                fields.append(key)
    with (c.DATA / 'quality.csv').open('w', newline='') as handle:
        writer = csv.DictWriter(handle, fieldnames=fields)
        writer.writeheader()
        for row in rows:
            writer.writerow(row)
    (c.AUDIT / 'quality_details.json').write_text(json.dumps(details, indent=1) + '\n')
    print('rows', len(rows))


if __name__ == '__main__':
    main()
