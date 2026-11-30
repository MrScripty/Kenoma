use super::*;

/// The law with R39a's alternative ("OCE-ratio") constants of its B4 table.
fn oce_set() -> SkinLaw {
    SkinLaw {
        shear_modulus: 43.0e3,
        k1: 30.0e3,
        k2: 7.4,
        dispersion: 0.14,
    }
}

/// R25a's default constants (`khatyr2004`'s ratio), R39a B4's first row.
fn r25a_set() -> SkinLaw {
    SkinLaw {
        shear_modulus: 40.0e3,
        k1: 130.0e3,
        k2: 5.0,
        dispersion: 0.14,
    }
}

/// `c` for a strip stretched `l` along a direction at `theta` to the
/// fibres, held at stretch 1 across it in the plane, thickness free.
fn strip(l: f64, theta: f64) -> Vector3<f64> {
    let e = Vector2::new(theta.cos(), theta.sin());
    let c = Matrix2::identity() + e * e.transpose() * (l * l - 1.0);
    Vector3::new(c[(0, 0)], c[(0, 1)], c[(1, 1)])
}

/// The strip's Cauchy stress per unit thickness, `l ∂ψ/∂l`, in pascals.
fn strip_cauchy(law: &SkinLaw, l: f64, theta: f64) -> f64 {
    let q = direction_voigt(&Vector2::new(1.0, 0.0));
    let e = Vector2::new(theta.cos(), theta.sin());
    let dc = Vector3::new(e[0] * e[0], e[0] * e[1], e[1] * e[1]) * (2.0 * l);
    let (_, g, _) = law.taut(&strip(l, theta), &q).unwrap();
    l * g.dot(&dc)
}

fn strip_tangent(law: &SkinLaw, l: f64, theta: f64) -> f64 {
    let h = 1e-5;
    (strip_cauchy(law, l + h, theta) - strip_cauchy(law, l - h, theta)) / (2.0 * h)
}

#[test]
fn the_strip_tangents_match_r39a_b4() {
    // R39a B4 (`tools/research/r39a/r39a_checks.py`), MPa, printed to three
    // places: along the fibres and across them.
    let rows = [
        (
            r25a_set(),
            [
                (1.0001, 0.335, 0.160),
                (1.155, 0.845, 0.149),
                (1.188, 1.158, 0.149),
            ],
        ),
        (
            oce_set(),
            [
                (1.0001, 0.212, 0.172),
                (1.155, 0.355, 0.156),
                (1.188, 0.470, 0.155),
            ],
        ),
    ];
    for (law, points) in rows {
        for (l, along, across) in points {
            let a = strip_tangent(&law, l, 0.0) / 1e6;
            let b = strip_tangent(&law, l, std::f64::consts::FRAC_PI_2) / 1e6;
            assert!(
                (a - along).abs() <= 0.0005,
                "along at {l}: {a} against {along}"
            );
            assert!(
                (b - across).abs() <= 0.0005,
                "across at {l}: {b} against {across}"
            );
        }
    }
}

#[test]
fn the_fibre_tangent_reaches_seventy_six_megapascals_at_one_point_three() {
    // Aligned fibres alone (no matrix, no dispersion) in a strip along them:
    // σ = 2 k₁ λ² (λ² − 1) exp(k₂ (λ² − 1)²), whose slope at 1.3 R39a B3
    // set to the ex vivo 76 MPa.
    let law = SkinLaw {
        shear_modulus: 0.0,
        dispersion: 0.0,
        ..ARM_SKIN
    };
    let tangent = strip_tangent(&law, 1.3, 0.0) / 1e6;
    assert!((tangent - 76.0).abs() < 0.8, "{tangent} MPa");
}

/// Finite-difference check of a law's gradient and second derivative in c.
fn check_derivatives(law: &SkinLaw, c: &Vector3<f64>, q: &Vector3<f64>, relaxed: bool) {
    let eval = |c: &Vector3<f64>| -> (f64, Vector3<f64>, Matrix3<f64>) {
        if relaxed {
            let r = law.relaxed(c, q).unwrap();
            (r.energy, r.gradient, r.hessian)
        } else {
            law.taut(c, q).unwrap()
        }
    };
    let (_, g, h) = eval(c);
    let scale = law.shear_modulus;
    let step = 1e-6;
    for k in 0..3 {
        let mut plus = *c;
        let mut minus = *c;
        plus[k] += step;
        minus[k] -= step;
        let (wp, gp, _) = eval(&plus);
        let (wm, gm, _) = eval(&minus);
        let slope = (wp - wm) / (2.0 * step);
        assert!(
            (slope - g[k]).abs() <= 1e-6 * (scale + g.norm()),
            "gradient {k}: {slope} against {}",
            g[k]
        );
        let column = (gp - gm) / (2.0 * step);
        for row in 0..3 {
            assert!(
                (column[row] - h[(row, k)]).abs() <= 1e-4 * (scale + h.norm()),
                "hessian ({row}, {k}): {} against {}",
                column[row],
                h[(row, k)]
            );
        }
    }
}

#[test]
fn the_taut_law_has_consistent_derivatives() {
    let q = direction_voigt(&Vector2::new(0.8, 0.6));
    for c in [
        Vector3::new(1.2, 0.05, 1.1),
        Vector3::new(1.4, -0.1, 1.05),
        Vector3::new(1.02, 0.0, 0.99),
    ] {
        check_derivatives(&ARM_SKIN, &c, &q, false);
    }
}

#[test]
fn a_triangle_compressed_one_way_wrinkles_and_its_derivatives_hold() {
    let q = direction_voigt(&Vector2::new(1.0, 0.0));
    // Stretched along the fibres, squeezed across: wrinkled.
    let c = Vector3::new(1.3, 0.02, 0.7);
    let state = ARM_SKIN.relaxed(&c, &q).unwrap();
    assert_eq!(state.state, MembraneState::Wrinkled);
    // The relaxed stress has one zero and one tensile eigenvalue.
    let stress = stress_tensor(&state.gradient).symmetric_eigen();
    let (low, high) = (stress.eigenvalues.min(), stress.eigenvalues.max());
    assert!(low.abs() <= 1e-9 * high, "{low} against {high}");
    assert!(high > 0.0);
    // Less energy than the law as written: the wrinkles relax it.
    let (taut, _, _) = ARM_SKIN.taut(&c, &q).unwrap();
    assert!(state.energy < taut);
    check_derivatives(&ARM_SKIN, &c, &q, true);
    // With the fibres at an angle to the wrinkles (away from the fibres'
    // kink at E = 0, where the second derivative jumps).
    let q = direction_voigt(&Vector2::new(0.6, 0.8));
    let c = Vector3::new(0.8, 0.1, 1.5);
    assert_eq!(
        ARM_SKIN.relaxed(&c, &q).unwrap().state,
        MembraneState::Wrinkled
    );
    check_derivatives(&ARM_SKIN, &c, &q, true);
}

#[test]
fn the_wrinkled_energy_is_the_least_over_the_free_width() {
    // Fibres along x, pulled along x with the width squeezed below its
    // natural width: with the principal axes aligned, the relaxed energy is
    // the least of W(diag(λ², s²)) over s at least the squeezed width.
    let q = direction_voigt(&Vector2::new(1.0, 0.0));
    let (l, s) = (1.25, 0.6);
    let relaxed = ARM_SKIN
        .relaxed(&Vector3::new(l * l, 0.0, s * s), &q)
        .unwrap();
    let mut best = f64::INFINITY;
    let mut w = s;
    while w < 1.2 {
        let (e, _, _) = ARM_SKIN.taut(&Vector3::new(l * l, 0.0, w * w), &q).unwrap();
        best = best.min(e);
        w += 1e-5;
    }
    assert!(
        (relaxed.energy - best).abs() <= 1e-6 * best,
        "{} against {best}",
        relaxed.energy
    );
}

#[test]
fn a_triangle_shorter_every_way_is_slack() {
    let q = direction_voigt(&Vector2::new(1.0, 0.0));
    let state = ARM_SKIN
        .relaxed(&Vector3::new(0.9, 0.01, 0.95), &q)
        .unwrap();
    assert_eq!(state.state, MembraneState::Slack);
    assert_eq!(state.energy, 0.0);
    assert_eq!(state.gradient, Vector3::zeros());
}

/// Two triangles making a 10 mm square in the x–y plane.
fn square(side: f64) -> Vec<Vector3<f64>> {
    vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(side, 0.0, 0.0),
        Vector3::new(side, side, 0.0),
        Vector3::new(0.0, side, 0.0),
    ]
}

fn sheet_on_square(prestretch: (f64, f64), thickness: f64) -> (SkinSheet, Vec<Vector3<f64>>) {
    let x = square(0.01);
    let fibre = Vector3::x();
    let triangles = [[0, 1, 2], [0, 2, 3]]
        .iter()
        .map(|&nodes| {
            SkinTriangle::new(nodes.map(|n| x[n]), nodes, &fibre, prestretch, thickness).unwrap()
        })
        .collect();
    (
        SkinSheet {
            law: ARM_SKIN,
            triangles,
        },
        x,
    )
}

#[test]
fn the_sheet_gradient_and_stiffness_match_finite_differences() {
    let (sheet, mut x) = sheet_on_square(SKIN_PRESTRETCH, 1.41e-3);
    x[2] += Vector3::new(0.0004, -0.0002, 0.0003);
    x[3] += Vector3::new(-0.0001, -0.003, -0.0002);
    let mut gradient = vec![Vector3::zeros(); 4];
    let mut matrix = BlockMatrix::for_elements(4, &[[0usize, 1, 2, 3]]);
    sheet
        .accumulate(&x, 0, &mut gradient, Some(&mut matrix), Curvature::Exact)
        .unwrap();
    let blocks: std::collections::HashMap<(usize, usize), Matrix3<f64>> =
        matrix.blocks().map(|(r, c, b)| ((r, c), *b)).collect();
    let h = 1e-8;
    for node in 0..4 {
        for k in 0..3 {
            let mut plus = x.clone();
            let mut minus = x.clone();
            plus[node][k] += h;
            minus[node][k] -= h;
            let slope = (sheet.energy(&plus).unwrap() - sheet.energy(&minus).unwrap()) / (2.0 * h);
            assert!(
                (slope - gradient[node][k]).abs() <= 1e-6 * (1.0 + gradient[node][k].abs()),
                "node {node}, {k}: {slope} against {}",
                gradient[node][k]
            );
            let mut gp = vec![Vector3::zeros(); 4];
            let mut gm = vec![Vector3::zeros(); 4];
            sheet
                .accumulate(&plus, 0, &mut gp, None, Curvature::Exact)
                .unwrap();
            sheet
                .accumulate(&minus, 0, &mut gm, None, Curvature::Exact)
                .unwrap();
            for other in 0..4 {
                let column = (gp[other] - gm[other]) / (2.0 * h);
                let block = blocks
                    .get(&(other, node))
                    .copied()
                    .unwrap_or_else(Matrix3::zeros);
                for row in 0..3 {
                    assert!(
                        (column[row] - block[(row, k)]).abs() <= 1e-4 * (1.0 + block.norm()),
                        "({other}, {node}) [{row}, {k}]: {} against {}",
                        column[row],
                        block[(row, k)]
                    );
                }
            }
        }
    }
}

#[test]
fn the_built_sheet_holds_its_resting_tension() {
    // Built at the pre-stretch, the sheet is taut with both tensions
    // positive; unstretched, it holds none.
    let (sheet, x) = sheet_on_square(SKIN_PRESTRETCH, 1.41e-3);
    for tension in sheet.tensions(&x) {
        let (high, low, state) = tension.unwrap();
        assert_eq!(state, MembraneState::Taut);
        assert!(low > 0.0 && high >= low);
        // The judged composite pre-stretch gives tens of N/m with the
        // R39a constants (reported against the leads' 5–20 N/m).
        assert!(high < 60.0, "{high}");
    }
    let (sheet, x) = sheet_on_square((1.0, 1.0), 1.41e-3);
    for tension in sheet.tensions(&x) {
        let (high, low, _) = tension.unwrap();
        assert!(high.abs() < 1e-9 && low.abs() < 1e-9);
    }
    // The reference thickness is the built one times both stretches.
    let (sheet, _) = sheet_on_square(SKIN_PRESTRETCH, 1.41e-3);
    let t0 = sheet.triangles[0].thickness;
    assert!((t0 - 1.41e-3 * 1.05 * 1.08).abs() < 1e-12);
}

/// The resting tensions of R47a 1.3's three brackets (R47a A, a 1.41 mm
/// strip: 7.7, 28.8 / 18.8 and 35 / 21 N/m), and the split turned so that
/// the larger stretch lies along the fibres (soft-tissue round ST4).
#[test]
fn the_prestretch_brackets_hold_r47a_tensions() {
    for (name, high_expected, low_expected) in
        [("low", 7.7, 7.7), ("mid", 28.8, 18.8), ("high", 35.0, 21.0)]
    {
        let (sheet, x) = sheet_on_square(prestretch_bracket(name).unwrap(), 1.41e-3);
        for tension in sheet.tensions(&x) {
            let (high, low, state) = tension.unwrap();
            assert_eq!(state, MembraneState::Taut);
            assert!((high - high_expected).abs() < 1.0, "{name}: {high}");
            assert!((low - low_expected).abs() < 1.0, "{name}: {low}");
        }
    }
    assert!(SKIN_PRESTRETCH.0 > SKIN_PRESTRETCH.1);
    assert_eq!(prestretch_bracket("mid"), Some(SKIN_PRESTRETCH));
    assert_eq!(prestretch_bracket("unstretched"), Some((1.0, 1.0)));
    assert_eq!(prestretch_bracket("other"), None);
}
