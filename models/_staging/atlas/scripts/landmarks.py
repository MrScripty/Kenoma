#!/usr/bin/env python3
"""Step 8. Bony landmarks and segment lengths of the right arm.

Computed from the unmodified meshes, in atlas coordinates (millimetres in the
files; written out in metres). Each landmark is computed twice, once from the
release-4.0 mesh and once from the denser release-3.0 mesh, and the second is
carried into release-4.0 coordinates with the per-bone rigid registration from
compare_releases.py. The difference between the two is the stated spread.
Release 3.0 is never committed (issue I48): its meshes and the registration
are read from the git-ignored local copy (bp3d_common.RELEASE3_*). Without it
the release-3.0 half is skipped with a message.

How each landmark is found (all on welded vertices):

  long axis          first principal axis of the bone's vertices, pointing
                     proximally.
  humeral head       least-squares sphere on the proximal 17 % of the bone,
    centre           refitted while discarding points further than 6, 4, 3, 2,
                     1.5 and finally 1.0 mm from the sphere (tubercles and
                     shaft drop out); centre and radius of the last fit.
  epicondyles        within the distal 12 % of the humerus, the transverse
                     direction is the first principal axis of the points
                     projected off the long axis; the medial epicondyle is
                     the extreme point towards the midline (+x), the lateral
                     the opposite extreme.
  capitellum centre  trimmed least-squares sphere on the distal articular
                     points whose transverse position is 8-40 % of the
                     epicondylar width from the lateral epicondyle and which
                     lie on the anterior-distal side.
  trochlea centre    trimmed least-squares cylinder (free axis, started along
                     the transverse direction) on distal points 48-80 % of
                     the width from the lateral epicondyle; the centre is the
                     axis point at the middle of that band.
  olecranon tip      most proximal ulna vertex along the ulna long axis.
  radial head centre circle fitted (trimmed) to the proximal 9 mm of the
                     radius in the plane normal to the axis of the proximal
                     30 mm; centre placed at mid-height of that 9 mm band.
  styloid tips       most distal vertex of the radius and of the ulna along
                     each bone's long axis.

Run:  .venv/bin/python -I -B scripts/landmarks.py
"""
import json
import pathlib
import sys

import numpy as np
from scipy.optimize import least_squares

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402
import mesh_tools as mt  # noqa: E402

BONES = {
    'humerus': ('FJ3368', 'FMA23130'),
    'radius': ('FJ3349', 'FMA23464'),
    'ulna': ('FJ3391', 'FMA23467'),
}


def sphere_fit(points):
    a = np.c_[2 * points, np.ones(len(points))]
    b = (points ** 2).sum(axis=1)
    x, *_ = np.linalg.lstsq(a, b, rcond=None)
    centre = x[:3]
    return centre, float(np.sqrt(x[3] + centre @ centre))


def trimmed_sphere(points, tolerances):
    centre, radius = sphere_fit(points)
    keep = np.ones(len(points), dtype=bool)
    for tol in tolerances:
        resid = np.abs(np.linalg.norm(points - centre, axis=1) - radius)
        keep = resid < tol
        if keep.sum() < 12:
            break
        centre, radius = sphere_fit(points[keep])
    resid = np.linalg.norm(points[keep] - centre, axis=1) - radius
    return centre, radius, int(keep.sum()), float(np.sqrt((resid ** 2).mean()))


def circle_fit_2d(xy):
    a = np.c_[2 * xy, np.ones(len(xy))]
    b = (xy ** 2).sum(axis=1)
    x, *_ = np.linalg.lstsq(a, b, rcond=None)
    centre = x[:2]
    return centre, float(np.sqrt(x[2] + centre @ centre))


def frame_from_axis(axis):
    helper = np.array([1.0, 0.0, 0.0]) if abs(axis[0]) < 0.9 else np.array([0.0, 1.0, 0.0])
    e1 = np.cross(axis, helper)
    e1 /= np.linalg.norm(e1)
    return e1, np.cross(axis, e1)


def cylinder_fit(points, axis0, tolerances):
    """Least-squares cylinder with free axis. Returns (point_on_axis, axis, radius, n, rms)."""
    axis0 = axis0 / np.linalg.norm(axis0)
    e1, e2 = frame_from_axis(axis0)
    centre0 = points.mean(axis=0)

    def unpack(p):
        axis = axis0 + p[0] * e1 + p[1] * e2
        axis /= np.linalg.norm(axis)
        point = centre0 + p[2] * e1 + p[3] * e2
        return point, axis, p[4]

    def residual(p, pts):
        point, axis, radius = unpack(p)
        rel = pts - point
        radial = rel - np.outer(rel @ axis, axis)
        return np.linalg.norm(radial, axis=1) - radius

    rel = points - centre0
    radial0 = np.linalg.norm(rel - np.outer(rel @ axis0, axis0), axis=1)
    p = np.array([0.0, 0.0, 0.0, 0.0, float(np.median(radial0)) + 1.0])
    keep = np.ones(len(points), dtype=bool)
    sol = least_squares(residual, p, args=(points,))
    for tol in tolerances:
        keep = np.abs(residual(sol.x, points)) < tol
        if keep.sum() < 15:
            break
        sol = least_squares(residual, sol.x, args=(points[keep],))
    point, axis, radius = unpack(sol.x)
    res = residual(sol.x, points[keep])
    return point, axis, float(abs(radius)), int(keep.sum()), float(np.sqrt((res ** 2).mean()))


def long_axis(v):
    centre, axes, _ext = mt.principal_axes(v)
    axis = axes[0] if axes[0][2] > 0 else -axes[0]
    s = (v - centre) @ axis
    return centre, axis, s


def humerus_landmarks(v):
    out = {}
    centre, axis, s = long_axis(v)
    length = float(s.max() - s.min())
    out['long_axis_unit'] = axis
    out['axis_length'] = length
    out['most_proximal_point'] = v[int(np.argmax(s))]
    out['most_distal_point'] = v[int(np.argmin(s))]
    proximal = v[s > s.max() - 0.17 * length]
    hc, hr, hn, hrms = trimmed_sphere(proximal, (6, 4, 3, 2, 1.5, 1.0))
    out['humeral_head_centre'] = hc
    out['humeral_head_radius'] = hr
    out['humeral_head_fit'] = {'points': hn, 'rms_mm': hrms, 'candidates': int(len(proximal))}
    # sensitivity of the head centre to the final trimming tolerance
    alt = [trimmed_sphere(proximal, (6, 4, 3, 2, 1.5, 1.0)[:k])[0] for k in (4, 5)]
    alt.append(trimmed_sphere(proximal, (6, 4, 3, 2, 1.5, 1.0, 0.8))[0])
    out['humeral_head_centre_spread_mm'] = float(max(np.linalg.norm(a - hc) for a in alt))

    distal_mask = s < s.min() + 0.12 * length
    distal = v[distal_mask]
    rel = distal - distal.mean(axis=0)
    perp = rel - np.outer(rel @ axis, axis)
    _u, _sv, vt = np.linalg.svd(perp, full_matrices=False)
    ml = vt[0] - (vt[0] @ axis) * axis
    ml /= np.linalg.norm(ml)
    if ml[0] < 0:            # right limb: medial is towards +x
        ml = -ml
    u = distal @ ml
    medial = distal[int(np.argmax(u))]
    lateral = distal[int(np.argmin(u))]
    out['medial_epicondyle'] = medial
    out['lateral_epicondyle'] = lateral
    out['transverse_unit'] = ml
    width = float(u.max() - u.min())
    out['epicondylar_width'] = float(np.linalg.norm(medial - lateral))
    anterior = np.cross(axis, ml)
    if anterior[1] > 0:      # anterior is -y
        anterior = -anterior
    out['anterior_unit'] = anterior
    frac = (u - u.min()) / width           # 0 at lateral epicondyle, 1 at medial
    sd = (distal - centre) @ axis
    ap = distal @ anterior
    # ---- capitellum ----
    cap_sel = (frac > 0.08) & (frac < 0.40) & (sd < sd.min() + 24.0) & \
              (ap > np.median(ap[(frac > 0.08) & (frac < 0.40)]) - 2.0)
    cap_pts = distal[cap_sel]
    if len(cap_pts) >= 20:
        cc, cr, cn, crms = trimmed_sphere(cap_pts, (3, 2, 1.5, 1.0, 0.7))
        out['capitellum_centre'] = cc
        out['capitellum_radius'] = cr
        out['capitellum_fit'] = {'points': cn, 'rms_mm': crms, 'candidates': int(len(cap_pts))}
    # ---- trochlea ----
    tro_sel = (frac > 0.48) & (frac < 0.80) & (sd < sd.min() + 26.0)
    tro_pts = distal[tro_sel]
    if len(tro_pts) >= 25:
        tp, ta, tr, tn, trms = cylinder_fit(tro_pts, ml, (3, 2, 1.5, 1.0))
        if ta @ ml < 0:
            ta = -ta
        mid = 0.5 * ((tro_pts @ ta).max() + (tro_pts @ ta).min())
        tc = tp + (mid - tp @ ta) * ta
        out['trochlea_centre'] = tc
        out['trochlea_radius'] = tr
        out['trochlea_axis_unit'] = ta
        out['trochlea_fit'] = {'points': tn, 'rms_mm': trms, 'candidates': int(len(tro_pts))}
    return out


def radius_landmarks(v):
    out = {}
    centre, axis, s = long_axis(v)
    out['long_axis_unit'] = axis
    out['axis_length'] = float(s.max() - s.min())
    top = v[int(np.argmax(s))]
    out['most_proximal_point'] = top
    out['radial_styloid_tip'] = v[int(np.argmin(s))]
    out['straight_length_proximal_to_styloid'] = float(
        np.linalg.norm(top - out['radial_styloid_tip']))
    # local axis of the proximal 30 mm (head + neck)
    near = v[s > s.max() - 30.0]
    _c2, axes2, _e = mt.principal_axes(near)
    local = axes2[0] if axes2[0] @ axis > 0 else -axes2[0]
    # The head is a disc: its own axis is the direction of least extent of
    # the top 9 mm band, refined from the shaft/neck direction.
    band = v[s > s.max() - 9.0]
    _c3, axes3, _e3 = mt.principal_axes(band)
    disc = axes3[2] if axes3[2] @ axis > 0 else -axes3[2]
    if disc @ axis < 0.8:            # degenerate band: fall back to the neck axis
        disc = local
    e1, e2 = frame_from_axis(disc)
    t = band @ disc
    xy = np.c_[band @ e1, band @ e2]
    cxy, rad = circle_fit_2d(xy)
    keep = np.ones(len(band), dtype=bool)
    for tol in (2.0, 1.5, 1.0):
        resid = np.abs(np.linalg.norm(xy - cxy, axis=1) - rad)
        new = resid < tol
        if new.sum() < 8:
            break
        keep = new
        cxy, rad = circle_fit_2d(xy[keep])
    resid = np.linalg.norm(xy[keep] - cxy, axis=1) - rad
    mid_t = 0.5 * (t.max() + t.min())
    out['radial_head_centre'] = cxy[0] * e1 + cxy[1] * e2 + mid_t * disc
    out['radial_head_radius'] = rad
    out['radial_head_axis_unit'] = disc
    out['radial_head_fit'] = {'points': int(keep.sum()), 'rms_mm': float(np.sqrt((resid ** 2).mean())),
                              'candidates': int(len(band))}
    return out


def ulna_landmarks(v):
    out = {}
    _centre, axis, s = long_axis(v)
    out['long_axis_unit'] = axis
    out['axis_length'] = float(s.max() - s.min())
    out['olecranon_tip'] = v[int(np.argmax(s))]
    out['ulnar_styloid_tip'] = v[int(np.argmin(s))]
    out['straight_length_olecranon_to_styloid'] = float(
        np.linalg.norm(out['olecranon_tip'] - out['ulnar_styloid_tip']))
    return out


def to_jsonable(value):
    if isinstance(value, np.ndarray):
        return [float(x) for x in value]
    if isinstance(value, dict):
        return {k: to_jsonable(x) for k, x in value.items()}
    if isinstance(value, (np.floating, np.integer)):
        return float(value)
    return value


POINT_KEYS = ['humeral_head_centre', 'medial_epicondyle', 'lateral_epicondyle',
              'capitellum_centre', 'trochlea_centre', 'most_proximal_point',
              'most_distal_point', 'olecranon_tip', 'ulnar_styloid_tip',
              'radial_head_centre', 'radial_styloid_tip']


def main():
    registration = {}
    reg_path = c.RELEASE3_REGISTRATION
    if c.release3_present('landmarks from the release-3.0 mesh', c.RELEASE3_ORIGINAL, reg_path):
        for e in json.loads(reg_path.read_text())['elements']:
            registration[e['release4_file_id']] = e
    funcs = {'humerus': humerus_landmarks, 'radius': radius_landmarks, 'ulna': ulna_landmarks}
    raw = {}
    for bone, (r4, r3) in BONES.items():
        raw[bone] = {}
        for label, folder, fid in (('release4', 'release4.0_isa_obj99', r4),
                                   ('release3', 'release3.0_obj95', r3)):
            path = c.original_folder(folder) / (fid + '.obj')
            if not path.exists():
                continue
            v, f, _ = mt.load_obj(path)
            vw, _fw = mt.weld(v, f)
            raw[bone][label] = funcs[bone](vw)
            raw[bone][label]['vertices'] = int(len(vw))
    # carry release-3 points into release-4 coordinates
    table = []
    for bone, (r4, _r3) in BONES.items():
        reg = registration.get(r4)
        a = raw[bone].get('release4', {})
        b = raw[bone].get('release3', {})
        for key in POINT_KEYS:
            if key not in a and key not in b:
                continue
            row = {'bone': bone, 'landmark': key}
            if key in a:
                row['release4_mesh_m'] = [float(x) / 1000 for x in a[key]]
            if key in b and reg:
                rot = np.array(reg['rotation_matrix_r4_to_r3'])
                trans = np.array(reg['translation_mm_r4_to_r3'])
                mapped = rot.T @ (np.asarray(b[key]) - trans)
                row['release3_mesh_in_release4_frame_m'] = [float(x) / 1000 for x in mapped]
                row['release3_mesh_own_frame_m'] = [float(x) / 1000 for x in b[key]]
                if key in a:
                    row['difference_between_meshes_mm'] = float(np.linalg.norm(mapped - a[key]))
            table.append(row)

    def point(bone, key, which='release4'):
        return np.asarray(raw[bone][which][key])

    lengths = {}
    for which in ('release4', 'release3'):
        if which not in raw['humerus']:
            continue
        h, r, u = raw['humerus'][which], raw['radius'][which], raw['ulna'][which]
        entry = {
            'humerus_maximum_length_along_long_axis_m': h['axis_length'] / 1000,
            'humerus_head_centre_to_epicondyle_midpoint_m': float(np.linalg.norm(
                h['humeral_head_centre'] - 0.5 * (h['medial_epicondyle'] + h['lateral_epicondyle']))) / 1000,
            'humerus_epicondylar_width_m': h['epicondylar_width'] / 1000,
            'humeral_head_diameter_m': 2 * h['humeral_head_radius'] / 1000,
            'radius_maximum_length_along_long_axis_m': r['axis_length'] / 1000,
            'radius_head_centre_to_styloid_tip_m': float(np.linalg.norm(
                r['radial_head_centre'] - r['radial_styloid_tip'])) / 1000,
            'radial_head_diameter_m': 2 * r['radial_head_radius'] / 1000,
            'ulna_maximum_length_along_long_axis_m': u['axis_length'] / 1000,
            'ulna_olecranon_tip_to_styloid_tip_m': u['straight_length_olecranon_to_styloid'] / 1000,
        }
        if 'capitellum_centre' in h and 'trochlea_centre' in h:
            mid = 0.5 * (h['capitellum_centre'] + h['trochlea_centre'])
            axis = h['trochlea_centre'] - h['capitellum_centre']
            entry['humerus_head_centre_to_elbow_axis_midpoint_m'] = float(
                np.linalg.norm(h['humeral_head_centre'] - mid)) / 1000
            entry['elbow_axis_unit_capitellum_to_trochlea'] = [
                float(x) for x in axis / np.linalg.norm(axis)]
            entry['elbow_axis_centre_separation_m'] = float(np.linalg.norm(axis)) / 1000
            entry['elbow_axis_angle_to_humerus_long_axis_deg'] = float(np.degrees(np.arccos(
                abs(axis @ h['long_axis_unit']) / np.linalg.norm(axis))))
            entry['elbow_axis_angle_to_epicondylar_line_deg'] = float(np.degrees(np.arccos(abs(
                axis @ (h['medial_epicondyle'] - h['lateral_epicondyle']))
                / (np.linalg.norm(axis) * h['epicondylar_width']))))
            wrist = 0.5 * (r['radial_styloid_tip'] + u['ulnar_styloid_tip'])
            entry['elbow_axis_midpoint_to_styloid_midpoint_m'] = float(
                np.linalg.norm(mid - wrist)) / 1000
        lengths[which] = entry
    out = {
        'units': 'metres unless a key ends in _mm or _deg',
        'frame': 'atlas coordinates: x to subject left, y posterior, z superior; '
                 'release-4.0 positions unless stated',
        'landmarks': table,
        'segment_lengths': lengths,
        'fit_details': {bone: {which: to_jsonable({k: v for k, v in d.items()
                                                   if k not in POINT_KEYS})
                               for which, d in per.items()} for bone, per in raw.items()},
    }
    (c.DATA / 'landmarks.json').write_text(json.dumps(to_jsonable(out), indent=1) + '\n')
    for row in table:
        print(row['bone'], row['landmark'],
              [round(x, 5) for x in row.get('release4_mesh_m', [])],
              'r3->r4', [round(x, 5) for x in row.get('release3_mesh_in_release4_frame_m', [])],
              'diff mm', round(row.get('difference_between_meshes_mm', float('nan')), 2))
    print(json.dumps(lengths, indent=1))
    for bone, per in raw.items():
        for which, d in per.items():
            print(bone, which, {k: to_jsonable(v) for k, v in d.items()
                                if k.endswith('_fit') or k.endswith('radius')
                                or k.endswith('spread_mm')})


if __name__ == '__main__':
    main()
