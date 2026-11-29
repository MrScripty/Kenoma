#!/usr/bin/env python3
"""Step 9. Print the report's tables as Markdown from the produced data files.

Standard library only. Nothing is computed here that is not already in
selection.json, manifest.json, quality.csv, the interpenetration CSVs,
landmarks.json or the registration file; this only formats them. The
release-3.0 interpenetration table and the registration file are never
committed (issue I48) and are read from the git-ignored local copy
(bp3d_common.RELEASE3_*); without it their sections are skipped with a message.

Run:  python3 -I -B scripts/make_report_tables.py > /some/scratch/tables.md
"""
import csv
import json
import pathlib
import statistics
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402


def presence(selection):
    print('### Presence table\n')
    print('| Structure | Group | Required? | Release 4.0 file | Release 3.0 file |')
    print('|---|---|---|---|---|')
    for row in selection['elements']:
        print('| %s | %s | %s | %s | %s |' % (
            row['structure'], row['group'], row['requirement'],
            row['release4_file_id'] or '**absent**', row['release3_file_id'] or '**absent**'))
    print('\n### Absent from every official release\n')
    print('| Structure | Kind | Region |')
    print('|---|---|---|')
    for item in selection['absent_from_every_release']:
        print('| %s | %s | %s |' % (item['structure'], item['kind'], item['region']))


def downloads(manifest):
    print('\n### Download summary\n')
    print('| Set | Elements | Bytes | Vertices | Triangles |')
    print('|---|---|---|---|---|')
    for key in manifest['sources']:
        els = [e for e in manifest['elements'] if e['release'] == key]
        print('| %s | %d | %d | %d | %d |' % (
            key, len(els), sum(e['bytes'] for e in els),
            sum(e['vertex_count'] for e in els), sum(e['triangle_count'] for e in els)))
    for key in manifest['sources']:
        for req in ('required', 'optional'):
            for group in ('bone', 'muscle', 'other'):
                els = [e for e in manifest['elements'] if e['release'] == key
                       and e['requirement'] == req and e['group'] == group]
                if els:
                    print('- %s, %s %s: %d files, %d bytes' % (
                        key, req, group, len(els), sum(e['bytes'] for e in els)))


def quality(rows):
    print('\n### Quality summary\n')
    for release in sorted({r['release'] for r in rows}):
        part = [r for r in rows if r['release'] == release]
        closed = [r for r in part if r['closed_manifold'] == 'True']
        multi = [r for r in part if int(r['connected_components']) > 1]
        neg = [r for r in part if int(r['components_with_negative_volume']) > 0]
        dup = [r for r in part if int(r['duplicate_triangles']) > 0]
        print('**%s** — %d elements; closed manifold after welding: %d; with more than one '
              'connected component: %d; with an inside-out component: %d; with coincident '
              'duplicate triangles: %d; duplicate vertices: %d of %d; degenerate triangles: %d.'
              % (release, len(part), len(closed), len(multi), len(neg), len(dup),
                 sum(int(r['duplicate_vertices']) for r in part),
                 sum(int(r['vertex_count']) for r in part),
                 sum(int(r['degenerate_triangles']) for r in part)))
        mean_edge = [float(r['edge_length_mean_m']) * 1000 for r in part]
        min_edge = [float(r['edge_length_min_m']) * 1000 for r in part]
        print('Mean edge length per element: median %.2f mm (range %.2f to %.2f mm). '
              'Shortest edge per element: median %.4f mm, smallest %.5f mm; elements with an '
              'edge shorter than 0.01 mm: %d.\n'
              % (statistics.median(mean_edge), min(mean_edge), max(mean_edge),
                 statistics.median(min_edge), min(min_edge),
                 sum(1 for x in min_edge if x < 0.01)))
        print('Not a closed manifold:')
        for r in part:
            if r['closed_manifold'] != 'True':
                print('- %s %s: %s open edges, %s non-manifold edges, %s pinch vertices'
                      % (r['file_id'], r['structure'], r['boundary_edges'],
                         r['nonmanifold_edges'], r['nonmanifold_vertices']))
        print('\nMost fragmented (components; share of triangles in the largest):')
        for r in sorted(multi, key=lambda r: -int(r['connected_components']))[:12]:
            print('- %s %s: %s components, largest holds %.1f %%, %s inside-out'
                  % (r['file_id'], r['structure'], r['connected_components'],
                     100 * float(r['largest_component_triangle_fraction']),
                     r['components_with_negative_volume']))
        print()


def muscles(rows, release):
    print('\n### Muscle shape and tendon judgement (%s)\n' % release)
    print('| Muscle | File | Triangles | Parts | Volume cm³ | Area cm² | Long-axis length mm '
          '| Peak section mm² | Thin run, origin half mm | Thin run, insertion half mm '
          '| Past wrist mm | Includes tendon? (judgement) |')
    print('|---|---|---|---|---|---|---|---|---|---|---|---|')

    def num(r, key, scale, digits=1):
        return '' if r[key] == '' else ('%.*f' % (digits, float(r[key]) * scale))

    for r in rows:
        if r['release'] != release or r['group'] != 'muscle':
            continue
        print('| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |' % (
            r['structure'], r['file_id'], r['triangle_count'], r['connected_components'],
            num(r, 'enclosed_volume_m3', 1e6), num(r, 'surface_area_m2', 1e4),
            num(r, 'long_axis_length_m', 1e3, 0), num(r, 'peak_cross_section_m2', 1e6, 0),
            num(r, 'thin_run_origin_end_m', 1e3, 0), num(r, 'thin_run_insertion_end_m', 1e3, 0),
            num(r, 'reach_beyond_radial_styloid_m', 1e3, 0), r['includes_tendon_judgement']))


def bones(rows, release):
    print('\n### Bones and other tissue (%s)\n' % release)
    print('| Structure | File | Triangles | Closed manifold | Parts | Volume cm³ | Area cm² '
          '| Mean edge mm | Min edge mm |')
    print('|---|---|---|---|---|---|---|---|---|')
    for r in rows:
        if r['release'] != release or r['group'] == 'muscle':
            continue
        print('| %s | %s | %s | %s | %s | %.2f | %.1f | %.2f | %.4f |' % (
            r['structure'], r['file_id'], r['triangle_count'],
            'yes' if r['closed_manifold'] == 'True' else 'NO', r['connected_components'],
            float(r['enclosed_volume_m3']) * 1e6, float(r['surface_area_m2']) * 1e4,
            float(r['edge_length_mean_m']) * 1e3, float(r['edge_length_min_m']) * 1e3))


def overlaps(label, top=30):
    release3 = label == c.RELEASE3_LABEL
    path = (c.RELEASE3_DATA if release3 else c.DATA) / ('interpenetration_%s.csv' % label)
    summary_path = ((c.RELEASE3_AUDIT if release3 else c.AUDIT)
                    / ('interpenetration_%s_summary.json' % label))
    if release3 and not c.release3_present('interpenetration table', path, summary_path):
        return
    if not path.exists():
        print('\n(no interpenetration table for %s)\n' % label)
        return
    rows = list(csv.DictReader(path.open()))
    summary = json.loads(summary_path.read_text())
    print('\n### Interpenetration (%s)\n' % label)
    print('Elements %d; pairs with overlapping bounding boxes %d; interpenetrating pairs %d.\n'
          % (summary['elements'], summary['pairs_with_bounding_box_overlap_tested'],
             summary['interpenetrating_pairs']))
    print('| Pair kind | Pairs | Deeper than 1 mm | Deeper than 5 mm |')
    print('|---|---|---|---|')
    for kind, k in sorted(summary['by_kind'].items()):
        print('| %s | %d | %d | %d |' % (kind, k['pairs'], k['deeper_than_1mm'],
                                        k['deeper_than_5mm']))
    for title, keep in (
            ('muscle-muscle', lambda r: r['pair_kind'] == 'muscle-muscle'),
            ('bone-muscle', lambda r: r['pair_kind'] == 'bone-muscle'),
            ('bone-bone', lambda r: r['pair_kind'] == 'bone-bone'),
            ('pairs involving membrane, retinaculum or cartilage',
             lambda r: 'other' in r['pair_kind'])):
        part = [r for r in rows if keep(r)]
        print('\nWorst %s (of %d):\n' % (title, len(part)))
        print('| A | B | Max depth mm | A samples inside B | B samples inside A '
              '| Overlap volume cm³ | Share of smaller volume |')
        print('|---|---|---|---|---|---|---|')
        for r in part[:top]:
            vol = ('%.2f' % (float(r['overlap_volume_m3']) * 1e6)
                   if r['overlap_volume_m3'] else 'not estimated')
            share = ('%.1f %%' % (100 * float(r['overlap_fraction_of_smaller_volume']))
                     if r['overlap_fraction_of_smaller_volume'] else '')
            print('| %s (%s) | %s (%s) | %.1f | %s (%.1f %%) | %s (%.1f %%) | %s | %s |' % (
                r['a_structure'], r['a_file_id'], r['b_structure'], r['b_file_id'],
                float(r['max_penetration_depth_m']) * 1e3,
                r['a_samples_inside_b'], 100 * float(r['a_fraction_inside_b']),
                r['b_samples_inside_a'], 100 * float(r['b_fraction_inside_a']), vol, share))


def landmarks():
    path = c.DATA / 'landmarks.json'
    if not path.exists():
        return
    data = json.loads(path.read_text())
    print('\n### Landmarks (release-4.0 atlas coordinates, metres)\n')
    print('| Bone | Landmark | x | y | z | Same landmark from release-3.0 mesh, carried '
          'over: difference mm |')
    print('|---|---|---|---|---|---|')
    for row in data['landmarks']:
        p = row.get('release4_mesh_m')
        if not p:
            continue
        diff = row.get('difference_between_meshes_mm')
        print('| %s | %s | %.5f | %.5f | %.5f | %s |' % (
            row['bone'], row['landmark'].replace('_', ' '), p[0], p[1], p[2],
            '' if diff is None else '%.2f' % diff))
    print('\n### Segment lengths\n')
    keys = list(data['segment_lengths'].get('release4', {}))
    print('| Measure | Release 4.0 mesh | Release 3.0 mesh |')
    print('|---|---|---|')
    for key in keys:
        a = data['segment_lengths']['release4'][key]
        b = data['segment_lengths'].get('release3', {}).get(key)

        def fmt(x):
            if x is None:
                return ''
            if isinstance(x, list):
                return '(' + ', '.join('%.4f' % v for v in x) + ')'
            return '%.4f' % x if key.endswith('_m') else '%.2f' % x
        print('| %s | %s | %s |' % (key.replace('_', ' '), fmt(a), fmt(b)))
    print('\nFit details:')
    for bone, per in data['fit_details'].items():
        for which, d in per.items():
            print('- %s %s: %s' % (bone, which, json.dumps(
                {k: (round(v, 3) if isinstance(v, float) else v) for k, v in d.items()
                 if k.endswith('_fit') or k.endswith('radius') or k.endswith('spread_mm')
                 or k == 'vertices'})))


def registration():
    path = c.RELEASE3_REGISTRATION
    if not c.release3_present('registration table', path):
        return
    data = json.loads(path.read_text())
    print('\n### Release 3.0 against release 4.0\n')
    print('Compared %d elements; same shape (rule: %s): %d.\n'
          % (data['compared'], data['same_shape_rule'], data['same_shape_count']))
    groups = {}
    for e in data['elements']:
        groups.setdefault(e['subgroup'], []).append(e)
    print('| Subgroup | Elements | Same shape | Median rotation ° | Max rotation ° '
          '| Median shift r3→r4 mm (x, y, z) | Median residual RMS mm | Max residual RMS mm '
          '| Median triangle ratio |')
    print('|---|---|---|---|---|---|---|---|---|')
    for name, els in groups.items():
        shift = [statistics.median(e['centre_displacement_mm_r3_to_r4'][k] for e in els)
                 for k in range(3)]
        print('| %s | %d | %d | %.2f | %.2f | (%.1f, %.1f, %.1f) | %.2f | %.2f | %.1f |' % (
            name, len(els), sum(e['same_shape'] for e in els),
            statistics.median(e['rotation_deg'] for e in els),
            max(e['rotation_deg'] for e in els), shift[0], shift[1], shift[2],
            statistics.median(e['residual_rms_mm'] for e in els),
            max(e['residual_rms_mm'] for e in els),
            statistics.median(e['triangle_ratio'] for e in els)))


def main():
    selection = json.loads((c.DATA / 'selection.json').read_text())
    manifest = json.loads((c.DATA / 'manifest.json').read_text())
    rows = list(csv.DictReader((c.DATA / 'quality.csv').open()))
    presence(selection)
    downloads(manifest)
    quality(rows)
    muscles(rows, 'release4.0_isa_obj99')
    bones(rows, 'release4.0_isa_obj99')
    overlaps('release4.0_isa_obj99')
    overlaps(c.RELEASE3_LABEL, top=15)
    landmarks()
    registration()


if __name__ == '__main__':
    main()
