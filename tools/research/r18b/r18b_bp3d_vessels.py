#!/usr/bin/env python3
"""What the BodyParts3D release-4.0 arm vessels contain (report R18b, section 2), and the length change of
the vessels that cross the elbow (section 5.4).

Inputs
- The 137 OBJ files fetched by r18b_bp3d_vessel_fetch.py into VESSEL_DIR (default
  local/research-data/bp3d-vessels/, git-ignored; CC BY 4.0). Their sorted sha256 listing must hash to
  LISTING_SHA256 below, so the script reads the same bytes the report used or stops. The files are
  untrusted data and are only parsed as text ("v" and "f" lines and the "# ..." header).
- models/atlas/bodyparts3d/landmarks.json (committed): epicondyles, trochlea and capitellum centres.

    python3 -I tools/research/r18b/r18b_bp3d_vessels.py [VESSEL_DIR]

Prints a table of the right-arm vessels (mesh size, closedness, volume, equivalent diameter and length),
the diameter profile of the main trunks, the brachial bifurcation level, and the chord-length change of
the vessels crossing the elbow from 0 to 145 deg of flexion; each value the report printed is checked
(`ok` / `MISMATCH`, exit 1 on any mismatch). Runs in a few seconds.
"""
import hashlib
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, "..", "r14"))
import arith  # noqa: E402

check, note = arith.check, arith.note
LISTING_SHA256 = "b35afe8dc53e21b7b563e8ec9398633705ec7f9d358e2ac9ec35435e852c3664"


# ------------------------------------------------------------------ reading
def verify(d):
    lines = []
    for f in sorted(os.listdir(d)):
        if f.endswith(".obj"):
            with open(os.path.join(d, f), "rb") as fh:
                lines.append(f"{hashlib.sha256(fh.read()).hexdigest()}  {f}")
    got = hashlib.sha256("\n".join(lines).encode()).hexdigest()
    if got != LISTING_SHA256:
        sys.exit(f"{d}: file listing sha256 {got} != {LISTING_SHA256}; refetch with r18b_bp3d_vessel_fetch.py")
    return [l.split("  ")[1] for l in lines]


def load(p):
    V, F, hdr = [], [], {}
    with open(p, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if line.startswith("v "):
                V.append(tuple(float(x) for x in line.split()[1:4]))
            elif line.startswith("f "):
                F.append(tuple(int(t.split("/")[0]) - 1 for t in line.split()[1:4]))
            elif line.startswith("# ") and " : " in line:
                k, v = line[2:].split(" : ", 1)
                hdr[k.strip()] = v.strip()
            elif line.startswith("# Volume(cm3):"):
                hdr["Volume(cm3)"] = line.split(":", 1)[1].strip()
            elif line.startswith("# License") or line.startswith("# The license"):
                hdr.setdefault("licence_line", line[2:].strip())
    return V, F, hdr


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def norm(a):
    return math.sqrt(dot(a, a))


def mesh_stats(V, F):
    area = vol = 0.0
    edges = {}
    for i, j, k in F:
        a, b, c = V[i], V[j], V[k]
        n = cross(sub(b, a), sub(c, a))
        area += 0.5 * norm(n)
        vol += dot(a, cross(b, c)) / 6.0
        for e in ((i, j), (j, k), (k, i)):
            key = (min(e), max(e))
            edges[key] = edges.get(key, 0) + 1
    boundary = sum(1 for c in edges.values() if c == 1)
    nonmanifold = sum(1 for c in edges.values() if c > 2)
    # connected components over faces
    parent = list(range(len(V)))

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    for i, j, k in F:
        for u, w in ((i, j), (j, k)):
            ru, rw = find(u), find(w)
            if ru != rw:
                parent[ru] = rw
    used = {v for f in F for v in f}
    comps = len({find(v) for v in used})
    return area, abs(vol), boundary, nonmanifold, comps


def profile(V, step=20.0):
    """Mean diameter in z slabs: 2 x mean distance of the slab's vertices from the slab centroid, measured
    perpendicular to the local axis (centroid of the slab above minus the slab below)."""
    zs = [v[2] for v in V]
    z0, z1 = min(zs), max(zs)
    nb = max(1, int((z1 - z0) // step))
    bins = [[] for _ in range(nb)]
    for v in V:
        b = min(nb - 1, int((v[2] - z0) / step))
        bins[b].append(v)
    cents = []
    for b in bins:
        cents.append(tuple(sum(c[i] for c in b) / len(b) for i in range(3)) if b else None)
    out = []
    for i, b in enumerate(bins):
        if len(b) < 12 or cents[i] is None:
            continue
        lo = cents[i - 1] if i > 0 and cents[i - 1] else cents[i]
        hi = cents[i + 1] if i + 1 < nb and cents[i + 1] else cents[i]
        t = sub(hi, lo)
        if norm(t) < 1e-9:
            t = (0.0, 0.0, 1.0)
        t = tuple(x / norm(t) for x in t)
        rs = []
        for v in b:
            d = sub(v, cents[i])
            perp = sub(d, tuple(dot(d, t) * x for x in t))
            rs.append(norm(perp))
        out.append((z0 + (i + 0.5) * step, 2.0 * sum(rs) / len(rs), len(b)))
    return out


# ------------------------------------------------------------------ main
def main():
    d = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "local", "research-data", "bp3d-vessels")
    files = verify(d)
    lm = json.load(open(os.path.join(ROOT, "models", "atlas", "bodyparts3d", "landmarks.json")))
    L = {(x["bone"], x["landmark"]): [1000.0 * c for c in x["release4_mesh_m"]] for x in lm["landmarks"]}

    rows = {}
    lic = set()
    for f in files:
        V, F, h = load(os.path.join(d, f))
        name = h.get("English name", "?")
        lic.add(h.get("licence_line", "")[:80])
        xs = [v[0] for v in V]
        if max(xs) > 0 or "hepatic" in name:  # right side only (x < 0); two liver arteries share the range
            continue
        area, vol, bnd, nm, comps = mesh_stats(V, F)
        rows[f[:-4]] = dict(name=name, V=V, nv=len(V), nf=len(F), area=area, vol=vol, hvol=float(h["Volume(cm3)"]),
                            bnd=bnd, nm=nm, comps=comps, deq=4 * vol / area, leq=area * area / (4 * math.pi * vol),
                            z=(min(v[2] for v in V), max(v[2] for v in V)))
    note("licence line in the file headers: " + " | ".join(sorted(lic)))
    note("(the archive's licence page, 2025-02-27, grants CC BY 4.0; see LICENSE-AND-ATTRIBUTION.md)")

    neck = ("cervical", "thyrocervical", "costocervical", "dorsal scapular", "suprascapular", "thoraco-acromial",
            "lateral thoracic", "thoracodorsal", "subscapular", "circumflex scapular")
    print(f"\n{'file':7} {'name':58} {'verts':>6} {'tris':>6} {'comp':>4} {'open':>5} {'V cm3':>7} "
          f"{'hdr':>7} {'d_eq':>5} {'L_eq':>6} {'z range mm':>15}")
    arm = {}
    for k in sorted(rows):
        r = rows[k]
        tag = "shoulder/trunk" if any(s in r["name"] for s in neck) else "arm"
        r["tag"] = tag
        if tag == "arm":
            arm[k] = r
        print(f"{k:7} {r['name'][:58]:58} {r['nv']:6d} {r['nf']:6d} {r['comps']:4d} {r['bnd']:5d} "
              f"{r['vol'] / 1000:7.3f} {r['hvol']:7.3f} {r['deq']:5.2f} {r['leq']:6.0f} "
              f"{r['z'][0]:7.0f}-{r['z'][1]:<7.0f}{'' if tag == 'arm' else ' (' + tag + ')'}")

    check("right-side vessel files in FJ2262-FJ2373", len(rows), "83")
    check("  of which arm (not neck/shoulder-girdle trunk branches)", len(arm), "64")
    vein = [r for r in arm.values() if "vein" in r["name"] or "venous" in r["name"]]
    art = [r for r in arm.values() if r not in vein]
    va = sum(r["vol"] for r in art) / 1000
    vv = sum(r["vol"] for r in vein) / 1000
    check("arm arteries: total mesh volume (cm3)", va, "21.6")
    check("arm veins: total mesh volume (cm3)", vv, "32.4")
    check("  count of arm arteries", len(art), "39")
    check("  count of arm veins", len(vein), "25")
    closed = sum(1 for r in arm.values() if r["bnd"] == 0 and r["nm"] == 0)
    check("arm files that are closed 2-manifolds", closed, "14")
    multi = [k for k, r in arm.items() if r["comps"] > 1]
    note("arm files with more than one connected piece: " + ", ".join(f"{k} {arm[k]['name']} ({arm[k]['comps']})" for k in multi))
    # volume by region
    sty_z = 0.5 * (L[("radius", "radial_styloid_tip")][2] + L[("ulna", "ulnar_styloid_tip")][2])
    epi = 0.5 * (L[("humerus", "medial_epicondyle")][2] + L[("humerus", "lateral_epicondyle")][2])
    reg = {"hand": 0.0, "forearm": 0.0, "upper arm": 0.0, "axilla": 0.0}
    for r in arm.values():  # a file's volume is shared out in proportion to its vertices in each region
        for v in r["V"]:
            key = "hand" if v[2] < sty_z else "forearm" if v[2] < epi else "upper arm" if v[2] < 1258.0 else "axilla"
            reg[key] += r["vol"] / 1000 / len(r["V"])
    note("arm vessel volume by region (cm3; hand below the styloid midpoint, forearm to the epicondyle "
         "midpoint, upper arm to z 1258 mm = the axillary artery's lower end): "
         + ", ".join(f"{k} {v:.1f}" for k, v in reg.items()))
    check("  hand (cm3)", reg["hand"], "7.0")
    check("  forearm (cm3)", reg["forearm"], "16.7")
    check("  upper arm (cm3)", reg["upper arm"], "16.6")
    check("  axilla (cm3)", reg["axilla"], "13.7")
    worst = max(abs(r["vol"] / 1000 - r["hvol"]) / r["hvol"] for r in arm.values())
    check("largest relative difference, computed volume vs header Volume(cm3)", worst, "0.000", tol=0.0015)

    # equivalent diameters of the trunks (tube: d = 4V/A, L = A^2/(4 pi V))
    trunks = {"FJ2268": "axillary artery", "FJ2271": "brachial artery", "FJ2294": "radial artery",
              "FJ2310": "ulnar artery", "FJ2277": "deep brachial artery", "FJ2266": "anterior interosseous artery",
              "FJ2269": "axillary vein", "FJ2341": "medial brachial vein", "FJ2270": "basilic vein",
              "FJ2272": "cephalic vein", "FJ2287": "median cubital vein", "FJ2296": "radial vein",
              "FJ2312": "ulnar vein", "FJ2286": "median antebrachial vein"}
    printed = {"FJ2268": ("6.3", "122"), "FJ2271": ("5.6", "262"), "FJ2294": ("3.1", "261"), "FJ2310": ("3.1", "242"),
               "FJ2277": ("3.2", "81"), "FJ2266": ("1.6", "138"), "FJ2269": ("6.2", "149"), "FJ2341": ("5.3", "227"),
               "FJ2270": ("4.5", "449"), "FJ2272": ("4.1", "618"), "FJ2287": ("3.4", "77"),
               "FJ2296": ("2.7", "211"), "FJ2312": ("3.0", "219"), "FJ2286": ("2.4", "244")}
    note("equivalent tube diameter d = 4V/A and length L = A^2/(4 pi V)")
    for k, nm in trunks.items():
        r = rows[k]
        check(f"{nm}: d_eq (mm)", r["deq"], printed[k][0])
        check(f"{nm}: L_eq (mm)", r["leq"], printed[k][1], tol=0.5 + 0.005 * r["leq"])

    note("diameter profiles (z of slab centre, mean diameter mm, vertices), 20 mm slabs:")
    for k in ("FJ2271", "FJ2294", "FJ2310", "FJ2270", "FJ2341", "FJ2272"):
        p = profile(rows[k]["V"])
        note(f"  {trunks[k]}: " + "; ".join(f"{z:.0f}:{dd:.1f}" for z, dd, n in p))
    pb = profile(rows["FJ2271"]["V"])
    dmid = [dd for z, dd, n in pb[1:-1]]  # end slabs hold the caps and the bifurcation
    check("brachial artery: profile diameter, smallest interior slab (mm)", min(dmid), "4.2")
    check("brachial artery: profile diameter, largest interior slab (mm)", max(dmid), "6.5")

    # brachial bifurcation level
    me, le = L[("humerus", "medial_epicondyle")], L[("humerus", "lateral_epicondyle")]
    epi_z = 0.5 * (me[2] + le[2])
    rh = L[("radius", "radial_head_centre")]
    zb = rows["FJ2271"]["z"][0]
    check("brachial artery lowest point below the epicondyle midpoint (mm)", epi_z - zb, "31.3")
    check("  below the radial head centre (mm)", rh[2] - zb, "8.8")
    check("ulnar and radial arteries' top z vs brachial bottom (mm, radial)", rows["FJ2294"]["z"][1] - zb, "3.9")

    # chord change of the vessels crossing the elbow
    tr, ca = L[("humerus", "trochlea_centre")], L[("humerus", "capitellum_centre")]
    ax_o = tuple(0.5 * (tr[i] + ca[i]) for i in range(3))
    u = sub(tr, ca)
    u = tuple(x / norm(u) for x in u)

    def rot(p, th):
        """Rotate p about the elbow axis (through ax_o along u) by th (Rodrigues)."""
        v = sub(p, ax_o)
        c, s = math.cos(th), math.sin(th)
        w = cross(u, v)
        k = dot(u, v)
        return tuple(ax_o[i] + v[i] * c + w[i] * s + u[i] * k * (1 - c) for i in range(3))

    sty = L[("radius", "radial_styloid_tip")]
    sgn = 1.0
    if rot(sty, math.radians(90))[1] > ax_o[1]:  # flexion must carry the hand anterior (-y)
        sgn = -1.0
    s90 = rot(sty, sgn * math.radians(90))
    note(f"flexion sign {sgn:+.0f}: styloid at 90 deg, y {s90[1]:.0f}, z {s90[2]:.0f} (axis z {ax_o[2]:.0f})")

    def slab_centroid(Vs, z, half=5.0):
        pts = [v for v in Vs if abs(v[2] - z) <= half]
        return tuple(sum(p[i] for p in pts) / len(pts) for i in range(3)), len(pts)

    def perp_dist(p):
        v = sub(p, ax_o)
        return norm(sub(v, tuple(dot(v, u) * x for x in u)))

    # the brachial artery in front of the axis
    pa, n = slab_centroid(rows["FJ2271"]["V"], ax_o[2] + 20.0)
    check("brachial artery 20 mm above the axis: distance from the elbow axis (mm)", perp_dist(pa), "28.2")
    check("  its depth anterior to the axis (mm, -y)", ax_o[1] - pa[1], "17.5")
    res = {}
    for label, kp, kd in (("brachial->ulnar", "FJ2271", "FJ2310"), ("brachial->radial", "FJ2271", "FJ2294"),
                          ("basilic", "FJ2270", "FJ2270"), ("cephalic", "FJ2272", "FJ2272"),
                          ("medial brachial vein->ulnar vein", "FJ2341", "FJ2312")):
        P, _ = slab_centroid(rows[kp]["V"], ax_o[2] + 50.0)
        D, _ = slab_centroid(rows[kd]["V"], ax_o[2] - 50.0)
        l0 = norm(sub(P, D))
        l145 = norm(sub(P, rot(D, sgn * math.radians(145))))
        l90 = norm(sub(P, rot(D, sgn * math.radians(90))))
        h = 1e-4
        arm_ = (norm(sub(P, rot(D, sgn * h))) - l0) / h  # dL/dtheta at full extension, mm/rad
        res[label] = (l0, l90, l145, arm_)
        note(f"{label}: chord 50 mm above to 50 mm below the axis: {l0:.1f} mm at 0, {l90:.1f} at 90, "
             f"{l145:.1f} at 145 deg ({100 * (l145 / l0 - 1):+.0f} %); dL/dtheta at 0 deg {arm_:.1f} mm/rad")
    b0, b90, b145, ba = res["brachial->ulnar"]
    check("brachial->ulnar chord at 0 deg (mm)", b0, "102.0")
    check("  at 145 deg (mm)", b145, "11.9")
    check("  shortening 0->145 (%)", 100 * (1 - b145 / b0), "88")
    check("  dL/dtheta at full extension (mm/rad)", ba, "-11.1")
    check("brachial->radial dL/dtheta at full extension (mm/rad)", res["brachial->radial"][3], "-19.7")
    check("medial brachial vein->ulnar vein shortening 0->145 (%)",
          100 * (1 - res["medial brachial vein->ulnar vein"][2] / res["medial brachial vein->ulnar vein"][0]), "89")
    check("basilic chord shortening 0->145 (%)", 100 * (1 - res["basilic"][2] / res["basilic"][0]), "55")
    c0, c90, c145, cc = res["cephalic"]
    check("cephalic chord shortening 0->145 (%)", 100 * (1 - c145 / c0), "71")
    arith.summary()


if __name__ == "__main__":
    main()
