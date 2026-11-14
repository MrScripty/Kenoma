#!/usr/bin/env python3
"""Lists the surface points of the atlas humerus that the elbow's joint surfaces were fitted to.

    joint_surface_points.py          rewrite crates/biomech_labs/assets/joints/humeral_surface_points.csv
    joint_surface_points.py --check  fail if that file is out of date

`cargo run -p arm_builder` fits one axis, a profile for the trochlea and a ball
for the capitellum to surface points of the atlas humerus and writes the result
to models/arm/elbow.json. It records how many points it used and how far they
lie from the fitted surfaces, but not the points themselves. This script picks
the same points by the same rules (the windows in models/arm/elbow-spec.toml)
and writes each one as a position along the fitted axis and a distance from it,
in millimetres, for the laboratory that draws the fit.

The script fails unless its points reproduce the count and the root-mean-square
misfit that elbow.json records for each surface, so the file cannot drift away
from the model. Only the standard library is used.
"""
import json
import math
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
ATLAS = ROOT / "models" / "atlas" / "bodyparts3d"
ARM = ROOT / "models" / "arm"
OUTPUT = ROOT / "crates" / "biomech_labs" / "assets" / "joints" / "humeral_surface_points.csv"
MM = 1e-3


def world(atlas):
    """Atlas axes (x left, y back, z up) to world axes (x forward, y up, z right)."""
    return (-atlas[1], atlas[2], -atlas[0])


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def scale(a, k):
    return tuple(x * k for x in a)


def norm(a):
    return math.sqrt(dot(a, a))


def unit(a):
    return scale(a, 1.0 / norm(a))


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def along_and_radius(point, origin, direction):
    offset = sub(point, origin)
    along = dot(offset, direction)
    return along, norm(sub(offset, scale(direction, along)))


def humerus_vertices(file_id):
    """Vertices of the atlas surface in world metres, each position once."""
    seen, points = set(), []
    path = ATLAS / "original" / "release4.0_isa_obj99" / f"{file_id}.obj"
    for line in path.read_text(encoding="utf-8").splitlines():
        parts = line.split()
        if parts and parts[0] == "v":
            atlas = tuple(float(value) for value in parts[1:4])
            if atlas not in seen:
                seen.add(atlas)
                points.append(scale(world(atlas), MM))
    return points


def polynomial(coefficients, u):
    value = 0.0
    for c in reversed(coefficients):
        value = value * u + c
    return value


def rms(values):
    return math.sqrt(sum(v * v for v in values) / len(values))


def fit_polynomial(u, r, degree):
    """Least-squares coefficients, lowest power first (normal equations)."""
    n = degree + 1
    rows = [[sum(x ** (i + j) for x in u) for j in range(n)] + [sum(y * x**i for x, y in zip(u, r))] for i in range(n)]
    for column in range(n):
        pivot = max(range(column, n), key=lambda row: abs(rows[row][column]))
        rows[column], rows[pivot] = rows[pivot], rows[column]
        for row in range(column + 1, n):
            factor = rows[row][column] / rows[column][column]
            for k in range(column, n + 1):
                rows[row][k] -= factor * rows[column][k]
    found = [0.0] * n
    for row in reversed(range(n)):
        rest = sum(rows[row][k] * found[k] for k in range(row + 1, n))
        found[row] = (rows[row][n] - rest) / rows[row][row]
    return found


def add(a, b):
    return tuple(x + y for x, y in zip(a, b))


def adjusted(line, x):
    """The line tilted by x[0], x[1] (radians) and shifted by x[2], x[3] (units of 20 mm), across itself."""
    point, direction = line
    helper = (1.0, 0.0, 0.0) if abs(direction[0]) < 0.9 else (0.0, 1.0, 0.0)
    u = unit(cross(direction, helper))
    v = cross(direction, u)
    shift = scale(add(scale(u, x[2]), scale(v, x[3])), 20.0 * MM)
    return add(point, shift), unit(add(direction, add(scale(u, x[0]), scale(v, x[1]))))


def trial(line, trochlea, capitellum, stretch, degree):
    """Misfits of the trochlea's profile and of the capitellum's ball fitted about `line`."""
    point, direction = line
    u, r = [], []
    for p in trochlea:
        along, radius = along_and_radius(p, point, direction)
        u.append((along - stretch[0]) / stretch[1])
        r.append(radius)
    coefficients = fit_polynomial(u, r, degree)
    trochlea_errors = [y - polynomial(coefficients, x) for x, y in zip(u, r)]
    # A ball centred on the line at position c with radius R: every point
    # has s^2 + rho^2 = 2 c s + (R^2 - c^2), a straight line in s.
    points = [along_and_radius(p, point, direction) for p in capitellum]
    count = len(points)
    sum_s = sum(s for s, _ in points)
    sum_ss = sum(s * s for s, _ in points)
    sum_y = sum(s * s + rho * rho for s, rho in points)
    sum_sy = sum(s * (s * s + rho * rho) for s, rho in points)
    slope = (count * sum_sy - sum_s * sum_y) / (count * sum_ss - sum_s * sum_s)
    ball_at = 0.5 * slope
    radius = math.sqrt((sum_y - slope * sum_s) / count + ball_at * ball_at)
    capitellum_errors = [math.hypot(s - ball_at, rho) - radius for s, rho in points]
    return trochlea_errors, capitellum_errors


def minimise(f, start, step):
    """The downhill simplex method of Nelder and Mead, as in the builder."""
    n = len(start)
    simplex = [(f(start), list(start))]
    for i in range(n):
        x = list(start)
        x[i] += step[i]
        simplex.append((f(x), x))

    def towards(origin, target, t):
        return [a + (b - a) * t for a, b in zip(origin, target)]

    for _ in range(400 * n):
        simplex.sort(key=lambda entry: entry[0])
        best, worst = simplex[0][0], simplex[n][0]
        if abs(worst - best) <= 1e-14 * (abs(best) + abs(worst)):
            break
        centre = [sum(x[k] for _, x in simplex[:n]) / n for k in range(n)]
        reflected = towards(simplex[n][1], centre, 2.0)
        value = f(reflected)
        if value < best:
            expanded = towards(simplex[n][1], centre, 3.0)
            further = f(expanded)
            simplex[n] = (further, expanded) if further < value else (value, reflected)
        elif value < simplex[n - 1][0]:
            simplex[n] = (value, reflected)
        else:
            contracted = towards(simplex[n][1], centre, 0.5)
            nearer = f(contracted)
            if nearer < worst:
                simplex[n] = (nearer, contracted)
            else:
                anchor = simplex[0][1]
                for index in range(1, n + 1):
                    moved = towards(anchor, simplex[index][1], 0.5)
                    simplex[index] = (f(moved), moved)
    simplex.sort(key=lambda entry: entry[0])
    return simplex[0][1]


def best_axis(start, trochlea, capitellum, stretch, degree):
    def cost(x):
        errors = trial(adjusted(start, x), trochlea, capitellum, stretch, degree)
        return sum(error * error for part in errors for error in part)

    return adjusted(start, minimise(cost, [0.0] * 4, [0.05] * 4))


def build():
    spec = tomllib.loads((ARM / "elbow-spec.toml").read_text(encoding="utf-8"))
    elbow = json.loads((ARM / "elbow.json").read_text(encoding="utf-8"))
    arm = json.loads((ARM / "arm.json").read_text(encoding="utf-8"))
    landmarks = json.loads((ATLAS / "landmarks.json").read_text(encoding="utf-8"))["landmarks"]
    fit, thickness = spec["fit"], spec["contact"]["thickness"]

    bodies = {body["name"]: body for body in arm["bodies"]}
    shoulder = tuple(bodies[spec["bones"]["humerus"]["body"]]["joint_centre"])
    ulna = bodies[spec["bones"]["ulna"]["body"]]
    centre, lateral = tuple(ulna["joint_centre"]), unit(tuple(ulna["joints"][0]["axis"]))
    up = sub(shoulder, centre)
    proximal = unit(sub(up, scale(lateral, dot(up, lateral))))
    anterior = cross(proximal, lateral)
    capitellum_mark = next(
        world(tuple(entry["release4_mesh_m"]))
        for entry in landmarks
        if entry["landmark"] == "capitellum_centre"
    )

    pair = elbow["humeroulnar"]
    axis_point, axis = tuple(pair["axis_point"]), unit(tuple(pair["axis"]))
    middle, half = pair["profile_centre"], pair["profile_half_width"]
    # elbow.json holds the cartilage surface; the bone lies one layer inside it.
    bone = list(pair["profile_coefficients"])
    bone[0] -= thickness["trochlea_mm"] * MM
    ball = elbow["humeroradial"]
    ball_along = dot(sub(tuple(ball["centre"]), axis_point), axis)
    ball_radius = ball["radius"] - thickness["capitellum_mm"] * MM

    def in_window(value, window_mm):
        return window_mm[0] * MM <= value <= window_mm[1] * MM

    # The points inside the specification's windows, which are stated about
    # the hinge axis of the arm definition.
    trochlea, capitellum = [], []
    fossa, sector = fit["fossa_sector_deg"], fit["capitellum_sector_deg"]
    for p in humerus_vertices(spec["bones"]["humerus"]["file"]):
        along, radius = along_and_radius(p, centre, lateral)
        offset = sub(p, centre)
        angle = math.degrees(math.atan2(dot(offset, proximal), dot(offset, anterior)))
        if (
            in_window(along, fit["trochlea_along_mm"])
            and radius < fit["trochlea_within_mm"] * MM
            and not fossa[0] <= angle <= fossa[1]
        ):
            trochlea.append(p)
        distance = norm(sub(p, capitellum_mark))
        if (
            in_window(along, fit["capitellum_along_mm"])
            and fit["capitellum_shell_mm"][0] * MM < distance < fit["capitellum_shell_mm"][1] * MM
            and sector[0] <= angle <= sector[1]
        ):
            capitellum.append(p)

    # The builder's fit, repeated: the axis that best describes all the
    # points, then twice more after dropping the points further from the
    # fitted surfaces than the trim distance.
    first, last = (value * MM for value in fit["trochlea_along_mm"])
    stretch = (0.5 * (first + last), 0.5 * (last - first))
    degree, trim = fit["profile_degree"], fit["trim_mm"] * MM
    hinge = (centre, lateral)
    line = best_axis(hinge, trochlea, capitellum, stretch, degree)
    for _ in range(2):
        trochlea_errors, capitellum_errors = trial(line, trochlea, capitellum, stretch, degree)
        trochlea = [p for p, error in zip(trochlea, trochlea_errors) if abs(error) < trim]
        capitellum = [p for p, error in zip(capitellum, capitellum_errors) if abs(error) < trim]
        line = best_axis(hinge, trochlea, capitellum, stretch, degree)
    if math.degrees(math.acos(min(1.0, abs(dot(line[1], axis))))) > 1e-3:
        raise SystemExit("the axis fitted here is not the axis recorded in elbow.json")

    # Positions about the axis elbow.json records. The trochlea's profile
    # covers the stretch between its two crests and a margin beyond.
    margin = fit["crest_margin_mm"] * MM
    measured = []
    for p in trochlea:
        s, rho = along_and_radius(p, axis_point, axis)
        if middle - half - margin <= s <= middle + half + margin:
            measured.append((s, rho, rho - polynomial(bone, (s - middle) / half)))
    trochlea = measured
    measured = []
    for p in capitellum:
        s, rho = along_and_radius(p, axis_point, axis)
        measured.append((s, rho, math.hypot(s - ball_along, rho) - ball_radius))
    capitellum = measured

    fits = elbow["fits"]
    for name, points, count, misfit in (
        ("trochlea", trochlea, fits["trochlea_points"], fits["trochlea_rms"]),
        ("capitellum", capitellum, fits["capitellum_points"], fits["capitellum_rms"]),
    ):
        found = rms([error for _, _, error in points])
        if len(points) != count or abs(found - misfit) > 2e-9:
            raise SystemExit(
                f"{name}: {len(points)} points with a misfit of {found / MM:.4f} mm, but elbow.json "
                f"records {count} points and {misfit / MM:.4f} mm"
            )

    lines = [
        "# Surface points of the atlas humerus (BodyParts3D 4.0, element FJ3368) that the elbow's joint",
        "# surfaces were fitted to: the points models/arm/elbow.json counts in `fits`.",
        "# Written by tools/meshes/joint_surface_points.py. Do not edit.",
        "# BodyParts3D, (c) The Database Center for Life Science licensed under CC Attribution 4.0 International.",
        "# along_mm: position along the fitted axis of the joint surfaces from the point of the axis nearest",
        "# the elbow centre, lateral positive. from_axis_mm: distance from that axis.",
        "surface,along_mm,from_axis_mm",
    ]
    for name, points in (("trochlea", trochlea), ("capitellum", capitellum)):
        for s, rho, _ in sorted(points):
            lines.append(f"{name},{s / MM:.4f},{rho / MM:.4f}")
    return "\n".join(lines) + "\n"


def main():
    text = build()
    if "--check" in sys.argv[1:]:
        if not OUTPUT.exists() or OUTPUT.read_text(encoding="utf-8") != text:
            raise SystemExit(f"{OUTPUT.relative_to(ROOT)} is out of date; run this script without --check")
        print(f"{OUTPUT.relative_to(ROOT)} is up to date")
        return
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    OUTPUT.write_text(text, encoding="utf-8")
    print(f"wrote {OUTPUT.relative_to(ROOT)}: {text.count(chr(10)) - 7} points")


if __name__ == "__main__":
    main()
