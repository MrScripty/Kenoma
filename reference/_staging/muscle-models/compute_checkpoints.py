#!/usr/bin/env python3
"""Evaluate the transcribed Hill-type muscle equations and write checkpoints.csv.

Standard library only. Every function below is a direct transcription of the
equation recorded in thelen2003.md, millard2013.md or degroote2016.md, which in
turn cite the fetched source (file + line range at opensim-core tag 4.6, or
paper equation/table number).

The numbers written by this script are COMPUTED FROM THE TRANSCRIPTION. They
are not measurements and they were not produced by running OpenSim.

Usage:  python3 -I compute_checkpoints.py [--derived]
        (writes checkpoints.csv next to this file; --derived also prints the
        derived constants and Bezier control points quoted in the .md files)
"""

import csv
import math
import os
import sys

EPS = sys.float_info.epsilon  # SimTK::Eps for double
ROOT_EPS = math.sqrt(EPS)


def clamp(lo, x, hi):
    return max(lo, min(x, hi))


# =============================================================================
# 1. Thelen 2003 as coded in OpenSim::Thelen2003Muscle (tag 4.6)
# =============================================================================

THELEN_DEFAULT = dict(
    FmaxTendonStrain=0.04,
    FmaxMuscleStrain=0.6,
    KshapeActive=0.45,
    KshapePassive=5.0,
    Af=0.25,
    Flen=1.4,
    fv_linear_extrap_threshold=0.95,
    activation_time_constant=0.015,
    deactivation_time_constant=0.050,
    minimum_activation=0.01,
)

# Values written in education/data/elbow-v1/sources/arm26.osim for all six
# Thelen2003Muscle actuators; properties the file does not set keep the
# OpenSim defaults above.
THELEN_ARM26 = dict(
    THELEN_DEFAULT,
    FmaxTendonStrain=0.033,
    KshapeActive=0.5,
    KshapePassive=4.0,
    Af=0.3,
    Flen=1.8,
    activation_time_constant=0.01,
    deactivation_time_constant=0.04,
)


def first_order_activation_rate(a, u, t_act, t_deact, a_min):
    """MuscleFirstOrderActivationDynamicModel::calcDerivative (cpp 77-87)."""
    a = clamp(a_min, a, 1.0)
    if u > a:
        tau = t_act * (0.5 + 1.5 * a)
    else:
        tau = t_deact / (0.5 + 1.5 * a)
    return (u - a) / tau


def thelen_fal(lce_n, p):
    """Thelen2003Muscle::calcfal (cpp 1419-1424)."""
    x = (lce_n - 1.0) * (lce_n - 1.0)
    return math.exp(-x / p["KshapeActive"])


def thelen_fpe(lce_n, p):
    """Thelen2003Muscle::calcfpe (cpp 1440-1452)."""
    if lce_n > 1.0:
        e0 = p["FmaxMuscleStrain"]
        kpe = p["KshapePassive"]
        return (math.exp(kpe * (lce_n - 1.0) / e0) - 1.0) / (math.exp(kpe) - 1.0)
    return 0.0


def thelen_tendon_constants(p):
    """eToe and klin as coded in Thelen2003Muscle::calcfse (cpp 1284-1290)."""
    e0 = p["FmaxTendonStrain"]
    k_toe = 3.0
    f_toe = 33.0 / 100.0
    t1 = math.exp(3.0)
    e_toe = (99.0 * e0 * t1) / (166.0 * t1 - 67.0)
    klin = (67.0 / 100.0) * 1.0 / (e0 - (99.0 * e0 * t1) / (166.0 * t1 - 67.0))
    return k_toe, f_toe, e_toe, klin


def thelen_fse(tl_n, p):
    """Thelen2003Muscle::calcfse (cpp 1273-1302)."""
    x = tl_n - 1.0
    k_toe, f_toe, e_toe, klin = thelen_tendon_constants(p)
    if x > e_toe:
        return klin * (x - e_toe) + f_toe
    if x > 0.0:
        return (f_toe / (math.exp(k_toe) - 1.0)) * (math.exp(k_toe * x / e_toe) - 1.0)
    return 0.0


def thelen_dlce_n(act, fal, act_fal_fv, p):
    """Thelen2003Muscle::calcdlceN (cpp 1509-1580).

    Returns normalised fibre velocity (fibre velocity / (Vmax * optimal fibre
    length)); positive is lengthening.
    """
    af = p["Af"]
    a = act
    afl = a * fal
    fm = act_fal_fv
    flen = p["Flen"]
    fm_asy_c = 0.0
    fm_asy_e = afl * flen
    thresh = p["fv_linear_extrap_threshold"]
    if fm > fm_asy_c and fm < fm_asy_e * thresh:
        if fm <= afl:
            b = afl + fm / af
        else:
            b = ((2.0 + 2.0 / af) * (afl * flen - fm)) / (flen - 1.0)
        return (0.25 + 0.75 * a) * (fm - afl) / b
    if fm <= fm_asy_c:
        fm0 = fm_asy_c
        b = afl + fm0 / af
        db = 1.0 / af
    else:
        fm0 = thresh * fm_asy_e
        b = ((2.0 + 2.0 / af) * (afl * flen - fm0)) / (flen - 1.0)
        db = ((2.0 + 2.0 / af) * (-1.0)) / (flen - 1.0)
    dlce0 = (0.25 + 0.75 * a) * (fm0 - afl) / b
    dlce_dfm = (0.25 + 0.75 * a) * 1.0 / b - ((0.25 + 0.75 * a) * (fm0 - afl) / (b * b)) * db
    return dlce0 + dlce_dfm * (fm - fm0)


def thelen_ddlce_dfm(act, fal, act_fal_fv, p):
    """Thelen2003Muscle::calcDdlceDaFalFv (cpp 1593-1657)."""
    af = p["Af"]
    a = act
    afl = a * fal
    fm = act_fal_fv
    flen = p["Flen"]
    fm_asy_c = 0.0
    fm_asy_e = afl * flen
    thresh = p["fv_linear_extrap_threshold"]
    if fm > fm_asy_c and fm < fm_asy_e * thresh:
        if fm <= afl:
            b = afl + fm / af
            db = 1.0 / af
        else:
            b = ((2.0 + 2.0 / af) * (afl * flen - fm)) / (flen - 1.0)
            db = ((2.0 + 2.0 / af) * (-1.0)) / (flen - 1.0)
        return (0.25 + 0.75 * a) * 1.0 / b - ((0.25 + 0.75 * a) * (fm - afl) / (b * b)) * db
    if fm <= fm_asy_c:
        fm0 = fm_asy_c
        b = afl + fm0 / af
        db = 1.0 / af
    else:
        fm0 = thresh * fm_asy_e
        b = ((2.0 + 2.0 / af) * (afl * flen - fm0)) / (flen - 1.0)
        db = ((2.0 + 2.0 / af) * (-1.0)) / (flen - 1.0)
    return (0.25 + 0.75 * a) * 1.0 / b - ((0.25 + 0.75 * a) * (fm0 - afl) / (b * b)) * db


def thelen_fv_inv(act, fal, dlce_n, p, tol=1e-14, max_iter=200):
    """Thelen2003Muscle::calcfvInv (cpp 1664-1699), Newton on a*fal*fv.

    OpenSim calls this with tol = 1e-6 (or the equilibrium tolerance); a
    tighter tolerance is used here so the checkpoint is the converged root.
    """
    ferr = 1.0
    it = 0
    afalfv = 1.0 * act * fal
    while abs(ferr) >= tol and it < max_iter:
        d1 = thelen_dlce_n(act, fal, afalfv, p)
        ferr = d1 - dlce_n
        dd = thelen_ddlce_dfm(act, fal, afalfv, p)
        if abs(dd) > 0.0:
            afalfv = afalfv - ferr / dd
        it += 1
    if abs(ferr) >= tol:
        raise RuntimeError("thelen_fv_inv did not converge")
    return max(0.0, afalfv / (act * fal))


# --- fixed-width parallelogram pennation model (shared by Thelen and Millard)

def penn_height(lopt, alpha0):
    """MuscleFixedWidthPennationModel (cpp 107-108)."""
    return lopt * math.sin(alpha0)


def penn_min_fiber_length(lopt, alpha0, alpha_max):
    """MuscleFixedWidthPennationModel (cpp 114-118)."""
    if alpha_max > 0.0:
        return penn_height(lopt, alpha0) / math.sin(alpha_max)
    return lopt * 0.01


def penn_angle(lce, lopt, alpha0, alpha_max):
    """MuscleFixedWidthPennationModel::calcPennationAngle (cpp 126-143)."""
    phi = 0.0
    if alpha0 > EPS:
        lmin = penn_min_fiber_length(lopt, alpha0, alpha_max)
        if lce > lmin:
            sin_phi = penn_height(lopt, alpha0) / lce
            phi = math.asin(sin_phi) if sin_phi < math.sin(alpha_max) else alpha_max
        else:
            phi = alpha_max
    return phi


# =============================================================================
# 2. Millard 2013 as coded in OpenSim::Millard2012EquilibriumMuscle (tag 4.6)
# =============================================================================

def scale_curviness(curviness):
    """SmoothSegmentedFunctionFactory::scaleCurviness (cpp 54-58)."""
    return 0.1 + 0.8 * curviness


def corner(x0, y0, dydx0, x1, y1, dydx1, curviness):
    """SegmentedQuinticBezierToolkit::calcQuinticBezierCornerControlPoints
    (cpp 141-231). Returns (xpts, ypts), six control points each."""
    if abs(dydx0 - dydx1) > ROOT_EPS:
        xc = (y1 - y0 - x1 * dydx1 + x0 * dydx0) / (dydx0 - dydx1)
    else:
        xc = (x1 + x0) / 2.0
    yc = (xc - x1) * dydx1 + y1
    a = (xc - x0) ** 2 + (yc - y0) ** 2
    b = (xc - x1) ** 2 + (yc - y1) ** 2
    c = (x1 - x0) ** 2 + (y1 - y0) ** 2
    if not (c > a and c > b):
        raise ValueError("inputs are not consistent with a C-shaped corner")
    x0_mid = x0 + curviness * (xc - x0)
    y0_mid = y0 + curviness * (yc - y0)
    x1_mid = x1 + curviness * (xc - x1)
    y1_mid = y1 + curviness * (yc - y1)
    return ([x0, x0_mid, x0_mid, x1_mid, x1_mid, x1],
            [y0, y0_mid, y0_mid, y1_mid, y1_mid, y1])


def bezier(u, p):
    """Quintic Bezier value (Bernstein form; equals the expanded polynomial in
    SegmentedQuinticBezierToolkit::calcQuinticBezierCurveDerivU order 0,
    cpp 622-646)."""
    v = 1.0 - u
    return (p[0] * v ** 5 + 5.0 * p[1] * v ** 4 * u + 10.0 * p[2] * v ** 3 * u ** 2
            + 10.0 * p[3] * v ** 2 * u ** 3 + 5.0 * p[4] * v * u ** 4 + p[5] * u ** 5)


def bezier_du(u, p):
    """d/du of the quintic Bezier (order 1, cpp 647-667)."""
    v = 1.0 - u
    d = [5.0 * (p[i + 1] - p[i]) for i in range(5)]
    return (d[0] * v ** 4 + 4.0 * d[1] * v ** 3 * u + 6.0 * d[2] * v ** 2 * u ** 2
            + 4.0 * d[3] * v * u ** 3 + d[4] * u ** 4)


class SmoothSegmented:
    """SmoothSegmentedFunction value/first derivative (cpp 604-655).

    x(u) is solved for u by bisection to machine precision. OpenSim seeds a
    Newton iteration from a cubic-spline guess and stops at |x(u) - x| <=
    100*eps; both locate the same root.
    """

    def __init__(self, xs, ys, x0, x1, y0, y1, dydx0, dydx1):
        self.xs, self.ys = xs, ys
        self.x0, self.x1, self.y0, self.y1 = x0, x1, y0, y1
        self.dydx0, self.dydx1 = dydx0, dydx1

    def _segment(self, x):
        for i, px in enumerate(self.xs):
            if px[0] <= x < px[5]:
                return i
        if x == self.xs[-1][5]:
            return len(self.xs) - 1
        raise ValueError("x outside the Bezier set")

    def _u(self, x, px):
        if x == px[0]:
            return 0.0
        if x == px[5]:
            return 1.0
        lo, hi = 0.0, 1.0
        for _ in range(200):
            mid = 0.5 * (lo + hi)
            if bezier(mid, px) < x:
                lo = mid
            else:
                hi = mid
        return 0.5 * (lo + hi)

    def value(self, x):
        if x < self.x0:
            return self.y0 + self.dydx0 * (x - self.x0)
        if x > self.x1:
            return self.y1 + self.dydx1 * (x - self.x1)
        i = self._segment(x)
        return bezier(self._u(x, self.xs[i]), self.ys[i])

    def derivative(self, x):
        if x < self.x0:
            return self.dydx0
        if x > self.x1:
            return self.dydx1
        i = self._segment(x)
        u = self._u(x, self.xs[i])
        return bezier_du(u, self.ys[i]) / bezier_du(u, self.xs[i])


def millard_active_force_length(x0=0.47 - 0.0259, x1=0.73, x2=1.0, x3=1.8123,
                                ylow=0.1, dydx=0.8616, curviness=1.0):
    """SmoothSegmentedFunctionFactory::createFiberActiveForceLengthCurve
    (cpp 62-186) with the ActiveForceLengthCurve defaults (cpp 70-83, 103-116).
    """
    c = scale_curviness(curviness)
    x_delta = 0.05 * x2
    xs = x2 - x_delta
    y0 = 0.0
    dydx0 = 0.0
    y1 = 1.0 - dydx * (xs - x1)
    dydx01 = 1.25 * (y1 - y0) / (x1 - x0)
    x01 = x0 + 0.5 * (x1 - x0)
    y01 = y0 + 0.5 * (y1 - y0)
    x1s = x1 + 0.5 * (xs - x1)
    y1s = y1 + 0.5 * (1.0 - y1)
    dydx1s = dydx
    y2 = 1.0
    dydx2 = 0.0
    y3 = 0.0
    dydx3 = 0.0
    x23 = (x2 + x_delta) + 0.5 * (x3 - (x2 + x_delta))
    y23 = y2 + 0.5 * (y3 - y2)
    dydx23 = (y3 - y2) / ((x3 - x_delta) - (x2 + x_delta))
    segs = [
        corner(x0, ylow, dydx0, x01, y01, dydx01, c),
        corner(x01, y01, dydx01, x1s, y1s, dydx1s, c),
        corner(x1s, y1s, dydx1s, x2, y2, dydx2, c),
        corner(x2, y2, dydx2, x23, y23, dydx23, c),
        corner(x23, y23, dydx23, x3, ylow, dydx3, c),
    ]
    return SmoothSegmented([s[0] for s in segs], [s[1] for s in segs],
                           x0, x3, ylow, ylow, 0.0, 0.0)


def _fv_segments(fmax_e, dydx_c, dydx_near_c, dydx_iso, dydx_e, dydx_near_e,
                 conc_curviness, ecc_curviness):
    c_c = scale_curviness(conc_curviness)
    c_e = scale_curviness(ecc_curviness)
    x_c, y_c = -1.0, 0.0
    x_near_c = -0.9
    y_near_c = y_c + 0.5 * dydx_near_c * (x_near_c - x_c) + 0.5 * dydx_c * (x_near_c - x_c)
    x_iso, y_iso = 0.0, 1.0
    x_e, y_e = 1.0, fmax_e
    x_near_e = 0.9
    y_near_e = y_e + 0.5 * dydx_near_e * (x_near_e - x_e) + 0.5 * dydx_e * (x_near_e - x_e)
    segs = [
        corner(x_c, y_c, dydx_c, x_near_c, y_near_c, dydx_near_c, c_c),
        corner(x_near_c, y_near_c, dydx_near_c, x_iso, y_iso, dydx_iso, c_c),
        corner(x_iso, y_iso, dydx_iso, x_near_e, y_near_e, dydx_near_e, c_e),
        corner(x_near_e, y_near_e, dydx_near_e, x_e, y_e, dydx_e, c_e),
    ]
    return segs, (x_c, x_e, y_c, y_e)


def millard_force_velocity(fmax_e=1.4, dydx_c=0.0, dydx_near_c=0.25, dydx_iso=5.0,
                           dydx_e=0.0, dydx_near_e=0.15, conc_curviness=0.6,
                           ecc_curviness=0.9):
    """SmoothSegmentedFunctionFactory::createFiberForceVelocityCurve
    (cpp 188-295) with the ForceVelocityCurve defaults (cpp 75-85)."""
    segs, (x_c, x_e, y_c, y_e) = _fv_segments(
        fmax_e, dydx_c, dydx_near_c, dydx_iso, dydx_e, dydx_near_e,
        conc_curviness, ecc_curviness)
    return SmoothSegmented([s[0] for s in segs], [s[1] for s in segs],
                           x_c, x_e, y_c, y_e, dydx_c, dydx_e)


def millard_force_velocity_inverse(fmax_e=1.4, dydx_c=0.125, dydx_near_c=0.25,
                                   dydx_iso=5.0, dydx_e=0.075, dydx_near_e=0.15,
                                   conc_curviness=0.6, ecc_curviness=0.9):
    """SmoothSegmentedFunctionFactory::createFiberForceVelocityInverseCurve
    (cpp 298-405); x and y control points are swapped. Default end slopes are
    the ones Millard2012EquilibriumMuscle passes: 0.5 * the 'near' slopes
    (Millard2012EquilibriumMuscle.cpp 479-485)."""
    segs, (x_c, x_e, y_c, y_e) = _fv_segments(
        fmax_e, dydx_c, dydx_near_c, dydx_iso, dydx_e, dydx_near_e,
        conc_curviness, ecc_curviness)
    return SmoothSegmented([s[1] for s in segs], [s[0] for s in segs],
                           y_c, y_e, x_c, x_e, 1.0 / dydx_c, 1.0 / dydx_e)


def millard_fiber_force_length(e_zero=0.0, e_iso=0.7, k_low=0.2, k_iso=None,
                               curviness=0.75):
    """SmoothSegmentedFunctionFactory::createFiberForceLengthCurve
    (cpp 581-678) with the FiberForceLengthCurve fitted defaults
    (FiberForceLengthCurve.cpp 73-80, 130-142)."""
    if k_iso is None:
        k_iso = 2.0 / (e_iso - e_zero)
    c = scale_curviness(curviness)
    x_zero = 1.0 + e_zero
    y_zero = 0.0
    x_iso = 1.0 + e_iso
    y_iso = 1.0
    delta_x = min(0.1 * (1.0 / k_iso), 0.1 * (x_iso - x_zero))
    x_low = x_zero + delta_x
    x_foot = x_zero + 0.5 * (x_low - x_zero)
    y_foot = 0.0
    y_low = y_foot + k_low * (x_low - x_foot)
    segs = [
        corner(x_zero, y_zero, 0.0, x_low, y_low, k_low, c),
        corner(x_low, y_low, k_low, x_iso, y_iso, k_iso, c),
    ]
    return SmoothSegmented([s[0] for s in segs], [s[1] for s in segs],
                           x_zero, x_iso, y_zero, y_iso, 0.0, k_iso)


def millard_tendon_force_length(e_iso=0.049, k_iso=None, f_toe=2.0 / 3.0,
                                curviness=0.5):
    """SmoothSegmentedFunctionFactory::createTendonForceLengthCurve
    (cpp 683-782) with the TendonForceLengthCurve fitted defaults
    (TendonForceLengthCurve.cpp 82-91, 137-139)."""
    if k_iso is None:
        k_iso = 1.375 / e_iso
    c = scale_curviness(curviness)
    x0, y0, dydx0 = 1.0, 0.0, 0.0
    x_iso = 1.0 + e_iso
    y_iso = 1.0
    y_toe = f_toe
    x_toe = (y_toe - 1.0) / k_iso + x_iso
    x_foot = 1.0 + (x_toe - 1.0) / 10.0
    y_foot = 0.0
    y_toe_mid = y_toe * 0.5
    x_toe_mid = (y_toe_mid - y_iso) / k_iso + x_iso
    dydx_toe_mid = (y_toe_mid - y_foot) / (x_toe_mid - x_foot)
    x_toe_ctrl = x_foot + 0.5 * (x_toe_mid - x_foot)
    y_toe_ctrl = y_foot + dydx_toe_mid * (x_toe_ctrl - x_foot)
    segs = [
        corner(x0, y0, dydx0, x_toe_ctrl, y_toe_ctrl, dydx_toe_mid, c),
        corner(x_toe_ctrl, y_toe_ctrl, dydx_toe_mid, x_toe, y_toe, k_iso, c),
    ]
    return SmoothSegmented([s[0] for s in segs], [s[1] for s in segs],
                           x0, x_toe, y0, y_toe, dydx0, k_iso)


def millard_paper_activation_rate(a, u, t_act, t_deact, a_min):
    """Millard et al. 2013, Eqs. (1)-(3)."""
    a_hat = (a - a_min) / (1.0 - a_min)
    if u > a_hat:
        tau = t_act * (0.5 + 1.5 * a_hat)
    else:
        tau = t_deact / (0.5 + 1.5 * a_hat)
    return (u - a_hat) / tau


# =============================================================================
# 3. De Groote 2016: paper supplement (Table 1) and OpenSim
#    DeGrooteFregly2016Muscle (tag 4.6)
# =============================================================================

DGF_PAPER = dict(
    kT=35.0, c1=0.200, c2=0.995, c3=0.250,
    b=[(0.815, 1.055, 0.162, 0.063),   # (b1i, b2i, b3i, b4i), i = 1
       (0.433, 0.717, -0.030, 0.200),  # i = 2
       (0.100, 1.000, 0.354, 0.000)],  # i = 3
    kpe=4.0, e0=0.6,
    d1=-0.318, d2=-8.149, d3=-0.374, d4=0.886,
)

DGF_CODE = dict(
    c1=0.200, c2=1.0, c3=0.200,
    tendon_strain_at_one_norm_force=0.049,
    b=[(0.8150671134243542, 1.055033428970575, 0.162384573599574, 0.063303448465465),
       (0.433004984392647, 0.716775413397760, -0.029947116970696, 0.200356847296188),
       (0.1, 1.0, 0.353553390593274, 0.0)],
    kpe=4.0, e0=0.6, min_norm_fiber_length=0.2,
    d1=-0.3211346127989808, d2=-8.149, d3=-0.374, d4=0.8825327733249912,
)


def dgf_activation_rate(a, e, t_act, t_deact, b):
    """De Groote et al. 2016 Eqs. (1)-(2); identical in
    DeGrooteFregly2016Muscle.cpp 226-236."""
    f = 0.5 * math.tanh(b * (e - a))
    z = 0.5 + 1.5 * a
    return ((f + 0.5) / (t_act * z) + (-f + 0.5) * z / t_deact) * (e - a)


def dgf_fact_as_printed(lm, p):
    """Supplement Eq. (S2) exactly as printed: denominator NOT squared."""
    return sum(b1 * math.exp(-0.5 * (lm - b2) ** 2 / (b3 + b4 * lm))
               for (b1, b2, b3, b4) in p["b"])


def dgf_fact_squared(lm, p):
    """DeGrooteFregly2016Muscle::calcGaussianLikeCurve (h 901-906):
    denominator squared."""
    return sum(b1 * math.exp(-0.5 * (lm - b2) ** 2 / (b3 + b4 * lm) ** 2)
               for (b1, b2, b3, b4) in p["b"])


def dgf_fv(v, p):
    """Supplement Eq. (S4); DeGrooteFregly2016Muscle.h 449-455."""
    t = p["d2"] * v + p["d3"]
    return p["d1"] * math.log(t + math.sqrt(t * t + 1.0)) + p["d4"]


def dgf_fv_inverse_code(fv, p):
    """DeGrooteFregly2016Muscle::calcForceVelocityInverseCurve (h 460-466)."""
    return (math.sinh(1.0 / p["d1"] * (fv - p["d4"])) - p["d3"]) / p["d2"]


def dgf_fpas_paper(lm, p):
    """Supplement Eq. (S3)."""
    return (math.exp(p["kpe"] * (lm - 1.0) / p["e0"]) - 1.0) / (math.exp(p["kpe"]) - 1.0)


def dgf_fpas_code(lm, p):
    """DeGrooteFregly2016Muscle::calcPassiveForceMultiplier (h 479-490)."""
    offset = math.exp(p["kpe"] * (p["min_norm_fiber_length"] - 1.0) / p["e0"])
    denom = math.exp(p["kpe"]) - offset
    return (math.exp(p["kpe"] * (lm - 1.0) / p["e0"]) - offset) / denom


def dgf_ft_paper(lt, p):
    """Supplement Eq. (S1)."""
    return p["c1"] * math.exp(p["kT"] * (lt - p["c2"])) - p["c3"]


def dgf_kt_code(p):
    """DeGrooteFregly2016Muscle::getTendonStiffnessParameter (h 891-894)."""
    return math.log((1.0 + p["c3"]) / p["c1"]) / (
        1.0 + p["tendon_strain_at_one_norm_force"] - p["c2"])


def dgf_ft_code(lt, p):
    """DeGrooteFregly2016Muscle::calcTendonForceMultiplier (h 529-532)."""
    return p["c1"] * math.exp(dgf_kt_code(p) * (lt - p["c2"])) - p["c3"]


def dgf_ft_inverse_code(ft, p):
    """DeGrooteFregly2016Muscle::calcTendonForceLengthInverseCurve (h 561-565)."""
    return math.log((1.0 / p["c1"]) * (ft + p["c3"])) / dgf_kt_code(p) + p["c2"]


# =============================================================================
# Static fibre-tendon equilibrium (zero muscle-tendon velocity)
# =============================================================================

def _roots(f, lo, hi, n=4000):
    """All sign changes of f on [lo, hi], refined by bisection."""
    out = []
    xs = [lo + (hi - lo) * i / n for i in range(n + 1)]
    prev_x, prev_f = xs[0], f(xs[0])
    for x in xs[1:]:
        fx = f(x)
        if prev_f == 0.0:
            out.append(prev_x)
        elif prev_f * fx < 0.0:
            a, b, fa = prev_x, x, prev_f
            for _ in range(200):
                m = 0.5 * (a + b)
                fm = f(m)
                if fa * fm <= 0.0:
                    b = m
                else:
                    a, fa = m, fm
            out.append(0.5 * (a + b))
        prev_x, prev_f = x, fx
    return out


def static_equilibrium_fiber_state(act, lmt, lopt, lts, alpha0, alpha_max,
                                   fal, fpe, fse, lce_lo, lce_hi):
    """Roots lce of  (act*fal(lce/lopt)*1 + fpe(lce/lopt))*cos(phi) - fse(lt/lts) = 0
    with lt = lmt - lce*cos(phi) (fv = 1, fibre velocity 0, no damping force).
    Forces are in units of Fmax."""
    def err(lce):
        phi = penn_angle(lce, lopt, alpha0, alpha_max)
        lt = lmt - lce * math.cos(phi)
        return (act * fal(lce / lopt) + fpe(lce / lopt)) * math.cos(phi) - fse(lt / lts)
    return _roots(err, lce_lo, lce_hi)


def dgf_static_equilibrium(act, lmt, lopt, lts, alpha0, p):
    """DeGrooteFregly2016Muscle::computeInitialFiberEquilibrium (cpp 570-598):
    bisection on normalised tendon force in [0, 5] of
        residual = FT~ - (a*fact*fv + fpas)*cos(alpha)
    in implicit mode with dFT~/dt = 0; here muscle-tendon velocity = 0 so the
    fibre velocity is 0 and fv = fv(0). Fibre damping default is 0."""
    width = lopt * math.sin(alpha0)
    fv0 = dgf_fv(0.0, p)

    def residual(ft):
        lt = lts * dgf_ft_inverse_code(ft, p)
        lm_at = lmt - lt
        lm = math.sqrt(lm_at * lm_at + width * width)
        cos_a = lm_at / lm
        lmn = lm / lopt
        return ft - (act * dgf_fact_squared(lmn, p) * fv0 + dgf_fpas_code(lmn, p)) * cos_a
    return _roots(residual, 0.0, 5.0), residual


# =============================================================================
# Checkpoint table
# =============================================================================

HEADER = ["formulation", "curve", "variant", "x1_name", "x1", "x2_name", "x2",
          "x3_name", "x3", "y_name", "y"]


def g(x):
    return "" if x is None else repr(float(x))


def main():
    rows = []

    def add(form, curve, variant, y_name, y, x1, x2=(None, None), x3=(None, None)):
        rows.append([form, curve, variant, x1[0], g(x1[1]),
                     x2[0] or "", g(x2[1]), x3[0] or "", g(x3[1]), y_name, g(y)])

    act_pairs = [(0.01, 1.0), (0.05, 1.0), (0.2, 0.5), (0.5, 1.0), (0.9, 1.0),
                 (1.0, 1.0), (1.0, 0.0), (0.8, 0.2), (0.5, 0.0), (0.1, 0.01),
                 (0.005, 0.3), (0.3, 0.3)]

    # ---------------- Thelen ----------------
    for variant, p in (("opensim_default", THELEN_DEFAULT), ("arm26", THELEN_ARM26)):
        for a, u in act_pairs:
            add("thelen2003", "activation_dynamics", variant, "dadt_per_s",
                first_order_activation_rate(a, u, p["activation_time_constant"],
                                            p["deactivation_time_constant"],
                                            p["minimum_activation"]),
                ("activation", a), ("excitation", u))
        for l in (0.2, 0.4, 0.6, 0.8, 0.9, 1.0, 1.1, 1.2, 1.4, 1.6, 1.8, 2.0):
            add("thelen2003", "active_force_length", variant, "fal",
                thelen_fal(l, p), ("norm_fiber_length", l))
        for l in (0.8, 1.0, 1.05, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 2.0):
            add("thelen2003", "passive_force_length", variant, "fpe",
                thelen_fpe(l, p), ("norm_fiber_length", l))
        _, _, e_toe, _ = thelen_tendon_constants(p)
        e0 = p["FmaxTendonStrain"]
        for s in (-0.01, 0.0, 0.005, 0.01, 0.015, 0.02, e_toe, 0.025, 0.03, e0,
                  0.05, 0.08):
            add("thelen2003", "tendon_force_length", variant, "fse",
                thelen_fse(1.0 + s, p), ("norm_tendon_length", 1.0 + s))
        flen = p["Flen"]
        thr = p["fv_linear_extrap_threshold"]
        fv_vals = (-0.2, 0.0, 0.1, 0.25, 0.5, 0.75, 1.0, 0.5 * (1.0 + thr * flen),
                   0.9 * thr * flen, thr * flen, flen, flen + 0.2)
        for a in (1.0, 0.5):
            for fv in fv_vals:
                add("thelen2003", "force_velocity_forward", variant,
                    "norm_fiber_velocity",
                    thelen_dlce_n(a, 1.0, a * 1.0 * fv, p),
                    ("activation", a), ("fal", 1.0), ("fv_multiplier", fv))
        for a in (1.0, 0.5):
            for v in (-1.2, -1.0, -0.75, -0.5, -0.25, -0.1, 0.0, 0.05, 0.1, 0.25,
                      0.5, 1.0):
                add("thelen2003", "force_velocity_inverse", variant,
                    "fv_multiplier", thelen_fv_inv(a, 1.0, v, p),
                    ("activation", a), ("fal", 1.0), ("norm_fiber_velocity", v))

    # pennation (shared model); alpha0 = TRIlong value in arm26.osim
    alpha0 = 0.20943951
    alpha_max = math.acos(0.1)
    for l in (0.2, 0.2089, 0.25, 0.3, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0):
        phi = penn_angle(l, 1.0, alpha0, alpha_max)
        add("thelen2003", "pennation_angle", "alpha0_0.20943951_lopt_1",
            "pennation_angle_rad", phi, ("norm_fiber_length", l))
        add("thelen2003", "pennation_cos", "alpha0_0.20943951_lopt_1",
            "cos_pennation", math.cos(phi), ("norm_fiber_length", l))

    # static equilibrium, unit muscle (Fmax = 1, lopt = 1, lts = 1)
    for variant, p in (("opensim_default", THELEN_DEFAULT), ("arm26", THELEN_ARM26)):
        for alpha0_case in (0.0, 0.2):
            lmin = penn_min_fiber_length(1.0, alpha0_case, alpha_max)
            for a, lmt in ((0.01, 1.7), (0.5, 1.7), (1.0, 1.7), (0.01, 1.9),
                           (0.5, 1.9), (1.0, 1.9), (0.01, 2.1), (1.0, 2.0)):
                roots = static_equilibrium_fiber_state(
                    a, lmt, 1.0, 1.0, alpha0_case, alpha_max,
                    lambda x: thelen_fal(x, p), lambda x: thelen_fpe(x, p),
                    lambda x: thelen_fse(x, p), max(lmin, 0.05) + 1e-9, 2.2)
                if len(roots) != 1:
                    continue  # only unambiguous states are recorded
                lce = roots[0]
                phi = penn_angle(lce, 1.0, alpha0_case, alpha_max)
                v = "%s_alpha0_%g" % (variant, alpha0_case)
                add("thelen2003", "static_equilibrium_fiber_length", v,
                    "norm_fiber_length", lce, ("activation", a),
                    ("norm_mtu_length_over_lopt", lmt))
                add("thelen2003", "static_equilibrium_tendon_force", v,
                    "norm_tendon_force", thelen_fse(lmt - lce * math.cos(phi), p),
                    ("activation", a), ("norm_mtu_length_over_lopt", lmt))

    # ---------------- Millard ----------------
    for variant, t_act, t_deact, a_min in (("opensim_default", 0.010, 0.040, 0.01),):
        for a, u in act_pairs:
            add("millard2013", "activation_dynamics_code", variant, "dadt_per_s",
                first_order_activation_rate(a, u, t_act, t_deact, a_min),
                ("activation", a), ("excitation", u))
        for a, u in act_pairs:
            if a < a_min:
                continue  # Eq. (1) is stated for a in [a_min, 1]
            add("millard2013", "activation_dynamics_paper_eq1to3", variant,
                "dadt_per_s", millard_paper_activation_rate(a, u, t_act, t_deact, a_min),
                ("activation", a), ("excitation", u))

    afl_pts = (0.3, 0.4441, 0.5, 0.6, 0.73, 0.85, 0.95, 1.0, 1.1, 1.3, 1.6, 1.8123, 1.9)
    for variant, ylow in (("min_value_0.1_undamped_elastic", 0.1),
                          ("min_value_0.0_damped_default", 0.0)):
        cur = millard_active_force_length(ylow=ylow)
        for l in afl_pts:
            add("millard2013", "active_force_length", variant, "fal",
                cur.value(l), ("norm_fiber_length", l))
    fv_pts = (-1.2, -1.0, -0.95, -0.75, -0.5, -0.25, -0.1, 0.0, 0.1, 0.25, 0.5,
              0.95, 1.0, 1.2)
    for variant, dc, de in (("end_slopes_0_damped_default", 0.0, 0.0),
                            ("end_slopes_half_near_undamped_elastic", 0.125, 0.075)):
        cur = millard_force_velocity(dydx_c=dc, dydx_e=de)
        for v in fv_pts:
            add("millard2013", "force_velocity", variant, "fv_multiplier",
                cur.value(v), ("norm_fiber_velocity", v))
    inv = millard_force_velocity_inverse()
    for f in (-0.1, 0.0, 0.01, 0.1, 0.25, 0.5, 0.75, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5):
        add("millard2013", "force_velocity_inverse", "as_built_by_millard_muscle",
            "norm_fiber_velocity", inv.value(f), ("fv_multiplier", f))
    fpe = millard_fiber_force_length()
    for l in (0.9, 1.0, 1.0175, 1.035, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8):
        add("millard2013", "passive_force_length", "fitted_default", "fpe",
            fpe.value(l), ("norm_fiber_length", l))
    fse = millard_tendon_force_length()
    for s in (-0.01, 0.0, 0.005, 0.01, 0.015, 0.02, 0.025, 0.03, 0.035, 0.04,
              0.049, 0.06):
        add("millard2013", "tendon_force_length", "fitted_default", "fse",
            fse.value(1.0 + s), ("norm_tendon_length", 1.0 + s))

    # static equilibrium for the damped default muscle (fal minimum 0), unit muscle
    afl0 = millard_active_force_length(ylow=0.0)
    for alpha0_case in (0.0, 0.2):
        lmin = max(0.47 - 0.0259, penn_min_fiber_length(1.0, alpha0_case, alpha_max))
        for a, lmt in ((0.01, 1.7), (0.5, 1.7), (1.0, 1.7), (0.01, 1.9), (0.5, 1.9),
                       (1.0, 1.9), (0.01, 2.1), (1.0, 2.0)):
            roots = static_equilibrium_fiber_state(
                a, lmt, 1.0, 1.0, alpha0_case, alpha_max,
                afl0.value, fpe.value, fse.value, lmin + 1e-9, 2.2)
            if len(roots) != 1:
                continue
            lce = roots[0]
            phi = penn_angle(lce, 1.0, alpha0_case, alpha_max)
            v = "damped_default_alpha0_%g" % alpha0_case
            add("millard2013", "static_equilibrium_fiber_length", v,
                "norm_fiber_length", lce, ("activation", a),
                ("norm_mtu_length_over_lopt", lmt))
            add("millard2013", "static_equilibrium_tendon_force", v,
                "norm_tendon_force", fse.value(lmt - lce * math.cos(phi)),
                ("activation", a), ("norm_mtu_length_over_lopt", lmt))

    # ---------------- De Groote ----------------
    for variant, b in (("b_0.1_paper_and_code_default", 0.1),
                       ("b_10_code_recommended", 10.0)):
        for a, e in act_pairs:
            add("degroote2016", "activation_dynamics", variant, "dadt_per_s",
                dgf_activation_rate(a, e, 0.015, 0.060, b),
                ("activation", a), ("excitation", e))
    dgf_l = (0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.4, 1.6, 1.8)
    for l in dgf_l:
        add("degroote2016", "active_force_length",
            "paper_table1_eqS2_as_printed_unsquared_denominator", "fact",
            dgf_fact_as_printed(l, DGF_PAPER), ("norm_fiber_length", l))
    for l in dgf_l:
        add("degroote2016", "active_force_length",
            "paper_table1_coefficients_squared_denominator", "fact",
            dgf_fact_squared(l, DGF_PAPER), ("norm_fiber_length", l))
    for l in dgf_l:
        add("degroote2016", "active_force_length", "opensim_4.6", "fact",
            dgf_fact_squared(l, DGF_CODE), ("norm_fiber_length", l))
    dgf_v = (-1.0, -0.75, -0.5, -0.25, -0.1, 0.0, 0.1, 0.25, 0.5, 0.75, 1.0)
    for variant, p in (("paper_table1", DGF_PAPER), ("opensim_4.6", DGF_CODE)):
        for v in dgf_v:
            add("degroote2016", "force_velocity", variant, "fv_multiplier",
                dgf_fv(v, p), ("norm_fiber_velocity", v))
    for f in (0.0, 0.1, 0.25, 0.5, 0.75, 1.0, 1.2, 1.4, 1.6, 1.75):
        add("degroote2016", "force_velocity_inverse", "opensim_4.6",
            "norm_fiber_velocity", dgf_fv_inverse_code(f, DGF_CODE),
            ("fv_multiplier", f))
    dgf_lp = (0.2, 0.4, 0.6, 0.8, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.8)
    for l in dgf_lp:
        add("degroote2016", "passive_force_length", "paper_eqS3", "fpas",
            dgf_fpas_paper(l, DGF_PAPER), ("norm_fiber_length", l))
    for l in dgf_lp:
        add("degroote2016", "passive_force_length", "opensim_4.6", "fpas",
            dgf_fpas_code(l, DGF_CODE), ("norm_fiber_length", l))
    dgf_s = (-0.01, 0.0, 0.005, 0.01, 0.02, 0.03, 0.04, 0.0474, 0.049, 0.06, 0.08)
    for s in dgf_s:
        add("degroote2016", "tendon_force_length", "paper_table1_kT35", "ft",
            dgf_ft_paper(1.0 + s, DGF_PAPER), ("norm_tendon_length", 1.0 + s))
    for s in dgf_s:
        add("degroote2016", "tendon_force_length", "opensim_4.6_strain_0.049", "ft",
            dgf_ft_code(1.0 + s, DGF_CODE), ("norm_tendon_length", 1.0 + s))

    for alpha0_case in (0.0, 0.2):
        for a, lmt in ((0.01, 1.7), (0.5, 1.7), (1.0, 1.7), (0.01, 1.9), (0.5, 1.9),
                       (1.0, 1.9), (0.01, 2.1), (1.0, 2.0)):
            roots, _ = dgf_static_equilibrium(a, lmt, 1.0, 1.0, alpha0_case, DGF_CODE)
            if len(roots) != 1:
                continue
            ft = roots[0]
            lt = dgf_ft_inverse_code(ft, DGF_CODE)
            lm = math.sqrt((lmt - lt) ** 2 + math.sin(alpha0_case) ** 2)
            v = "opensim_4.6_alpha0_%g" % alpha0_case
            add("degroote2016", "static_equilibrium_tendon_force", v,
                "norm_tendon_force", ft, ("activation", a),
                ("norm_mtu_length_over_lopt", lmt))
            add("degroote2016", "static_equilibrium_fiber_length", v,
                "norm_fiber_length", lm, ("activation", a),
                ("norm_mtu_length_over_lopt", lmt))

    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "checkpoints.csv")
    with open(out, "w", newline="") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(HEADER)
        w.writerows(rows)
    print("wrote %d rows to %s" % (len(rows), out))

    if "--derived" in sys.argv:
        print_derived()


def print_derived():
    print("\n== Thelen derived tendon constants ==")
    for name, p in (("default", THELEN_DEFAULT), ("arm26", THELEN_ARM26)):
        k_toe, f_toe, e_toe, klin = thelen_tendon_constants(p)
        print(name, "e0", p["FmaxTendonStrain"], "eToe", repr(e_toe),
              "eToe/e0", repr(e_toe / p["FmaxTendonStrain"]),
              "klin", repr(klin), "klin*e0", repr(klin * p["FmaxTendonStrain"]),
              "fse(1+e0)", repr(thelen_fse(1.0 + p["FmaxTendonStrain"], p)))
        print(name, "fpe(1+e0m)", repr(thelen_fpe(1.0 + p["FmaxMuscleStrain"], p)),
              "fal(0.5)", repr(thelen_fal(0.5, p)))
        print(name, "dlceN at fv=0, a=1:", repr(thelen_dlce_n(1.0, 1.0, 0.0, p)),
              " a=0.5:", repr(thelen_dlce_n(0.5, 1.0, 0.0, p)))
    print("\n== Millard control points (x; y) ==")
    for name, cur in (("active_force_length ylow=0.1", millard_active_force_length(ylow=0.1)),
                      ("active_force_length ylow=0.0", millard_active_force_length(ylow=0.0)),
                      ("force_velocity default", millard_force_velocity()),
                      ("force_velocity end slopes 0.125/0.075",
                       millard_force_velocity(dydx_c=0.125, dydx_e=0.075)),
                      ("fiber_force_length", millard_fiber_force_length()),
                      ("tendon_force_length", millard_tendon_force_length())):
        print(name, " domain [%r, %r] y0 %r y1 %r dydx0 %r dydx1 %r" % (
            cur.x0, cur.x1, cur.y0, cur.y1, cur.dydx0, cur.dydx1))
        for i, (px, py) in enumerate(zip(cur.xs, cur.ys)):
            print("  seg", i, "x", ["%.10g" % v for v in px])
            print("       ", "y", ["%.10g" % v for v in py])
    t = millard_tendon_force_length()
    print("tendon: kIso", repr(1.375 / 0.049), "xToe", repr(t.x1),
          "fse(1.049)", repr(t.value(1.049)))
    f = millard_fiber_force_length()
    print("fiber: kIso", repr(2.0 / 0.7), "fpe(1.7)", repr(f.value(1.7)))
    a = millard_active_force_length()
    print("afl(1.0)", repr(a.value(1.0)), "fv(0)", repr(millard_force_velocity().value(0.0)))
    print("\n== De Groote derived ==")
    p = DGF_PAPER
    print("paper strain at ft=1:",
          repr(p["c2"] + math.log((1.0 + p["c3"]) / p["c1"]) / p["kT"] - 1.0))
    print("paper ft(1.0):", repr(dgf_ft_paper(1.0, p)), "ft(1.04):", repr(dgf_ft_paper(1.04, p)),
          "dft/dl(1.04):", repr(p["c1"] * p["kT"] * math.exp(p["kT"] * (1.04 - p["c2"]))))
    print("code kT:", repr(dgf_kt_code(DGF_CODE)), "code ft(1.0):", repr(dgf_ft_code(1.0, DGF_CODE)),
          "code ft(1.049):", repr(dgf_ft_code(1.049, DGF_CODE)))
    print("fact(1) printed:", repr(dgf_fact_as_printed(1.0, p)),
          "squared/paper coeffs:", repr(dgf_fact_squared(1.0, p)),
          "code:", repr(dgf_fact_squared(1.0, DGF_CODE)))
    print("fv paper(-1), (0), (1):", repr(dgf_fv(-1.0, p)), repr(dgf_fv(0.0, p)), repr(dgf_fv(1.0, p)))
    print("fv code(-1), (0), (1):", repr(dgf_fv(-1.0, DGF_CODE)), repr(dgf_fv(0.0, DGF_CODE)),
          repr(dgf_fv(1.0, DGF_CODE)))
    print("fpas paper(1.0), (1.6):", repr(dgf_fpas_paper(1.0, p)), repr(dgf_fpas_paper(1.6, p)))
    print("fpas code(0.2), (1.0), (1.6):", repr(dgf_fpas_code(0.2, DGF_CODE)),
          repr(dgf_fpas_code(1.0, DGF_CODE)), repr(dgf_fpas_code(1.6, DGF_CODE)))
    print("activation rate (a=0.5,e=1) b=0.1:", repr(dgf_activation_rate(0.5, 1.0, 0.015, 0.060, 0.1)),
          " b=10:", repr(dgf_activation_rate(0.5, 1.0, 0.015, 0.060, 10.0)),
          " pure activation branch:", repr((1.0 - 0.5) / (0.015 * (0.5 + 1.5 * 0.5))))


if __name__ == "__main__":
    main()
