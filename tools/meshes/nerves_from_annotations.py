#!/usr/bin/env python3
"""The arm's nerves as sliding lines (nerves round 1, report R18a section 8).

Reads the AnatomicMaps `human-nerves` point annotations (Apache-2.0, commit 4e64bd1b; fetched by
tools/research/r18a/r18a_human_nerves_fetch.py into the git-ignored local/research-data/human-nerves/,
sha256 checked), models/arm/nerves/nerve-spec.toml, the atlas landmarks, the brachial artery's
centreline and models/arm/arm.json, and writes models/arm/nerves/nerves.json: for each nerve line
(median, anterior interosseous, ulnar, radial, posterior interosseous, superficial radial,
musculocutaneous, axillary) its stations in order from proximal to distal, each a point on a body of
the arm in the reference pose (world frame, metres), the cylinders it is held on at the elbow, the
law, thresholds, cross-sections and the bed's grip (nerves round 2, R23a section 3). biomech_arm::nerves
reads it. It also checks the form of models/arm/nerves/tunnel-pressures.toml (R23a section 5), data
kept for when the tunnels get walls.

The annotations are textbook-placed and coarse (R18a 2.3). They give each nerve's depth and course;
R18a's measured landmarks give the levels of its fixed points and branch origins (the spec says
which, by how much and from what). Each station records where it came from and how far it was moved.

    python3 -I tools/meshes/nerves_from_annotations.py local/research-data/human-nerves \
        models/arm/nerves/nerves.json

`--check` compares with the committed file instead of writing it.
"""
import hashlib
import json
import math
import os
import sys
import tomllib
import urllib.parse

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
SHA = "3664fcc55d7988d06d47285d9509c50065805822b212ca4d1cc33b776b9300e0"
COMMIT = "4e64bd1baeec806f9a3bd532c88dabacfab27f5a"
SPEC = os.path.join(ROOT, "models", "arm", "nerves", "nerve-spec.toml")
ARM = os.path.join(ROOT, "models", "arm", "arm.json")
LANDMARKS = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "landmarks.json")
CENTRELINES = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "vessels_interim", "centrelines.json")
ARTERY = "FJ2271_brachial_artery.obj"
# The atlas humerus (BodyParts3D release 4, FJ3368; models/atlas/bodyparts3d/selection.json), read for the
# medial epicondyle's extent and the floor behind it (neurovascular round 4).
HUMERUS_OBJ = os.path.join(ROOT, "models", "atlas", "bodyparts3d", "original", "release4.0_isa_obj99", "FJ3368.obj")
ROW = "proximal_row"


# ------------------------------------------------------------------ small vector helpers (metres)
def add(a, b):
    return tuple(x + y for x, y in zip(a, b))


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def mul(a, s):
    return tuple(x * s for x in a)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def norm(a):
    return math.sqrt(dot(a, a))


def unit(a):
    return mul(a, 1.0 / norm(a))


def lerp(a, b, t):
    return add(a, mul(sub(b, a), t))


def square_to(v, axis):
    """v without its component along the unit vector `axis`."""
    return sub(v, mul(axis, dot(v, axis)))


def world(atlas_mm):
    """Atlas (mm; x to the subject's left, y back, z up) to the model's world (m; x forward, y up,
    z to the subject's right): world = (-y, z, -x) / 1000 (crates/arm_builder/src/atlas.rs)."""
    x, y, z = atlas_mm
    return (-y / 1000.0, z / 1000.0, -x / 1000.0)


def mm(v):
    return round(v * 1000.0, 2)


# ------------------------------------------------------------------ inputs
def annotations(directory):
    path = os.path.join(directory, "nerve_point_annotations.json")
    with open(path, "rb") as fh:
        raw = fh.read()
    if hashlib.sha256(raw).hexdigest() != SHA:
        raise SystemExit(f"{path}: sha256 differs from the pinned {SHA}")
    points = {}
    for item in json.loads(raw):
        ident = urllib.parse.unquote(item["item"]["id"]).replace("__annotation/", "")
        nerve, label = ident.split("/", 1)
        if nerve.startswith("Right ") or nerve.startswith("Brachial plexus"):
            points.setdefault(nerve, {})[label] = world(item["feature"]["geometry"]["coordinates"][0])
    return points


def find(labels, fragment):
    found = [p for label, p in labels.items() if fragment in label]
    if len(found) != 1:
        raise SystemExit(f"annotation `{fragment}` matched {len(found)} labels")
    return found[0]


class Frame:
    """The arm's axes and landmarks in the reference pose, world metres."""

    def __init__(self, arm, landmarks):
        self.arm = arm
        bodies = {b["name"]: b for b in arm["bodies"]}
        self.bodies = bodies
        marks = {m["name"]: tuple(m["at"]) for m in arm["landmarks"]}
        self.marks = marks
        lm = {(l["bone"], l["landmark"]): world(tuple(1000 * v for v in l["release4_mesh_m"]))
              for l in landmarks["landmarks"]}
        self.me = lm[("humerus", "medial_epicondyle")]
        self.le = lm[("humerus", "lateral_epicondyle")]
        self.olecranon = lm[("ulna", "olecranon_tip")]
        self.humerus_distal = lm[("humerus", "most_distal_point")]
        ulna = bodies["ulna"]["joints"][0]
        self.elbow_centre = tuple(bodies["ulna"]["joint_centre"])
        self.elbow_axis = unit(tuple(ulna["axis"]))
        # R18a's forearm axis: elbow centre to the mid-styloid point (atlas landmarks).
        rs, us = lm[("radius", "radial_styloid_tip")], lm[("ulna", "ulnar_styloid_tip")]
        self.rs = rs
        self.mid_styloid = mul(add(rs, us), 0.5)
        along = sub(self.mid_styloid, self.elbow_centre)
        self.forearm_length = norm(along)
        self.forearm = unit(along)
        self.humerus = unit(sub(tuple(bodies["humerus"]["joint_centre"]), self.elbow_centre))
        carpus = arm.get("carpus") or {}
        self.radiocarpal = tuple(carpus.get("radiocarpal_centre", marks["wrist_centre"]))
        self.midcarpal = tuple(carpus.get("midcarpal_centre", marks["wrist_centre"]))
        hand = {j["coordinate"]: j for j in bodies["hand"]["joints"]}
        self.wrist_flexion_axis = unit(tuple(hand["wrist_flexion"]["axis"]))
        self.hand_axis = unit(sub(marks["knuckle"], marks["wrist_centre"]))
        # Palmar: square to the wrist's flexion axis and to the hand, pointing forward (the
        # reference forearm is supinated, palm forward).
        palmar = unit(cross(self.wrist_flexion_axis, self.hand_axis))
        self.palmar = palmar if palmar[0] > 0 else mul(palmar, -1.0)
        radial = square_to(sub(marks["radial_styloid"], marks["ulnar_styloid"]), self.hand_axis)
        self.radial = unit(square_to(radial, self.palmar))
        self.muscles = {m["name"]: m for m in arm["muscles"]}
        self.has_row = bool(carpus) and carpus.get("series", False)

    def level(self, p):
        """Distance distal of the elbow's flexion axis along the forearm axis (m)."""
        return dot(sub(p, self.elbow_centre), self.forearm)

    def iel_level(self):
        return 0.5 * (self.level(self.me) + self.level(self.le))

    def anterior_offset(self, p):
        """The point's offset from the flexion axis, square to it and to the humerus, forward
        positive (m)."""
        off = square_to(sub(p, self.elbow_centre), self.elbow_axis)
        forward = unit(square_to(square_to((1.0, 0.0, 0.0), self.elbow_axis), self.humerus))
        return dot(off, forward)

    def axis_distance(self, p):
        return norm(square_to(sub(p, self.elbow_centre), self.elbow_axis))

    def elbow_axes(self):
        """Unit vectors along the flexion axis towards the lateral epicondyle, up the humerus square to the
        axis, and forward square to both."""
        up = unit(square_to(self.humerus, self.elbow_axis))
        forward = cross(up, self.elbow_axis)
        forward = forward if dot(forward, (1.0, 0.0, 0.0)) > 0 else mul(forward, -1.0)
        lateral = self.elbow_axis if dot(sub(self.le, self.me), self.elbow_axis) > 0 else mul(self.elbow_axis, -1.0)
        return lateral, up, forward

    def humeral(self, p):
        """The point in the elbow's frame (m): along `elbow_axes` from the elbow centre."""
        d = sub(p, self.elbow_centre)
        return tuple(dot(d, e) for e in self.elbow_axes())

    def from_humeral(self, h):
        lateral, up, forward = self.elbow_axes()
        return add(self.elbow_centre, add(mul(lateral, h[0]), add(mul(up, h[1]), mul(forward, h[2]))))


class Humerus:
    """The atlas humerus in the elbow's frame (Frame.humeral), cut by planes square to the humerus."""

    def __init__(self, frame):
        vertices, faces = [], []
        with open(HUMERUS_OBJ) as fh:
            for line in fh:
                if line.startswith("v "):
                    vertices.append(frame.humeral(world(tuple(float(c) for c in line.split()[1:4]))))
                elif line.startswith("f "):
                    faces.append([int(t.split("/")[0]) - 1 for t in line.split()[1:]])
        self.vertices, self.faces = vertices, faces

    def cut(self, level):
        """The mesh's section by the plane `level` up the humerus: segments of (lateral, forward) points."""
        segments = []
        for face in self.faces:
            ring = [self.vertices[i] for i in face]
            crossing = []
            for a, b in zip(ring, ring[1:] + ring[:1]):
                if (a[1] - level) * (b[1] - level) < 0:
                    t = (level - a[1]) / (b[1] - a[1])
                    crossing.append((a[0] + t * (b[0] - a[0]), a[2] + t * (b[2] - a[2])))
            if len(crossing) == 2:
                segments.append(crossing)
        return segments

    def medial_most(self, level):
        return min((p[0] for s in self.cut(level) for p in s), default=None)

    def back_at(self, level, lateral):
        """The most posterior point of the section at `lateral` (m forward; None off the bone)."""
        best = None
        for (a0, f0), (a1, f1) in self.cut(level):
            if (a0 - lateral) * (a1 - lateral) <= 0 and a0 != a1:
                f = f0 + (f1 - f0) * (lateral - a0) / (a1 - a0)
                best = f if best is None or f < best else best
        return best

    def medial_epicondyle(self, frame, margin, below):
        """The levels (m up the humerus from the flexion axis) of the medial epicondyle's distal and proximal
        ends: where the bone reaches more than `margin` medial of the trochlea's medial boundary (przyklenk2024
        measures the epicondyle's offset from that boundary), taken as the medial-most point of the sections
        from the bone's distal end to `below` under the flexion axis, the trochlea under the epicondyle."""
        distal = frame.humeral(frame.humerus_distal)[1]
        steps = int((-below - distal) / 2.5e-4)
        boundary = min(m for k in range(steps + 1)
                       if (m := self.medial_most(distal + k * 2.5e-4)) is not None)
        inside = []
        for k in range(-80, 200):
            level = k * 2.5e-4
            m = self.medial_most(level)
            if m is not None and m < boundary - margin:
                inside.append(level)
        return min(inside), max(inside), boundary


def at_level(polyline, frame, level):
    """The point of the polyline (proximal to distal) whose forearm level is `level`."""
    for a, b in zip(polyline, polyline[1:]):
        la, lb = frame.level(a), frame.level(b)
        if (la - level) * (lb - level) <= 0 and la != lb:
            return lerp(a, b, (level - la) / (lb - la))
    raise SystemExit(f"level {level * 1000:.1f} mm is not on the course")


def extend_to_level(a, b, frame, level):
    """The point on the line through a and b (beyond b if need be) at forearm level `level`."""
    la, lb = frame.level(a), frame.level(b)
    return lerp(a, b, (level - la) / (lb - la))


def at_distance(polyline, centre, distance):
    """The first point along the polyline at `distance` from `centre`, entering from beyond it."""
    for a, b in zip(polyline, polyline[1:]):
        # |a + t (b - a) - c| = d
        d = sub(b, a)
        f = sub(a, centre)
        qa, qb, qc = dot(d, d), 2 * dot(f, d), dot(f, f) - distance * distance
        disc = qb * qb - 4 * qa * qc
        if disc < 0:
            continue
        for t in sorted(((-qb - math.sqrt(disc)) / (2 * qa), (-qb + math.sqrt(disc)) / (2 * qa))):
            if 0.0 <= t <= 1.0:
                return lerp(a, b, t)
    raise SystemExit(f"no point of the course lies {distance * 1000:.1f} mm from the landmark")


def nearest_between(polyline, p, q):
    """The point of the polyline nearest the segment pq (sampled, 0.1 mm)."""
    best = None
    for a, b in zip(polyline, polyline[1:]):
        steps = max(1, int(norm(sub(b, a)) / 1e-4))
        for i in range(steps + 1):
            x = lerp(a, b, i / steps)
            t = max(0.0, min(1.0, dot(sub(x, p), sub(q, p)) / dot(sub(q, p), sub(q, p))))
            d = norm(sub(x, lerp(p, q, t)))
            if best is None or d < best[0]:
                best = (d, x)
    return best[1], best[0]


def snap(p, centreline, low, high):
    """Hold p between `low` and `high` from the centreline: returns the point and how far it moved."""
    best = None
    for a, b in zip(centreline, centreline[1:]):
        t = max(0.0, min(1.0, dot(sub(p, a), sub(b, a)) / dot(sub(b, a), sub(b, a))))
        c = lerp(a, b, t)
        d = norm(sub(p, c))
        if best is None or d < best[0]:
            best = (d, c)
    d, c = best
    target = min(max(d, low), high)
    moved = add(c, mul(sub(p, c), target / d))
    return moved, d, norm(sub(moved, p))


# ------------------------------------------------------------------ the build
def station(name, kind, body, at, provenance, note, moved=None):
    entry = {"name": name, "kind": kind, "body": body, "at": [round(c, 10) for c in at],
             "provenance": provenance, "note": note}
    if moved is not None:
        entry["moved_mm"] = round(moved * 1000.0, 2)
    return entry


# Each nerve's line starts where one spinal nerve leaves its foramen (the root's origin), the root
# whose fibres the nerve mainly carries (judged: one root per nerve), and follows that root's trunk,
# division and cord in the annotations to the nerve's own start. The plexus lies on the thorax.
P = "Brachial plexus "
ROUTES = {
    "C7 anterior": [
        (P + "right C7 root", "C7 root starts (origin)"),
        (P + "right C7 root", "middle trunk starts (destination)"),
        (P + "right middle trunk", "anterior division of right middle trunk starts"),
        (P + "anterior division of right middle trunk", "lateral cord starts"),
        (P + "right lateral cord", "trunk division merge"),
        (P + "right lateral cord", "just before it divides"),
    ],
    "C8 anterior": [
        (P + "right C8 root", "C8 root starts (origin)"),
        (P + "right C8 root", "inferior trunk starts (destination)"),
        (P + "right inferior trunk", "anterior division of right inferior trunk starts (de"),
        (P + "anterior division of right inferior trunk", "medial cord starts"),
    ],
    "C7 posterior": [
        (P + "right C7 root", "C7 root starts (origin)"),
        (P + "right C7 root", "middle trunk starts (destination)"),
        (P + "right middle trunk", "posterior division of right middle trunk starts"),
        (P + "posterior division of right middle trunk", "posterior cord starts"),
        (P + "right posterior cord", "division of trunks merge"),
        (P + "right posterior cord", "just before it divides"),
    ],
    "C6 anterior": [
        (P + "right C6 root", "C6 root starts (origin)"),
        (P + "right C6 root", "superior trunk starts (destination)"),
        (P + "right superior trunk", "anterior scalene"),
        (P + "right superior trunk", "in relation to clavicle"),
        (P + "right superior trunk", "anterior division of right superior trunk starts"),
        (P + "anterior division of right superior trunk", "lateral cord starts"),
        (P + "right lateral cord", "trunk division merge"),
        (P + "right lateral cord", "just before it divides"),
    ],
    "C5 posterior": [
        (P + "right C5 root", "C5 root starts (origin)"),
        (P + "right C5 root", "superior trunk starts (destination)"),
        (P + "right superior trunk", "anterior scalene"),
        (P + "right superior trunk", "in relation to clavicle"),
        (P + "right superior trunk", "posterior division of right superior trunk starts"),
        (P + "posterior division of right superior trunk", "posterior cord starts"),
        (P + "right posterior cord", "division of trunks merge"),
        (P + "right posterior cord", "just before it divides"),
    ],
}


def plexus(ann, route, start):
    """Stations from the root's origin along the plexus to the nerve's start (which follows them).
    Points within 2 mm of the one before, or of the start, are dropped."""
    points = [find(ann[nerve], fragment) for nerve, fragment in ROUTES[route]]
    kept = []
    for p in points:
        if (kept and norm(sub(p, kept[-1])) < 2e-3) or norm(sub(p, start)) < 2e-3:
            continue
        kept.append(p)
    root = route.split()[0]
    out = [station(f"{root} root, leaving its foramen", "tie", "thorax", kept[0], "annotation",
                   f"the line starts at the {root} spinal nerve's root (judged: the root the nerve mainly "
                   "carries); the plexus is carried by the thorax")]
    out += [station(f"plexus ({route}) {i}", "ring", "thorax", p, "annotation", "")
            for i, p in enumerate(kept[1:], 1)]
    return out


def hand_seat(arm):
    """The translation the seated hand's bones were moved by (carpus round 2), world metres: the
    one most of them share."""
    counts = {}
    for entry in (arm.get("carpus") or {}).get("seated", []):
        if entry["rotation"] == [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]:
            key = tuple(entry["translation"])
            counts[key] = counts.get(key, 0) + 1
    return max(counts, key=counts.get) if counts else (0.0, 0.0, 0.0)


def resolve_wraps(line):
    """A wrap names the station it follows; the file holds that station's index."""
    names = [s["name"] for s in line["stations"]]
    for wrap in line["wraps"]:
        wrap["after_station"] = names.index(wrap["after_station"])
    return line


def held_cylinder(frame, after, radius, sense, why, least_turn=-math.pi):
    """least_turn: the turn from the first point to the second is counted from it over a full
    turn; chosen so that the elbow's whole range (0-145 deg) lies inside that window. `after`
    names the station the wrap follows."""
    return {"after_station": after, "body": "humerus", "radius": round(radius, 10), "sense": sense,
            "point": list(frame.elbow_centre), "axis": [round(c, 12) for c in frame.elbow_axis],
            "least_turn": round(least_turn, 10), "note": why}


def build(directory):
    with open(SPEC, "rb") as fh:
        spec = tomllib.load(fh)
    with open(ARM) as fh:
        arm = json.load(fh)
    with open(LANDMARKS) as fh:
        landmarks = json.load(fh)
    with open(CENTRELINES) as fh:
        artery = [world(p) for p in json.load(fh)["files"][ARTERY]["points_mm"]]
    frame = Frame(arm, landmarks)
    ann = annotations(directory)
    seat = hand_seat(arm)
    lm = spec["landmark"]
    lo, hi = (v / 1000.0 for v in lm["artery_offset"]["range"])
    row_body = ROW if frame.has_row else "radius"
    lines = []
    report = []

    def moved_from(p, original):
        return norm(sub(p, original))

    # ---------------------------------------------------------------- median
    med = ann["Right median nerve"]
    m_merge = find(med, "origins merge")
    m_artery = find(med, "brachial artery")
    m_biceps = find(med, "short head of biceps")
    m_pronator = find(med, "humeral head of pronator teres")
    m_ain = find(med, "anterior interosseous nerve starts")
    m_pcl = find(med, "palmar carpal ligament")
    m_palmar = find(med, "palmar branch")
    m_division = find(med, "lateral portion")
    course = [m_merge, m_artery, m_biceps, m_pronator, m_ain, m_pcl, m_palmar, m_division]
    forearm_course = [m_pronator, m_ain, m_pcl, m_palmar]
    s1, d1, mv1 = snap(m_artery, artery, lo, hi)
    s2, d2, mv2 = snap(m_biceps, artery, lo, hi)
    pt = frame.muscles["pronator_teres_ulnar"]["points"]
    heads, gap = nearest_between(forearm_course, tuple(pt[0]["at"]), tuple(pt[-1]["at"]))
    iel = frame.iel_level()
    ain = at_level(forearm_course, frame, iel + lm["ain_origin_below_iel"]["value"] / 1000.0)
    fds = at_distance(forearm_course, frame.me, lm["fds_arch_from_me"]["value"] / 1000.0)
    crease = frame.forearm_length
    palmar_site = at_level(forearm_course, frame, crease - lm["palmar_branch_above_crease"]["value"] / 1000.0)
    # The carpal tunnel: the line at the FDS tendons' moment arm plus the nerve's half-thickness,
    # palmar of the radiocarpal centre (on the proximal row) and of the hand's axis at the
    # annotated division's level (on the hand).
    fds_wrap = [w for w in frame.muscles["flexor_digitorum_superficialis"]["wraps"]
                if "cylinder" in w["surface"] and w["surface"]["cylinder"].get("held")][0]
    r_wrist = fds_wrap["surface"]["cylinder"]["radius"] + spec["wrist"]["median_beyond_fds_mm"]["value"] / 1000.0
    tunnel = add(frame.radiocarpal, mul(frame.palmar, r_wrist))
    division_along = dot(sub(m_division, frame.midcarpal), frame.hand_axis)
    division = add(add(frame.midcarpal, mul(frame.hand_axis, division_along)), mul(frame.palmar, r_wrist))
    r_median = frame.anterior_offset(m_pronator)
    median_stations = [
        *plexus(ann, "C7 anterior", m_merge),
        station("roots merge", "ring", "thorax", m_merge, "annotation",
                "the median nerve's start where its two roots merge, on the cords (anatomicmaps2024)"),
        station("medial bicipital groove, with the brachial artery", "ring", "humerus", s1, "annotation, snapped",
                f"annotation {mm(d1)} mm from the artery's centreline, held to {mm(lo)}-{mm(hi)} mm", mv1),
        station("medial to biceps, above the elbow", "ring", "humerus", s2, "annotation, snapped",
                f"annotation {mm(d2)} mm from the artery's centreline, held to {mm(lo)}-{mm(hi)} mm", mv2),
        station("between the heads of pronator teres", "ring", "ulna", heads, "derived",
                f"where the annotated course passes nearest the ulnar head of pronator teres in arm.json "
                f"({mm(gap)} mm from its line); the nerve passes between the heads in about 74 % (R10b)"),
        station("anterior interosseous origin", "fork", "ulna", ain, "pooled",
                f"{lm['ain_origin_below_iel']['value']} mm below the inter-epicondylar line (ankolekar2021, "
                f"caetano2018ain); the annotation's origin moved {mm(moved_from(ain, m_ain))} mm", moved_from(ain, m_ain)),
        station("arch of flexor digitorum superficialis", "ring", "ulna", fds, "measured",
                "75 mm from the medial epicondyle (caetano2018fds)"),
        station("palmar cutaneous branch origin", "site", "radius", palmar_site, "measured",
                f"48.6 mm above the mid-styloid level (contimica2016); the annotation's origin moved "
                f"{mm(moved_from(palmar_site, m_palmar))} mm", moved_from(palmar_site, m_palmar)),
        station("carpal tunnel, proximal", "ring", row_body, tunnel, "derived",
                f"palmar of the radiocarpal centre by the FDS wrap's {mm(fds_wrap['surface']['cylinder']['radius'])} mm "
                f"plus the nerve's half-thickness: {mm(r_wrist)} mm"),
        station("carpal tunnel, distal (division in the palm)", "ring", "hand", division, "annotation level, derived depth",
                f"at the annotated division's level along the hand, {mm(r_wrist)} mm palmar of the hand's axis; "
                f"moved {mm(moved_from(division, m_division))} mm from the annotation", moved_from(division, m_division)),
        station("common palmar digital nerve to digits 2 and 3", "ring", "hand",
                add(find(ann["Right common palmar digital nerve C"], "proper palmar digital nerve F"), seat),
                "annotation, seated", "the annotation's point, moved with the seated hand (carpus round 2)"),
        station("end in the index finger", "tie", "hand",
                add(find(ann["Right proper palmar digital nerve G"], "skin"), seat), "annotation, seated",
                "the annotation's point on the skin of digit 2, moved with the seated hand; the fingers are "
                "carried by the hand in this arm"),
    ]
    lines.append(resolve_wraps({
        "name": "median", "nerve": "median", "origin": {"kind": "tie"}, "area": "median",
        "stations": median_stations,
        "wraps": [held_cylinder(frame, "medial to biceps, above the elbow", abs(r_median), "negative",
                                f"in front of the elbow: the pronator point's offset {mm(r_median)} mm")],
    }))
    report.append(("median: anterior offset at the elbow (mm)", mm(r_median)))
    report.append(("median: carpal tunnel moment arm (mm)", mm(r_wrist)))

    ai = ann["Right anterior interosseous nerve"]
    ai_end = find(ai, "interosseous membrane")
    lines.append({
        "name": "anterior_interosseous", "nerve": "median",
        "origin": {"kind": "passenger", "of": "median", "fork": "anterior interosseous origin"},
        "area": None,
        "stations": [
            station("anterior interosseous origin", "fork", "ulna", ain, "pooled", "as on the median"),
            station("on the interosseous membrane", "tie", "ulna", ai_end, "annotation",
                    "the annotation's destination on the interosseous membrane (anatomicmaps2024)"),
        ],
        "wraps": [],
    })

    # ---------------------------------------------------------------- ulnar
    uln = ann["Right ulnar nerve"]
    u_origin = find(uln, "medial cord")
    u_me = find(uln, "medial epicondyle")
    u_dorsal = find(uln, "dorsal branch")
    u_palmar = find(uln, "palmar cutaneous branch")
    arm_course = [u_origin, u_me]
    forearm_u = [u_me, u_dorsal, u_palmar]
    upper = at_level(arm_course, frame, frame.level(s1))
    su, du, mvu = snap(upper, artery, lo, hi)
    struthers = at_distance([u_me, u_origin], frame.me, lm["struthers_above_me"]["value"] / 1000.0)
    cubital = mul(add(frame.me, frame.olecranon), 0.5)
    # Neurovascular round 4 (R42a 6.1 item 1): the nerve enters its groove behind the medial epicondyle at the
    # groove's proximal end (przyklenk2024's M3), held there by the bone, and the cubital tunnel's station is
    # its roof's edge, carried between the epicondyle and the olecranon.
    humerus = Humerus(frame)
    groove = lm["groove_proximal_end"]
    m4, m3, trochlea_edge = humerus.medial_epicondyle(frame, groove["margin_mm"] / 1000.0,
                                                      groove["trochlea_below_axis_mm"] / 1000.0)
    a, b = frame.humeral(struthers), frame.humeral(cubital)
    t = (m3 - a[1]) / (b[1] - a[1])
    g = [a[i] + t * (b[i] - a[i]) for i in range(3)]
    nerve_radius = math.sqrt(spec["area_mm2"]["ulnar"]["value"] / math.pi) / 1000.0
    floor = humerus.back_at(m3, g[0])
    g_moved = 0.0
    if floor is not None and g[2] > floor - nerve_radius:
        g_moved = g[2] - (floor - nerve_radius)
        g[2] = floor - nerve_radius
    groove_entry = frame.from_humeral(g)
    exit_ = at_level(forearm_u, frame, iel + lm["cubital_exit_below_iel"]["value"] / 1000.0)
    dorsal = at_level(forearm_u, frame, crease - lm["dorsal_ulnar_above_articular"]["value"] / 1000.0)
    fcu = frame.muscles["flexor_carpi_ulnaris"]["points"]
    pisiform_pt = [tuple(p["at"]) for p in fcu if p["body"] == "pisiform"][0]
    guyon = add(pisiform_pt, mul(frame.radial, lm["guyon_radial_of_pisiform"]["value"] / 1000.0))
    bifurcation = add(guyon, mul(frame.hand_axis, lm["guyon_bifurcation_below_pisiform"]["value"] / 1000.0))
    pisiform_body = "pisiform"
    r_ulnar = frame.anterior_offset(cubital)
    lines.append(resolve_wraps({
        "name": "ulnar", "nerve": "ulnar", "origin": {"kind": "tie"}, "area": "ulnar",
        "stations": [
            *plexus(ann, "C8 anterior", u_origin),
            station("medial cord", "ring", "thorax", u_origin, "annotation", "the ulnar nerve's start on the medial cord"),
            station("medial to the brachial artery, upper arm", "ring", "humerus", su, "annotation course, snapped",
                    f"on the annotated course at the median's artery level, {mm(du)} mm from the artery, held to "
                    f"{mm(lo)}-{mm(hi)} mm", mvu),
            station("arcade of Struthers", "ring", "humerus", struthers, "measured",
                    "48.2 mm from the medial epicondyle on the annotated course (patra2026)"),
            station("retrocondylar groove, proximal end", "ring", "humerus", groove_entry, "derived",
                    f"the nerve enters its groove behind the medial epicondyle at the groove's most proximal point "
                    f"(przyklenk2024's M3), taken at the epicondyle's proximal end on the model's humerus, "
                    f"{mm(m3)} mm up the humerus from the flexion axis (its distal end {mm(m4)} mm); on the course "
                    f"from the arcade to the tunnel, held {mm(nerve_radius)} mm (the nerve's radius) behind the bone "
                    f"(moved {mm(g_moved)} mm)"),
            {**station("cubital tunnel (Osborne's band)", "ring", "humerus", cubital, "judged",
                       f"under the edge of the cubital tunnel's roof (R18a 8: its midpoint between the medial "
                       f"epicondyle and the olecranon, {mm(moved_from(cubital, u_me))} mm from the annotation); "
                       f"neurovascular round 4: the roof's olecranon end is carried by the ulna, so the station "
                       f"is where the line passes nearest the roof's edge and moves along the course with "
                       f"flexion", moved_from(cubital, u_me)),
             "roof": {"from": {"body": "humerus", "at": [round(c, 10) for c in frame.me]},
                      "to": {"body": "ulna", "at": [round(c, 10) for c in frame.olecranon]}}},
            station("between the heads of flexor carpi ulnaris", "ring", "ulna", exit_, "judged",
                    "30 mm below the inter-epicondylar line on the annotated course (no measured distance)"),
            station("dorsal cutaneous branch origin", "site", "ulna", dorsal, "measured",
                    f"51 mm above the mid-styloid level (root2013); the annotation's origin moved "
                    f"{mm(moved_from(dorsal, u_dorsal))} mm", moved_from(dorsal, u_dorsal)),
            station("distal forearm, with the ulnar artery", "ring", "ulna", u_palmar, "annotation",
                    "the annotation's palmar cutaneous branch origin"),
            station("Guyon's canal, proximal", "ring", pisiform_body, guyon, "judged",
                    "5 mm radial of the pisiform point of flexor carpi ulnaris in arm.json"),
            station("bifurcation in Guyon's canal", "ring", "hand", bifurcation, "measured",
                    "24.5 mm distal to the proximal pisiform along the hand (depukat2017)"),
            station("end in the little finger", "tie", "hand",
                    add(find(ann["Right proper palmar digital nerve A"], "skin"), seat), "annotation, seated",
                    "the superficial branch's proper palmar digital nerve: the annotation's point on the skin of "
                    "digit 5, moved with the seated hand"),
        ],
        "wraps": [held_cylinder(frame, "retrocondylar groove, proximal end", abs(r_ulnar), "positive",
                                f"behind the elbow, from the groove: the cubital tunnel point's offset {mm(r_ulnar)} mm",
                                # the turn from the groove's entry to the FCU heads is about 139 deg at full
                                # extension and 284 deg at 145 deg of flexion: the window from -45 deg holds both
                                least_turn=-math.pi / 4)],
    }))
    report.append(("ulnar: posterior offset at the cubital tunnel (mm)", mm(r_ulnar)))
    report.append(("ulnar: medial epicondyle's distal end up the humerus from the flexion axis (mm)", mm(m4)))
    report.append(("ulnar: groove's proximal end (M3) up the humerus from the flexion axis (mm)", mm(m3)))
    report.append(("ulnar: trochlea's medial boundary along the axis from the elbow centre (mm)", mm(trochlea_edge)))
    report.append(("ulnar: roof length, medial epicondyle to olecranon tip, reference pose (mm)",
                   mm(norm(sub(frame.me, frame.olecranon)))))

    # ---------------------------------------------------------------- radial, PIN, SRN
    rad = ann["Right radial nerve"]
    r_origin = find(rad, "posterior cord")
    r_pcna = find(rad, "posterior cutaneous nerve of arm")
    r_groove = find(rad, "radial groove")
    r_pcnf = find(rad, "posterior cutaneous nerve of forearm")
    r_lateral = find(rad, "lateral humerus")
    r_division = find(rad, "posterior interosseous nerve starts")
    d = lm["radial_division_below_axis"]
    me_level = frame.level(frame.me)
    levels = [(d["qawasmi_mm"] / 1000.0, d["qawasmi_n"]),
              (me_level - d["theeuwes_above_me_mm"] / 1000.0, d["theeuwes_n"]),
              (frame.iel_level() - d["caetano_above_iel_mm"] / 1000.0, d["caetano_n"])]
    div_level = sum(l * n for l, n in levels) / sum(n for _, n in levels)
    division_r = extend_to_level(r_lateral, r_division, frame, div_level)
    fork_body = "ulna" if div_level > 0 else "humerus"
    r_radial = frame.anterior_offset(division_r)
    rcj = lm["radiocapitellar_below_axis"]["value"] / 1000.0
    frohse_level = rcj + lm["frohse_below_rcj"]["value"] / 1000.0
    exit_level = frohse_level + lm["supinator_exit_below_frohse"]["value"] / 1000.0
    pin = ann["Right posterior interosseous nerve"]
    pin_end = find(pin, "interosseous membrane")
    frohse = extend_to_level(division_r, pin_end, frame, frohse_level)
    pin_axis = mul(frame.forearm, exit_level - frame.level(pin_end))
    supinator_exit = add(pin_end, pin_axis)
    srn = ann["Right superficial branch of radial nerve"]
    srn_split = find(srn, "lateral branch starts")
    rs_level = frame.level(frame.rs)
    emergence = extend_to_level(division_r, srn_split, frame, rs_level - lm["srn_emergence_above_rs"]["value"] / 1000.0)
    srn_end = extend_to_level(division_r, srn_split, frame, rs_level - lm["srn_division_above_rs"]["value"] / 1000.0)
    fork_note = (f"level {mm(div_level)} mm distal of the flexion axis: the subject-weighted mean of qawasmi2025pin "
                 f"({d['qawasmi_mm']} mm, n {d['qawasmi_n']}), theeuwes2017 ({mm(levels[1][0])} mm, n {d['theeuwes_n']}) "
                 f"and caetano2020rb ({mm(levels[2][0])} mm, n {d['caetano_n']}); pooled SD {d['pooled_sd_mm']} mm (R23a 4.3); "
                 f"moved {mm(moved_from(division_r, r_division))} mm from the annotation along its course")
    radial_wraps = [] if fork_body == "humerus" else [
        held_cylinder(frame, "through the lateral septum", abs(r_radial), "negative",
                      f"in front of the elbow: the division's offset {mm(r_radial)} mm")]
    lines.append(resolve_wraps({
        "name": "radial", "nerve": "radial", "origin": {"kind": "tie"}, "area": "radial",
        "stations": [
            *plexus(ann, "C7 posterior", r_origin),
            station("posterior cord", "ring", "thorax", r_origin, "annotation", "the radial nerve's start"),
            station("posterior cutaneous nerve of arm origin", "ring", "humerus", r_pcna, "annotation", ""),
            station("spiral groove", "ring", "humerus", r_groove, "annotation",
                    "bound in the groove under the lateral head's origin (R13c)"),
            station("posterior antebrachial cutaneous origin", "ring", "humerus", r_pcnf, "annotation", ""),
            station("through the lateral septum", "ring", "humerus", r_lateral, "annotation",
                    "72.6 mm above the lateral epicondyle; agrees with theeuwes2017 and dasilva2025rn (R18a 2.3)"),
            station("division", "fork", fork_body, division_r, "pooled", fork_note, moved_from(division_r, r_division)),
        ],
        "wraps": radial_wraps,
    }))
    branch_wraps = [] if fork_body == "ulna" else [
        held_cylinder(frame, "division", abs(r_radial), "negative",
                      f"in front of the elbow: the division's offset {mm(r_radial)} mm")]
    fraction = spec["division"]
    lines.append(resolve_wraps({
        "name": "posterior_interosseous", "nerve": "radial",
        "origin": {"kind": "division", "of": "radial",
                   "area_fraction": fraction["posterior_interosseous_area_fraction"]["value"]},
        "area": "radial",
        "stations": [
            station("division", "fork", fork_body, division_r, "pooled", "as on the radial nerve"),
            station("arcade of Frohse", "ring", "ulna", frohse, "measured",
                    f"22 mm below the radiocapitellar joint ({mm(frohse_level)} mm below the axis; qawasmi2025pin), "
                    "on the course from the division to the annotated end"),
            station("supinator exit", "tie", "radius", supinator_exit, "measured",
                    f"38 mm below the arcade (thomas2000): the annotation's end moved {mm(norm(pin_axis))} mm down the forearm"),
        ],
        "wraps": [dict(w) for w in branch_wraps],
    }))
    lines.append(resolve_wraps({
        "name": "superficial_radial", "nerve": "radial",
        "origin": {"kind": "division", "of": "radial",
                   "area_fraction": fraction["superficial_radial_area_fraction"]["value"]},
        "area": "radial",
        "stations": [
            station("division", "fork", fork_body, division_r, "pooled", "as on the radial nerve"),
            station("emergence between brachioradialis and ECRL", "ring", "radius", emergence, "pooled",
                    "85.9 mm above the radial styloid (samarakoon2011, folberg2009)"),
            station("division into terminal branches", "tie", "radius", srn_end, "measured",
                    f"55.7 mm above the radial styloid (samarakoon2011); the annotation's split moved "
                    f"{mm(moved_from(srn_end, srn_split))} mm", moved_from(srn_end, srn_split)),
        ],
        "wraps": [dict(w) for w in branch_wraps],
    }))
    report.append(("radial: division level distal of the axis (mm)", mm(div_level)))
    report.append(("radial: anterior offset at the division (mm)", mm(r_radial)))

    # ---------------------------------------------------------------- musculocutaneous
    mcn = ann["Right musculocutaneous nerve"]
    c_origin = find(mcn, "lateral cord")
    c_exit = find(mcn, "lateral cutaneous nerve of forearm")
    cb = frame.muscles["coracobrachialis"]["points"]
    tip, insertion = tuple(cb[0]["at"]), tuple(cb[-1]["at"])
    entry = add(tip, mul(unit(sub(insertion, tip)), lm["mcn_entry_below_coracoid"]["value"] / 1000.0))
    lines.append({
        "name": "musculocutaneous", "nerve": "musculocutaneous", "origin": {"kind": "tie"}, "area": "musculocutaneous",
        "stations": [
            *plexus(ann, "C6 anterior", c_origin),
            station("lateral cord", "ring", "thorax", c_origin, "annotation", "the nerve's start"),
            station("entry into coracobrachialis", "ring", "humerus", entry, "measured",
                    "51.1 mm from the coracobrachialis line's origin along it (singh2020mcn)"),
            station("lateral antebrachial cutaneous exit", "tie", "humerus", c_exit, "annotation",
                    "where it leaves as the lateral antebrachial cutaneous nerve, 28.7 mm above the lateral "
                    "epicondyle (rosen1998: 3.2 cm, abstract); beyond it the nerve is cutaneous"),
        ],
        "wraps": [],
    })

    # ---------------------------------------------------------------- axillary
    ax = ann["Right axillary nerve"]
    lines.append({
        "name": "axillary", "nerve": "axillary", "origin": {"kind": "tie"}, "area": None,
        "stations": [
            *plexus(ann, "C5 posterior", find(ax, "posterior cord")),
            station("posterior cord", "ring", "thorax", find(ax, "posterior cord"), "annotation", "the nerve's start"),
            station("quadrangular space, round the surgical neck", "ring", "humerus", find(ax, "neck of humerus"),
                    "annotation", "not corrected: the atlas landmarks hold no lateral acromion for gulihar2008 / ikemoto2015"),
            station("deltoid (anterior branch)", "tie", "humerus", find(ax, "anterior branch starts (destination)"),
                    "annotation", ""),
        ],
        "wraps": [],
    })

    law = spec["law"]
    return {
        "description": "The arm's nerves as tension-only lines sliding through rings carried by the bones "
        "(nerves round 1, R18a section 8). Stations in the reference pose, world frame, metres.",
        "generated_by": "tools/meshes/nerves_from_annotations.py",
        "spec": "models/arm/nerves/nerve-spec.toml",
        "source": {
            "data_set": "AnatomicMaps human-nerves (University of Auckland, NIH SPARC MAP-Core)",
            "id": "anatomicmaps2024",
            "url": "https://github.com/AnatomicMaps/human-nerves",
            "commit": COMMIT, "file": "nerve_point_annotations.json", "sha256": SHA,
            "licence": "Apache-2.0",
        },
        "law": {
            "in_situ_strain": law["in_situ_strain"]["value"],
            "toe_end_strain": law["toe_end_strain"]["value"],
            "linear_modulus_pa": law["linear_modulus_mpa"]["value"] * 1e6,
            "in_situ_point": [law["in_situ_stress_point"]["strain"], law["in_situ_stress_point"]["stress_mpa"] * 1e6],
            "failure": [law["failure"]["strain"], law["failure"]["stress_mpa"] * 1e6],
        },
        "thresholds": [{"name": t["name"], "effect": t["effect"], "strain_beyond_in_situ": t["strain_beyond_in_situ"],
                        "sources": t["source"]} for t in spec["threshold"]],
        "pressure_thresholds": [{"name": t["name"], "effect": t["effect"], "mmhg": t["mmhg"], "sources": t["source"]}
                                for t in spec["pressure_threshold"]],
        "areas_m2": {k: v["value"] * 1e-6 for k, v in spec["area_mm2"].items()},
        "bed": bed(spec["bed"]),
        "build": [{"quantity": q, "value": v} for q, v in report],
        "lines": lines,
    }


def bed(spec):
    """The bed's grip in the file's units (N/m, m), each condition with its kind, sources and note."""
    def condition(c):
        return {"resistance_n_per_m": c["resistance_n_per_m"], "kind": c["kind"], "sources": c["source"],
                "note": c["note"]}
    slip = spec["slip_to_limit_mm"]
    if spec["default"] not in ("living", "cadaver"):
        raise SystemExit(f"bed.default `{spec['default']}` is not a condition")
    return {
        "default": spec["default"],
        "slip_to_limit_m": slip["value"] / 1000.0,
        "slip_to_limit_kind": slip["kind"],
        "slip_to_limit_note": slip["note"],
        "living": condition(spec["living"]),
        "cadaver": condition(spec["cadaver"]),
    }


PRESSURES = os.path.join(ROOT, "models", "arm", "nerves", "tunnel-pressures.toml")
READS = {"full", "abstract", "secondary", "snippet"}


def check_pressures():
    """The tunnel pressure tables (R23a section 5) are data only: check their form, so that a later
    walled tunnel can read them. Each table names a registered source (sources.py checks the id),
    its read depth and its subjects, and gives rows with a posture or effect."""
    with open(PRESSURES, "rb") as fh:
        tables = tomllib.load(fh)
    count = 0
    for group, entries in tables.items():
        if group == "units":
            continue
        for entry in entries:
            for key in ("source", "read", "subjects", "rows"):
                if key not in entry:
                    raise SystemExit(f"{PRESSURES}: a [[{group}]] table has no `{key}`")
            if entry["read"] not in READS:
                raise SystemExit(f"{PRESSURES}: {entry['source']}: read `{entry['read']}` not one of {sorted(READS)}")
            for row in entry["rows"]:
                if "posture" not in row and "effect" not in row:
                    raise SystemExit(f"{PRESSURES}: {entry['source']}: a row has no posture or effect")
                count += 1
    return count


def main():
    args = [a for a in sys.argv[1:] if a != "--check"]
    if len(args) != 2:
        raise SystemExit(__doc__)
    check_pressures()
    text = json.dumps(build(args[0]), indent=1) + "\n"
    if "--check" in sys.argv:
        with open(args[1]) as fh:
            if fh.read() != text:
                raise SystemExit(f"{args[1]} differs from what the annotations give")
        print("ok")
        return
    with open(args[1], "w") as fh:
        fh.write(text)


if __name__ == "__main__":
    main()
