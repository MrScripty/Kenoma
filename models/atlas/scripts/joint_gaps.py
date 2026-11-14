#!/usr/bin/env python3
"""Step 8b. Bone-to-bone clearance at the main joints, in the atlas pose.

The atlas has no articular cartilage, so the space left between two bone
surfaces is the room available for a constructed cartilage layer. For each
articulating pair this reports the smallest distance between the two surfaces
(sampled at vertices and triangle centroids of each bone against the other
bone's exact surface) and how many samples lie within 3 mm.

Output: bodyparts3d/joint_gaps.json (release-4.0 meshes, millimetres -> metres)

Run:  .venv/bin/python -I -B scripts/joint_gaps.py
"""
import json
import pathlib
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402
import mesh_tools as mt  # noqa: E402

PAIRS = [
    ('FJ3362', 'FJ3290', 'sternoclavicular', 'clavicle', 'manubrium'),
    ('FJ3362', 'FJ3384', 'acromioclavicular', 'clavicle', 'scapula'),
    ('FJ3368', 'FJ3384', 'glenohumeral', 'humerus', 'scapula'),
    ('FJ3368', 'FJ3391', 'humero-ulnar', 'humerus', 'ulna'),
    ('FJ3368', 'FJ3349', 'humero-radial', 'humerus', 'radius'),
    ('FJ3349', 'FJ3391', 'radio-ulnar (proximal and distal)', 'radius', 'ulna'),
    ('FJ3349', 'FJ3383', 'radiocarpal: radius-scaphoid', 'radius', 'scaphoid'),
    ('FJ3349', 'FJ3374', 'radiocarpal: radius-lunate', 'radius', 'lunate'),
    ('FJ3391', 'FJ3390', 'ulnocarpal: ulna-triquetral', 'ulna', 'triquetral'),
    ('FJ3383', 'FJ3374', 'scaphoid-lunate', 'scaphoid', 'lunate'),
    ('FJ3388', 'FJ3350', 'first carpometacarpal: trapezium-first metacarpal',
     'trapezium', 'first metacarpal'),
    ('FJ3361', 'FJ3354', 'third carpometacarpal: capitate-third metacarpal',
     'capitate', 'third metacarpal'),
    ('FJ3354', 'FJ3325', 'third metacarpophalangeal', 'third metacarpal',
     'proximal phalanx of middle finger'),
]
NEAR_MM = 3.0


def main():
    folder = c.ORIGINAL / 'release4.0_isa_obj99'
    cache = {}

    def mesh(file_id):
        if file_id not in cache:
            v, f, _ = mt.load_obj(folder / (file_id + '.obj'))
            vw, fw = mt.oriented_outward(v, f)
            cache[file_id] = (vw, fw, np.vstack([vw, vw[fw].mean(axis=1)]))
        return cache[file_id]

    out = []
    for a, b, joint, name_a, name_b in PAIRS:
        va, fa, sa = mesh(a)
        vb, fb, sb = mesh(b)

        def distances(samples, v, f):
            lo, hi = v.min(axis=0) - 15.0, v.max(axis=0) + 15.0
            near = samples[np.all((samples >= lo) & (samples <= hi), axis=1)]
            if not len(near):
                return np.array([np.inf]), near
            return mt.point_triangle_distance(near, v, f), near

        d_ab, near_a = distances(sa, vb, fb)
        d_ba, near_b = distances(sb, va, fa)
        # Interpenetration: any sample of one bone inside the other.
        inside = 0
        if len(near_a):
            inside += int((mt.winding_number(near_a, vb, fb) > 0.5).sum())
        if len(near_b):
            inside += int((mt.winding_number(near_b, va, fa) > 0.5).sum())
        out.append({
            'joint': joint, 'bone_a': name_a, 'file_a': a, 'bone_b': name_b, 'file_b': b,
            'minimum_surface_distance_m': float(min(d_ab.min(), d_ba.min())) / 1000.0,
            'samples_within_3mm': int((d_ab < NEAR_MM).sum() + (d_ba < NEAR_MM).sum()),
            'samples_inside_the_other_bone': inside,
        })
        print('%-52s min %.2f mm, within 3 mm: %d, inside: %d' % (
            joint, out[-1]['minimum_surface_distance_m'] * 1000,
            out[-1]['samples_within_3mm'], inside))
    (c.DATA / 'joint_gaps.json').write_text(json.dumps({
        'release': 'release4.0_isa_obj99',
        'note': 'Smallest bone-to-bone surface distance in the atlas pose; zero with a '
                'non-zero inside count means the bones interpenetrate.',
        'joints': out}, indent=1) + '\n')


if __name__ == '__main__':
    main()
