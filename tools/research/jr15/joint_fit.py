#!/usr/bin/env python3
"""Joint round 15, part 2: one fit of every measured relation of the distal forearm and wrist.

    python3 -I tools/research/jr15/joint_fit.py [--floor MM [--floor-offset MM]] [--start FILE [--both-starts]]
                                                [--only I,J] [--druj-seat] [--write]
                                                              (numpy; .tools/opensim-env/bin/python3)

Joint round 16 (reports/joint-round16.md) added the non-penetration floor on the radio-ulnar space (`--floor`), the
ulnar styloid's shape change `s` and its relation, the measured SD of ulna - radius, Doornberg's rule for the radial
head against the coronoid, and three reported elbow-end relations (R24a); the adopted run is
`--floor 0.38 --start tools/research/jr16/in_jr15_fit.json --write`.

The lead's brief (2026-11-27): a correction must satisfy the measured relations together, each weighted by its
measured spread, not trade one for another. This script fits, by weighted least squares, the candidate corrections

  c   the ulna shortened along its line by the arm builder's ramp (`ulna_length.rs`), mm;
  L   the radius lengthened distally (its distal end, the carpus and the hand moved along its distal-shaft axis), mm;
  p   the radius re-placed distally as a whole along the forearm's axis (the radial head moves with it), mm;
  dr, dv  the ulnar head moved towards the radius (dr, the radius frame's radial axis) and volarly (dv), square to
      the ulna's line, by the same ramp as c (seating the head in the sigmoid notch), mm;
  carpus  each carpal translated from carpus round 1's pose (24 unknowns; attitudes kept),

alone and in combination, against these relations (`ct_relations.json` for the three CT wrists, and the sources
named in RELATIONS below):

  ulnar variance; the radius's and the ulna's maximum lengths and their difference; the radial head against the
  coronoid; the ulnar head's place on the radius; the distal radio-ulnar joint's space; the lunate's place on the
  ulnar head; every carpal's place on the radius; the 17 carpal joint spaces.

Each residual is (model - measured mean) / measured SD. Where only the three wrists measure a quantity, the SD is
theirs (sample SD), with a floor (0.10 mm for a joint space, 0.5 mm for a position; judgement: the CT's
segmentation, smoothing and registration are not better than that). Where a population measures it, the
population's spread is used (stated per relation). The misfit is the sum of squares; the candidates are compared by
it and by AIC = misfit + 2 x (number of free unknowns), so that a correction is chosen only if it pays for itself.

Model, in the atlas frame (atlas millimetres; the line model's frame, in which the carpus is seated):
  - surfaces sampled 0.4 mm apart, each point with its outward normal; a joint space is the soft minimum
    of each point's signed distance to the other surface (negative inside, so an overlap is seen), its gradient
    the soft minimum's (tau = 0.03 mm), so that the fit is smooth; the chosen optimum is then re-measured with the closest-surface gap (`carpus_reseat.gap`);
  - at the wrist, c, L, p, dr and dv move the ulna's distal end relative to the radius and the carpus rigidly (the
    ramp is 1 over the ulna's distal 25 mm, where every wrist relation lies);
  - the variance is joint round 11's rule along the radius's own distal-shaft axis (`forearm_lengths.dome_and_rim`),
    read on 0.5 mm samples for the atlas and the three CT wrists alike.
Joint round 18 (reports/joint-round18.md; the lead's decision 1 of 2026-11-28), `--druj-seat`: the distal radio-ulnar
joint's seat against its cartilage, in this fit (`../jr18/druj_seat.py`). The CT wrists' closest-surface radio-ulnar
space (0.22 mm) is not weighed: CT surfaces read the bone space below the cartilage the joints carry (the bias test,
`../jr18/ct_gaps.py`, `../jr18/multis_gaps.py`), so it is replaced by the least bone space through the range against
the cartilage (1.28 +/- 0.18 mm), with `matsuki2010`'s offset and translation and the spread through the range as
relations, and two more unknowns, `ad` and `ar`, the forearm axis's distal point moved dorsally and radially (their
derivatives, and those of c, dr and dv in these relations, are finite differences). The CT space is printed beside.
Joint round 19 (reports/joint-round19.md; the lead's decision 2 of 2026-11-28), `--ct-bias FILE`: every CT joint-space
relation (the 17 carpal spaces and the distal radio-ulnar space) corrected for the CT surfaces' measured bias, like for
like: FILE (`../jr19/out_ct_bias.json`, written by `../jr19/ct_bias.py`) gives each pair's shift (added to the CT
mean) and the shift's uncertainty (added to the CT SD in quadrature); derived. `--hold-built` holds every candidate's
unknowns that are not free at the built model's values (`out_joint_fit.json`), so that `--only 1` re-seats the carpus
alone against the built ulna (the lead's decision 1: the DRUJ seat waits for bones reshaped from CT). `--out FILE`
writes the `--write` output there instead of `out_joint_fit.json`.
Optimiser: Levenberg-Marquardt with analytic derivatives. `--write` writes `out_joint_fit.json` (the candidates and
the chosen one's unknowns); the printout is `out_joint_fit.txt`.
"""
import json
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
for sub in ("carpus1", "r19a", "r14", "jr13", "jr11"):
    sys.path.insert(0, os.path.join(HERE, "..", sub))
import atlas_obj  # noqa: E402
sys.path.insert(0, os.path.join(HERE, "..", "ownmesh4"))
import variant_bones as VB  # noqa: E402
import r19a_lib as R19  # noqa: E402
import forearm_lengths as FL  # noqa: E402
from druj_relation import densify  # noqa: E402

ATLAS = {"Scaphoid": "FJ3383", "Lunate": "FJ3374", "Triquetrum": "FJ3390", "Pisiform": "FJ3382",
         "Trapezium": "FJ3388", "Trapezoid": "FJ3389", "Capitate": "FJ3361", "Hamate": "FJ3367",
         "Radius": "FJ3349", "Ulna": "FJ3391"}
CARPALS = ["Scaphoid", "Lunate", "Triquetrum", "Pisiform", "Trapezium", "Trapezoid", "Capitate", "Hamate"]
W = np.array([[0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]])  # world = W atlas
TAU = 0.03
SPACING = 0.4
FLOOR_GAP = 0.10
DEEPEST = 1.5
FLOOR_POS = 0.5
SCALARS = ["c", "L", "p", "dr", "dv", "s", "o", "ad", "ar"]
DRUJ_FD = ("c", "dr", "dv", "ad", "ar")
DRUJ_STEP = 0.05
# Joint round 16 (R24a, then R24b; the lead's items of 2026-11-28): `s` is a local shape change of the ulnar styloid,
# its points moved distally along the ulna's own principal axis (the frame of its M1) by s x w, w = clamp((rho -
# STYLOID_INNER) / (STYLOID_OUTER - STYLOID_INNER)) x clamp(1 - (tip - level) / STYLOID_LENGTH), rho the distance
# from the head's centroid line (constructed: the central dome, within 3 mm of that line, does not move). It enters
# the styloid's projection, the ulna's M1 and, through the dome rule, the variance. `o` moves the olecranon's tip
# region proximally along the ulna's axis (R24b section 6 item 3): it enters the ulna's M1, the difference and the
# olecranon-to-coronoid span, and nothing at the wrist.
STYLOID_INNER, STYLOID_OUTER, STYLOID_LENGTH = 3.0, 4.0, 8.0
# Joint round 16 (`--floor MM`): a non-penetration floor on the distal radio-ulnar space, the cartilage between the
# bones (reports/joint-round16.md section 2). Below the floor a hinge residual (floor - space) / FLOOR_SD is added,
# for the line model's radius and for the radius slid by the seated elbow's `radius_slide`, whichever is nearer;
# above it the residual is 0. `--floor-offset MM` raises the floor that the fit's sampled gap must meet, so that the
# closest-surface gap (`write_seating.py`) meets the floor itself. The hinge is stiffened in stages (FLOOR_STAGES),
# each fit starting from the last, so that the optimiser is not stalled at the floor's edge (constructed: the first
# run with the stiff hinge alone stopped in local minima, a superset of unknowns fitting worse than its subset).
# `--start FILE` starts every candidate's free unknowns from a fit file's values (out_joint_fit.json's schema);
# `--both-starts` fits each candidate from that file and from zero and keeps the lower misfit (the floor's hinge
# leaves local minima: in this round's first runs a superset of unknowns fitted worse than its subset).
FLOOR_SD = 0.03
FLOOR_STAGES = (0.1, FLOOR_SD)
ITERS = 120


def floor_arg(name):
    return float(sys.argv[sys.argv.index(name) + 1]) if name in sys.argv else None

# Relations measured in populations (mean, SD, source, how).
RELATIONS = {
    # The three CT wrists' mean is the target (the carpus comes from the same wrists); their SD (0.17 mm, n = 3)
    # cannot stand for a person's spread: the healthy 3-D distribution's SD is used (joint round 12: cone-beam CT,
    # 121 wrists, -1.6 +/- 1.5 mm; `waris2023uv`).
    "variance_sd": (1.5, "waris2023uv (joint-round12.md): 3-D CT, 121 wrists, SD 1.5 mm"),
    # Ulna minus radius, Martin M1: the four populations' means (joint-round13.md 1.1: Edo Japanese 18.0, Korean
    # 16.6, Thai 17.6 and 16.5); a person's SD is not reported for adults. Derived: the radius/ulna ratio's SD is at
    # least 0.010 within an age group (wu2022ru, children, AP radiographs), times the radius's 237.5 mm.
    # Joint round 16 (R24a): the SD is hong2021's per-donor SD of ulna - radius (132 Korean donors, CT, S1 workbook;
    # the mean of its four side-and-sex groups, 3.11-3.43), replacing joint round 15's derived 2.4 mm.
    # Joint round 18: MULTIS's own ulna - radius on whole bones is 17.40 +/- 2.48 mm (n 9, own-mesh stage 1; R24b's
    # slabs read 18.05); the SD stays hong2021's (n 132 against 9).
    "difference": (17.2, 3.17, "suzuki1967edo, hong2021, duangto2020, gocha2013 (means); SD hong2021 per donor"),
    # The ulnar styloid's tip beyond the head's central dome (within 3 mm of the head's centroid line), along each
    # radius's own distal-shaft axis on 0.5 mm samples (joint round 13's rule); the three CT wrists' mean and SD
    # (R24a: 1.30, 2.00, 2.94), recomputed from the CT in `targets`. Derived (n 3).
    # R24b supersedes R24a's 2.08 +/- 0.82 (read along the radius's shaft against an atlas read along the forearm
    # axis: unlike frames): along the ulna's own axis, MULTIS n 9 reads 2.55 +/- 1.86, the atlas 0.44.
    "styloid": (2.55, 1.86, "multis-simtk n 9 (4 F 5 M, 39-65 y), joint round 13's rule along the ulna's own axis "
                "(R24b section 4)"),
    # R24b section 6 item 3: the olecranon tip to the coronoid tip along the ulna's axis, MULTIS n 9.
    "olecranon_span": (27.46, 1.52, "multis-simtk n 9, R24b's rule (`../r24b/elbow_wrist_ct.py`)"),
    # The lengths for a 172.8 cm man (hong2021's proportions 0.139 and 0.149 of stature); the regression SE about
    # 13 mm (joint-round13.md 1.1).
    "radius_m1": (240.2, 13.0, "hong2021 proportion x the atlas's stature; SE 13 mm"),
    "ulna_m1": (257.5, 13.0, "hong2021 proportion x the atlas's stature; SE 13 mm"),
    # The radial head's top proximal of the coronoid tip (+ = coronoid distal): doornberg2006 0.8-0.9 mm (n 17,
    # abstract) and vanriet2007 -0.02 mm (range -1.24 to +0.97, n 8, abstract), n-weighted; SD derived from van Riet's
    # range over 8 arms (range / 3).
    "head_coronoid": (0.57, 0.74, "doornberg2006, vanriet2007 (n-weighted mean; SD from van Riet's range)"),
}

# Reported beside the fit, not weighed and with no unknown (R24a section 4, the lead's item 3): mean, SD, source.
REPORTED = {
    # Joint round 18 (the lead, 2026-11-28): own-mesh stage 1's whole bones of the nine donors
    # (reports/ownmesh-stage1.md); R24b's wrist slabs had cut off the radial styloid of donors 005 and 006 (7.23 +/-
    # 1.60 before).
    "radial styloid beyond the distal rim": (7.92, 1.79, "multis-simtk n 9, whole bones (own-mesh stage 1; R24b's "
                                             "slabs 7.23 +/- 1.60); andreassen2026data 6.73 +/- 1.35"),
    "olecranon tip beyond the radial head's top, ulna's axis": (29.78, 1.65, "multis-simtk n 9 (R24b)"),
    "coronoid tip beyond the radial head's top, ulna's axis": (-2.32, 0.94, "multis-simtk n 9 (R24b; rotation-"
                                                                         "dependent)"),
    "coronoid tip beyond the head's rim plane (R24b's Doornberg rule)": (-2.42, 1.12, "multis-simtk n 9 (R24b)"),
    "trochlear notch arc": (189.6, 8.7, "multis-simtk n 9 (R24b)"),
}


def unit(v):
    return v / np.linalg.norm(v)


def near(P, Q, margin=1.5, mask=False):
    """The points of P whose distance to the point set Q is within `margin` of the least such distance."""
    d = np.empty(len(P))
    for i in range(0, len(P), 2000):
        d[i:i + 2000] = np.sqrt(((P[i:i + 2000, None, :] - Q[None, :, :]) ** 2).sum(-1)).min(1)
    keep = d < d.min() + margin
    return keep if mask else P[keep]


def contact(A, B, margin=3.0):
    """Indices of the points of A and of B within `margin` of the two sets' closest approach (a coarse pass)."""
    lo, hi = B.min(0) - 6.0, B.max(0) + 6.0
    ia = np.nonzero(np.all((A > lo) & (A < hi), axis=1))[0]
    lo, hi = A.min(0) - 6.0, A.max(0) + 6.0
    ib = np.nonzero(np.all((B > lo) & (B < hi), axis=1))[0]
    if len(ia) == 0 or len(ib) == 0:
        return ia, ib
    return ia[near(A[ia], B[ib][::8], margin, True)], ib[near(B[ib], A[ia][::8], margin, True)]


def sampled(V, F, spacing):
    """The surface sampled about `spacing` apart over its triangles, each point with its triangle's outward unit
    normal (the mesh's orientation is taken from the sign of its enclosed volume)."""
    V = np.asarray(V, float)
    F = np.asarray(F)
    a, b, c = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    n = np.cross(b - a, c - a)
    if np.einsum("ij,ij->i", a, n).sum() < 0:
        n = -n
    n /= np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]
    pts, nrm = [], []
    for k in range(len(F)):
        m = int(np.ceil(max(np.linalg.norm(b[k] - a[k]), np.linalg.norm(c[k] - a[k]),
                            np.linalg.norm(c[k] - b[k])) / spacing))
        m = max(m, 1)
        i, j = np.meshgrid(np.arange(m + 1), np.arange(m + 1))
        keep = i + j <= m
        u, w = i[keep] / m, j[keep] / m
        pts.append(a[k] + np.outer(u, b[k] - a[k]) + np.outer(w, c[k] - a[k]))
        nrm.append(np.repeat(n[k][None, :], len(u), 0))
    return np.concatenate(pts), np.concatenate(nrm)


def winding(P, V, F):
    """Generalised winding number of the closed triangle mesh (V, F) about each point of P (1 inside, 0 outside)."""
    out = np.zeros(len(P))
    A, B, C = V[F[:, 0]], V[F[:, 1]], V[F[:, 2]]
    for i in range(0, len(P), 256):
        p = P[i:i + 256, None, :]
        a, b, c = A[None] - p, B[None] - p, C[None] - p
        la, lb, lc = (np.linalg.norm(x, axis=2) for x in (a, b, c))
        num = np.einsum("ijk,ijk->ij", a, np.cross(b, c))
        den = (la * lb * lc + np.einsum("ijk,ijk->ij", a, b) * lc + np.einsum("ijk,ijk->ij", b, c) * la
               + np.einsum("ijk,ijk->ij", c, a) * lb)
        out[i:i + 256] = np.arctan2(num, den).sum(1) / (2 * math.pi)
    return out


def softgap(a, b, mesh_a, mesh_b):
    """Signed gap between two surfaces sampled as points (both already reduced to their contact regions), and its
    gradient with respect to a translation of b. Each point's distance to the other surface's nearest point is
    negative when the point lies inside that surface (the generalised winding number, as carpus_reseat.gap); the
    gap is the least of them, and its gradient the soft minimum's (tau), so that the fit is smooth. `mesh_a` and
    `mesh_b` are (vertices, triangles) where the points are."""
    if len(a) == 0 or len(b) == 0:
        return 10.0, np.zeros(3)
    d2 = ((b[None, :, :] - a[:, None, :]) ** 2).sum(-1)
    ia = d2.argmin(0)  # for each b point, its nearest a point
    jb = d2.argmin(1)  # for each a point, its nearest b point
    rb, ra = b - a[ia], a - b[jb]
    db, da = np.linalg.norm(rb, axis=1), np.linalg.norm(ra, axis=1)
    sb, sa = db.copy(), da.copy()
    close_b, close_a = db < DEEPEST, da < DEEPEST
    if close_b.any():
        inside = winding(b[close_b], *mesh_a) > 0.5
        sb[np.nonzero(close_b)[0][inside]] *= -1.0
    if close_a.any():
        inside = winding(a[close_a], *mesh_b) > 0.5
        sa[np.nonzero(close_a)[0][inside]] *= -1.0
    vals = np.concatenate([sb, sa])
    m = vals.min()
    w = np.exp(-(vals - m) / TAU)
    w /= w.sum()
    # d sb / d(translation of b) = rb / sb; d sa / d(translation of b) = -ra / sa
    grad = (w[:len(sb), None] * rb / np.where(np.abs(sb) > 1e-9, sb, 1e-9)[:, None]).sum(0) \
        - (w[len(sb):, None] * ra / np.where(np.abs(sa) > 1e-9, sa, 1e-9)[:, None]).sum(0)
    return m, grad


class Model:
    def __init__(self):
        with open(os.path.join(ROOT, "models/atlas/bodyparts3d/carpus_seating.json")) as fh:
            seating = json.load(fh)
        # own-mesh stage 4a: `--relations FILE`, the CT wrists carried onto another radius (`ct_relations.py --out`)
        relations = sys.argv[sys.argv.index("--relations") + 1] if "--relations" in sys.argv else \
            os.path.join(HERE, "ct_relations.json")
        with open(relations) as fh:
            self.ct = json.load(fh)
        ax = seating["rcs_axes_in_atlas"]
        self.RR = np.array([ax["ulnar"], ax["volar"], ax["distal"]]).T  # columns: RCS axes in atlas
        self.distal = np.array(ax["distal"])
        adopted = seating["adopted"]
        self.windows = [tuple(k.split("-")) for k in adopted["gaps_mm"]]
        mesh = {b: atlas_obj.load(f) for b, f in ATLAS.items()}
        self.pts, self.nrm, self.cent, self.meshes = {}, {}, {}, {}
        for b, (V, F) in mesh.items():
            V = np.array(V, float)
            if b in CARPALS:
                R = np.array(adopted["bones"][b]["rotation"])
                t = np.array(adopted["bones"][b]["translation"])
                V = V @ R.T + t
            self.pts[b], self.nrm[b] = sampled(V, F, SPACING)
            self.meshes[b] = (V, np.array(F))
            if b in CARPALS:
                self.cent[b] = np.array(R19.centroid_volume([tuple(v) for v in V], F)[1])
        self.vertices = {b: np.array(mesh[b][0], float) for b in ("Ulna",)}
        # the ulna's line, the radius's distal-shaft axis, the forearm's axis (atlas frame)
        with open(VB.landmarks_path(os.path.join(ROOT, "models/atlas/bodyparts3d/landmarks.json"))) as fh:
            marks = {e["landmark"]: np.array(e["release4_mesh_m"]) * 1e3
                     for e in json.load(fh)["landmarks"] if "release4_mesh_m" in e}
        self.olecranon, styloid = marks["olecranon_tip"], marks["ulnar_styloid_tip"]
        self.a_u = unit(styloid - self.olecranon)
        self.ulna_length = float(np.linalg.norm(styloid - self.olecranon))
        with open(VB.arm_path("elbow-seated.json")) as fh:
            seat = json.load(fh)["seating"]
        rot = np.array(seat["ulna"]["rotation"])
        # own-mesh stage 4a: in the variant's `hand` frame the world's directions are pulled back by the hand's move
        pull = self.pull = np.array(VB.hand_pullback())
        self.a_x = unit(pull @ (W.T @ (rot.T @ -np.array(seat["forearm_axis"]))))
        # the seated elbow's further slide of the radius on the ulna, atlas mm (for the floor)
        self.slide = pull @ (W.T @ (rot.T @ np.array(seat["radius_slide"]))) * 1e3
        self.floor = floor_arg("--floor")
        self.floor_offset = floor_arg("--floor-offset") or 0.0
        self.floor_sd = FLOOR_SD
        self.radius_dense = densify(np.array(mesh["Radius"][0], float), np.array(mesh["Radius"][1]), 0.5)
        self.ulna_dense = densify(np.array(mesh["Ulna"][0], float), np.array(mesh["Ulna"][1]), 0.5)
        self.a_s = FL.shaft_axis(self.radius_dense, self.distal)
        radial = -self.RR[:, 0]
        self.r_hat = unit(radial - self.a_u * (radial @ self.a_u))
        self.v_hat = np.cross(self.a_u, self.r_hat)
        if self.v_hat @ self.RR[:, 1] < 0:
            self.v_hat = -self.v_hat
        # distal regions for the radio-ulnar joint (45 mm, as joint_reseat.py)
        sr, su = self.pts["Radius"] @ self.distal, self.pts["Ulna"] @ self.distal
        self.radius_end = self.pts["Radius"][sr > sr.max() - 45.0]
        self.radius_end_n = self.nrm["Radius"][sr > sr.max() - 45.0]
        self.ulna_end = self.pts["Ulna"][su > su.max() - 45.0]
        self.ulna_end_n = self.nrm["Ulna"][su > su.max() - 45.0]
        sv = self.vertices["Ulna"] @ self.distal
        self.head0 = self.vertices["Ulna"][sv > sv.max() - 12.0].mean(0)
        # the variance and its frame at no correction
        tip, rim, *_ = FL.dome_and_rim(self.radius_dense, self.ulna_dense, self.a_s)
        self.V0 = tip - rim
        self.lengths0 = (FL.max_length(self.radius_dense)[0], FL.max_length(self.ulna_dense)[0])
        self.H0_jr13 = self.head_coronoid_jr13()
        self.H0_plate = self.head_coronoid()
        # the styloid's shape change (joint round 16): its effect, per mm, on the relations it enters; the projection
        # is read along the ulna's own principal axis (R24b)
        _, a_ulna = FL.principal(self.ulna_dense)
        self.a_ulna = a_ulna if a_ulna @ self.distal > 0 else -a_ulna
        moved = self.styloid_moved(self.ulna_dense, 1.0)
        self.S0 = -FL.central_dome(self.ulna_dense, self.a_ulna)
        self.S0_shaft = -FL.central_dome(self.ulna_dense, self.a_s)
        self.k_styloid = -FL.central_dome(moved, self.a_ulna) - self.S0
        self.k_m1 = FL.max_length(moved)[0] - self.lengths0[1]
        tip1, rim1, *_ = FL.dome_and_rim(self.radius_dense, moved, self.a_s)
        self.k_variance = (tip1 - rim1) - self.V0
        # the reported relations, on the atlas (no unknown moves them but p, for the olecranon)
        _, rim, styloid, *_ = FL.dome_and_rim(self.radius_dense, self.ulna_dense, self.a_s)
        self.radial_styloid = styloid - rim
        # the atlas's elbow end by R24b's rules (seated frame; `../r24b/out_elbow_wrist_ct.json`)
        with open(os.path.join(HERE, "..", "r24b", "out_elbow_wrist_ct.json")) as fh:
            atlas_end = VB.elbow_end(next(r for r in json.load(fh)["arms"] if "atlas" in r["name"]))
        self.notch_arc = atlas_end["notch_arc_deg"]
        # the relation to doornberg2006 is read by R24b's rule (the coronoid tip along the normal of the plane fitted
        # to the head's rim), the rule its MULTIS values use; this script's plate rule is printed beside it
        self.H0 = atlas_end["coronoid_beyond_head_plane_doornberg"]
        self.olecranon0 = atlas_end["olecranon_beyond_head_top_on_ulna_axis"]
        self.coronoid_top0 = atlas_end["coronoid_beyond_head_top_on_ulna_axis"]
        self.span0 = self.olecranon0 + self.coronoid_top0
        self.coronoid_plane0 = atlas_end["coronoid_beyond_head_plane_doornberg"]
        self.regions = {}
        self.druj = None
        if "--druj-seat" in sys.argv:
            sys.path.insert(0, os.path.join(HERE, "..", "jr18"))
            import druj_seat
            with open(os.path.join(HERE, "out_joint_fit.json")) as fh:
                built = json.load(fh)["scalars_mm"]
            # the built model's correction (the fit the arm builder has applied); its axis is ad = ar = 0
            self.built = {k: built.get(k, 0.0) for k in SCALARS}
            self.druj_mod = druj_seat
            self.druj = druj_seat.DrujSeat(self.u(self.built))
        self.targets()

    def region(self, key, A, B, rel):
        """The contact region of a pair, recomputed when the pair has moved 1 mm since it was found."""
        found = self.regions.get(key)
        if found is None or np.linalg.norm(rel - found[0]) > 1.0:
            ia, ib = contact(A, B)
            found = (np.array(rel, float), ia, ib)
            self.regions[key] = found
        return found[1], found[2]

    def styloid_moved(self, P, amount):
        """P (ulna points) with the styloid's shape change of `amount` mm (see STYLOID_INNER), along the ulna's axis."""
        a = self.a_ulna
        level = P @ a
        tip = level.max()
        centre = P[level > tip - 15.0].mean(0)
        off = P - centre
        off = off - np.outer(off @ a, a)
        rho = np.linalg.norm(off, axis=1)
        w = (np.clip((rho - STYLOID_INNER) / (STYLOID_OUTER - STYLOID_INNER), 0.0, 1.0)
             * np.clip(1.0 - (tip - level) / STYLOID_LENGTH, 0.0, 1.0))
        return P + amount * w[:, None] * a

    def head_coronoid(self):
        """The coronoid against the radial head by `doornberg2006`'s definition (joint round 16, R24a section 4.6):
        the tip of the coronoid's central ridge against the plane of the radial head's articular rim, along the
        forearm axis (+ = coronoid distal), atlas frame, the joint-centre frame of joint round 15 (constructed rule):
        - the rim: the crest of the head's proximal edge, the most proximal point in each 15 deg sector about the
          head's centroid line among the points within 4 mm of the head's most proximal level and at least 0.8 of
          its largest radius off that line; the plane resting on them (a plate laid on the head: the crests'
          least-squares orientation, moved proximally until every crest lies on or distal of it); its level where
          the head's centroid line meets it (the least-squares plane's own level is kept as `rim_mean_level`, a
          sensitivity);
        - the central ridge: among the ulna points in front of the head (as joint round 13's rule), those within
          2 mm (across the notch, square to the forearm axis and the front) of the middle of the coronoid's
          proximal 3 mm; its tip is their most proximal level."""
        d = self.a_x
        su, sr = self.ulna_dense @ d, self.radius_dense @ d
        olecranon, head_top = su.min(), sr.min()
        head = self.radius_dense[sr < head_top + 10.0]
        hc = head.mean(0)
        top = self.radius_dense[sr < head_top + 4.0]
        off = top - hc
        off = off - np.outer(off @ d, d)
        rho = np.linalg.norm(off, axis=1)
        e1 = unit(np.cross(d, [1.0, 0.0, 0.0] if abs(d[0]) < 0.9 else [0.0, 1.0, 0.0]))
        e2 = np.cross(d, e1)
        sector = np.floor((np.degrees(np.arctan2(off @ e2, off @ e1)) + 180.0) / 15.0).astype(int)
        outer = rho > 0.8 * rho.max()
        crests = []
        for k in range(24):
            sel = outer & (sector == k)
            if sel.any():
                crests.append(top[sel][np.argmin(top[sel] @ d)])
        rim = np.array(crests)
        c = rim.mean(0)
        n = np.linalg.svd(rim - c, full_matrices=False)[2][2]
        n = n if n @ d > 0 else -n
        # the head's centroid line hc + t d meets the plane n.(x - c) = 0
        t = float(n @ (c - hc)) / float(n @ d)
        mean_level = float((hc + t * d) @ d)
        # the plate: the same orientation through the most proximal crest
        c0 = rim[np.argmin(rim @ n)]
        t = float(n @ (c0 - hc)) / float(n @ d)
        rim_level = float((hc + t * d) @ d)
        ant = self.pull @ (W.T @ np.array([1.0, 0.0, 0.0]))
        ant = unit(ant - d * (ant @ d))
        across = np.cross(d, ant)
        centre = self.radius_dense[sr < head_top + 20.0].mean(0)
        front = self.ulna_dense[((self.ulna_dense - centre) @ ant > 0) & (su < head_top + 40.0)
                                & (su > olecranon + 10.0)]
        lev = front @ d
        band = front[lev < lev.min() + 3.0]
        middle = float(np.median(band @ across))
        ridge = front[np.abs(front @ across - middle) < 2.0]
        self.rim_tilt_deg = float(np.degrees(np.arccos(min(1.0, abs(n @ d)))))
        self.rim_below_top = rim_level - head_top
        self.rim_mean_below_top = mean_level - head_top
        return float((ridge @ d).min() - rim_level)

    def head_coronoid_jr13(self):
        """The coronoid tip relative to the radial head's top along the forearm axis (+ = coronoid distal), atlas
        frame (joint round 13's rule, `forearm_lengths.py`, without the seated elbow's slide); joint rounds 13-15."""
        d = self.a_x
        su, sr = self.ulna_dense @ d, self.radius_dense @ d
        olecranon, head_top = su.min(), sr.min()
        ant = self.pull @ (W.T @ np.array([1.0, 0.0, 0.0]))
        ant = unit(ant - d * (ant @ d))
        centre = self.radius_dense[sr < head_top + 20.0].mean(0)
        front = self.ulna_dense[((self.ulna_dense - centre) @ ant > 0) & (su < head_top + 40.0) & (su > olecranon + 10.0)]
        return float((front @ d).min() - head_top)

    def targets(self):
        parts = self.ct["participants"]
        rcs = lambda v: self.RR.T @ np.asarray(v)  # noqa: E731
        self.rel = []  # (name, kind, mean, sd)
        for b in CARPALS:
            vals = np.array([rcs(parts[p]["carpals"][b]) for p in "123"])
            for k, axis in enumerate("xyz"):
                self.rel.append((f"{b} on the radius, {axis}", "pos", vals[:, k].mean(),
                                 max(vals[:, k].std(ddof=1), FLOOR_POS)))
        heads = np.array([rcs(parts[p]["ulnar_head"]) for p in "123"])
        for k, axis in enumerate("xyz"):
            self.rel.append((f"ulnar head on the radius, {axis}", "head", heads[:, k].mean(),
                             max(heads[:, k].std(ddof=1), FLOOR_POS)))
        lh = np.array([rcs(parts[p]["carpals"]["Lunate"]) - rcs(parts[p]["ulnar_head"]) for p in "123"])
        for k, axis in enumerate("xyz"):
            self.rel.append((f"lunate on the ulnar head, {axis}", "lunate_head", lh[:, k].mean(),
                             max(lh[:, k].std(ddof=1), FLOOR_POS)))
        bias = None
        if "--ct-bias" in sys.argv:
            with open(sys.argv[sys.argv.index("--ct-bias") + 1]) as fh:
                bias = json.load(fh)["pairs"]
        self.bias = bias
        for a, b in self.windows + [("Radius", "Ulna")]:
            vals = np.array([parts[p]["spaces"][f"{a}-{b}"] for p in "123"])
            name = "distal radio-ulnar space" if a == "Radius" else f"{a}-{b} space"
            mean, sd = vals.mean(), max(vals.std(ddof=1), FLOOR_GAP)
            if bias is not None:
                # joint round 19: the CT surfaces' bias, like for like (module docstring)
                shift = bias[f"{a}-{b}"]
                mean, sd = mean + shift["shift_mm"], math.hypot(sd, shift["sd_mm"])
            self.rel.append((name, ("gap", a, b), mean, sd))
        if self.druj is not None:
            # joint round 18: the CT's closest-surface radio-ulnar space is reported, not weighed (module docstring)
            self.ct_druj = next(r for r in self.rel if r[0] == "distal radio-ulnar space")
            self.rel = [r for r in self.rel if r[0] != "distal radio-ulnar space"] + self.druj_mod.DrujSeat.relations()
        ct_v, ct_s = [], []
        for p in (1, 2, 3):
            rv, rt = R19.load_stl(R19.COMMITTED, str(p), "Radius")
            uv, ut = R19.load_stl(R19.COMMITTED, str(p), "Ulna")
            r = densify(np.array(rv), np.array(rt), 0.5)
            u = densify(np.array(uv), np.array(ut), 0.5)
            a = FL.shaft_axis(r, np.array([0.0, 0.0, 1.0]))
            tip, rim, *_ = FL.dome_and_rim(r, u, a)
            ct_v.append(tip - rim)
            ct_s.append(-FL.central_dome(u, a))
        self.ct_variance = ct_v
        self.ct_styloid = ct_s
        sd, _ = RELATIONS["variance_sd"]
        self.rel.append(("ulnar variance", "variance", float(np.mean(ct_v)), sd))
        mean, sd, _ = RELATIONS["styloid"]
        self.rel.append(("ulnar styloid beyond the head's dome, ulna's axis", "styloid", mean, sd))
        mean, sd, _ = RELATIONS["olecranon_span"]
        self.rel.append(("olecranon tip to coronoid tip, ulna's axis", "olecranon_span", mean, sd))
        for key, name in (("difference", "ulna minus radius (M1)"), ("radius_m1", "radius M1"),
                          ("ulna_m1", "ulna M1"), ("head_coronoid", "coronoid against the radial head (doornberg2006's rule)")):
            mean, sd, _ = RELATIONS[key]
            self.rel.append((name, key, mean, sd))
        # own-mesh stage 4a, a sensitivity: `--without KIND` leaves one weighed relation out (for example
        # `head_coronoid`, on which the nine MULTIS arms and the published references disagree)
        if "--without" in sys.argv:
            left_out = sys.argv[sys.argv.index("--without") + 1]
            self.rel = [r for r in self.rel if r[1] != left_out]

    def u(self, s):
        return (-s["c"] * self.a_u - s["L"] * self.a_s - s["p"] * self.a_x + s["dr"] * self.r_hat
                + s["dv"] * self.v_hat)

    def du(self):
        return {"c": -self.a_u, "L": -self.a_s, "p": -self.a_x, "dr": self.r_hat, "dv": self.v_hat,
                "s": np.zeros(3), "o": np.zeros(3), "ad": np.zeros(3), "ar": np.zeros(3)}

    def evaluate(self, s, t):
        """Residuals (z) and Jacobian against [scalars..., carpal translations...] (carpal t: dict bone -> 3)."""
        u = self.u(s)
        du = self.du()
        rcsT = self.RR.T
        n_x = len(SCALARS) + 3 * len(CARPALS)
        col = {k: i for i, k in enumerate(SCALARS)}
        ccol = {b: len(SCALARS) + 3 * i for i, b in enumerate(CARPALS)}
        z, J, val = [], [], []
        pos = {b: self.pts[b] + t[b] for b in CARPALS}
        pos["Radius"] = self.pts["Radius"]
        pos["Ulna"] = self.pts["Ulna"] + u
        druj = None
        if self.druj is not None:
            # the seat relations and their finite-difference derivatives (c, dr, dv move the head and the axis with
            # it; ad, ar the axis's distal point)
            def seat(x):
                return self.druj.evaluate(self.u(x), x["ad"], x["ar"])
            druj = {"e": seat(s), "d": {}}
            for key in DRUJ_FD:
                x = dict(s)
                x[key] += DRUJ_STEP
                druj["d"][key] = seat(x)
        for name, kind, mean, sd in self.rel:
            row = np.zeros(n_x)
            if isinstance(kind, str) and kind.startswith("druj_"):
                v = self.druj_mod.DrujSeat.value(kind, druj["e"])
                for key in DRUJ_FD:
                    row[col[key]] = (self.druj_mod.DrujSeat.value(kind, druj["d"][key]) - v) / DRUJ_STEP
            elif kind == "pos":
                b, k = name.split(" on the radius, ")[0], "xyz".index(name[-1])
                v = (rcsT @ (self.cent[b] + t[b]))[k]
                row[ccol[b]:ccol[b] + 3] = rcsT[k]
            elif kind == "head":
                k = "xyz".index(name[-1])
                v = (rcsT @ (self.head0 + u))[k]
                for key, vec in du.items():
                    row[col[key]] = (rcsT @ vec)[k]
            elif kind == "lunate_head":
                k = "xyz".index(name[-1])
                v = (rcsT @ (self.cent["Lunate"] + t["Lunate"] - self.head0 - u))[k]
                row[ccol["Lunate"]:ccol["Lunate"] + 3] = rcsT[k]
                for key, vec in du.items():
                    row[col[key]] = -(rcsT @ vec)[k]
            elif isinstance(kind, tuple):
                _, a, b = kind
                if a == "Radius" and b == "Ulna":
                    ia, ib = self.region(("Radius", "Ulna"), self.radius_end, self.ulna_end + u, u)
                    v, g = softgap(self.radius_end[ia], (self.ulna_end + u)[ib], self.meshes["Radius"],
                                   (self.meshes["Ulna"][0] + u, self.meshes["Ulna"][1]))
                    for key, vec in du.items():
                        row[col[key]] = g @ vec
                else:
                    off = {"Radius": np.zeros(3), "Ulna": u}
                    rel = t.get(b, off.get(b)) - t.get(a, off.get(a))
                    ia, ib = self.region((a, b), pos[a], pos[b], rel)
                    shift = {"Radius": np.zeros(3), "Ulna": u}
                    ma = (self.meshes[a][0] + t.get(a, shift.get(a)), self.meshes[a][1])
                    mb = (self.meshes[b][0] + t.get(b, shift.get(b)), self.meshes[b][1])
                    v, g = softgap(pos[a][ia], pos[b][ib], ma, mb)
                    if b in ccol:
                        row[ccol[b]:ccol[b] + 3] += g
                    if a in ccol:
                        row[ccol[a]:ccol[a] + 3] -= g
                    if b == "Ulna":
                        for key, vec in du.items():
                            row[col[key]] = g @ vec
                    if a == "Ulna":
                        for key, vec in du.items():
                            row[col[key]] = -(g @ vec)
            elif kind == "variance":
                v = self.V0 + u @ self.a_s + self.k_variance * s["s"]
                for key, vec in du.items():
                    row[col[key]] = vec @ self.a_s
                row[col["s"]] = self.k_variance
            elif kind == "styloid":
                v = self.S0 + self.k_styloid * s["s"]
                row[col["s"]] = self.k_styloid
            elif kind == "difference":
                v = self.lengths0[1] - self.lengths0[0] - s["c"] - s["L"] + self.k_m1 * s["s"] + s["o"]
                row[col["c"]] = row[col["L"]] = -1.0
                row[col["s"]] = self.k_m1
                row[col["o"]] = 1.0
            elif kind == "radius_m1":
                v = self.lengths0[0] + s["L"]
                row[col["L"]] = 1.0
            elif kind == "ulna_m1":
                v = self.lengths0[1] - s["c"] + self.k_m1 * s["s"] + s["o"]
                row[col["c"]] = -1.0
                row[col["s"]] = self.k_m1
                row[col["o"]] = 1.0
            elif kind == "olecranon_span":
                v = self.span0 + s["o"]
                row[col["o"]] = 1.0
            elif kind == "head_coronoid":
                v = self.H0 - s["p"]
                row[col["p"]] = -1.0
            val.append(v)
            z.append((v - mean) / sd)
            J.append(row / sd)
        if self.floor is not None:
            # the non-penetration floor (joint round 16): the nearer of the line model's and the seated elbow's
            # radio-ulnar space
            least = None
            for key, shift in ((("Radius", "Ulna"), np.zeros(3)), (("Radius", "Ulna", "slid"), self.slide)):
                radius_end = self.radius_end + shift
                ia, ib = self.region(key, radius_end, self.ulna_end + u, u - shift)
                v, g = softgap(radius_end[ia], (self.ulna_end + u)[ib],
                               (self.meshes["Radius"][0] + shift, self.meshes["Radius"][1]),
                               (self.meshes["Ulna"][0] + u, self.meshes["Ulna"][1]))
                if least is None or v < least[0]:
                    least = (v, g)
            v, g = least
            row = np.zeros(n_x)
            target = self.floor + self.floor_offset
            if v < target:
                for key, vec in du.items():
                    row[col[key]] = -(g @ vec) / self.floor_sd
                z.append((target - v) / self.floor_sd)
            else:
                z.append(0.0)
            val.append(v)
            J.append(row)
        return np.array(z), np.array(J), np.array(val)

    def fit(self, free_scalars, free_carpus, start=None, iters=60):
        s = {k: 0.0 for k in SCALARS}
        t = {b: np.zeros(3) for b in CARPALS}
        if start:
            s.update(start.get("s", {}))
            for b, v in start.get("t", {}).items():
                t[b] = np.array(v)
        mask = np.array([k in free_scalars for k in SCALARS] + [free_carpus] * (3 * len(CARPALS)))
        lam = 1e-2
        z, J, _ = self.evaluate(s, t)
        cost = float(z @ z)
        for _ in range(iters):
            if not mask.any():
                break
            Jm = J[:, mask]
            A = Jm.T @ Jm
            gvec = Jm.T @ z
            step = np.linalg.solve(A + lam * np.diag(np.diag(A) + 1e-9), -gvec)
            full = np.zeros(len(mask))
            full[mask] = step
            s2 = {k: s[k] + full[i] for i, k in enumerate(SCALARS)}
            t2 = {b: t[b] + full[len(SCALARS) + 3 * i:len(SCALARS) + 3 * i + 3] for i, b in enumerate(CARPALS)}
            z2, J2, _ = self.evaluate(s2, t2)
            c2 = float(z2 @ z2)
            if c2 < cost:
                done = cost - c2 < 1e-4 * cost
                s, t, z, J, cost = s2, t2, z2, J2, c2
                lam = max(lam / 3, 1e-6)
                if done:
                    break
            else:
                lam *= 4
                if lam > 1e6:
                    break
        return s, t, cost


CANDIDATES = [
    ("none (carpus round 1's seat, the atlas ulna)", [], False),
    ("re-place the carpus on the radius", [], True),
    ("shorten the ulna + carpus", ["c"], True),
    ("lengthen the radius + carpus", ["L"], True),
    ("re-place the radius distally + carpus", ["p"], True),
    ("seat the ulnar head + carpus", ["dr", "dv"], True),
    ("shorten the ulna + seat the head + carpus", ["c", "dr", "dv"], True),
    ("lengthen the radius + seat the head + carpus", ["L", "dr", "dv"], True),
    ("ulna, radius length, head seat + carpus", ["c", "L", "dr", "dv"], True),
    ("everything", ["c", "L", "p", "dr", "dv"], True),
    # joint round 16 (R24a, R24b): the styloid's shape change and the olecranon with the joint round 15 choice
    ("shorten the ulna + seat the head + styloid + carpus", ["c", "dr", "dv", "s"], True),
    ("everything + styloid", ["c", "L", "p", "dr", "dv", "s"], True),
    ("shorten the ulna + seat the head + olecranon + carpus", ["c", "dr", "dv", "o"], True),
    ("shorten the ulna + seat the head + styloid + olecranon + carpus", ["c", "dr", "dv", "s", "o"], True),
    # joint round 18 (`--druj-seat`): the forearm axis's distal point free, against matsuki2010 and the seat
    ("shorten the ulna + seat the head + olecranon + axis + carpus", ["c", "dr", "dv", "o", "ad", "ar"], True),
]


MODEL = None


START = None


def fit_candidate(job):
    """One candidate's fit (run in a worker that shares the parent's model): from START's values of its free
    unknowns (zero without `--start`), through the floor's stages when there is a floor."""
    i, (_, scal, carp) = job
    start = None
    if "--hold-built" in sys.argv:
        # joint round 19: the unknowns that are not free stay at the built model's values
        with open(os.path.join(HERE, "out_joint_fit.json")) as fh:
            built = json.load(fh)
        held = {k: built["scalars_mm"].get(k, 0.0) for k in SCALARS if k not in ("ad", "ar")}
        source = START or built
        held.update({k: (0.0 if k in ("ad", "ar") else source["scalars_mm"].get(k, 0.0)) for k in scal})
        start = {"s": held, "t": source["carpus_translation_atlas_mm"] if carp else {}}
    elif START is not None:
        # ad, ar are moves of the axis from the built model's (which already holds any earlier fit's), so they
        # start from 0
        start = {"s": {k: (0.0 if k in ("ad", "ar") else START["scalars_mm"].get(k, 0.0)) for k in scal},
                 "t": START["carpus_translation_atlas_mm"] if carp else {}}
    starts = [start, None] if start is not None and "--both-starts" in sys.argv else [start]
    best = None
    for first in starts:
        if MODEL.floor is None:
            found = MODEL.fit(scal, carp, first, iters=ITERS)
        else:
            for sd in FLOOR_STAGES:
                MODEL.floor_sd = sd
                found = MODEL.fit(scal, carp, first, iters=ITERS)
                s, t, _ = found
                first = {"s": {k: s[k] for k in scal}, "t": {b: t[b].tolist() for b in CARPALS} if carp else {}}
        if best is None or found[2] < best[2]:
            best = found
    return i, best


def main():
    m = Model()
    print("## Inputs (atlas frame)")
    print(f"variance at no correction {m.V0:+.2f} mm; CT {', '.join(f'{v:+.2f}' for v in m.ct_variance)} "
          f"(0.5 mm samples, each radius's own shaft axis)")
    print(f"radius M1 {m.lengths0[0]:.1f}, ulna M1 {m.lengths0[1]:.1f}, difference {m.lengths0[1] - m.lengths0[0]:.1f} mm; "
          f"coronoid against the radial head {m.H0:+.2f} mm (R24b's Doornberg rule, seated frame; this script's plate "
          f"rule {m.H0_plate:+.2f}, the plate {m.rim_below_top:.2f} mm beyond the head's top, tilted "
          f"{m.rim_tilt_deg:.1f} deg; joint round 13's rule {m.H0_jr13:+.2f})")
    print(f"ulnar styloid beyond the dome: atlas {m.S0:.2f} mm along the ulna's axis ({m.S0_shaft:.2f} along the "
          f"radius's shaft; CT wrists there {', '.join(f'{v:.2f}' for v in m.ct_styloid)}); per mm of the styloid's "
          f"change: projection {m.k_styloid:+.3f}, ulna M1 {m.k_m1:+.3f}, variance {m.k_variance:+.3f}")
    print(f"olecranon tip to coronoid tip (ulna's axis, R24b's rule): atlas {m.span0:.2f} mm (olecranon "
          f"{m.olecranon0:.2f} beyond the radial head's top, coronoid {m.coronoid_top0:+.2f})")
    if m.floor is not None:
        print(f"non-penetration floor on the radio-ulnar space: {m.floor:.2f} mm (+ {m.floor_offset:.2f} for the "
              f"sampled gap), the line model's radius and the seated elbow's (slid {np.round(m.slide, 3)} mm)")
    print(f"directions (RCS x ulnar, y volar, z distal): ulna line {np.round(m.RR.T @ m.a_u, 3)}, radius shaft "
          f"{np.round(m.RR.T @ m.a_s, 3)}, forearm axis {np.round(m.RR.T @ m.a_x, 3)}, seat radial "
          f"{np.round(m.RR.T @ m.r_hat, 3)}, seat volar {np.round(m.RR.T @ m.v_hat, 3)}")
    global MODEL, START
    MODEL = m
    if "--start" in sys.argv:
        with open(sys.argv[sys.argv.index("--start") + 1]) as fh:
            START = json.load(fh)
        print(f"every candidate starts from {sys.argv[sys.argv.index('--start') + 1]}")
    import multiprocessing
    results = [None] * len(CANDIDATES)
    # `--only I,J` fits those candidates only (by their index in CANDIDATES), for a quick re-run
    only = [int(i) for i in sys.argv[sys.argv.index("--only") + 1].split(",")] if "--only" in sys.argv else None
    jobs = [job for job in enumerate(CANDIDATES) if only is None or job[0] in only]
    with multiprocessing.get_context("fork").Pool(min(8, len(CANDIDATES))) as pool:
        for i, (s, t, cost) in pool.imap_unordered(fit_candidate, jobs):
            name, scal, carp = CANDIDATES[i]
            k = len(scal) + (24 if carp else 0)
            results[i] = (name, scal, carp, s, t, cost, k)
            print(f"\n## {name}: misfit {cost:.1f}, unknowns {k}, AIC {cost + 2 * k:.1f}", flush=True)
            print("   " + ", ".join(f"{key} {s[key]:+.2f}" for key in SCALARS if key in scal), flush=True)
    # this round's first solution, for comparison: c = 3.85 and the jr15 seat
    with open(os.path.join(ROOT, "models/atlas/bodyparts3d/carpus_seating_jr15.json")) as fh:
        seat15 = json.load(fh)["adopted"]["bones"]
    with open(os.path.join(ROOT, "models/atlas/bodyparts3d/carpus_seating.json")) as fh:
        seat1 = json.load(fh)["adopted"]["bones"]
    t15 = {b: np.array(seat15[b]["translation"]) - np.array(seat1[b]["translation"]) for b in CARPALS}
    s15 = {k: 0.0 for k in SCALARS}
    s15["c"] = 3.85
    z15, _, v15 = m.evaluate(s15, t15)
    s13 = {k: 0.0 for k in SCALARS}
    s13["c"] = 1.70
    z13, _, v13 = m.evaluate(s13, {b: np.zeros(3) for b in CARPALS})
    # joint round 15's adopted fit (its out_joint_fit.json, kept as tools/research/jr16/in_jr15_fit.json)
    with open(os.path.join(HERE, "..", "jr16", "in_jr15_fit.json")) as fh:
        f15 = json.load(fh)
    sf = {k: f15["scalars_mm"].get(k, 0.0) for k in SCALARS}
    zf, _, vf = m.evaluate(sf, {b: np.array(v) for b, v in f15["carpus_translation_atlas_mm"].items()})
    # the built model (out_joint_fit.json: the fit the arm builder applies)
    with open(os.path.join(HERE, "out_joint_fit.json")) as fh:
        fb = json.load(fh)
    sbuilt = {k: fb["scalars_mm"].get(k, 0.0) for k in SCALARS}
    zbuilt, _, vbuilt = m.evaluate(sbuilt, {b: np.array(v) for b, v in fb["carpus_translation_atlas_mm"].items()})
    results = [r for r in results if r is not None]
    best = min(results, key=lambda r: r[5] + 2 * r[6])
    zb, _, vb = m.evaluate(best[3], best[4])
    z0, _, v0 = m.evaluate({k: 0.0 for k in SCALARS}, {b: np.zeros(3) for b in CARPALS})
    print("\n## Candidates")
    print("candidate | misfit | unknowns | AIC")
    print(f"joint round 13 (c 1.70, carpus round 1's seat) | {float(z13 @ z13):.1f} | - | -")
    print(f"joint round 15 first solution (c 3.85, jr15 seat) | {float(z15 @ z15):.1f} | - | -")
    print(f"joint round 15's fit (c 3.86, dr 2.31, dv 0.91), these relations | {float(zf @ zf):.1f} | - | -")
    print(f"the built model (out_joint_fit.json), these relations | {float(zbuilt @ zbuilt):.1f} | - | -")
    for name, scal, carp, s, t, cost, k in results:
        print(f"{name} | {cost:.1f} | {k} | {cost + 2 * k:.1f}")
    print(f"\n## Chosen by AIC: {best[0]}")
    print("   " + ", ".join(f"{key} {best[3][key]:+.3f} mm" for key in SCALARS))
    for b in CARPALS:
        print(f"   {b:10s} moved {np.round(m.RR.T @ best[4][b], 2)} mm (RCS) from carpus round 1's seat")
    print("\n## Residuals, in SDs: relation | measured mean (SD) | none | JR13 | JR15 first | JR15 fit | built "
          "(value) | chosen (value)")
    for i, (name, _, mean, sd) in enumerate(m.rel):
        print(f"{name} | {mean:.2f} ({sd:.2f}) | {z0[i]:+.1f} | {z13[i]:+.1f} | {z15[i]:+.1f} | {zf[i]:+.1f} | "
              f"{zbuilt[i]:+.1f} ({vbuilt[i]:.2f}) | {zb[i]:+.1f} ({vb[i]:.2f})")
    if m.druj is not None:
        name, kind, mean, sd = m.ct_druj
        _, a, b = kind
        for label, x in (("none", {k: 0.0 for k in SCALARS}), ("built", m.built), ("chosen", best[3])):
            u = m.u(x)
            ia, ib = m.region(("Radius", "Ulna"), m.radius_end, m.ulna_end + u, u)
            v, _ = softgap(m.radius_end[ia], (m.ulna_end + u)[ib], m.meshes["Radius"],
                           (m.meshes["Ulna"][0] + u, m.meshes["Ulna"][1]))
            print(f"reported, not weighed: {name} (CT closest surface) | {mean:.2f} ({sd:.2f}) | {label} {v:.2f} mm")
        for label, x in (("built", m.built), ("chosen", best[3])):
            e = m.druj.evaluate(m.u(x), x["ad"] if label == "chosen" else 0.0, x["ar"] if label == "chosen" else 0.0)
            print(f"DRUJ seat, {label}: least bone space {e['least']:+.2f} mm, spread {e['spread']:.2f}, translation "
                  f"{e['translation']:+.2f}, axis offset {e['offset_dorsal']:+.2f} dorsal / {e['offset_radial']:+.2f} "
                  f"radial; spaces through the range {np.round(e['spaces'], 2).tolist()}")
    if m.floor is not None:
        print(f"non-penetration floor (nearer radio-ulnar space, sampled) | >= {m.floor + m.floor_offset:.2f} | "
              f"{v0[-1]:.2f} | {v13[-1]:.2f} | {v15[-1]:.2f} | {vf[-1]:.2f} | {vb[-1]:.2f} (residual {zb[-1]:+.2f})")
    print("\n## Reported, not weighed (no unknown): relation | measured mean (SD) | chosen (value, SD)")
    olecranon = m.olecranon0 + best[3]["o"] + best[3]["p"] * float(m.a_x @ m.a_ulna)
    for name, value in (("radial styloid beyond the distal rim", m.radial_styloid),
                        ("olecranon tip beyond the radial head's top, ulna's axis", olecranon),
                        ("coronoid tip beyond the radial head's top, ulna's axis", m.coronoid_top0 - best[3]["p"]),
                        ("coronoid tip beyond the head's rim plane (R24b's Doornberg rule)", m.H0 - best[3]["p"]),
                        ("trochlear notch arc", m.notch_arc)):
        mean, sd, src = REPORTED[name]
        print(f"{name} | {mean:.2f} ({sd:.2f}) | {value:.2f} ({(value - mean) / sd:+.2f} SD); {src}")
    if "--write" in sys.argv:
        out = {"generated_by": "tools/research/jr15/joint_fit.py " + " ".join(sys.argv[1:]),
               "report": "docs/plans/accurate-arm-baseline/reports/joint-round16.md (joint-round15.md sections 7-9)",
               "chosen": best[0], "scalars_mm": {k: round(best[3][k], 3) for k in SCALARS},
               "carpus_translation_atlas_mm": {b: [round(x, 4) for x in best[4][b]] for b in CARPALS},
               "candidates": [{"name": r[0], "misfit": round(r[5], 2), "unknowns": r[6],
                               "scalars_mm": {k: round(r[3][k], 3) for k in r[1]}} for r in results]}
        target = sys.argv[sys.argv.index("--out") + 1] if "--out" in sys.argv else os.path.join(HERE, "out_joint_fit.json")
        with open(target, "w") as fh:
            fh.write(json.dumps(out, indent=1) + "\n")
        print(f"wrote {target}")


if __name__ == "__main__":
    main()
