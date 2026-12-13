// The arm's fibre laws at every Gauss point, on the device (lane GPU3):
// `biomech::tissue::belly::BellyFibre` (the belly's fibres, held still or
// over a time step with the force–velocity law) and
// `biomech::tissue::fibre::TendonFibre` and (tissue round T27)
// `biomech::tissue::fibre::ToeLinearTendon`, written as the Rust is, operation
// for operation and in its order (`--fmad=false`), from De Groote et al.'s
// curves (`biomech::muscle::curves`). The transcendental functions are the
// device's (`exp`, `log`, `sinh`, `sqrt`, `hypot`, `log1p`), which may
// differ from the host's by an ulp; Rust's own `asinh` formula is repeated.

#define FIBRE_NONE 0
#define FIBRE_BELLY 1
#define FIBRE_TENDON 2
#define FIBRE_TOE_LINEAR 3
#define FIBRE_PARAMETERS 12

__device__ const double ACTIVE_CURVE[3][4] = {
    {0.8150671134243542, 1.055033428970575, 0.162384573599574, 0.063303448465465},
    {0.433004984392647, 0.716775413397760, -0.029947116970696, 0.200356847296188},
    {0.1, 1.0, 0.353553390593274, 0.0},
};
__device__ const double MIN_NORM_FIBER_LENGTH = 0.2;
__device__ const double TENDON_CURVE[3] = {0.200, 1.0, 0.200};
__device__ const double GAUSS_NODE[8] = {
    -0.9602898564975363, -0.7966664774136267, -0.525532409916329, -0.1834346424956498,
    0.1834346424956498, 0.525532409916329, 0.7966664774136267, 0.9602898564975363,
};
__device__ const double GAUSS_WEIGHT[8] = {
    0.10122853629037626, 0.22238103445337448, 0.3137066458778873, 0.362683783378362,
    0.362683783378362, 0.3137066458778873, 0.22238103445337448, 0.10122853629037626,
};
__device__ const double LENGTH_PANEL = 0.05;
__device__ const double SLOW_STEP = 0.02;
__device__ const double MULTIPLIER_PANEL = 0.25;

// `active_force_length`: value and slope.
__device__ void active_force_length(double l, double* value, double* slope) {
    double v = 0.0, s = 0.0;
    for (int k = 0; k < 3; ++k) {
        double b1 = ACTIVE_CURVE[k][0], b2 = ACTIVE_CURVE[k][1];
        double b3 = ACTIVE_CURVE[k][2], b4 = ACTIVE_CURVE[k][3];
        double width = b3 + b4 * l;
        double u = (l - b2) / width;
        double term = b1 * exp(-0.5 * u * u);
        if (term == 0.0 || !isfinite(term)) continue;
        double du = (width - (l - b2) * b4) / (width * width);
        v = v + term;
        s = s - term * u * du;
    }
    *value = v;
    *slope = s;
}

struct Passive {
    double rate, offset, denominator;
};

// `PassiveForceLength::constants`.
__device__ Passive passive_constants(double shape, double strain_at_one) {
    Passive p;
    p.rate = shape / strain_at_one;
    p.offset = exp(p.rate * (MIN_NORM_FIBER_LENGTH - 1.0));
    p.denominator = exp(shape) - p.offset;
    return p;
}

__device__ void passive_value(Passive p, double l, double* value, double* slope) {
    double exponential = exp(p.rate * (l - 1.0));
    *value = (exponential - p.offset) / p.denominator;
    *slope = p.rate * exponential / p.denominator;
}

__device__ double passive_energy(Passive p, double l) {
    return ((exp(p.rate * (l - 1.0)) - p.offset) / p.rate - p.offset * (l - MIN_NORM_FIBER_LENGTH))
        / p.denominator;
}

// Rust's `f64::asinh`: `(ax + ax / (hypot(1, 1/ax) + 1/ax)).ln_1p()` with
// the sign of `x`.
__device__ double rust_asinh(double x) {
    double ax = fabs(x);
    double ix = 1.0 / ax;
    return copysign(log1p(ax + ax / (hypot(1.0, ix) + ix)), x);
}

// `ForceVelocity::value`.
__device__ void force_velocity(const double* d, double v, double* value, double* slope) {
    double w = d[1] * v + d[2];
    *value = d[0] * rust_asinh(w) + d[3];
    *slope = d[0] * d[1] / sqrt(w * w + 1.0);
}

// `ForceVelocity::inverse`.
__device__ double force_velocity_inverse(const double* d, double multiplier) {
    return (sinh((multiplier - d[3]) / d[0]) - d[2]) / d[1];
}

// `panels_for`.
__device__ int panels_for(double length, double width) {
    double count = ceil(fabs(length) / width);
    return count < 1.0 ? 1 : (int)count;
}

// `active_work`: the eight-point rule on panels of the active curve.
__device__ double active_work(double from, double to) {
    int panels = panels_for(to - from, LENGTH_PANEL);
    double half = 0.5 * (to - from) / (double)panels;
    double sum = 0.0;
    for (int panel = 0; panel < panels; ++panel) {
        double centre = from + (2.0 * (double)panel + 1.0) * half;
        double inner = -0.0;
        for (int k = 0; k < 8; ++k) {
            double value, slope;
            active_force_length(centre + half * GAUSS_NODE[k], &value, &slope);
            inner = inner + GAUSS_WEIGHT[k] * value;
        }
        sum = sum + inner;
    }
    return half * sum;
}

// `active_work_over_step`.
__device__ double active_work_over_step(const double* d, double length, double previous, double reach) {
    double end = (length - previous) / reach;
    if (fabs(end) <= SLOW_STEP) {
        int panels = panels_for(end * reach, LENGTH_PANEL);
        double half = 0.5 * (end - 0.0) / (double)panels;
        double sum = 0.0;
        for (int panel = 0; panel < panels; ++panel) {
            double centre = 0.0 + (2.0 * (double)panel + 1.0) * half;
            double inner = -0.0;
            for (int k = 0; k < 8; ++k) {
                double velocity = centre + half * GAUSS_NODE[k];
                double active, active_slope, multiplier, multiplier_slope;
                active_force_length(previous + reach * velocity, &active, &active_slope);
                force_velocity(d, velocity, &multiplier, &multiplier_slope);
                inner = inner + GAUSS_WEIGHT[k] * (active * multiplier);
            }
            sum = sum + inner;
        }
        return reach * (half * sum);
    }
    double from, to, slope;
    force_velocity(d, 0.0, &from, &slope);
    force_velocity(d, end, &to, &slope);
    int coarse = panels_for(to - from, MULTIPLIER_PANEL);
    double width = (to - from) / (double)coarse;
    double work = 0.0;
    for (int panel = 0; panel < coarse; ++panel) {
        double low = from + width * (double)panel;
        double high = from + width * (double)(panel + 1);
        double stretch_of_length =
            (force_velocity_inverse(d, high) - force_velocity_inverse(d, low)) * reach;
        int fine = panels_for(2.0 * stretch_of_length, LENGTH_PANEL);
        double half = 0.5 * (high - low) / (double)fine;
        double sum = 0.0;
        for (int p = 0; p < fine; ++p) {
            double centre = low + (2.0 * (double)p + 1.0) * half;
            double inner = -0.0;
            for (int k = 0; k < 8; ++k) {
                double multiplier = centre + half * GAUSS_NODE[k];
                double velocity = force_velocity_inverse(d, multiplier);
                double active, active_slope, value, derivative;
                active_force_length(previous + reach * velocity, &active, &active_slope);
                force_velocity(d, velocity, &value, &derivative);
                inner = inner + GAUSS_WEIGHT[k] * (active * multiplier / derivative);
            }
            sum = sum + inner;
        }
        work = work + half * sum;
    }
    return reach * work;
}

struct Geometry {
    double length, slope, curvature, cosine;
};

// `BellyFibre::geometry`; the parameters are `[peak_stress,
// reference_extent, length_gain, width, passive shape, passive strain at
// one, max_shortening_velocity, d1, d2, d3, d4]`.
__device__ Geometry belly_geometry(const double* q, double stretch) {
    double extent = q[1] + q[2] * (stretch - 1.0);
    double length = sqrt(extent * extent + q[3] * q[3]);
    Geometry g;
    g.length = length;
    g.cosine = extent / length;
    g.slope = q[2] * g.cosine;
    g.curvature = q[2] * q[2] * q[3] * q[3] / (length * length * length);
    return g;
}

// `BellyFibre::respond`.
__device__ void belly_respond(const double* q, Geometry at, double h, double slope, double work, double* out) {
    out[0] = q[0] * work / q[2];
    out[1] = q[0] * h * at.cosine;
    out[2] = q[0] * (slope * at.slope * at.slope + h * at.curvature) / q[2];
}

// `tendon_stiffness`, `tendon_force`, `tendon_energy`.
__device__ double tendon_stiffness(double strain_at_one) {
    return log((1.0 + TENDON_CURVE[2]) / TENDON_CURVE[0]) / (1.0 + strain_at_one - TENDON_CURVE[1]);
}

__device__ double tendon_energy(double l, double strain_at_one) {
    double c1 = TENDON_CURVE[0], c2 = TENDON_CURVE[1], c3 = TENDON_CURVE[2];
    double k = tendon_stiffness(strain_at_one);
    return c1 / k * (exp(k * (l - c2)) - exp(k * (1.0 - c2))) - c3 * (l - 1.0);
}

// `ToeLinearTendon`, parameters `[modulus, toe_strain, toe_shape,
// reference_norm_length]`: `toe_scale`, `stress_at_strain`,
// `energy_at_strain` and `response`, in the Rust's order.
__device__ double toe_scale(const double* q) {
    return q[0] * q[1] * exp(-q[2]) / q[2];
}

__device__ void toe_linear_stress(const double* q, double strain, double* stress, double* slope) {
    double e = q[0], t = q[1], k = q[2];
    if (strain <= 0.0) {
        *stress = 0.0;
        *slope = 0.0;
    } else if (strain <= t) {
        double a = toe_scale(q);
        double rate = k / t;
        *stress = a * expm1(rate * strain);
        *slope = a * rate * exp(rate * strain);
    } else {
        double at_toe = toe_scale(q) * expm1(k);
        *stress = at_toe + e * (strain - t);
        *slope = e;
    }
}

__device__ double toe_linear_energy(const double* q, double strain) {
    double e = q[0], t = q[1], k = q[2];
    if (strain <= 0.0) return 0.0;
    double a = toe_scale(q);
    if (strain <= t) return a * (t / k * expm1(k / t * strain) - strain);
    double excess = strain - t;
    double toe = a * (t / k * expm1(k / t * t) - t);
    return toe + a * expm1(k) * excess + 0.5 * e * excess * excess;
}

__device__ void toe_linear_respond(const double* q, double lambda, double* out) {
    double rho = q[3];
    double stress, slope;
    toe_linear_stress(q, lambda * rho - 1.0, &stress, &slope);
    out[0] = (toe_linear_energy(q, lambda * rho - 1.0) - toe_linear_energy(q, rho - 1.0)) / rho;
    out[1] = stress;
    out[2] = slope * rho;
}

// Each point's fibre law: `out[3 p ..]` its energy, stress and stiffness
// (per unit reference volume) at the point's isochoric fibre stretch, held
// still where `time_step[b]` is zero, else over the step from
// `previous[p]`; zero for a brick without fibres. One thread per point.
extern "C" __global__ void fibre_laws(
    int points, const int* kinds, const double* parameters, const double* activation,
    const double* time_step, const double* previous, const double* stretch, double* out
) {
    int p = blockIdx.x * blockDim.x + threadIdx.x;
    if (p >= points) return;
    int b = p / 8;
    double* o = out + 3 * p;
    const double* q = parameters + FIBRE_PARAMETERS * b;
    double lambda = stretch[p];
    double a = activation[b];
    if (kinds[b] == FIBRE_BELLY) {
        Passive curve = passive_constants(q[4], q[5]);
        const double* d = q + 7;
        Geometry at = belly_geometry(q, lambda);
        double length = at.length;
        double active, active_slope, passive, passive_slope;
        active_force_length(length, &active, &active_slope);
        passive_value(curve, length, &passive, &passive_slope);
        if (time_step[b] == 0.0) {
            double reference = belly_geometry(q, 1.0).length;
            double work = a * active_work(reference, length) + passive_energy(curve, length)
                - passive_energy(curve, reference);
            belly_respond(q, at, a * active + passive, a * active_slope + passive_slope, work, o);
        } else {
            double before = belly_geometry(q, previous[p]).length;
            double reach = time_step[b] * q[6];
            double multiplier, multiplier_slope;
            force_velocity(d, (length - before) / reach, &multiplier, &multiplier_slope);
            double work = a * active_work_over_step(d, length, before, reach)
                + passive_energy(curve, length) - passive_energy(curve, before);
            belly_respond(
                q, at, a * active * multiplier + passive,
                a * (active_slope * multiplier + active * multiplier_slope / reach) + passive_slope,
                work, o);
        }
    } else if (kinds[b] == FIBRE_TENDON) {
        // `[reference_stress, strain_at_reference_stress, reference_norm_length]`.
        double l = lambda * q[2];
        double stress = 0.0, stiffness = 0.0;
        if (!(l <= 1.0)) {
            double k = tendon_stiffness(q[1]);
            double exponential = TENDON_CURVE[0] * exp(k * (l - TENDON_CURVE[1]));
            stress = q[0] * (exponential - TENDON_CURVE[2]);
            stiffness = q[0] * (k * exponential) * q[2];
        }
        double above = tendon_energy(fmax(lambda * q[2], 1.0), q[1]);
        double at_reference = tendon_energy(fmax(q[2], 1.0), q[1]);
        o[0] = q[0] * (above - at_reference) / q[2];
        o[1] = stress;
        o[2] = stiffness;
    } else if (kinds[b] == FIBRE_TOE_LINEAR) {
        toe_linear_respond(q, lambda, o);
    } else {
        o[0] = 0.0;
        o[1] = 0.0;
        o[2] = 0.0;
    }
}

// Lane GPU9: the Prony term's scaled fibre law at each Gauss point
// (`biomech::tissue::prony::Scaled`, as `ViscoelasticBody::brick` gives it):
// the brick's own law held still at activation 0, then `scale · energy +
// linear · λ`, `scale · stress + linear`, `scale · stiffness`; zero where
// `branched[b]` is 0. With no activation the belly's active work is not
// formed (the host forms `0 · work` and adds it; the two can differ only in
// the sign of a zero). The device's `exp` may differ from the host's by an
// ulp, so this is not the host's arithmetic to the bit. One thread per
// point.
extern "C" __global__ void prony_fibre_laws(
    int points, const int* kinds, const double* parameters, const int* branched,
    const double* scale, const double* linear, const double* stretch, double* out
) {
    int p = blockIdx.x * blockDim.x + threadIdx.x;
    if (p >= points) return;
    int b = p / 8;
    double* o = out + 3 * p;
    if (!branched[b]) {
        o[0] = 0.0;
        o[1] = 0.0;
        o[2] = 0.0;
        return;
    }
    const double* q = parameters + FIBRE_PARAMETERS * b;
    double lambda = stretch[p];
    double r[3] = {0.0, 0.0, 0.0};
    if (kinds[b] == FIBRE_BELLY) {
        Passive curve = passive_constants(q[4], q[5]);
        Geometry at = belly_geometry(q, lambda);
        double length = at.length;
        double active, active_slope, passive, passive_slope;
        active_force_length(length, &active, &active_slope);
        passive_value(curve, length, &passive, &passive_slope);
        double reference = belly_geometry(q, 1.0).length;
        double work = passive_energy(curve, length) - passive_energy(curve, reference);
        belly_respond(q, at, 0.0 * active + passive, 0.0 * active_slope + passive_slope, work, r);
    } else if (kinds[b] == FIBRE_TENDON) {
        double l = lambda * q[2];
        if (!(l <= 1.0)) {
            double k = tendon_stiffness(q[1]);
            double exponential = TENDON_CURVE[0] * exp(k * (l - TENDON_CURVE[1]));
            r[1] = q[0] * (exponential - TENDON_CURVE[2]);
            r[2] = q[0] * (k * exponential) * q[2];
        }
        double above = tendon_energy(fmax(lambda * q[2], 1.0), q[1]);
        double at_reference = tendon_energy(fmax(q[2], 1.0), q[1]);
        r[0] = q[0] * (above - at_reference) / q[2];
    } else if (kinds[b] == FIBRE_TOE_LINEAR) {
        toe_linear_respond(q, lambda, r);
    }
    double s = scale[b], c = linear[p];
    o[0] = s * r[0] + c * lambda;
    o[1] = s * r[1] + c;
    o[2] = s * r[2];
}
