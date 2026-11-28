"""Joint round 17: the distal radio-ulnar joint's frames on the model's bones (numpy; imported by the scripts).

- The ulnar head's centre by the arm builder's rule (`crates/arm_builder/src/elbow/seating.rs` `fit_ulnar_head`,
  `elbow-spec.toml` `[seated.forearm_axis]`): a sphere fitted to the ulna's surface points 2 to 12 mm short of its
  distal end along the ulna's line and further than 6 mm from the styloid's tip.
- The forearm axis of the seated elbow (`seating.forearm_point`, `forearm_axis`, towards the elbow) and its offset
  from the head's centre, in the ulna's dorsal and radial directions square to the axis (dorsal: posterior in the
  atlas pose, as the builder takes it).
- The sigmoid notch (constructed): the radius's surface samples within 20 mm of its distal end that lie within
  `NOTCH_REACH` of the ulna's surface at some rotation of the range and face it (normal within 60 deg of the
  direction to the ulna's nearest sample). Its midpoint is the samples' area-weighted centroid, its normal their mean
  normal, its dorsal-volar tangent the axis crossed with that normal.
"""
import numpy as np

import geometry as G

NOTCH_REACH = 2.5e-3


def fit_sphere(P):
    A = np.c_[2 * P, np.ones(len(P))]
    b = (P ** 2).sum(1)
    x, *_ = np.linalg.lstsq(A, b, rcond=None)
    c = x[:3]
    rad = np.sqrt(x[3] + c @ c)
    rms = np.sqrt(((np.linalg.norm(P - c, axis=1) - rad) ** 2).mean())
    return c, rad, rms


class Druj:
    def __init__(self, levels=3):
        (u, uf), (r, rf), _ = G.seated_bones()
        self.u, self.uf, self.r, self.rf = u, uf, r, rf
        s = G.seating()
        self.point = np.array(s["forearm_point"])
        a = np.array(s["forearm_axis"])
        self.axis = a / np.linalg.norm(a)
        with open(G.os.path.join(G.ROOT, "models", "arm", "elbow-seated.json")) as fh:
            seated = G.json.load(fh)
        self.anterior = np.array(seated["joints"][0]["axis"])
        back = -self.anterior
        self.dorsal = back - self.axis * (back @ self.axis)
        self.dorsal /= np.linalg.norm(self.dorsal)
        _, joint = G.arm_joint("radius", "forearm_pronation")
        self.reference = np.degrees(joint["reference_angle"])
        self.range = np.degrees(joint["range"])
        R, t = np.array(s["ulna"]["rotation"]), np.array(s["ulna"]["translation"])
        marks = G.landmarks_world()
        self.olecranon = R @ marks["olecranon_tip"] + t
        self.styloid = R @ marks["ulnar_styloid_tip"] + t
        line = self.styloid - self.olecranon
        self.ulna_line = line / np.linalg.norm(line)
        # The head's centre, the builder's rule.
        end = max(u @ self.ulna_line)
        s_from_end = end - u @ self.ulna_line
        pick = (s_from_end >= 2e-3) & (s_from_end <= 12e-3) & (np.linalg.norm(u - self.styloid, axis=1) > 6e-3)
        self.head_centre, self.head_radius, self.head_rms = fit_sphere(u[pick])
        self.head_points = pick.sum()
        # Radial (towards the radius, square to the axis) in the ulna's frame.
        self.radial = np.cross(self.axis, self.dorsal)
        towards_radius = self.point - self.head_centre
        if self.radial @ towards_radius < 0:
            self.radial = -self.radial
        # Dense samples of the distal ends.
        keep_u = np.all((u[uf] @ self.axis) < min(u @ self.axis) + 0.040, axis=1)
        keep_r = np.all((r[rf] @ self.axis) < min(r @ self.axis) + 0.040, axis=1)
        self.UP, self.UA, self.UN = G.samples(u, uf, levels, keep_u)
        self.RP, self.RA, self.RN = G.samples(r, rf, levels, keep_r)
        self.notch_mask = self._notch()
        m = self.notch_mask
        w = self.RA[m]
        self.notch_mid = (self.RP[m] * w[:, None]).sum(0) / w.sum()
        n = (self.RN[m] * w[:, None]).sum(0)
        n -= self.axis * (n @ self.axis)
        self.notch_normal = n / np.linalg.norm(n)
        self.notch_dorsal = np.cross(self.axis, self.notch_normal)
        if self.notch_dorsal @ self.dorsal < 0:
            self.notch_dorsal = -self.notch_dorsal

    def turn(self, angle):
        """The rotation about the forearm axis from the reference pose to `angle` (deg) and its shift."""
        Rz = G.rodrigues(self.axis, np.radians(angle - self.reference))
        return Rz, self.point - Rz @ self.point

    def angles(self, step=5):
        lo, hi = self.range
        return sorted(set([lo, self.reference, hi] + [a for a in range(-85, 80, step) if lo <= a <= hi]))

    def _notch(self):
        near_any = np.zeros(len(self.RP), dtype=bool)
        distal = (self.RP @ self.axis) < min(self.r @ self.axis) + 0.020
        for angle in self.angles(10):
            Rz, sh = self.turn(angle)
            P = (Rz @ self.RP.T).T + sh
            N = (Rz @ self.RN.T).T
            j, d = G.nearest(P, self.UP)
            towards = self.UP[j] - P
            facing = np.einsum("ij,ij->i", towards, N) > 0.5 * np.maximum(d, 1e-9)
            near_any |= (d < NOTCH_REACH) & (facing | (d < 0.3e-3))
        return near_any & distal

    def offset(self, centre=None):
        """The axis's offset from the head's centre, mm, (dorsal, radial) in the ulna's frame."""
        c = self.head_centre if centre is None else centre
        q = c - self.point
        foot = self.point + self.axis * (q @ self.axis)
        off = foot - c
        return 1e3 * (off @ self.dorsal), 1e3 * (off @ self.radial)

    def head_in_notch(self, angle, centre=None):
        """The head's centre against the notch's midpoint at `angle`, mm: (volar, across towards the radius)."""
        c = self.head_centre if centre is None else centre
        Rz, sh = self.turn(angle)
        mid = Rz @ self.notch_mid + sh
        q = c - mid
        return -1e3 * (q @ (Rz @ self.notch_dorsal)), -1e3 * (q @ (Rz @ self.notch_normal))
