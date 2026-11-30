use super::*;
use crate::tissue::newton::minimise;
use crate::tissue::solid::{NewtonOptions, Solid};
use crate::tissue::system::System;

fn wedge_corners() -> [Vector3<f64>; 6] {
    [
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.004, 0.0005, 0.0),
        Vector3::new(0.0008, 0.0035, 0.0002),
        Vector3::new(0.0002, 0.0001, 0.003),
        Vector3::new(0.0041, 0.0004, 0.0032),
        Vector3::new(0.0009, 0.0037, 0.0029),
    ]
}

#[test]
fn a_homogeneous_deformation_stores_the_law_times_the_volume() {
    let corners = wedge_corners();
    let wedge = Wedge::new(&corners).unwrap();
    let f = Matrix3::new(1.1, 0.2, 0.0, -0.05, 0.95, 0.1, 0.03, 0.0, 0.9);
    let x = corners.map(|c| f * c + Vector3::new(0.01, -0.02, 0.005));
    let (shear, bulk) = (6.68e3, 6.68e3 * 500.0);
    let response = wedge.evaluate(&x, shear, bulk, true).unwrap();
    let j: f64 = f.determinant();
    let i1_bar = j.powf(-2.0 / 3.0) * f.norm_squared();
    let expected = wedge.volume() * (0.5 * shear * (i1_bar - 3.0) + 0.5 * bulk * j.ln().powi(2));
    assert!(
        (response.energy - expected).abs() <= 1e-10 * expected,
        "{} against {expected}",
        response.energy
    );
    assert!((response.volume_ratio - j).abs() < 1e-12);
    // No net force or moment on a free element.
    let mut net = Vector3::zeros();
    let mut moment = Vector3::zeros();
    for (a, corner) in x.iter().enumerate() {
        let force = response.gradient.fixed_rows::<3>(3 * a).into_owned();
        net += force;
        moment += corner.cross(&force);
    }
    assert!(net.norm() < 1e-9 * response.gradient.norm());
    assert!(moment.norm() < 1e-9 * response.gradient.norm());
}

#[test]
fn the_wedge_volume_is_exact() {
    // A right prism on a triangle of area 6 mm² and height 3 mm.
    let base = [
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.004, 0.0, 0.0),
        Vector3::new(0.0, 0.003, 0.0),
    ];
    let lift = Vector3::new(0.0, 0.0, 0.003);
    let corners = [
        base[0],
        base[1],
        base[2],
        base[0] + lift,
        base[1] + lift,
        base[2] + lift,
    ];
    let wedge = Wedge::new(&corners).unwrap();
    assert!((wedge.volume() - 6e-6 * 3e-3).abs() < 1e-18);
    // A wedge built from the wrong side is refused.
    let flipped = [
        corners[3], corners[4], corners[5], corners[0], corners[1], corners[2],
    ];
    assert!(Wedge::new(&flipped).is_err());
}

#[test]
fn the_wedge_derivatives_match_finite_differences() {
    let corners = wedge_corners();
    let wedge = Wedge::new(&corners).unwrap();
    let mut x = corners;
    x[1] += Vector3::new(0.0003, -0.0002, 0.0001);
    x[4] += Vector3::new(-0.0004, 0.0001, -0.0003);
    x[5] += Vector3::new(0.0001, 0.0002, 0.0002);
    let (shear, bulk) = (6.68e3, 6.68e3 * 50.0);
    let response = wedge.evaluate(&x, shear, bulk, true).unwrap();
    let h = 1e-8;
    for a in 0..6 {
        for i in 0..3 {
            let mut plus = x;
            let mut minus = x;
            plus[a][i] += h;
            minus[a][i] -= h;
            let rp = wedge.evaluate(&plus, shear, bulk, false).unwrap();
            let rm = wedge.evaluate(&minus, shear, bulk, false).unwrap();
            let slope = (rp.energy - rm.energy) / (2.0 * h);
            let g = response.gradient[3 * a + i];
            assert!(
                (slope - g).abs() <= 1e-6 * (1.0 + response.gradient.norm()),
                "{slope} against {g}"
            );
            let column = (rp.gradient - rm.gradient) / (2.0 * h);
            for row in 0..18 {
                let k = response.hessian[(row, 3 * a + i)];
                assert!(
                    (column[row] - k).abs() <= 1e-5 * response.hessian.norm(),
                    "({row}, {}): {} against {k}",
                    3 * a + i,
                    column[row]
                );
            }
        }
    }
}

/// A slab `side × side × height` of `n × n` squares, each cut into two
/// triangles, with `through` wedges across its height: positions, the
/// wedges, and the nodes of its bottom and top faces.
type Slab = (Vec<Vector3<f64>>, Vec<[usize; 6]>, Vec<usize>, Vec<usize>);

fn slab(side: f64, height: f64, n: usize, through: usize) -> Slab {
    let per = n + 1;
    let mut inner_x = Vec::new();
    for j in 0..per {
        for i in 0..per {
            inner_x.push(Vector3::new(
                side * i as f64 / n as f64,
                side * j as f64 / n as f64,
                0.0,
            ));
        }
    }
    let outer_x: Vec<_> = inner_x
        .iter()
        .map(|p| p + Vector3::new(0.0, 0.0, height))
        .collect();
    let mut triangles = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let a = j * per + i;
            triangles.push([a, a + 1, a + per + 1]);
            triangles.push([a, a + per + 1, a + per]);
        }
    }
    let count = inner_x.len();
    let inner: Vec<usize> = (0..count).collect();
    let outer: Vec<usize> = (count..2 * count).collect();
    let (wedges, extra) = layer_between(
        &triangles,
        &inner,
        &outer,
        &inner_x,
        &outer_x,
        through,
        2 * count,
    );
    let mut x = inner_x;
    x.extend(outer_x);
    x.extend(extra);
    (x, wedges, inner, outer)
}

#[test]
fn a_slab_squeezed_on_a_smooth_floor_follows_the_closed_form() {
    // Uniaxial compression of a nearly incompressible neo-Hookean block,
    // sliding freely on its floor: nominal stress P = μ (λ − λ⁻²).
    let (side, height) = (0.01, 0.005);
    let (mut x, wedges, bottom, top) = slab(side, height, 4, 2);
    let shear = 6.68e3;
    let layer = PrismLayer::new(&x, wedges, shear, shear * FAT_BULK_RATIO).unwrap();
    assert!((layer.volume() - side * side * height).abs() < 1e-15);
    let solid = Solid::new(x.clone(), Vec::new(), Vec::new()).unwrap();
    let mut system = System::new();
    system.add_body(&solid, &[], None);
    let term = layer.term(0);
    system.add_term(&term);
    let mut held = vec![[false; 3]; x.len()];
    for &node in &bottom {
        held[node][2] = true;
    }
    held[bottom[0]] = [true; 3];
    held[bottom[4]][1] = true; // the corner along x: no turning about z
                               // The load of a uniform pressure on the top, per node (each triangle's
                               // area shared by its corners).
    let nominal = 0.10 * shear;
    let mut loads = vec![Vector3::zeros(); x.len()];
    let per = 5;
    for j in 0..4 {
        for i in 0..4 {
            let a = j * per + i;
            for tri in [[a, a + 1, a + per + 1], [a, a + per + 1, a + per]] {
                for v in tri {
                    loads[top[v]] += Vector3::new(0.0, 0.0, -nominal * side * side / 32.0 / 3.0);
                }
            }
        }
    }
    let options = NewtonOptions {
        force_tolerance: 1e-12,
        max_iterations: 60,
        linear_tolerance: 1e-12,
        max_linear_iterations: 10_000,
    };
    let report = minimise(&system, &mut x, &held, &loads, &options).unwrap();
    assert!(report.converged, "{report:?}");
    let lambda = x[top[12]].z / height;
    // Solve μ (λ − λ⁻²) = −P for λ < 1.
    let mut l: f64 = 0.9;
    for _ in 0..100 {
        let f = shear * (l - l.powi(-2)) + nominal;
        let df = shear * (1.0 + 2.0 * l.powi(-3));
        l -= f / df;
    }
    assert!(
        (lambda - l).abs() < 2e-3 * (1.0 - l),
        "{lambda} against {l}"
    );
    // The top stays flat: a uniform compression.
    for &node in &top {
        assert!((x[node].z - x[top[12]].z).abs() < 1e-9);
    }
}

#[test]
fn a_slab_sheared_homogeneously_stores_half_mu_gamma_squared() {
    let (side, height) = (0.01, 0.004);
    let (x, wedges, _, _) = slab(side, height, 3, 1);
    let shear = 6.68e3;
    let layer = PrismLayer::new(&x, wedges, shear, shear * FAT_BULK_RATIO).unwrap();
    let gamma = 0.4;
    let moved: Vec<_> = x
        .iter()
        .map(|p| p + Vector3::new(gamma * p.z, 0.0, 0.0))
        .collect();
    let energy = layer.energy(&moved).unwrap();
    let expected = 0.5 * shear * gamma * gamma * side * side * height;
    assert!(
        (energy - expected).abs() < 1e-9 * expected,
        "{energy} against {expected}"
    );
}
