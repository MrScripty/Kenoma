//! Shear waves in R14c's Prony matrix law (round P14): the simulated
//! elastography of R14c's tests 5 (supersonic shear imaging along the
//! fibres, 100–800 Hz) and 6 (MR elastography, 25–62.5 Hz).
//!
//! **The model.** A line of tissue along `x` carrying a plane shear wave,
//! `ρ ü = ∂τ/∂x`, with the law's small-strain shear stress
//! `τ = G∞ γ + Σᵢ Qᵢ` and each branch advanced by the recursion
//! `biomech::tissue::prony` uses (`Qᵢ¹ = aᵢ Qᵢⁿ + gᵢ βᵢ (γ¹ − γⁿ)`; one brick
//! of the 3-D law follows the same spectrum within 2 %, `tests/
//! tissue_prony.rs`). It is advanced by the explicit central difference on
//! cells of a sixtieth of the wavelength. A plane wave is what both
//! methods invert for; a 3-D strip would add the guided-wave dispersion of
//! its finite width (`brum2014`), which is not the material's.
//!
//! - **Phase speed and attenuation** at each frequency from a steady
//!   sinusoid driven at `x = 0`: the phase and amplitude at two stations,
//!   then `G* = ρ ω² / k²` (`k = k′ − i k″`).
//! - **Group speed** at 300 Hz from a tone burst: the arrival of its
//!   envelope's peak at two stations.
//! - **MRE**: the springpot exponent fitted to `G*` at 25–62.5 Hz, `α =
//!   (2/π) arg G*` and the slope of `ln |G*|` against `ln ω`.
//!
//! Ignored measurements (`--ignored --nocapture`); they print each of
//! R14c's criteria with its verdict.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::f64::consts::PI;

const DENSITY: f64 = 1060.0;

/// R14c's matrix series, Pa: G∞ and `(τ, g)`.
const EQUILIBRIUM: f64 = 448.0;
const TERMS: [(f64, f64); 7] = [
    (1e-4, 4178.0),
    (1e-3, 2021.0),
    (1e-2, 1325.0),
    (0.1, 828.0),
    (1.0, 522.0),
    (10.0, 348.0),
    (100.0, 105.0),
];

fn complex_modulus(frequency: f64) -> (f64, f64) {
    let w = 2.0 * PI * frequency;
    let mut storage = EQUILIBRIUM;
    let mut loss = 0.0;
    for (t, g) in TERMS {
        let x = w * t;
        storage += g * x * x / (1.0 + x * x);
        loss += g * x / (1.0 + x * x);
    }
    (storage, loss)
}

/// The analytic plane-wave phase speed and attenuation (1/m).
fn analytic(frequency: f64) -> (f64, f64) {
    let (gr, gi) = complex_modulus(frequency);
    let w = 2.0 * PI * frequency;
    // k = ω √(ρ / G*), the root with positive real part.
    let modulus = (gr * gr + gi * gi).sqrt();
    let arg = gi.atan2(gr);
    let k_abs = w * (DENSITY / modulus).sqrt();
    let k_arg = -0.5 * arg;
    let (kr, ki) = (k_abs * k_arg.cos(), -k_abs * k_arg.sin());
    (w / kr, ki)
}

/// The line: displacement `u` at nodes `dx` apart, driven at node 0 by
/// `source(t)`, stepped `steps` times by `dt`; `watch` is called after each
/// step with the time and the displacements.
fn simulate(
    dx: f64,
    nodes: usize,
    dt: f64,
    steps: usize,
    source: impl Fn(f64) -> f64,
    mut watch: impl FnMut(f64, &[f64]),
) {
    let factors: Vec<(f64, f64, f64)> = TERMS
        .iter()
        .map(|&(t, g)| {
            let r = dt / t;
            let a = (-r).exp();
            let b = -(-r).exp_m1() / r;
            (a, g * b, t)
        })
        .collect();
    let cells = nodes - 1;
    let mut u = vec![0.0; nodes];
    let mut v = vec![0.0; nodes];
    let mut strain = vec![0.0; cells];
    let mut branches = vec![[0.0; 7]; cells];
    let mut stress = vec![0.0; cells];
    for n in 1..=steps {
        let t = n as f64 * dt;
        // Velocities at the half step, then displacements.
        for i in 1..nodes - 1 {
            v[i] += dt / DENSITY * (stress[i] - stress[i - 1]) / dx;
        }
        // The far end is free (τ = 0 beyond it); it is far enough that its
        // reflection is spent before it returns.
        v[nodes - 1] += dt / DENSITY * (0.0 - stress[cells - 1]) / (0.5 * dx);
        for i in 1..nodes {
            u[i] += dt * v[i];
        }
        u[0] = source(t);
        for c in 0..cells {
            let gamma = (u[c + 1] - u[c]) / dx;
            let change = gamma - strain[c];
            let mut tau = EQUILIBRIUM * gamma;
            for (q, (a, gb, _)) in branches[c].iter_mut().zip(&factors) {
                *q = *a * *q + gb * change;
                tau += *q;
            }
            strain[c] = gamma;
            stress[c] = tau;
        }
        watch(t, &u);
    }
}

/// Phase speed and attenuation measured at `frequency` from a steady drive.
fn measured(frequency: f64) -> (f64, f64) {
    let (c, _) = analytic(frequency);
    let wavelength = c / frequency;
    let dx = wavelength / 60.0;
    let nodes = (15.0 * wavelength / dx) as usize;
    let c0 = ((EQUILIBRIUM + TERMS.iter().map(|t| t.1).sum::<f64>()) / DENSITY).sqrt();
    let dt = 0.4 * dx / c0;
    let period = 1.0 / frequency;
    let cycles = 12.0;
    let steps = (cycles * period / dt) as usize;
    // Stations one and two wavelengths out.
    let (a, b) = (60, 120);
    let w = 2.0 * PI * frequency;
    let ramp = 2.0 * period;
    let start_window = steps as f64 * dt - 4.0 * period;
    let (mut sa, mut ca, mut sb, mut cb) = (0.0, 0.0, 0.0, 0.0);
    simulate(
        dx,
        nodes,
        dt,
        steps,
        |t| 1e-6 * (w * t).sin() * (t / ramp).min(1.0),
        |t, u| {
            if t > start_window {
                sa += u[a] * (w * t).sin();
                ca += u[a] * (w * t).cos();
                sb += u[b] * (w * t).sin();
                cb += u[b] * (w * t).cos();
            }
        },
    );
    let phase_a = ca.atan2(sa);
    let phase_b = cb.atan2(sb);
    let mut delta = phase_a - phase_b;
    while delta < 0.0 {
        delta += 2.0 * PI;
    }
    // One wavelength apart: about 2π.
    while delta < PI {
        delta += 2.0 * PI;
    }
    let distance = (b - a) as f64 * dx;
    let speed = w * distance / delta;
    let attenuation = ((sa * sa + ca * ca).sqrt() / (sb * sb + cb * cb).sqrt()).ln() / distance;
    (speed, attenuation)
}

#[test]
#[ignore = "R14c tests 5 and 6, printed with their verdicts"]
fn measure_shear_waves_in_the_prony_matrix() {
    println!("| f (Hz) | phase speed (m/s), simulated | analytic | attenuation (1/m), simulated | analytic | G′ (Pa) | tan δ |");
    println!("|---|---|---|---|---|---|---|");
    let mut speeds = Vec::new();
    for frequency in [
        25.0, 37.5, 50.0, 62.5, 100.0, 200.0, 300.0, 400.0, 600.0, 800.0,
    ] {
        let (c, k) = measured(frequency);
        let (ca, ka) = analytic(frequency);
        let (gr, gi) = complex_modulus(frequency);
        println!(
            "| {frequency} | {c:.4} | {ca:.4} | {k:.1} | {ka:.1} | {gr:.0} | {:.3} |",
            gi / gr
        );
        assert!(
            (c / ca - 1.0).abs() < 0.01,
            "the line's discretisation: {c} against {ca}"
        );
        assert!((k / ka - 1.0).abs() < 0.03, "attenuation {k} against {ka}");
        speeds.push((frequency, c, k));
    }
    let at = |f: f64| {
        speeds
            .iter()
            .find(|s| (s.0 - f).abs() < 1e-9)
            .map_or(f64::NAN, |s| s.1)
    };
    // R14c test 5. The group speed at 300 Hz from a tone burst.
    let frequency = 300.0;
    let (c, _) = analytic(frequency);
    let dx = c / frequency / 60.0;
    let c0 = ((EQUILIBRIUM + TERMS.iter().map(|t| t.1).sum::<f64>()) / DENSITY).sqrt();
    let dt = 0.4 * dx / c0;
    let length = 0.06;
    let nodes = (length / dx) as usize;
    let steps = (0.03 / dt) as usize;
    let w = 2.0 * PI * frequency;
    let (centre, width) = (3.0 / frequency, 1.2 / frequency);
    let stations = [(0.005 / dx) as usize, (0.015 / dx) as usize];
    let mut envelopes: Vec<Vec<(f64, f64)>> = vec![Vec::new(); 2];
    simulate(
        dx,
        nodes,
        dt,
        steps,
        |t| 1e-6 * (w * t).sin() * (-((t - centre) / width).powi(2)).exp(),
        |t, u| {
            for (list, &station) in envelopes.iter_mut().zip(&stations) {
                list.push((t, u[station]));
            }
        },
    );
    // Envelope: the demodulated amplitude, averaged over one period.
    let peak_time = |series: &[(f64, f64)]| -> f64 {
        let per = (1.0 / frequency / dt) as usize;
        let mut best = (0.0, 0.0);
        for window in series.windows(per) {
            let (mut s, mut cc) = (0.0, 0.0);
            for &(t, u) in window {
                s += u * (w * t).sin();
                cc += u * (w * t).cos();
            }
            let amplitude = s * s + cc * cc;
            if amplitude > best.1 {
                best = (window[per / 2].0, amplitude);
            }
        }
        best.0
    };
    let (t1, t2) = (peak_time(&envelopes[0]), peak_time(&envelopes[1]));
    let group = (stations[1] - stations[0]) as f64 * dx / (t2 - t1);
    // dω/dk from the analytic phase speeds about 300 Hz.
    let (fa, fb) = (290.0, 310.0);
    let (ka, kb) = (
        2.0 * PI * fa / analytic(fa).0,
        2.0 * PI * fb / analytic(fb).0,
    );
    let group_analytic = 2.0 * PI * (fb - fa) / (kb - ka);
    let target = (5230.0_f64 / DENSITY).sqrt();
    println!(
        "\nR14c test 5 (SWE along the fibres, 300 Hz push): group speed {group:.3} m/s by the \
         burst's envelope ({group_analytic:.3} by dω/dk), phase speed {:.3} m/s; target √(5230/1060) \
         = {target:.3} m/s ± 5 %: group {:+.1} % — {}; phase {:+.1} %",
        at(300.0),
        100.0 * (group / target - 1.0),
        if (group / target - 1.0).abs() <= 0.05 { "PASS" } else { "FAIL" },
        100.0 * (at(300.0) / target - 1.0)
    );
    let dispersion = at(800.0) / at(100.0);
    // Gennisson's along-fibre Voigt fit (5.86 kPa, 0.65 Pa·s) over the
    // same band.
    let voigt = |f: f64| {
        let (mu, eta) = (5860.0, 0.65);
        let w = 2.0 * PI * f;
        let m = (mu * mu + w * w * eta * eta).sqrt();
        (2.0 * m * m / (DENSITY * (mu + m))).sqrt()
    };
    println!(
        "phase speed 800 Hz / 100 Hz: {dispersion:.3} (R14c: 1.23 for α = 0.2); Gennisson's \
         along-fibre fit gives {:.3} (\"non dispersive\"): {}",
        voigt(800.0) / voigt(100.0),
        if dispersion < 1.10 {
            "PASS"
        } else {
            "FAIL (the law is more dispersive than measured along the fibres)"
        }
    );
    // R14c test 6: the springpot exponent at 25–62.5 Hz.
    let mre: Vec<(f64, f64, f64)> = speeds
        .iter()
        .filter(|s| s.0 <= 62.5)
        .map(|&(f, c, k)| {
            let w = 2.0 * PI * f;
            // k = ω/c − i k″; G* = ρ ω² / k².
            let (kr, ki) = (w / c, -k);
            let (k2r, k2i) = (kr * kr - ki * ki, 2.0 * kr * ki);
            let norm = k2r * k2r + k2i * k2i;
            let (gr, gi) = (DENSITY * w * w * k2r / norm, -DENSITY * w * w * k2i / norm);
            (f, gr, gi)
        })
        .collect();
    let alpha_phase = mre
        .iter()
        .map(|&(_, gr, gi)| 2.0 / PI * gi.atan2(gr))
        .sum::<f64>()
        / mre.len() as f64;
    let (first, last) = (mre[0], mre[mre.len() - 1]);
    let alpha_slope =
        ((last.1.hypot(last.2)).ln() - (first.1.hypot(first.2)).ln()) / (last.0 / first.0).ln();
    println!(
        "\nR14c test 6 (MRE 25–62.5 Hz): springpot α from the phase {alpha_phase:.3}, from the \
         modulus's slope {alpha_slope:.3}; input 0.20 ± 0.03: {}; Klatt 2010's 0.253 ± 0.03: {}",
        if (alpha_phase - 0.20).abs() <= 0.03 && (alpha_slope - 0.20).abs() <= 0.03 {
            "PASS"
        } else {
            "FAIL"
        },
        if (alpha_phase - 0.253).abs() <= 0.03 && (alpha_slope - 0.253).abs() <= 0.03 {
            "PASS"
        } else {
            "FAIL"
        }
    );
}
