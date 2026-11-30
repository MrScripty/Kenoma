"""Joint round 17: the olecranon and the olecranon fossa on the model's bones (numpy; imported by the scripts).

The seated ulna (the model's own, its olecranon's tip region extended by the arm builder) is turned about the
trochlea's axis (`models/arm/elbow-seated.json` `humeroulnar.axis_point` / `axis`, the axis the notch's contact
turns about) from the reference pose's flexion (the atlas's, `models/arm/arm.json`) towards hyperextension.
"""
import json
import os

import numpy as np

import geometry as G

TIP_REACH = 8e-3  # the olecranon's tip region, as `crates/arm_builder/src/ulna_length.rs` OLECRANON_REACH
# Own-mesh stage 4a: `--tip-reach MM` narrows the tip region. On the variant mean-bones the 8 mm region takes in the
# olecranon's lateral side, which stands 0.4-0.8 mm from the humerus (or inside it) at every flexion from 60 deg down,
# so the rule's "first meeting in extension" is not the tip's (tools/research/ownmesh4/out_olecranon_contact_mean.txt).
if "--tip-reach" in __import__("sys").argv:
    _argv = __import__("sys").argv
    TIP_REACH = float(_argv[_argv.index("--tip-reach") + 1]) * 1e-3


class Olecranon:
    def __init__(self, levels=3):
        (u, uf), _, (h, hf) = G.seated_bones()
        self.u, self.uf, self.h, self.hf = u, uf, h, hf
        with open(G.VB.arm_path("elbow-seated.json")) as fh:
            seated = json.load(fh)
        pair = seated["humeroulnar"]
        self.axis_point = np.array(pair["axis_point"])
        a = np.array(pair["axis"])
        self.axis = a / np.linalg.norm(a)
        flexion = next(j for j in seated["joints"] if j["coordinate"] == "elbow_flexion")
        self.flexion_axis = np.array(flexion["axis"]) / np.linalg.norm(flexion["axis"])
        _, joint = G.arm_joint("ulna", "elbow_flexion")
        self.reference = np.degrees(joint["reference_angle"])
        self.range = np.degrees(joint["range"])
        s = G.seating()
        R, t = np.array(s["ulna"]["rotation"]), np.array(s["ulna"]["translation"])
        marks = G.landmarks_world()
        drawn_tip = R @ marks["olecranon_tip"] + t
        styloid = R @ marks["ulnar_styloid_tip"] + t
        self.along = (styloid - drawn_tip) / np.linalg.norm(styloid - drawn_tip)
        # The extended tip: the most proximal point of the bone along its line.
        self.tip = u[np.argmin(u @ self.along)]
        near_tip = np.all(((u[uf] - self.tip) @ self.along) < TIP_REACH + 1e-3, axis=1)
        self.TP, self.TA, self.TN = G.samples(u, uf, levels, near_tip)
        # The humerus's distal 60 mm.
        distal = np.all((h[hf] @ np.array([0, 1.0, 0])) < min(h[:, 1]) + 0.060, axis=1)
        self.HP, self.HA, self.HN = G.samples(h, hf, levels, distal)

    def turn(self, flexion):
        """The ulna's rotation about the trochlea's axis from the reference flexion to `flexion` (deg); the axis's
        sense is the flexion joint's (positive flexes)."""
        sense = 1.0 if self.axis @ self.flexion_axis > 0 else -1.0
        Rz = G.rodrigues(self.axis * sense, np.radians(flexion - self.reference))
        return Rz, self.axis_point - Rz @ self.axis_point
