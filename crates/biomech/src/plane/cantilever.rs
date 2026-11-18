//! The exact displacement of a cantilever under a load at its end, from the
//! theory of elasticity: the yardstick of the accuracy chapters.
//!
//! A slice `L` long and `D` deep, its depth centred on `y = 0`, is held at
//! `x = 0` and carries a total load `P` (newtons, upward positive) at
//! `x = L`, spread over the end in the parabola `τ(y) = (P/t)(D²/4 − y²)/(2I)`,
//! with `t` the thickness and `I = D³/12`. Then the stress
//! `σ_xx = −(P/t)(L − x) y / I`, `σ_yy = 0`, `τ_xy = τ(y)` balances
//! everywhere, and the displacement is, in plane stress with Young's modulus
//! `E` and Poisson's ratio `ν`,
//!
//! ```text
//! u_x = −(P/t) y / (6 E I) · [ (6L − 3x) x + (2 + ν)(y² − D²/4) ]
//! u_y =  (P/t) / (6 E I)   · [ 3ν y² (L − x) + (4 + 5ν) D² x / 4 + (3L − x) x² ]
//! ```
//!
//! (Timoshenko & Goodier, *Theory of Elasticity*, the cantilever loaded at
//! its end; written as Augarde & Deeks 2008 give it). In plane strain the
//! same holds with `E` replaced by `E/(1 − ν²)` and `ν` by `ν/(1 − ν)`. At
//! the held end the displacement is not zero: the exact answer needs the end
//! held in exactly this shape, so a mesh is given these displacements there.

use super::analysis::edge_loads;
use super::mesh::Mesh;
use super::Elastic;

#[derive(Clone, Copy, Debug)]
pub struct Cantilever {
    pub length: f64,
    pub depth: f64,
    pub thickness: f64,
    /// Total load at the free end, newtons, upward positive.
    pub load: f64,
    pub material: Elastic,
}

impl Cantilever {
    /// Young's modulus and Poisson's ratio of the plane-strain slice.
    fn constants(&self) -> (f64, f64) {
        let (e, nu) = (self.material.young(), self.material.poisson());
        (e / (1.0 - nu * nu), nu / (1.0 - nu))
    }

    fn inertia(&self) -> f64 {
        self.depth.powi(3) / 12.0
    }

    /// The exact displacement at `(x, y)`, in metres.
    pub fn displacement(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (e, nu) = self.constants();
        let p = self.load / self.thickness;
        let (l, d) = (self.length, self.depth);
        let c = p / (6.0 * e * self.inertia());
        [
            -c * y * ((6.0 * l - 3.0 * x) * x + (2.0 + nu) * (y * y - 0.25 * d * d)),
            c * (3.0 * nu * y * y * (l - x)
                + 0.25 * (4.0 + 5.0 * nu) * d * d * x
                + (3.0 * l - x) * x * x),
        ]
    }

    /// The exact strain `(ε_xx, ε_yy, γ_xy)` at `(x, y)`.
    pub fn strain(&self, [x, y]: [f64; 2]) -> [f64; 3] {
        let (e, nu) = self.constants();
        let p = self.load / self.thickness;
        let i = self.inertia();
        let sxx = -p * (self.length - x) * y / i;
        let txy = p * (0.25 * self.depth * self.depth - y * y) / (2.0 * i);
        [sxx / e, -nu * sxx / e, 2.0 * (1.0 + nu) * txy / e]
    }

    /// The exact deflection of the middle of the free end, `u_y(L, 0)`.
    pub fn tip_deflection(&self) -> f64 {
        self.displacement([self.length, 0.0])[1]
    }

    /// The deflection of beam theory, `P L³ / (3 E' I t)`, with the
    /// plane-strain modulus `E'`.
    pub fn beam_deflection(&self) -> f64 {
        let (e, _) = self.constants();
        self.load * self.length.powi(3) / (3.0 * e * self.inertia() * self.thickness)
    }

    /// The end held in the exact shape: prescribed displacements at the
    /// nodes on `x = 0`.
    pub fn held_end(&self, mesh: &Mesh) -> Vec<[Option<f64>; 2]> {
        let tolerance = 1e-9 * self.length;
        mesh.nodes()
            .iter()
            .map(|p| {
                if p[0].abs() <= tolerance {
                    let u = self.displacement(*p);
                    [Some(u[0]), Some(u[1])]
                } else {
                    [None, None]
                }
            })
            .collect()
    }

    /// The end load as forces on the nodes of `x = L`.
    pub fn end_loads(&self, mesh: &Mesh) -> Vec<[f64; 2]> {
        let p = self.load / self.thickness;
        let i = self.inertia();
        let d = self.depth;
        edge_loads(mesh, self.length, self.thickness, |y| {
            [0.0, p * (0.25 * d * d - y * y) / (2.0 * i)]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::analysis::{displacement_at, energy_error, solve};
    use super::super::{Kind, PlaneError};
    use super::*;

    fn bar(ratio: f64) -> Result<Cantilever, PlaneError> {
        Ok(Cantilever {
            length: 0.06,
            depth: 0.01,
            thickness: 0.01,
            load: -0.05,
            material: Elastic::new(4.0e5, ratio * 4.0e5)?,
        })
    }

    #[test]
    fn the_exact_field_is_consistent_with_its_strain() -> Result<(), PlaneError> {
        let c = bar(1000.0)?;
        let h = 1e-6;
        for p in [[0.01, 0.002], [0.05, -0.004], [0.03, 0.0]] {
            let u = |q: [f64; 2]| c.displacement(q);
            let dx = |k: usize| (u([p[0] + h, p[1]])[k] - u([p[0] - h, p[1]])[k]) / (2.0 * h);
            let dy = |k: usize| (u([p[0], p[1] + h])[k] - u([p[0], p[1] - h])[k]) / (2.0 * h);
            let e = c.strain(p);
            let scale = e.iter().map(|v| v.abs()).fold(0.0, f64::max);
            assert!((dx(0) - e[0]).abs() < 1e-6 * scale);
            assert!((dy(1) - e[1]).abs() < 1e-6 * scale);
            assert!((dy(0) + dx(1) - e[2]).abs() < 1e-6 * scale);
        }
        // Beam theory is the slender limit; the exact bar also shears, a few
        // per cent more here.
        let ratio = c.tip_deflection() / c.beam_deflection();
        assert!(ratio > 1.0 && ratio < 1.05, "{ratio}");
        Ok(())
    }

    #[test]
    fn the_quadratic_elements_approach_the_exact_answer() -> Result<(), PlaneError> {
        let c = bar(100.0)?;
        let mut last = f64::INFINITY;
        for n in [1, 2, 4] {
            let mesh = Mesh::rectangle(
                Kind::Q9Linear,
                [0.0, -0.005],
                [0.06, 0.01],
                [6 * n, n],
                |_| true,
            )?;
            let solution = solve(
                &mesh,
                &c.material,
                c.thickness,
                &c.held_end(&mesh),
                &c.end_loads(&mesh),
            )?;
            let tip = displacement_at(&mesh, &solution, [c.length, 0.0]).map_or(f64::NAN, |u| u[1]);
            let error = energy_error(&mesh, &c.material, c.thickness, &solution, |p| c.strain(p))?;
            let tip_error = (tip / c.tip_deflection() - 1.0).abs();
            assert!(error.relative() < last, "{n}: {}", error.relative());
            last = error.relative();
            assert!(tip_error < 0.02, "{n}: {tip_error}");
        }
        assert!(last < 0.01, "{last}");
        Ok(())
    }

    /// Prints the tip deflection and energy error of every element on five
    /// meshes, for the book's tables: `cargo test -p biomech --lib
    /// measure_the_cantilever -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn measure_the_cantilever() -> Result<(), PlaneError> {
        for ratio in [10.0, 1000.0, 1.0e5] {
            let c = bar(ratio)?;
            println!(
                "kappa/mu {ratio}: exact tip {:.6} mm, beam {:.6} mm",
                1e3 * c.tip_deflection(),
                1e3 * c.beam_deflection()
            );
            for kind in Kind::ALL {
                for n in [1, 2, 3, 4, 8] {
                    let mesh =
                        Mesh::rectangle(kind, [0.0, -0.005], [0.06, 0.01], [6 * n, n], |_| true)?;
                    let solution = solve(
                        &mesh,
                        &c.material,
                        c.thickness,
                        &c.held_end(&mesh),
                        &c.end_loads(&mesh),
                    )?;
                    let tip = displacement_at(&mesh, &solution, [c.length, 0.0])
                        .map_or(f64::NAN, |u| u[1]);
                    let error =
                        energy_error(&mesh, &c.material, c.thickness, &solution, |p| c.strain(p))?;
                    println!(
                        "  {kind:?} n={n} unknowns={} tip={:.6} ratio={:.5} energy={:.5}",
                        solution.unknowns,
                        1e3 * tip,
                        tip / c.tip_deflection(),
                        error.relative()
                    );
                }
            }
        }
        Ok(())
    }
}
