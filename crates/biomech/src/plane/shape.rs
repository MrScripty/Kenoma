//! Interpolation weights of the plane elements and the sample points their
//! integrals are taken at.
//!
//! A square element has parent coordinates `(ξ, η)` from −1 to 1. Its nodes
//! are listed corners first, anticlockwise from `(−1, −1)`; a nine-node
//! square then lists its edge midpoints `(0, −1)`, `(1, 0)`, `(0, 1)`,
//! `(−1, 0)` and its centre. A triangle has parent coordinates `(ξ, η)` with
//! corners `(0, 0)`, `(1, 0)`, `(0, 1)`; a six-node triangle then lists the
//! midpoints of the edges 0–1, 1–2 and 2–0.

/// The arrangement of an element's nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layout {
    Quad4,
    Quad9,
    Tri3,
    Tri6,
}

/// Parent coordinates of the nine nodes of a nine-node square.
pub const QUAD9_NODES: [[f64; 2]; 9] = [
    [-1.0, -1.0],
    [1.0, -1.0],
    [1.0, 1.0],
    [-1.0, 1.0],
    [0.0, -1.0],
    [1.0, 0.0],
    [0.0, 1.0],
    [-1.0, 0.0],
    [0.0, 0.0],
];

impl Layout {
    pub fn node_count(self) -> usize {
        match self {
            Layout::Quad4 => 4,
            Layout::Quad9 => 9,
            Layout::Tri3 => 3,
            Layout::Tri6 => 6,
        }
    }

    pub fn is_square(self) -> bool {
        matches!(self, Layout::Quad4 | Layout::Quad9)
    }

    /// The element's edges, each as its nodes in order along it (two for a
    /// linear element, three, middle one second, for a quadratic one).
    pub fn edges(self) -> Vec<Vec<usize>> {
        match self {
            Layout::Quad4 => vec![vec![0, 1], vec![1, 2], vec![2, 3], vec![3, 0]],
            Layout::Quad9 => vec![vec![0, 4, 1], vec![1, 5, 2], vec![2, 6, 3], vec![3, 7, 0]],
            Layout::Tri3 => vec![vec![0, 1], vec![1, 2], vec![2, 0]],
            Layout::Tri6 => vec![vec![0, 3, 1], vec![1, 4, 2], vec![2, 5, 0]],
        }
    }

    /// The weight of each node at `(ξ, η)` and its rates of change along
    /// `ξ` and along `η`.
    pub fn weights(self, [s, t]: [f64; 2]) -> Weights {
        match self {
            Layout::Quad4 => {
                let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
                let mut w = Weights::with(4);
                for (a, [sa, ta]) in corners.into_iter().enumerate() {
                    w.value[a] = 0.25 * (1.0 + sa * s) * (1.0 + ta * t);
                    w.d_xi[a] = 0.25 * sa * (1.0 + ta * t);
                    w.d_eta[a] = 0.25 * (1.0 + sa * s) * ta;
                }
                w
            }
            Layout::Quad9 => {
                let mut w = Weights::with(9);
                for (a, [sa, ta]) in QUAD9_NODES.into_iter().enumerate() {
                    let (ls, dls) = quadratic(sa, s);
                    let (lt, dlt) = quadratic(ta, t);
                    w.value[a] = ls * lt;
                    w.d_xi[a] = dls * lt;
                    w.d_eta[a] = ls * dlt;
                }
                w
            }
            Layout::Tri3 => Weights {
                value: vec![1.0 - s - t, s, t],
                d_xi: vec![-1.0, 1.0, 0.0],
                d_eta: vec![-1.0, 0.0, 1.0],
            },
            Layout::Tri6 => {
                let l = [1.0 - s - t, s, t];
                // Rates of change of the three area coordinates along ξ and η.
                let dl_xi = [-1.0, 1.0, 0.0];
                let dl_eta = [-1.0, 0.0, 1.0];
                let mut w = Weights::with(6);
                for a in 0..3 {
                    w.value[a] = l[a] * (2.0 * l[a] - 1.0);
                    w.d_xi[a] = (4.0 * l[a] - 1.0) * dl_xi[a];
                    w.d_eta[a] = (4.0 * l[a] - 1.0) * dl_eta[a];
                }
                for (m, (i, j)) in [(0, 1), (1, 2), (2, 0)].into_iter().enumerate() {
                    w.value[3 + m] = 4.0 * l[i] * l[j];
                    w.d_xi[3 + m] = 4.0 * (dl_xi[i] * l[j] + l[i] * dl_xi[j]);
                    w.d_eta[3 + m] = 4.0 * (dl_eta[i] * l[j] + l[i] * dl_eta[j]);
                }
                w
            }
        }
    }

    /// Sample points and their weights (summing to the parent area: 4 for a
    /// square, ½ for a triangle). `exact_degree` is the highest degree of
    /// polynomial the rule must integrate exactly, up to 7 for a square
    /// and 4 for a triangle.
    pub fn rule(self, exact_degree: usize) -> Vec<([f64; 2], f64)> {
        if self.is_square() {
            let line = gauss_legendre(exact_degree.div_ceil(2).max(1));
            let mut points = Vec::with_capacity(line.len() * line.len());
            for &(t, wt) in &line {
                for &(s, ws) in &line {
                    points.push(([s, t], ws * wt));
                }
            }
            points
        } else if exact_degree <= 1 {
            vec![([1.0 / 3.0, 1.0 / 3.0], 0.5)]
        } else if exact_degree == 2 {
            let (a, b) = (1.0 / 6.0, 2.0 / 3.0);
            vec![
                ([a, a], 1.0 / 6.0),
                ([b, a], 1.0 / 6.0),
                ([a, b], 1.0 / 6.0),
            ]
        } else {
            // Dunavant's six-point rule, exact for degree 4 (weights for a
            // triangle of area 1, halved here).
            let (a1, w1) = (0.445_948_490_915_965, 0.223_381_589_678_011);
            let (a2, w2) = (0.091_576_213_509_771, 0.109_951_743_655_322);
            let (b1, b2) = (1.0 - 2.0 * a1, 1.0 - 2.0 * a2);
            vec![
                ([a1, a1], 0.5 * w1),
                ([b1, a1], 0.5 * w1),
                ([a1, b1], 0.5 * w1),
                ([a2, a2], 0.5 * w2),
                ([b2, a2], 0.5 * w2),
                ([a2, b2], 0.5 * w2),
            ]
        }
    }

    /// The rule the element's stiffness is integrated with: 2 × 2 points for
    /// the four-node square, 3 × 3 for the nine-node one, one point for the
    /// linear triangle and three for the quadratic one.
    pub fn stiffness_rule(self) -> Vec<([f64; 2], f64)> {
        match self {
            Layout::Quad4 => self.rule(3),
            Layout::Quad9 => self.rule(5),
            Layout::Tri3 => self.rule(1),
            Layout::Tri6 => self.rule(2),
        }
    }
}

/// The weights of an element's nodes at one point, and their rates of change.
#[derive(Clone, Debug, PartialEq)]
pub struct Weights {
    pub value: Vec<f64>,
    pub d_xi: Vec<f64>,
    pub d_eta: Vec<f64>,
}

impl Weights {
    fn with(count: usize) -> Self {
        Self {
            value: vec![0.0; count],
            d_xi: vec![0.0; count],
            d_eta: vec![0.0; count],
        }
    }
}

/// The quadratic weight of the node at `at` ∈ {−1, 0, 1} of the three-node
/// line, at `s`, and its rate of change: `s(s − 1)/2`, `1 − s²`, `s(s + 1)/2`.
pub fn quadratic(at: f64, s: f64) -> (f64, f64) {
    if at < -0.5 {
        (0.5 * s * (s - 1.0), s - 0.5)
    } else if at > 0.5 {
        (0.5 * s * (s + 1.0), s + 0.5)
    } else {
        (1.0 - s * s, -2.0 * s)
    }
}

/// Gauss–Legendre points and weights on −1 to 1, for 1 to 4 points (more
/// are given as four).
pub fn gauss_legendre(points: usize) -> Vec<(f64, f64)> {
    match points {
        0 | 1 => vec![(0.0, 2.0)],
        2 => {
            let a = 1.0 / 3.0_f64.sqrt();
            vec![(-a, 1.0), (a, 1.0)]
        }
        3 => {
            let a = 0.6_f64.sqrt();
            vec![(-a, 5.0 / 9.0), (0.0, 8.0 / 9.0), (a, 5.0 / 9.0)]
        }
        _ => {
            let inner = (3.0 / 7.0 - 2.0 / 7.0 * (6.0_f64 / 5.0).sqrt()).sqrt();
            let outer = (3.0 / 7.0 + 2.0 / 7.0 * (6.0_f64 / 5.0).sqrt()).sqrt();
            let wi = (18.0 + 30.0_f64.sqrt()) / 36.0;
            let wo = (18.0 - 30.0_f64.sqrt()) / 36.0;
            vec![(-outer, wo), (-inner, wi), (inner, wi), (outer, wo)]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAYOUTS: [Layout; 4] = [Layout::Quad4, Layout::Quad9, Layout::Tri3, Layout::Tri6];

    #[test]
    fn weights_sum_to_one_and_carry_an_affine_field_exactly() {
        for layout in LAYOUTS {
            let nodes = parent_nodes(layout);
            for point in [[0.3, -0.2], [0.1, 0.25], [-0.7, 0.9]] {
                let w = layout.weights(point);
                let sum: f64 = w.value.iter().sum();
                let x: f64 = w.value.iter().zip(&nodes).map(|(n, p)| n * p[0]).sum();
                let y: f64 = w.value.iter().zip(&nodes).map(|(n, p)| n * p[1]).sum();
                let dx: f64 = w.d_xi.iter().zip(&nodes).map(|(n, p)| n * p[0]).sum();
                let dy: f64 = w.d_eta.iter().zip(&nodes).map(|(n, p)| n * p[0]).sum();
                assert!((sum - 1.0).abs() < 1e-12, "{layout:?}");
                assert!((x - point[0]).abs() < 1e-12 && (y - point[1]).abs() < 1e-12);
                assert!((dx - 1.0).abs() < 1e-12 && dy.abs() < 1e-12, "{layout:?}");
            }
            // Each weight is 1 at its own node and 0 at the others.
            for (a, p) in nodes.iter().enumerate() {
                let w = layout.weights(*p);
                for (b, value) in w.value.iter().enumerate() {
                    let expected = if a == b { 1.0 } else { 0.0 };
                    assert!((value - expected).abs() < 1e-12, "{layout:?} {a} {b}");
                }
            }
        }
    }

    #[test]
    fn the_rules_integrate_polynomials_of_their_degree_exactly() {
        // ∫ ξ^i η^j over the square is (2/(i+1))(2/(j+1)) for even i, j.
        for degree in [1, 3, 5, 7] {
            let rule = Layout::Quad4.rule(degree);
            for (i, j) in [
                (0, 0),
                (degree - 1, 0),
                (0, degree - 1),
                (degree / 2, degree / 2),
            ] {
                let sum: f64 = rule
                    .iter()
                    .map(|([s, t], w)| w * s.powi(i as i32) * t.powi(j as i32))
                    .sum();
                let exact = if i % 2 == 0 && j % 2 == 0 {
                    2.0 / (i as f64 + 1.0) * 2.0 / (j as f64 + 1.0)
                } else {
                    0.0
                };
                assert!((sum - exact).abs() < 1e-12, "degree {degree}: {i} {j}");
            }
        }
        // ∫ ξ^i η^j over the triangle is i! j! / (i + j + 2)!.
        let factorial = |n: u32| (1..=n).map(f64::from).product::<f64>();
        for degree in [1, 2, 4] {
            let rule = Layout::Tri3.rule(degree);
            for i in 0..=degree as u32 {
                let j = degree as u32 - i;
                let sum: f64 = rule
                    .iter()
                    .map(|([s, t], w)| w * s.powi(i as i32) * t.powi(j as i32))
                    .sum();
                let exact = factorial(i) * factorial(j) / factorial(i + j + 2);
                assert!((sum - exact).abs() < 1e-12, "degree {degree}: {i} {j}");
            }
        }
    }

    fn parent_nodes(layout: Layout) -> Vec<[f64; 2]> {
        match layout {
            Layout::Quad4 => QUAD9_NODES[..4].to_vec(),
            Layout::Quad9 => QUAD9_NODES.to_vec(),
            Layout::Tri3 => vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            Layout::Tri6 => vec![
                [0.0, 0.0],
                [1.0, 0.0],
                [0.0, 1.0],
                [0.5, 0.0],
                [0.5, 0.5],
                [0.0, 0.5],
            ],
        }
    }
}
