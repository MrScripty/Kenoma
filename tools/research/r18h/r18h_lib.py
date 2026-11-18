"""Shared vectors and model readers for the R18h scripts (standard library only).

Reads the committed model files `models/arm/arm.json` and `models/arm/elbow-seated.json`
(repository files, produced by `arm_builder`; no outside data).
"""
import json
import math
import os

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))


def load(rel):
    with open(os.path.join(ROOT, rel)) as fh:
        return json.load(fh)


def sub(u, v):
    return [x - y for x, y in zip(u, v)]


def add(u, v):
    return [x + y for x, y in zip(u, v)]


def mul(s, u):
    return [s * x for x in u]


def dot(u, v):
    return sum(x * y for x, y in zip(u, v))


def cross(u, v):
    return [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]


def norm(u):
    return math.sqrt(dot(u, u))


def unit(u):
    return mul(1.0 / norm(u), u)


def rot(p, c, ax, th):
    """Rotate point p about the line through c along ax by th (right hand)."""
    v = sub(p, c)
    k = unit(ax)
    return add(c, add(add(mul(math.cos(th), v), mul(math.sin(th), cross(k, v))),
                      mul(dot(k, v) * (1 - math.cos(th)), k)))


def profile(coefficients, centre, half_width, s):
    """The trochlea's radius (m) and its first two derivatives along the axis inside the
    polynomial's range, as `biomech::joint::contact::Profile::at` evaluates them."""
    u = (s - centre) / half_width
    r = sum(c * u ** i for i, c in enumerate(coefficients))
    d1 = sum(i * c * u ** (i - 1) for i, c in enumerate(coefficients) if i > 0) / half_width
    d2 = sum(i * (i - 1) * c * u ** (i - 2) for i, c in enumerate(coefficients) if i > 1) / half_width ** 2
    return r, d1, d2
