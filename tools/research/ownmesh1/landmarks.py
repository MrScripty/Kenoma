"""Own-mesh stage 1: the humerus's measures and the ISB frames of the humerus, the ulna and the radius (numpy).

Every rule here is constructed for this stage unless it names its source; the forearm's elbow-end and distal-end
rules are R24a's and R24b's, imported unchanged (`measure.py`).

Humerus
  long axis      the principal axis of the humerus's surface points, pointing distally.
  length         Martin's H1 read two ways (R24a's `max_lengths`): the extent along the long axis, and the largest
                 chord from the proximal to the distal tenth (the osteometric board's maximum length).
  head (GH)      the humeral head's sphere: points of the proximal 30 mm, fitted (algebraic least squares,
                 `../jr13/forearm_lengths.sphere_fit`), then refitted 8 times on the points within 1.5 mm of the
                 last sphere, so that the tuberosities and the neck drop out. Its centre is the ISB's GH, which
                 `wu-isb-upper-limb-2005` (2.2.1) allows to be estimated from CT.
  TEW            R22a's prototype rule (`../r22a/tew_prototype.py`): the distal shaft's axis, a line through the
                 centroids of 2 mm sections 50-110 mm above the distal end, and the largest distance between two
                 surface points of the distal 50 mm projected on the plane normal to it, plus one pixel.
  EL, EM         the two ends of that diameter; the lateral one (EL) is the one nearer the radius. The ISB's "most
                 caudal point" on each epicondyle is not defined for a bone with no posture; the prominences are
                 used (constructed).
ISB frames (`wu-isb-upper-limb-2005`; right arm: Y proximal, X anterior or volar, Z to the right, X = Y x Z)
  humerus        option 1 (2.3.4): O = GH; Y from the midpoint of EL and EM to GH; X normal to the plane EL, EM,
                 GH, forward; Z = X x Y. Option 2 needs the forearm flexed 90 degrees and pronated; these arms are
                 straight, so option 1 is the one their posture allows (the ISB's own advice when the forearm is not
                 available).
  radius         the wrist section's frame (4.3.1), bone landmarks only: O midway between the distal end (the
                 centroid of the radius's distal 6 mm, standing for the ridge between the scaphoid and lunate fossae)
                 and the head's top (the centroid of its proximal 3 mm), moved to the centroid of the bone's section
                 there; Y from the distal point to O (proximal); Z square to Y in the plane through the radial
                 styloid's tip, the sigmoid notch's base (the centroid of the radius's points within 3 mm of the
                 ulna in its distal 25 mm) and O, pointing from the notch towards the styloid; X = Y x Z (volar).
  ulna           the wrist section's frame (4.3.2): O midway between the dome's level and the coronoid tip's level
                 along the ulna's axis, at the centroid of the section there; Y from the dome's centre point (joint
                 round 13's central dome) to O. The ISB's X_u (parallel to X_r in neutral rotation) needs a posture
                 these arms do not have, so X is taken from the bone itself (constructed): the direction from the
                 olecranon tip to the coronoid tip, square to Y (volar); Z = X x Y.
  check          X of the humerus must point away from the olecranon (posterior), the humerus's and the ulna's Z
                 towards the radial head, and the ulna's X the humerus's way (the elbows are straight): a mirrored
                 image or a left arm would fail the first two.
"""
import numpy as np
from scipy.spatial import cKDTree


def unit(v):
    return v / np.linalg.norm(v)


def principal(points):
    c = points.mean(0)
    _, _, vt = np.linalg.svd(points - c, full_matrices=False)
    return c, vt[0]


def sphere_fit(points):
    a = np.c_[2 * points, np.ones(len(points))]
    b = (points ** 2).sum(1)
    x, *_ = np.linalg.lstsq(a, b, rcond=None)
    centre = x[:3]
    return centre, float(np.sqrt(x[3] + centre @ centre))


def head_sphere(H, distal, depth=30.0, band=1.5, rounds=8):
    s = H @ distal
    P = H[s < s.min() + depth]
    c, r = sphere_fit(P)
    for _ in range(rounds):
        res = np.abs(np.linalg.norm(P - c, axis=1) - r)
        Q = P[res < band]
        c, r = sphere_fit(Q)
    res = np.linalg.norm(Q - c, axis=1) - r
    return c, r, float(np.sqrt((res ** 2).mean())), int(len(Q))


def hull(points):
    pts = sorted(map(tuple, points))
    if len(pts) <= 2:
        return np.array(pts)

    def cross(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    lower, upper = [], []
    for p in pts:
        while len(lower) >= 2 and cross(lower[-2], lower[-1], p) <= 0:
            lower.pop()
        lower.append(p)
    for p in reversed(pts):
        while len(upper) >= 2 and cross(upper[-2], upper[-1], p) <= 0:
            upper.pop()
        upper.append(p)
    return np.array(lower[:-1] + upper[:-1])


def plane_basis(u):
    a = np.array([1.0, 0, 0]) if abs(u[0]) < 0.9 else np.array([0, 1.0, 0])
    e1 = unit(np.cross(u, a))
    return e1, np.cross(u, e1)


def tew(H, distal, pixel, radius_pts):
    """(width, EL, EM, distal-shaft axis pointing distally)."""
    s = H @ distal
    end = s.max()
    sel = (s > end - 110.0) & (s < end - 50.0)
    cents = []
    for lev in np.arange(end - 110.0, end - 50.0, 2.0):
        m = sel & (np.abs(s - lev - 1.0) <= 1.0)
        if m.sum() > 20:
            cents.append(H[m].mean(0))
    _, u = principal(np.array(cents))
    u = u if u @ distal > 0 else -u
    D = H[(H @ u) > (H @ u).max() - 50.0]
    e1, e2 = plane_basis(u)
    q = np.c_[D @ e1, D @ e2]
    h = hull(q)
    dd = np.linalg.norm(h[:, None, :] - h[None, :, :], axis=2)
    i, j = np.unravel_index(np.argmax(dd), dd.shape)
    a = D[int(np.argmin(np.linalg.norm(q - h[i], axis=1)))]
    b = D[int(np.argmin(np.linalg.norm(q - h[j], axis=1)))]
    rc = radius_pts.mean(0)
    el, em = (a, b) if np.linalg.norm(a - rc) < np.linalg.norm(b - rc) else (b, a)
    return float(dd[i, j] + pixel), el, em, u


def frame(origin, y, z_hint):
    """Right-handed frame: Y given, Z square to Y towards z_hint, X = Y x Z. 4x4, columns X, Y, Z, O."""
    y = unit(y)
    z = unit(z_hint - (z_hint @ y) * y)
    x = np.cross(y, z)
    T = np.eye(4)
    T[:3, 0], T[:3, 1], T[:3, 2], T[:3, 3] = x, y, z, origin
    return T


def section_centroid(P, a, level, half=2.0):
    s = P @ a
    return P[np.abs(s - level) < half].mean(0)


def humerus_frame(gh, el, em):
    y = gh - (el + em) / 2
    return frame(gh, y, el - em)


def radius_frame(R, U, a_r):
    """a_r: the radius's long axis pointing distally."""
    s = R @ a_r
    dist = R[s > s.max() - 6.0].mean(0)
    prox = R[s < s.min() + 3.0].mean(0)
    o = section_centroid(R, a_r, ((dist + prox) / 2) @ a_r)
    rs = R[int(np.argmax(s))]
    near = R[(s > s.max() - 25.0)]
    su = U @ a_r
    Ud = U[su > s.max() - 35.0]
    dist_u, _ = cKDTree(Ud).query(near)
    notch = near[dist_u < 3.0].mean(0)
    y = o - dist
    n = np.cross(rs - o, notch - o)
    z = unit(np.cross(unit(y), n))
    if z @ (rs - notch) < 0:
        z = -z
    return frame(o, y, z), {"RS": rs, "sigmoid_notch_base": notch, "radius_distal_centre": dist,
                            "radius_head_top_centre": prox}


def ulna_frame(U, a_u, dome_pt, cor, olec):
    s = U @ a_u
    o = section_centroid(U, a_u, (dome_pt @ a_u + cor @ a_u) / 2)
    y = o - dome_pt
    x_hint = cor - olec
    yu = unit(y)
    x = unit(x_hint - (x_hint @ yu) * yu)
    z = np.cross(x, yu)
    T = np.eye(4)
    T[:3, 0], T[:3, 1], T[:3, 2], T[:3, 3] = x, yu, z, o
    us = U[int(np.argmax(s))]
    return T, {"US": us, "ulnar_dome_centre": dome_pt, "coronoid_tip": cor, "olecranon_tip": olec}


def dome_point(U, a, within=3.0):
    """Joint round 13's central dome as a point: the most distal point of the ulna's distal 15 mm within `within` mm
    of the line through that 15 mm's centroid (`../r24b/elbow_wrist_ct.dome`)."""
    s = U @ a
    head = U[s > s.max() - 15.0]
    off = head - head.mean(0)
    off = off - np.outer(off @ a, a)
    cand = head[np.linalg.norm(off, axis=1) < within]
    return cand[int(np.argmax(cand @ a))]
