//! Permanent interfaces on one shared surface (`biomech::tissue::interface`,
//! round P10): its derivatives, and the prototypes of R13c section 6.6 with
//! the pass marks set before they were run
//! (`docs/plans/accurate-arm-baseline/reports/p10-shared-interfaces.md`).
//!
//! The comparisons with today's contact (`mesh_contact`, held planes and
//! augmented pressures, as `CoupledTissue` drives it) are measurements, run
//! by hand and one at a time because the work counters are process-wide:
//!
//! ```text
//! cargo test -p biomech --test tissue_interface -- --ignored --nocapture --test-threads=1
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;
use std::time::Instant;

use biomech::geometry::mesh::TriangleMesh;
use biomech::tissue::contact::{contact_pressure, ContactPoint, ContactSettings, ContactSurface};
use biomech::tissue::counters;
use biomech::tissue::dynamics::{BodyMass, GroupMass, Inertia, Integrator, MassMatrix, NodeMotion};
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::interface::{
    interface_samples, InterfaceLaw, InterfacePatch, InterfaceSettings, SaturatingShear,
    SharedInterface, Tangential,
};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::mesh_contact::{CarriedMesh, HeldPlane, MeshContact, SamplePoint};
use biomech::tissue::newton::{minimise_with, Factorisation, PathOptions};
use biomech::tissue::solid::{Curvature, Material, NewtonOptions, NewtonReport, Solid};
use biomech::tissue::sparse::{BlockMatrix, Held};
use biomech::tissue::stress;
use biomech::tissue::system::{EnergyTerm, System};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;
type Fallible<T> = Result<T, Box<dyn Error>>;

/// Rubber, as the contact tests use.
const SHEAR: f64 = 1.0e4;
const BULK: f64 = 1.0e7;

fn rubber(shear: f64) -> Material {
    Material {
        shear_modulus: shear,
        bulk_modulus: BULK,
        fibre_law: None,
    }
}

fn options(force_tolerance: f64) -> NewtonOptions {
    NewtonOptions {
        force_tolerance,
        max_iterations: 200,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

/// A body on a lattice, its nodes numbered from `offset` in the system.
struct Body {
    mesh: TriangleMesh,
    lattice: Lattice,
    solid: Solid,
    /// Its surface's vertices as the system's nodes carry them.
    vertices: Vec<ContactPoint>,
    offset: usize,
}

impl Body {
    fn new(
        mesh: TriangleMesh,
        spacing: f64,
        offset: usize,
        material: Material,
        fibre: Vector3<f64>,
    ) -> Fallible<Self> {
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
        let solid = lattice.solid(vec![material], |_| CellTissue {
            material: 0,
            fibre,
            activation_group: 0,
        })?;
        let embedded = lattice.embed_surface(&mesh)?;
        let vertices = ContactSurface::new(&lattice, &embedded, offset).points;
        Ok(Self {
            mesh,
            lattice,
            solid,
            vertices,
            offset,
        })
    }

    fn count(&self) -> usize {
        self.lattice.nodes().len()
    }

    /// The triangles of its surface whose outward normal is `normal`
    /// (within a few degrees) and whose centre `chosen` accepts.
    fn triangles(
        &self,
        normal: impl Fn(&Vector3<f64>) -> Vector3<f64>,
        chosen: impl Fn(&Vector3<f64>) -> bool,
    ) -> Vec<[u32; 3]> {
        (0..self.mesh.triangles().len())
            .filter_map(|index| {
                let [a, b, c] = self.mesh.triangle(index);
                let centre = (a + b + c) / 3.0;
                let unit = (b - a).cross(&(c - a)).try_normalize(0.0)?;
                (unit.dot(&normal(&centre)) > 0.99 && chosen(&centre))
                    .then_some(self.mesh.triangles()[index])
            })
            .collect()
    }

    /// The samples of the listed triangles of its surface.
    fn samples(&self, triangles: &[[u32; 3]]) -> Vec<SamplePoint> {
        interface_samples(&self.vertices, self.mesh.vertices(), triangles)
    }

    /// Its whole closed surface as other bodies press on it.
    fn carried(&self) -> CarriedMesh {
        CarriedMesh::new(self.vertices.clone(), self.mesh.triangles().to_vec())
    }

    fn patch(&self, triangles: Vec<[u32; 3]>) -> InterfacePatch {
        InterfacePatch {
            vertices: self.vertices.clone(),
            triangles,
            closed: false,
        }
    }

    fn nodes(&self) -> std::ops::Range<usize> {
        self.offset..self.offset + self.count()
    }
}

fn all_nodes(bodies: &[&Body]) -> Vec<Vector3<f64>> {
    bodies
        .iter()
        .flat_map(|body| body.lattice.nodes().iter().copied())
        .collect()
}

fn shaken(nodes: &[Vector3<f64>], amount: f64) -> Vec<Vector3<f64>> {
    nodes
        .iter()
        .enumerate()
        .map(|(n, p)| {
            let n = n as f64;
            p + Vector3::new((1.3 * n).sin(), (2.1 * n).cos(), (0.7 * n).sin()) * amount
        })
        .collect()
}

fn settings(law: InterfaceLaw, stiffness: f64, reach: f64) -> InterfaceSettings {
    InterfaceSettings {
        law,
        stiffness,
        reach,
    }
}

/// Largest unbalanced force at which a search of the sliding blocks
/// stops, in newtons: a millionth of the forces on them. (With the tied
/// normal the search crawls below about 1e-8 N, where the dropped part
/// of the normal term's stiffness and the creases of the closest point
/// matter; the first run asked for 1e-9 N and one search stopped at
/// 7.4e-9 N after 200 iterations.)
const BLOCK_TOLERANCE: f64 = 1e-6;

/// The lower block's top face meets the upper block's lower face.
struct Blocks {
    lower: Body,
    upper: Body,
    /// The upper block's lower-face triangles, and the lower block's
    /// upper-face triangles under it.
    upper_face: Vec<[u32; 3]>,
    lower_face: Vec<[u32; 3]>,
}

impl Blocks {
    /// Lower block `lower_size` from the origin, upper block `upper_size`
    /// from `upper_min` (its lower face at the lower block's top), both on
    /// cubes of `spacing` with triangles of half a cube.
    fn new(
        lower_size: Vector3<f64>,
        upper_min: Vector3<f64>,
        upper_size: Vector3<f64>,
        spacing: f64,
        shear: f64,
    ) -> Fallible<Self> {
        let divisions = |size: Vector3<f64>| {
            [0, 1, 2].map(|axis| (2.0 * size[axis] / spacing).round() as usize)
        };
        let lower_mesh =
            tissue_shapes::box_surface(Vector3::zeros(), lower_size, divisions(lower_size))?;
        let upper_mesh = tissue_shapes::box_surface(upper_min, upper_size, divisions(upper_size))?;
        let lower = Body::new(lower_mesh, spacing, 0, rubber(shear), Vector3::z())?;
        let upper = Body::new(
            upper_mesh,
            spacing,
            lower.count(),
            rubber(shear),
            Vector3::z(),
        )?;
        let top = lower_size.z;
        let upper_face = upper.triangles(|_| -Vector3::z(), |c| (c.z - top).abs() < 1e-9);
        let lower_face = lower.triangles(|_| Vector3::z(), |c| (c.z - top).abs() < 1e-9);
        Ok(Self {
            lower,
            upper,
            upper_face,
            lower_face,
        })
    }

    fn interface(&self, settings: InterfaceSettings) -> Fallible<SharedInterface> {
        Ok(SharedInterface::pair(
            &self.upper.samples(&self.upper_face),
            self.lower.patch(self.lower_face.clone()),
            &all_nodes(&[&self.lower, &self.upper]),
            settings,
        )?)
    }

    /// The lower block's bottom held, and the upper block's top held where
    /// `top` puts it: the nodes and their held flags.
    fn held(&self, x: &mut [Vector3<f64>], top: Vector3<f64>) -> Vec<Held> {
        let nodes = all_nodes(&[&self.lower, &self.upper]);
        let top_z = nodes.iter().map(|p| p.z).fold(f64::MIN, f64::max);
        nodes
            .iter()
            .enumerate()
            .map(|(node, p)| {
                if node < self.lower.count() && p.z.abs() < 1e-9 {
                    x[node] = *p;
                    [true; 3]
                } else if node >= self.lower.count() && (p.z - top_z).abs() < 1e-9 {
                    x[node] = p + top;
                    [true; 3]
                } else {
                    [false; 3]
                }
            })
            .collect()
    }

    /// The force the upper block applies to whatever holds its top: minus
    /// the system's gradient summed over those nodes (upward when the top
    /// is pressed down).
    fn top_reaction(
        &self,
        system: &System<'_>,
        x: &[Vector3<f64>],
        held: &[Held],
    ) -> Fallible<Vector3<f64>> {
        let evaluation = system.evaluate(x, None, Curvature::Exact)?;
        Ok(self
            .upper
            .nodes()
            .filter(|&node| held[node][0])
            .map(|node| -evaluation.gradient[node])
            .sum())
    }
}

/// Counts of one search or sequence of searches.
#[derive(Clone, Copy, Debug, Default)]
struct Work {
    searches: u64,
    iterations: u64,
    analyses: u64,
    trials: u64,
    updates: usize,
    seconds: f64,
}

impl Work {
    fn add(&mut self, other: &Work) {
        self.searches += other.searches;
        self.iterations += other.iterations;
        self.analyses += other.analyses;
        self.trials += other.trials;
        self.updates += other.updates;
        self.seconds += other.seconds;
    }
}

fn counted<T>(work: impl FnOnce() -> Fallible<T>) -> Fallible<(T, Work)> {
    let (before, start) = (counters::snapshot(), Instant::now());
    let result = work()?;
    let done = counters::snapshot().since(&before);
    Ok((
        result,
        Work {
            searches: done.searches,
            iterations: done.iterations,
            analyses: done.analyses,
            trials: done.line_search_trials,
            updates: 0,
            seconds: start.elapsed().as_secs_f64(),
        },
    ))
}

fn solve(
    system: &System<'_>,
    x: &mut [Vector3<f64>],
    held: &[Held],
    tolerance: f64,
) -> Fallible<NewtonReport> {
    let loads = vec![Vector3::zeros(); x.len()];
    let report = minimise_with(
        system,
        x,
        held,
        &loads,
        &options(tolerance),
        &PathOptions::default(),
        &mut Factorisation::default(),
    )?;
    if !report.converged {
        return Err(format!("search did not converge: {report:?}").into());
    }
    Ok(report)
}

/// The balance of `bodies` (each with its activations) held together by
/// `interface` with its closest points held through each search and paired
/// again after it, the search repeated while any point changes triangle
/// with another gap (at most `rounds` times; `SharedInterface::renew`), as
/// `CoupledTissue` drives a held interface with `interface-repair=rounds`.
/// Returns the work, and the number of points paired on another triangle
/// and with another gap.
fn solve_held(
    bodies: &[(&Solid, &[f64])],
    interface: &mut SharedInterface,
    x: &mut [Vector3<f64>],
    held: &[Held],
    tolerance: f64,
    rounds: usize,
) -> Fallible<(Work, usize, usize)> {
    let (mut moved, mut stale) = interface.renew(x)?;
    let mut total = Work::default();
    for round in 0..=rounds {
        let mut system = System::new();
        for (solid, activations) in bodies {
            system.add_body(solid, activations, None);
        }
        system.add_term(&*interface);
        let (_, work) = counted(|| solve(&system, x, held, tolerance))?;
        total.add(&work);
        if round == rounds {
            break;
        }
        let (changed, read) = interface.renew(x)?;
        moved += changed;
        stale += read;
        if read == 0 {
            break;
        }
        total.updates += 1;
    }
    Ok((total, moved, stale))
}

/// Today's contact between two bodies as `CoupledTissue` drives it: A's
/// points held against planes of B's triangles taken at the start, the
/// balance found, then the pressures and planes updated and the balance
/// found again until no point lies deeper than `tolerance` in B (at most
/// `max_updates` updates). Kept between calls: the planes and pressures.
struct Unilateral<'a> {
    samples: &'a [SamplePoint],
    other: &'a CarriedMesh,
    settings: ContactSettings,
    reach: f64,
    planes: Vec<HeldPlane>,
    pressures: Vec<f64>,
    tolerance: f64,
    max_updates: usize,
}

impl Unilateral<'_> {
    fn contact<'b>(
        &'b self,
        surface: &'b biomech::tissue::mesh_contact::SampleSurface,
    ) -> MeshContact<'b> {
        MeshContact {
            surface,
            other: self.other,
            settings: self.settings,
            reach: self.reach,
            multipliers: &self.pressures,
            frozen: Some(&self.planes),
        }
    }

    /// One solve; returns the work and how many points changed between
    /// pressing and not pressing over its updates.
    fn solve(
        &mut self,
        bodies: &[&Solid],
        x: &mut [Vector3<f64>],
        held: &[Held],
        tolerance: f64,
    ) -> Fallible<(Work, usize)> {
        let surface = biomech::tissue::mesh_contact::SampleSurface {
            points: self.samples.to_vec(),
        };
        let mut total = Work::default();
        let mut changes = 0;
        // Planes taken at the start of the solve, with the pressures kept.
        let (planes, pressures) = self.contact(&surface).freeze(x, &self.pressures)?;
        (self.planes, self.pressures) = (planes, pressures);
        let mut pressing = self.pressing(&surface, x)?;
        let (mut least, mut stalled) = (f64::INFINITY, 0);
        for update in 0..=self.max_updates {
            let contact = self.contact(&surface);
            let mut system = System::new();
            for body in bodies {
                system.add_body(body, &[], None);
            }
            system.add_term(&contact);
            let (_, work) = counted(|| solve(&system, x, held, tolerance))?;
            total.add(&work);
            let gaps = contact.gaps(x)?;
            let deepest = gaps.iter().flatten().map(|gap| -gap).fold(0.0, f64::max);
            let now = self.pressing(&surface, x)?;
            changes += now.iter().zip(&pressing).filter(|(a, b)| a != b).count();
            pressing = now;
            if deepest <= self.tolerance || update == self.max_updates {
                break;
            }
            if deepest < least {
                (least, stalled) = (deepest, 0);
            } else {
                stalled += 1;
                if stalled >= 2 {
                    break;
                }
            }
            let held_gaps = contact.held_gaps(x)?;
            let k = self.settings.stiffness;
            let new: Vec<f64> = held_gaps
                .iter()
                .enumerate()
                .map(|(index, gap)| {
                    let multiplier = self.pressures.get(index).copied().unwrap_or(0.0);
                    gap.map_or(0.0, |gap| contact_pressure(multiplier, k, gap))
                })
                .collect();
            let (planes, carried) = contact.freeze(x, &new)?;
            (self.planes, self.pressures) = (planes, carried);
            total.updates += 1;
        }
        Ok((total, changes))
    }

    /// Whether each sample presses (has a positive pressure on some held plane).
    fn pressing(
        &self,
        surface: &biomech::tissue::mesh_contact::SampleSurface,
        x: &[Vector3<f64>],
    ) -> Fallible<Vec<bool>> {
        let contact = self.contact(surface);
        let gaps = contact.held_gaps(x)?;
        let mut flags = vec![false; self.samples.len()];
        for ((plane, gap), multiplier) in self
            .planes
            .iter()
            .zip(gaps)
            .zip(self.pressures.iter().chain(std::iter::repeat(&0.0)))
        {
            if gap.is_some_and(|gap| {
                contact_pressure(*multiplier, self.settings.stiffness, gap) > 0.0
            }) {
                flags[plane.point] = true;
            }
        }
        Ok(flags)
    }

    /// The deepest point of A in B by B's triangles, in metres.
    fn deepest(&self, x: &[Vector3<f64>]) -> Fallible<f64> {
        let surface = biomech::tissue::mesh_contact::SampleSurface {
            points: self.samples.to_vec(),
        };
        Ok(self.contact(&surface).deepest_penetration(x)?)
    }
}

// ---------------------------------------------------------------------
// Derivatives
// ---------------------------------------------------------------------

#[test]
fn interface_forces_are_the_derivatives_of_its_energy_and_balance_exactly() -> TestResult {
    // Two blocks of 10 × 10 × 5 mm on 2.5 mm cubes, the upper on the lower,
    // every node shaken by 0.2 mm, for each law. Checked:
    //  - the gradient is the derivative of the energy (central differences,
    //    1e-6 of the largest force) at every node of both bodies;
    //  - the forces add up to nothing and so do their moments (1e-9);
    //  - the positive stiffness is positive semi-definite along a
    //    direction, and for
    //    the bond and the shear law (whose stiffness is exact) it is the
    //    derivative of the gradient (1e-5).
    let size = Vector3::new(0.01, 0.01, 0.005);
    let blocks = Blocks::new(size, Vector3::new(0.0, 0.0, size.z), size, 0.0025, SHEAR)?;
    let nodes = all_nodes(&[&blocks.lower, &blocks.upper]);
    let x = shaken(&nodes, 2.0e-4);
    for (law, stiffness) in [
        (InterfaceLaw::Bonded, 1.0e8),
        (InterfaceLaw::Sliding(Tangential::Free), 1.0e8),
        (
            InterfaceLaw::Sliding(Tangential::Saturating {
                stiffness: 1.0e7,
                limit: 1000.0,
            }),
            1.0e8,
        ),
        (
            InterfaceLaw::Sliding(Tangential::Saturating {
                stiffness: 1.0e7,
                limit: 1000.0,
            }),
            0.0,
        ),
    ] {
        let interface = blocks.interface(settings(law, stiffness, 0.002))?;
        assert!(interface.points.len() > 50);
        let evaluate = |x: &[Vector3<f64>]| -> Fallible<(f64, Vec<Vector3<f64>>)> {
            let mut gradient = vec![Vector3::zeros(); x.len()];
            let energy = interface.accumulate(x, &mut gradient, None, Curvature::Exact)?;
            Ok((energy, gradient))
        };
        let (energy, gradient) = evaluate(&x)?;
        assert!(energy > 0.0, "{law:?}");
        let largest = gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
        let h = 1e-9;
        for node in 0..x.len() {
            for axis in 0..3 {
                let (mut plus, mut minus) = (x.clone(), x.clone());
                plus[node][axis] += h;
                minus[node][axis] -= h;
                let slope = (evaluate(&plus)?.0 - evaluate(&minus)?.0) / (2.0 * h);
                assert!(
                    (slope - gradient[node][axis]).abs() < 1e-6 * largest,
                    "{law:?} node {node} axis {axis}: energy slope {slope}, gradient {}",
                    gradient[node][axis]
                );
            }
        }
        let sizes: f64 = gradient.iter().map(|g| g.norm()).sum();
        let net: Vector3<f64> = gradient.iter().sum();
        let moment: Vector3<f64> = gradient.iter().zip(&x).map(|(g, p)| p.cross(g)).sum();
        assert!(net.norm() < 1e-9 * sizes, "{law:?} net {net:?}");
        assert!(
            moment.norm() < 1e-9 * sizes * 0.02,
            "{law:?} moment {moment:?}"
        );
        // The load on B is what B's nodes receive.
        let on_lower: Vector3<f64> = -gradient[blocks.lower.nodes()].iter().sum::<Vector3<f64>>();
        let load = interface.load(&x)?;
        assert!((load.force - on_lower).norm() < 1e-9 * sizes, "{law:?}");

        let groups: Vec<[usize; 8]> = Vec::new();
        let mut matrix = BlockMatrix::for_elements(x.len(), &groups);
        let mut scratch = vec![Vector3::zeros(); x.len()];
        let direction: Vec<Vector3<f64>> = (0..x.len())
            .map(|n| {
                let n = n as f64;
                Vector3::new((0.9 * n).cos(), (1.7 * n).sin(), (2.9 * n).cos())
            })
            .collect();
        let mut positive = BlockMatrix::for_elements(x.len(), &groups);
        interface.accumulate(&x, &mut scratch, Some(&mut positive), Curvature::Positive)?;
        let along = positive.multiply(&direction);
        let curvature: f64 = direction.iter().zip(&along).map(|(d, k)| d.dot(k)).sum();
        assert!(curvature >= 0.0, "{law:?}");
        interface.accumulate(&x, &mut scratch, Some(&mut matrix), Curvature::Exact)?;
        let product = matrix.multiply(&direction);
        if stiffness == 0.0 || law == InterfaceLaw::Bonded {
            let h = 1e-9;
            let plus: Vec<Vector3<f64>> =
                x.iter().zip(&direction).map(|(p, d)| p + d * h).collect();
            let minus: Vec<Vector3<f64>> =
                x.iter().zip(&direction).map(|(p, d)| p - d * h).collect();
            let (high, low) = (evaluate(&plus)?.1, evaluate(&minus)?.1);
            let scale = product.iter().map(|v| v.norm()).fold(0.0, f64::max);
            for node in 0..x.len() {
                let slope = (high[node] - low[node]) / (2.0 * h);
                assert!(
                    (slope - product[node]).norm() < 1e-5 * scale,
                    "{law:?} node {node}: {slope:?} against {:?}",
                    product[node]
                );
            }
        }
    }
    Ok(())
}

/// Soft-tissue round ST7: with the closest point searched inside the energy,
/// no rest gap and `folds` set, a point over a fold of B's faceted side (its
/// closest point on the fold's edge) or over a corner is stiff along every
/// direction the fold holds it in, not only along the gap: the stiffness
/// for the point is `k A (I − t tᵀ)` on an edge along `t` and `k A I` at a
/// corner, the derivative of its gradient. Inside a face it is `k A n nᵀ`
/// as before.
#[test]
fn a_tied_point_over_a_fold_is_held_by_the_folds_stiffness() -> TestResult {
    // A ridge along y: two faces meeting at x = 0, falling away either side.
    let vertices = [
        Vector3::new(0.0, -0.01, 0.0),
        Vector3::new(0.0, 0.01, 0.0),
        Vector3::new(-0.01, 0.0, -0.004),
        Vector3::new(0.01, 0.0, -0.004),
    ];
    let carried = |n: usize| ContactPoint {
        nodes: [n; 8],
        weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        area: 0.0,
    };
    let patch = InterfacePatch {
        vertices: (0..4).map(carried).collect(),
        triangles: vec![[0, 1, 2], [1, 0, 3]],
        closed: false,
    };
    let (k, area) = (1.0e8, 1.0e-6);
    for (rest, moved, projector) in [
        // On the ridge's edge: held across it and out of it, free along it.
        (
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(0.0003, 0.0002, 0.0012),
            nalgebra::Matrix3::identity() - Vector3::y() * Vector3::y().transpose(),
        ),
        // Past the ridge's end corner: held every way.
        (
            Vector3::new(0.0, 0.0099, 0.0),
            Vector3::new(0.0002, 0.0105, 0.0006),
            nalgebra::Matrix3::identity(),
        ),
    ] {
        let mut x: Vec<Vector3<f64>> = vertices.to_vec();
        x.push(rest);
        let mut interface = SharedInterface::pair(
            &[SamplePoint {
                nodes: vec![(4, 1.0)],
                area,
            }],
            patch.clone(),
            &x,
            settings(InterfaceLaw::Sliding(Tangential::Free), k, 0.01),
        )?;
        interface.folds = true;
        assert_eq!(interface.points.len(), 1);
        assert!(interface.points[0].rest_gap.abs() < 1e-12);
        x[4] = moved;
        let gradient_at = |x: &[Vector3<f64>]| -> Fallible<Vector3<f64>> {
            let mut gradient = vec![Vector3::zeros(); x.len()];
            interface.accumulate(x, &mut gradient, None, Curvature::Exact)?;
            Ok(gradient[4])
        };
        let mut matrix = BlockMatrix::for_elements::<[usize; 8]>(x.len(), &[]);
        let mut scratch = vec![Vector3::zeros(); x.len()];
        interface.accumulate(&x, &mut scratch, Some(&mut matrix), Curvature::Exact)?;
        for axis in 0..3 {
            let mut direction = vec![Vector3::zeros(); x.len()];
            direction[4][axis] = 1.0;
            let product = matrix.multiply(&direction)[4];
            let h = 1e-9;
            let (mut plus, mut minus) = (x.clone(), x.clone());
            plus[4][axis] += h;
            minus[4][axis] -= h;
            let slope = (gradient_at(&plus)? - gradient_at(&minus)?) / (2.0 * h);
            assert!(
                (slope - product).norm() < 1e-6 * k * area,
                "axis {axis}: the gradient's derivative {slope:?} against the stiffness {product:?}"
            );
            let expected = projector.column(axis) * (k * area);
            assert!((product - expected).norm() < 1e-9 * k * area, "axis {axis}");
        }
    }
    Ok(())
}

#[test]
fn the_saturating_law_is_stiff_then_bounded() {
    // φ′ = τ tanh(k s / τ); φ″(0) = k; φ′/s → k; the energy is the integral
    // of the traction (trapezoid over 2000 steps, 1e-6).
    let (k, tau) = (1.0e6, 300.0);
    let at_zero = SaturatingShear::at(0.0, k, tau);
    assert_eq!(at_zero.energy, 0.0);
    assert!((at_zero.curvature - k).abs() < 1e-9 * k);
    assert!((at_zero.slope_over_slip - k).abs() < 1e-9 * k);
    let far = SaturatingShear::at(0.03, k, tau);
    assert!((far.traction - tau).abs() < 1e-9 * tau && far.traction <= tau);
    let mut integral = 0.0;
    let steps = 2000;
    let end = 0.002;
    for step in 0..steps {
        let (s0, s1) = (
            end * step as f64 / steps as f64,
            end * (step + 1) as f64 / steps as f64,
        );
        integral += 0.5
            * (SaturatingShear::at(s0, k, tau).traction + SaturatingShear::at(s1, k, tau).traction)
            * (s1 - s0);
    }
    let energy = SaturatingShear::at(end, k, tau).energy;
    assert!(
        (integral - energy).abs() < 1e-6 * energy,
        "{integral} {energy}"
    );
}

// ---------------------------------------------------------------------
// Prototype 1: two blocks (R13c 6.6, step 1)
// ---------------------------------------------------------------------

/// Pass mark (a), set before running: the bonded pair's displacement
/// matches one block of the combined size at every node of the lattice
/// within 2 % of the largest displacement plus twice the penalty's
/// separation `τ/k`.
#[test]
fn bonded_blocks_move_as_one_block() -> TestResult {
    let (spacing, k) = (0.0025, 1.0e9);
    let size = Vector3::new(0.02, 0.02, 0.01);
    let blocks = Blocks::new(size, Vector3::new(0.0, 0.0, size.z), size, spacing, SHEAR)?;
    let interface = blocks.interface(settings(InterfaceLaw::Bonded, k, 0.002))?;
    let whole_mesh = tissue_shapes::box_surface(
        Vector3::zeros(),
        Vector3::new(size.x, size.y, 2.0 * size.z),
        [16, 16, 16],
    )?;
    let whole = Body::new(whole_mesh, spacing, 0, rubber(SHEAR), Vector3::z())?;
    // The top moved 1 mm sideways and 0.5 mm down.
    let top = Vector3::new(0.001, 0.0, -0.0005);

    let mut x = all_nodes(&[&blocks.lower, &blocks.upper]);
    let held = blocks.held(&mut x, top);
    let mut system = System::new();
    system.add_body(&blocks.lower.solid, &[], None);
    system.add_body(&blocks.upper.solid, &[], None);
    system.add_term(&interface);
    solve(&system, &mut x, &held, 1e-9)?;
    let traction = interface.tractions(&x)?;
    let largest_traction = traction
        .iter()
        .map(|t| t.traction.norm())
        .fold(0.0, f64::max);

    let reference = whole.lattice.nodes().to_vec();
    let top_z = 2.0 * size.z;
    let mut y = reference.clone();
    let whole_held: Vec<Held> = reference
        .iter()
        .enumerate()
        .map(|(node, p)| {
            if p.z.abs() < 1e-9 {
                [true; 3]
            } else if (p.z - top_z).abs() < 1e-9 {
                y[node] = p + top;
                [true; 3]
            } else {
                [false; 3]
            }
        })
        .collect();
    let mut one = System::new();
    one.add_body(&whole.solid, &[], None);
    solve(&one, &mut y, &whole_held, 1e-9)?;

    // Each node of the pair against the node of the whole block at the same
    // reference place (the interface layer is in both lattices).
    let pair_nodes = all_nodes(&[&blocks.lower, &blocks.upper]);
    let largest_move = y
        .iter()
        .zip(&reference)
        .map(|(a, b)| (a - b).norm())
        .fold(0.0, f64::max);
    let mut worst: f64 = 0.0;
    for (node, p) in pair_nodes.iter().enumerate() {
        let Some(twin) = reference.iter().position(|q| (q - p).norm() < 1e-9) else {
            continue;
        };
        worst = worst.max(((x[node] - p) - (y[twin] - reference[twin])).norm());
    }
    let allowed = 0.02 * largest_move + 2.0 * largest_traction / k;
    println!(
        "bonded against one block: worst node difference {:.3} µm, largest move {:.1} µm, τ/k {:.3} µm",
        worst * 1e6,
        largest_move * 1e6,
        largest_traction / k * 1e6
    );
    assert!(worst < allowed, "worst {worst} m, allowed {allowed} m");
    Ok(())
}

/// Pass marks (b), set before running: with the tied-normal frictionless
/// law, the upper block's top pressed 0.5 mm and then dragged 12 mm
/// sideways (several cubes, many triangles of the lower face) in steps of
/// 1 mm: at every step the sideways force on the top is under 1 % of the
/// vertical force; every interface point stays paired; no point is
/// further from the lower face than 1.5 times the largest pressure over
/// the penalty. Then lifted 0.5 mm above the rest height: the vertical
/// force reverses (the interface pulls) with the same bound on the gap.
#[test]
fn tied_normal_blocks_slide_freely_and_do_not_part() -> TestResult {
    let (spacing, k) = (0.0025, 1.0e9);
    let blocks = Blocks::new(
        Vector3::new(0.05, 0.03, 0.01),
        Vector3::new(0.005, 0.005, 0.01),
        Vector3::new(0.02, 0.02, 0.01),
        spacing,
        SHEAR,
    )?;
    let interface =
        blocks.interface(settings(InterfaceLaw::Sliding(Tangential::Free), k, 0.004))?;
    let count = interface.points.len();
    let mut x = all_nodes(&[&blocks.lower, &blocks.upper]);
    let mut system = System::new();
    system.add_body(&blocks.lower.solid, &[], None);
    system.add_body(&blocks.upper.solid, &[], None);
    system.add_term(&interface);
    let check = |x: &[Vector3<f64>], what: &str| -> Fallible<f64> {
        let tractions = interface.tractions(x)?;
        let load = interface.load(x)?;
        let pressure = tractions
            .iter()
            .map(|t| t.pressure.abs())
            .fold(0.0, f64::max);
        assert_eq!(load.unpaired, 0, "{what}");
        assert!(tractions.len() == count);
        assert!(
            load.largest_gap <= 1.5 * pressure / k + 1e-12,
            "{what}: gap {} m, pressure {pressure} Pa",
            load.largest_gap
        );
        Ok(load.largest_gap)
    };
    for step in 0..=12 {
        let top = Vector3::new(0.001 * step as f64, 0.0, -0.0005);
        let held = blocks.held(&mut x, top);
        solve(&system, &mut x, &held, BLOCK_TOLERANCE)?;
        let force = blocks.top_reaction(&system, &x, &held)?;
        assert!(force.z > 0.0, "step {step}: {force:?}");
        assert!(
            force.xy().norm() < 0.01 * force.z.abs(),
            "step {step}: sideways {:?} against down {}",
            force.xy(),
            force.z
        );
        check(&x, &format!("step {step}"))?;
    }
    let top = Vector3::new(0.012, 0.0, 0.0005);
    let held = blocks.held(&mut x, top);
    solve(&system, &mut x, &held, BLOCK_TOLERANCE)?;
    let force = blocks.top_reaction(&system, &x, &held)?;
    assert!(force.z < 0.0, "lifted: {force:?}");
    check(&x, "lifted")?;
    Ok(())
}

/// Pass mark (c), set before running: blocks stiff enough that the slip
/// is the top's sideways move (shear modulus 1 MPa), held at the rest
/// height and moved sideways by 0.05 to 10 mm: the sideways force is
/// `τ tanh(k_t δ/τ)` times the interface's area within 2 %, for
/// k_t = 1e6 Pa/m and τ = 300 Pa.
#[test]
fn the_saturating_interface_carries_the_bounded_shear() -> TestResult {
    let (spacing, k) = (0.0025, 1.0e9);
    let (k_t, tau) = (1.0e6, 300.0);
    let blocks = Blocks::new(
        Vector3::new(0.05, 0.03, 0.01),
        Vector3::new(0.005, 0.005, 0.01),
        Vector3::new(0.02, 0.02, 0.01),
        spacing,
        1.0e6,
    )?;
    let interface = blocks.interface(settings(
        InterfaceLaw::Sliding(Tangential::Saturating {
            stiffness: k_t,
            limit: tau,
        }),
        k,
        0.004,
    ))?;
    let area: f64 = interface.points.iter().map(|p| p.area).sum();
    assert!((area - 4.0e-4).abs() < 1e-12, "area {area}");
    let mut x = all_nodes(&[&blocks.lower, &blocks.upper]);
    let mut system = System::new();
    system.add_body(&blocks.lower.solid, &[], None);
    system.add_body(&blocks.upper.solid, &[], None);
    system.add_term(&interface);
    for slip in [5.0e-5, 1.0e-4, 3.0e-4, 1.0e-3, 3.0e-3, 1.0e-2] {
        let held = blocks.held(&mut x, Vector3::new(slip, 0.0, 0.0));
        solve(&system, &mut x, &held, 1e-10)?;
        let force = blocks.top_reaction(&system, &x, &held)?;
        let expected = tau * (k_t * slip / tau).tanh() * area;
        println!(
            "slip {:.2} mm: force {:.5} N, law {:.5} N",
            slip * 1e3,
            -force.x,
            expected
        );
        assert!(
            (-force.x / expected - 1.0).abs() < 0.02,
            "slip {slip}: force {} N, law {expected} N",
            -force.x
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------
// Prototype 2: a sleeve round a core (R13c 6.6, step 2)
// ---------------------------------------------------------------------

/// A core of radius 10 mm and a sleeve from 10 to 13 mm, 40 mm long, on
/// cubes of `spacing`; the core's side and the sleeve's inner face are
/// one surface (the same vertices).
struct Sleeve {
    core: Body,
    sleeve: Body,
    core_side: Vec<[u32; 3]>,
    sleeve_inside: Vec<[u32; 3]>,
    inner: f64,
    length: f64,
}

const PEAK: f64 = 2.0e4;

impl Sleeve {
    fn new(spacing: f64) -> Fallible<Self> {
        let (inner, outer, length, segments) = (0.010, 0.013, 0.040, 48);
        let heights = tissue_shapes::evenly(0.0, length, 32);
        let core_mesh = tissue_shapes::revolved(&heights, |_| inner, segments)?;
        let outside = tissue_shapes::revolved(&heights, |_| outer, segments)?;
        let inside = tissue_shapes::revolved(&heights, |_| inner, segments)?.flipped();
        // The tube: the outer surface and the inner one turned inside out,
        // without the inner one's end caps; the ends closed by annuli.
        let mut vertices = outside.vertices().to_vec();
        let mut triangles = outside.triangles().to_vec();
        let shift = vertices.len() as u32;
        vertices.extend_from_slice(inside.vertices());
        triangles.extend(inside.triangles().iter().map(|t| t.map(|v| v + shift)));
        let tube = TriangleMesh::new(vertices, triangles)?;
        let tube = remove_caps_and_close(&tube, inner, outer, length)?;
        let fibre = Material {
            shear_modulus: SHEAR,
            bulk_modulus: BULK,
            fibre_law: Some(Box::new(MuscleFibre {
                peak_stress: PEAK,
                reference_norm_length: 1.0,
                passive_strain_at_peak: 0.6,
                velocity_multiplier: 1.0,
            })),
        };
        let core = Body::new(core_mesh, spacing, 0, fibre, Vector3::z())?;
        let sleeve = Body::new(
            tube,
            spacing,
            core.count(),
            rubber(3.0 * SHEAR),
            Vector3::z(),
        )?;
        let radial = |c: &Vector3<f64>| Vector3::new(c.x, c.y, 0.0).normalize();
        let core_side = core.triangles(radial, |_| true);
        let sleeve_inside =
            sleeve.triangles(|c| -radial(c), |c| c.xy().norm() < 0.5 * (inner + outer));
        Ok(Self {
            core,
            sleeve,
            core_side,
            sleeve_inside,
            inner,
            length,
        })
    }

    fn interface(&self, settings: InterfaceSettings) -> Fallible<SharedInterface> {
        Ok(SharedInterface::pair(
            &self.core.samples(&self.core_side),
            self.sleeve.patch(self.sleeve_inside.clone()),
            &all_nodes(&[&self.core, &self.sleeve]),
            settings,
        )?)
    }

    /// Both bodies held at their lower end.
    fn held(&self) -> Vec<Held> {
        all_nodes(&[&self.core, &self.sleeve])
            .iter()
            .map(|p| [p.z.abs() < 1e-9; 3])
            .collect()
    }

    /// The hoop force per unit length the sleeve carries over the middle
    /// third, `∫ σ_θθ dr`, from the stress of its bricks: Σ σ_θθ V / r over
    /// the Gauss points in the band, over 2π times the band's height.
    fn hoop_force(&self, x: &[Vector3<f64>]) -> Fallible<f64> {
        let nodes = &x[self.sleeve.nodes()];
        let sampled = stress::sample(&self.sleeve.solid, nodes, &[], None)?;
        let (low, high) = (self.length / 3.0, 2.0 * self.length / 3.0);
        let spacing = self.sleeve.lattice.spacing();
        let offset = 0.5 / 3.0_f64.sqrt();
        let mut sum = 0.0;
        for (element, values) in self.sleeve.solid.elements().iter().zip(&sampled.elements) {
            let reference: Vector3<f64> = element
                .nodes
                .iter()
                .map(|&node| self.sleeve.lattice.nodes()[node])
                .sum::<Vector3<f64>>()
                / 8.0;
            if reference.z < low || reference.z > high {
                continue;
            }
            for (corner, point) in values.points.iter().enumerate() {
                let local = Vector3::new(
                    if corner & 1 == 1 {
                        0.5 + offset
                    } else {
                        0.5 - offset
                    },
                    if corner & 2 == 2 {
                        0.5 + offset
                    } else {
                        0.5 - offset
                    },
                    if corner & 4 == 4 {
                        0.5 + offset
                    } else {
                        0.5 - offset
                    },
                );
                let weights = biomech::tissue::lattice::trilinear_weights(&local);
                let at: Vector3<f64> = element
                    .nodes
                    .iter()
                    .zip(weights)
                    .map(|(&node, w)| nodes[node] * w)
                    .sum();
                let r = at.xy().norm();
                let hoop = Vector3::new(-at.y, at.x, 0.0) / r;
                let sigma = (hoop.transpose() * point.cauchy * hoop)[(0, 0)];
                let volume = spacing.powi(3) / 8.0 * element.fill * point.volume_ratio;
                sum += sigma * volume / r;
            }
        }
        Ok(sum / (2.0 * std::f64::consts::PI * (high - low)))
    }

    /// The mean interface pressure over the middle third and the mean
    /// radius there.
    fn pressure_and_radius(
        &self,
        interface: &SharedInterface,
        x: &[Vector3<f64>],
    ) -> Fallible<(f64, f64)> {
        let (low, high) = (self.length / 3.0, 2.0 * self.length / 3.0);
        let reference = all_nodes(&[&self.core, &self.sleeve]);
        let (mut pressure, mut radius, mut area) = (0.0, 0.0, 0.0);
        for (traction, point) in interface.tractions(x)?.iter().zip(&interface.points) {
            let z: f64 = point.nodes.iter().map(|(n, w)| reference[*n].z * w).sum();
            if z < low || z > high {
                continue;
            }
            pressure += traction.pressure * point.area;
            radius += traction.on_b.xy().norm() * point.area;
            area += point.area;
        }
        Ok((pressure / area, radius / area))
    }

    /// How far the core's top came down: the mean over its top vertices.
    fn shortening(&self, x: &[Vector3<f64>]) -> f64 {
        let tops: Vec<f64> = self
            .core
            .vertices
            .iter()
            .zip(self.core.mesh.vertices())
            .filter(|(_, p)| (p.z - self.length).abs() < 1e-9)
            .map(|(vertex, p)| p.z - vertex.position(x).z)
            .collect();
        tops.iter().sum::<f64>() / tops.len() as f64
    }
}

/// The tube made of an outer and an inner revolved surface: their end caps
/// (fans to the axis) replaced by annuli between the two rings at each end.
fn remove_caps_and_close(
    tube: &TriangleMesh,
    inner: f64,
    outer: f64,
    length: f64,
) -> Fallible<TriangleMesh> {
    let vertices = tube.vertices().to_vec();
    let on_axis = |v: u32| vertices[v as usize].xy().norm() < 1e-12;
    let mut triangles: Vec<[u32; 3]> = tube
        .triangles()
        .iter()
        .copied()
        .filter(|t| !t.iter().any(|&v| on_axis(v)))
        .collect();
    for (z, outward) in [(0.0, -1.0), (length, 1.0)] {
        let ring = |radius: f64| -> Vec<u32> {
            let mut list: Vec<u32> = (0..vertices.len() as u32)
                .filter(|&v| {
                    let p = vertices[v as usize];
                    (p.z - z).abs() < 1e-12 && (p.xy().norm() - radius).abs() < 1e-9
                })
                .collect();
            list.sort_by(|a, b| {
                let (p, q) = (vertices[*a as usize], vertices[*b as usize]);
                p.y.atan2(p.x).total_cmp(&q.y.atan2(q.x))
            });
            list
        };
        let (outs, ins) = (ring(outer), ring(inner));
        let n = outs.len();
        for s in 0..n {
            let (o0, o1, i0, i1) = (outs[s], outs[(s + 1) % n], ins[s], ins[(s + 1) % n]);
            let mut first = [o0, o1, i1];
            let mut second = [o0, i1, i0];
            // Counter-clockwise seen from outside (+z at the top, −z below).
            let [a, b, c] = first.map(|v| vertices[v as usize]);
            if (b - a).cross(&(c - a)).z * outward < 0.0 {
                first.swap(1, 2);
                second.swap(1, 2);
            }
            triangles.push(first);
            triangles.push(second);
        }
    }
    let mesh = TriangleMesh::new(vertices, triangles)?;
    if (mesh.signed_volume() - std::f64::consts::PI * (outer * outer - inner * inner) * length)
        .abs()
        > 0.05 * std::f64::consts::PI * (outer * outer - inner * inner) * length
    {
        return Err(format!("the tube's volume is {}", mesh.signed_volume()).into());
    }
    Ok(mesh)
}

/// Pass marks (step 2), set before running, for a core of fibres along its
/// axis, fully activated (peak 20 kPa), shortening inside a sleeve three
/// times stiffer, both held at the lower end (set for 1.5 mm cubes; run on
/// 2 mm cubes, activation raised in four steps, the pairing held through
/// each search and renewed between them, because on 1.5 mm cubes with the
/// pairing renewed within each search one law took over 50 minutes):
///  - Laplace: the sleeve's hoop force per length over the middle third,
///    `∫σ_θθ dr`, equals the interface pressure there times the radius,
///    `p a`, within 10 % (tied-normal frictionless);
///  - no gap: every interface point stays paired and none is further from
///    the sleeve than twice the largest pressure over the penalty;
///  - the bracket: the core shortens most with the frictionless law, less
///    with the saturating law, least bonded.
#[test]
fn a_core_shortening_in_a_sleeve_obeys_laplace_and_leaves_no_gap() -> TestResult {
    let spacing = 0.002;
    let rig = Sleeve::new(spacing)?;
    let k = 0.1 * BULK / spacing;
    let held = rig.held();
    let mut shortenings = Vec::new();
    for law in [
        InterfaceLaw::Sliding(Tangential::Free),
        InterfaceLaw::Sliding(Tangential::loose_tissue()),
        InterfaceLaw::Bonded,
    ] {
        let mut interface = rig.interface(settings(law, k, 0.003))?;
        let mut x = all_nodes(&[&rig.core, &rig.sleeve]);
        for activation in [0.25, 0.5, 0.75, 1.0] {
            let ramp = [activation];
            let bodies: [(&Solid, &[f64]); 2] =
                [(&rig.core.solid, &ramp), (&rig.sleeve.solid, &[])];
            let (work, moved, stale) = solve_held(&bodies, &mut interface, &mut x, &held, 1e-6, 0)?;
            println!(
                "{law:?} at activation {activation}: {} searches, {} iterations, {moved} on another triangle, {stale} with another gap, {:.1} s",
                work.searches, work.iterations, work.seconds
            );
        }
        let load = interface.load(&x)?;
        let largest_pressure = interface
            .tractions(&x)?
            .iter()
            .map(|t| t.pressure.abs())
            .fold(0.0, f64::max);
        let shortening = rig.shortening(&x);
        let (pressure, radius) = rig.pressure_and_radius(&interface, &x)?;
        let hoop = rig.hoop_force(&x)?;
        println!(
            "{law:?}: shortening {:.3} mm, pressure {pressure:.1} Pa at {:.3} mm, p a {:.4} N/m, \
             hoop force {hoop:.4} N/m, largest gap {:.4} µm (2p/k {:.4} µm), slip {:.3} mm, unpaired {}",
            shortening * 1e3,
            radius * 1e3,
            pressure * radius,
            load.largest_gap * 1e6,
            2.0 * largest_pressure / k * 1e6,
            load.largest_slip * 1e3,
            load.unpaired
        );
        assert_eq!(load.unpaired, 0, "{law:?}");
        if law == InterfaceLaw::Sliding(Tangential::Free) {
            assert!(
                load.largest_gap <= 2.0 * largest_pressure / k,
                "{law:?}: gap {} m",
                load.largest_gap
            );
            assert!(
                (hoop / (pressure * radius) - 1.0).abs() < 0.10,
                "Laplace: hoop {hoop} N/m, p a {} N/m",
                pressure * radius
            );
        }
        shortenings.push(shortening);
    }
    assert!(
        shortenings[0] > shortenings[1] && shortenings[1] > shortenings[2],
        "{shortenings:?}"
    );
    let _ = rig.inner;
    Ok(())
}

// ---------------------------------------------------------------------
// Measurements against today's contact (run by hand)
// ---------------------------------------------------------------------

/// Prototype 1 (d): the slide of `tied_normal_blocks_slide_freely…` with
/// the shared interface and with today's unilateral contact (the upper
/// block's lower face against the lower block's closed surface, held
/// planes, pressures updated up to ten times a solve until no point is
/// deeper than a twentieth of a cube): searches, iterations, symbolic
/// analyses, line-search trials, contact updates, active-set changes,
/// re-pairings, the sideways force, the deepest penetration or largest gap.
#[test]
#[ignore = "a measurement; run by hand with --test-threads=1"]
fn measure_blocks_sliding_against_todays_contact() -> TestResult {
    let (spacing, k) = (0.0025, 1.0e9);
    let blocks = Blocks::new(
        Vector3::new(0.05, 0.03, 0.01),
        Vector3::new(0.005, 0.005, 0.01),
        Vector3::new(0.02, 0.02, 0.01),
        spacing,
        SHEAR,
    )?;
    let reference = all_nodes(&[&blocks.lower, &blocks.upper]);
    let samples = blocks.upper.samples(&blocks.upper_face);
    let tops: Vec<Vector3<f64>> = (0..=12)
        .map(|step| Vector3::new(0.001 * step as f64, 0.0, -0.0005))
        .chain([Vector3::new(0.012, 0.0, 0.0005)])
        .collect();
    let solids = [&blocks.lower.solid, &blocks.upper.solid];
    for law in [
        InterfaceLaw::Sliding(Tangential::Free),
        InterfaceLaw::Sliding(Tangential::loose_tissue()),
        InterfaceLaw::Bonded,
    ] {
        let interface = blocks.interface(settings(law, k, 0.004))?;
        let mut x = reference.clone();
        let mut system = System::new();
        system.add_body(solids[0], &[], None);
        system.add_body(solids[1], &[], None);
        system.add_term(&interface);
        let mut total = Work::default();
        let mut repairs = 0;
        let mut pairing = interface.pairing(&x)?;
        println!("shared interface, {law:?}");
        for top in &tops {
            let held = blocks.held(&mut x, *top);
            let (_, work) = counted(|| solve(&system, &mut x, &held, BLOCK_TOLERANCE))?;
            total.add(&work);
            let now = interface.pairing(&x)?;
            let changed = now.iter().zip(&pairing).filter(|(a, b)| a != b).count();
            repairs += changed;
            pairing = now;
            let force = blocks.top_reaction(&system, &x, &held)?;
            let load = interface.load(&x)?;
            println!(
                "  top ({:5.1}, {:4.1}) mm: {:2} iterations, {} analyses, re-paired {changed:3}, \
                 force ({:+.4}, {:+.4}) N, largest gap {:.4} µm, slip {:.2} mm",
                top.x * 1e3,
                top.z * 1e3,
                work.iterations,
                work.analyses,
                force.x,
                force.z,
                load.largest_gap * 1e6,
                load.largest_slip * 1e3
            );
        }
        println!(
            "  total: {} searches, {} iterations, {} analyses, {} line-search trials, {repairs} re-pairings, {:.2} s",
            total.searches, total.iterations, total.analyses, total.trials, total.seconds
        );
    }

    // The tied normal with each point's closest point held through each
    // search and paired again after it, the search repeated while any
    // point changes triangle (as `CoupledTissue` drives it).
    for law in [
        InterfaceLaw::Sliding(Tangential::Free),
        InterfaceLaw::Sliding(Tangential::loose_tissue()),
    ] {
        let mut interface = blocks.interface(settings(law, k, 0.004))?;
        let mut x = reference.clone();
        let mut total = Work::default();
        let mut repairs = 0;
        println!("shared interface, held pairing, {law:?}");
        for top in &tops {
            let held = blocks.held(&mut x, *top);
            let bodies: [(&Solid, &[f64]); 2] = [(solids[0], &[]), (solids[1], &[])];
            let (step, changed_here, stale) =
                solve_held(&bodies, &mut interface, &mut x, &held, BLOCK_TOLERANCE, 10)?;
            repairs += changed_here;
            total.add(&step);
            let mut system = System::new();
            system.add_body(solids[0], &[], None);
            system.add_body(solids[1], &[], None);
            system.add_term(&interface);
            let force = blocks.top_reaction(&system, &x, &held)?;
            let load = interface.load(&x)?;
            println!(
                "  top ({:5.1}, {:4.1}) mm: {:2} searches, {:3} iterations, {} analyses, re-paired {changed_here:3} ({stale} with another gap), \
                 force ({:+.4}, {:+.4}) N, largest gap {:.4} µm, slip {:.2} mm",
                top.x * 1e3,
                top.z * 1e3,
                step.searches,
                step.iterations,
                step.analyses,
                force.x,
                force.z,
                load.largest_gap * 1e6,
                load.largest_slip * 1e3
            );
        }
        println!(
            "  total: {} searches, {} iterations, {} analyses, {} line-search trials, {repairs} re-pairings, {:.2} s",
            total.searches, total.iterations, total.analyses, total.trials, total.seconds
        );
    }

    let lower_closed = blocks.lower.carried();
    let mut today = Unilateral {
        samples: &samples,
        other: &lower_closed,
        settings: ContactSettings {
            stiffness: k,
            offset: 0.0,
        },
        reach: 2.0 * spacing,
        planes: Vec::new(),
        pressures: Vec::new(),
        tolerance: 0.05 * spacing,
        max_updates: 10,
    };
    let mut x = reference.clone();
    let mut total = Work::default();
    let mut changes_total = 0;
    println!("today's contact (unilateral, held planes, augmented)");
    for top in &tops {
        let held = blocks.held(&mut x, *top);
        let (work, changes) = today.solve(&solids, &mut x, &held, BLOCK_TOLERANCE)?;
        total.add(&work);
        changes_total += changes;
        let surface = biomech::tissue::mesh_contact::SampleSurface {
            points: samples.clone(),
        };
        let mut system = System::new();
        system.add_body(solids[0], &[], None);
        system.add_body(solids[1], &[], None);
        let contact = today.contact(&surface);
        system.add_term(&contact);
        let force = blocks.top_reaction(&system, &x, &held)?;
        let gaps = contact.gaps(&x)?;
        let widest = gaps.iter().flatten().fold(0.0_f64, |a, g| a.max(*g));
        println!(
            "  top ({:5.1}, {:4.1}) mm: {:2} searches, {:3} iterations, {} analyses, {} updates, \
             {changes:3} active-set changes, force ({:+.4}, {:+.4}) N, deepest {:.4} µm, widest gap {:.1} µm",
            top.x * 1e3,
            top.z * 1e3,
            work.searches,
            work.iterations,
            work.analyses,
            work.updates,
            force.x,
            force.z,
            today.deepest(&x)? * 1e6,
            widest * 1e6
        );
    }
    println!(
        "  total: {} searches, {} iterations, {} analyses, {} line-search trials, {} updates, \
         {changes_total} active-set changes, {:.2} s",
        total.searches,
        total.iterations,
        total.analyses,
        total.trials,
        total.updates,
        total.seconds
    );
    Ok(())
}

/// Prototype 2's comparison: the core in the sleeve with the shared
/// interface and with today's contact (the core's side against the
/// sleeve's closed surface), activation raised to 1 in four steps.
#[test]
#[ignore = "a measurement; run by hand with --test-threads=1"]
fn measure_sleeve_against_todays_contact() -> TestResult {
    let spacing = 0.002;
    let rig = Sleeve::new(spacing)?;
    let k = 0.1 * BULK / spacing;
    let held = rig.held();
    let reference = all_nodes(&[&rig.core, &rig.sleeve]);
    let steps = [0.25, 0.5, 0.75, 1.0];
    for law in [
        InterfaceLaw::Sliding(Tangential::Free),
        InterfaceLaw::Sliding(Tangential::loose_tissue()),
        InterfaceLaw::Bonded,
    ] {
        let mut interface = rig.interface(settings(law, k, 0.003))?;
        let mut x = reference.clone();
        let mut total = Work::default();
        let mut repairs = 0;
        for activation in steps {
            let activations = [activation];
            let bodies: [(&Solid, &[f64]); 2] =
                [(&rig.core.solid, &activations), (&rig.sleeve.solid, &[])];
            let (work, moved, _) = solve_held(&bodies, &mut interface, &mut x, &held, 1e-6, 0)?;
            total.add(&work);
            repairs += moved;
        }
        let (pressure, radius) = rig.pressure_and_radius(&interface, &x)?;
        let load = interface.load(&x)?;
        println!(
            "shared {law:?}: {} searches, {} iterations, {} analyses, {} trials, {} re-pairing rounds, {repairs} re-pairings, {:.1} s; \
             shortening {:.3} mm, pressure {pressure:.1} Pa, p a {:.4} N/m, hoop {:.4} N/m, largest gap {:.4} µm, slip {:.3} mm",
            total.searches,
            total.iterations,
            total.analyses,
            total.trials,
            total.updates,
            total.seconds,
            rig.shortening(&x) * 1e3,
            pressure * radius,
            rig.hoop_force(&x)?,
            load.largest_gap * 1e6,
            load.largest_slip * 1e3
        );
    }
    let samples = rig.core.samples(&rig.core_side);
    let closed = rig.sleeve.carried();
    let mut today = Unilateral {
        samples: &samples,
        other: &closed,
        settings: ContactSettings {
            stiffness: k,
            offset: 0.0,
        },
        reach: 2.0 * spacing,
        planes: Vec::new(),
        pressures: Vec::new(),
        tolerance: 0.05 * spacing,
        max_updates: 10,
    };
    let mut x = reference.clone();
    let mut total = Work::default();
    let mut changes = 0;
    for activation in steps {
        let activations = [activation];
        let solids_activations: [(&Solid, &[f64]); 2] =
            [(&rig.core.solid, &activations), (&rig.sleeve.solid, &[])];
        // The unilateral helper adds bodies without activations; the core
        // needs its own, so the loop is written out here.
        let surface = biomech::tissue::mesh_contact::SampleSurface {
            points: samples.clone(),
        };
        let (planes, pressures) = today.contact(&surface).freeze(&x, &today.pressures)?;
        (today.planes, today.pressures) = (planes, pressures);
        let (mut least, mut stalled) = (f64::INFINITY, 0);
        let mut pressing = today.pressing(&surface, &x)?;
        for update in 0..=today.max_updates {
            let contact = today.contact(&surface);
            let mut system = System::new();
            for (solid, list) in &solids_activations {
                system.add_body(solid, list, None);
            }
            system.add_term(&contact);
            let (_, work) = counted(|| solve(&system, &mut x, &held, 1e-6))?;
            total.add(&work);
            let deepest = today.deepest(&x)?;
            let now = today.pressing(&surface, &x)?;
            changes += now.iter().zip(&pressing).filter(|(a, b)| a != b).count();
            pressing = now;
            if deepest <= today.tolerance || update == today.max_updates {
                break;
            }
            if deepest < least {
                (least, stalled) = (deepest, 0);
            } else {
                stalled += 1;
                if stalled >= 2 {
                    break;
                }
            }
            let held_gaps = contact.held_gaps(&x)?;
            let new: Vec<f64> = held_gaps
                .iter()
                .enumerate()
                .map(|(index, gap)| {
                    let multiplier = today.pressures.get(index).copied().unwrap_or(0.0);
                    gap.map_or(0.0, |gap| contact_pressure(multiplier, k, gap))
                })
                .collect();
            let (planes, carried) = contact.freeze(&x, &new)?;
            (today.planes, today.pressures) = (planes, carried);
            total.updates += 1;
        }
    }
    let gaps = today
        .contact(&biomech::tissue::mesh_contact::SampleSurface {
            points: samples.clone(),
        })
        .gaps(&x)?;
    let widest = gaps.iter().flatten().fold(0.0_f64, |a, g| a.max(*g));
    println!(
        "today's contact: {} searches, {} iterations, {} analyses, {} trials, {} updates, {changes} active-set changes, {:.1} s; \
         shortening {:.3} mm, deepest {:.4} µm, widest gap {:.2} µm, hoop {:.4} N/m",
        total.searches,
        total.iterations,
        total.analyses,
        total.trials,
        total.updates,
        total.seconds,
        rig.shortening(&x) * 1e3,
        today.deepest(&x)? * 1e6,
        widest * 1e6,
        rig.hoop_force(&x)?
    );
    Ok(())
}

/// P5's trapezoidal rule on the blocks: the upper block given 0.25 m/s
/// along the lower block's face and 0.05 m/s into it, nothing held but the
/// lower block's bottom, 40 steps of 2 ms; kinetic plus stored energy at
/// each step, with the shared interface (tied normal, frictionless) and
/// with today's contact (its energy measured with the pressures and
/// planes it has after the step; the change each update makes is printed
/// beside it).
#[test]
#[ignore = "a measurement; run by hand with --test-threads=1"]
fn measure_energy_with_the_trapezoidal_rule() -> TestResult {
    let (spacing, k) = (0.0025, 1.0e9);
    let blocks = Blocks::new(
        Vector3::new(0.05, 0.03, 0.01),
        Vector3::new(0.005, 0.005, 0.01),
        Vector3::new(0.02, 0.02, 0.01),
        spacing,
        SHEAR,
    )?;
    let reference = all_nodes(&[&blocks.lower, &blocks.upper]);
    let density = |solid: &Solid| vec![1000.0; solid.elements().len()];
    let lower_mass = BodyMass::new(&blocks.lower.solid, &density(&blocks.lower.solid))?;
    let upper_mass = BodyMass::new(&blocks.upper.solid, &density(&blocks.upper.solid))?;
    let mass = GroupMass::new(
        &[
            (Some(&lower_mass), 0),
            (Some(&upper_mass), blocks.lower.count()),
        ],
        reference.len(),
    );
    let held: Vec<Held> = reference
        .iter()
        .enumerate()
        .map(|(node, p)| [node < blocks.lower.count() && p.z.abs() < 1e-9; 3])
        .collect();
    let start_motion = || {
        let mut motion = NodeMotion::at_rest(reference.len());
        for node in blocks.upper.nodes() {
            motion.velocities[node] = Vector3::new(0.25, 0.0, -0.05);
        }
        motion
    };
    let (dt, steps) = (0.002, 40);
    let integrator = Integrator::TRAPEZOIDAL;
    let solids = [&blocks.lower.solid, &blocks.upper.solid];

    let stored = |x: &[Vector3<f64>], term: &dyn EnergyTerm| -> Fallible<f64> {
        let mut system = System::new();
        system.add_body(solids[0], &[], None);
        system.add_body(solids[1], &[], None);
        system.add_term(term);
        Ok(system.evaluate(x, None, Curvature::Exact)?.energy)
    };
    // Held pairing renewed at the start of each step (as the arm's
    // `interfaces=shared` does), and the closest point searched inside the
    // energy (which stalls near 6e-7 N on the closest point's creases, so
    // its searches stop at 1e-5 N).
    for (held_pairing, tolerance) in [(true, 1e-7), (false, 1e-5)] {
        let mut interface =
            blocks.interface(settings(InterfaceLaw::Sliding(Tangential::Free), k, 0.006))?;
        let mut x = reference.clone();
        let mut motion = start_motion();
        if held_pairing {
            interface.renew(&x)?;
        }
        let first =
            mass.kinetic_energy(MassMatrix::Lumped, &motion.velocities) + stored(&x, &interface)?;
        let mut worst: f64 = 0.0;
        let mut total = Work::default();
        let mut repairs = 0;
        let mut renewals = 0.0;
        for _ in 0..steps {
            if held_pairing {
                let before = stored(&x, &interface)?;
                repairs += interface.renew(&x)?.0;
                renewals += stored(&x, &interface)? - before;
            }
            let prediction = integrator.predict(dt, &x, &motion);
            let inertia = Inertia {
                mass: &mass,
                kind: MassMatrix::Lumped,
                prediction: &prediction,
            };
            let start = x.clone();
            let mut system = System::new();
            system.add_body(solids[0], &[], None);
            system.add_body(solids[1], &[], None);
            system.add_term(&interface);
            system.add_term(&inertia);
            let (_, work) = counted(|| solve(&system, &mut x, &held, tolerance))?;
            total.add(&work);
            motion = integrator.advance(dt, &start, &x, &motion);
            let energy = mass.kinetic_energy(MassMatrix::Lumped, &motion.velocities)
                + stored(&x, &interface)?;
            worst = worst.max((energy - first).abs());
        }
        println!(
        "shared, tied normal, held pairing {held_pairing}: energy at start {:.4e} J, largest change {:.3e} J ({:.2e} of it); \
         energy changed by the renewals of the pairing {renewals:.3e} J; \
         {} iterations, {repairs} re-pairings, slip {:.2} mm",
        first,
        worst,
        worst / first,
        total.iterations,
        interface.load(&x)?.largest_slip * 1e3
    );
    }

    let samples = blocks.upper.samples(&blocks.upper_face);
    let closed = blocks.lower.carried();
    let mut today = Unilateral {
        samples: &samples,
        other: &closed,
        settings: ContactSettings {
            stiffness: k,
            offset: 0.0,
        },
        reach: 2.0 * spacing,
        planes: Vec::new(),
        pressures: Vec::new(),
        tolerance: 0.05 * spacing,
        max_updates: 10,
    };
    let surface = biomech::tissue::mesh_contact::SampleSurface {
        points: samples.clone(),
    };
    let mut x = reference.clone();
    let mut motion = start_motion();
    let first = mass.kinetic_energy(MassMatrix::Lumped, &motion.velocities)
        + stored(&x, &today.contact(&surface))?;
    let (mut worst, mut total, mut changes, mut jumps) = (0.0_f64, Work::default(), 0, 0.0);
    for _ in 0..steps {
        let prediction = integrator.predict(dt, &x, &motion);
        let inertia = Inertia {
            mass: &mass,
            kind: MassMatrix::Lumped,
            prediction: &prediction,
        };
        let start = x.clone();
        // The unilateral loop with the inertia term in the system.
        let (planes, pressures) = today.contact(&surface).freeze(&x, &today.pressures)?;
        let before = stored(&x, &today.contact(&surface))?;
        (today.planes, today.pressures) = (planes, pressures);
        jumps += stored(&x, &today.contact(&surface))? - before;
        let (mut least, mut stalled) = (f64::INFINITY, 0);
        let mut pressing = today.pressing(&surface, &x)?;
        for update in 0..=today.max_updates {
            let contact = today.contact(&surface);
            let mut system = System::new();
            system.add_body(solids[0], &[], None);
            system.add_body(solids[1], &[], None);
            system.add_term(&contact);
            system.add_term(&inertia);
            let (_, work) = counted(|| solve(&system, &mut x, &held, 1e-7))?;
            total.add(&work);
            let deepest = today.deepest(&x)?;
            let now = today.pressing(&surface, &x)?;
            changes += now.iter().zip(&pressing).filter(|(a, b)| a != b).count();
            pressing = now;
            if deepest <= today.tolerance || update == today.max_updates {
                break;
            }
            if deepest < least {
                (least, stalled) = (deepest, 0);
            } else {
                stalled += 1;
                if stalled >= 2 {
                    break;
                }
            }
            let held_gaps = contact.held_gaps(&x)?;
            let new: Vec<f64> = held_gaps
                .iter()
                .enumerate()
                .map(|(index, gap)| {
                    let multiplier = today.pressures.get(index).copied().unwrap_or(0.0);
                    gap.map_or(0.0, |gap| contact_pressure(multiplier, k, gap))
                })
                .collect();
            let before = stored(&x, &contact)?;
            let (planes, carried) = contact.freeze(&x, &new)?;
            (today.planes, today.pressures) = (planes, carried);
            jumps += stored(&x, &today.contact(&surface))? - before;
            total.updates += 1;
        }
        motion = integrator.advance(dt, &start, &x, &motion);
        let energy = mass.kinetic_energy(MassMatrix::Lumped, &motion.velocities)
            + stored(&x, &today.contact(&surface))?;
        worst = worst.max((energy - first).abs());
    }
    println!(
        "today's contact: energy at start {:.4e} J, largest change {:.3e} J ({:.2e} of it); \
         energy changed by updates of pressures and planes {:.3e} J; {} iterations, {} updates, {changes} active-set changes",
        first,
        worst,
        worst / first,
        jumps,
        total.iterations,
        total.updates
    );
    Ok(())
}

/// Tissue round T30 (the owner's review, after the owner's reproduction):
/// a sliding interface's `largest_gap` reads an opening and a press of the
/// same size alike; `largest_press` and `largest_opening` keep them apart,
/// and its tie's displacement is the two together. A touching interface
/// counts only the press, and its tie moves nowhere.
#[test]
fn a_sliding_interfaces_press_and_opening_are_kept_apart() -> TestResult {
    let mut x = [
        Vector3::new(-0.01, -0.01, 0.0),
        Vector3::new(0.01, -0.01, 0.0),
        Vector3::new(0.0, 0.02, 0.0),
        Vector3::zeros(),
    ];
    let patch = || InterfacePatch {
        vertices: (0..3)
            .map(|n| ContactPoint {
                nodes: [n; 8],
                weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                area: 0.0,
            })
            .collect(),
        triangles: vec![[0, 1, 2]],
        closed: false,
    };
    let sample = [SamplePoint {
        nodes: vec![(3, 1.0)],
        area: 1e-6,
    }];
    let make = |law: InterfaceLaw, x: &[Vector3<f64>]| {
        SharedInterface::pair(
            &sample,
            patch(),
            x,
            InterfaceSettings {
                law,
                stiffness: 1e8,
                reach: 0.002,
            },
        )
    };
    let sliding = make(InterfaceLaw::Sliding(Tangential::loose_tissue()), &x)?;
    let touching = make(InterfaceLaw::Touching, &x)?;
    let moved = 0.001029;
    // Out of the triangle (+z, its outward side): an opening.
    x[3].z = moved;
    let load = sliding.load(&x)?;
    assert!((load.largest_gap - moved).abs() < 1e-12);
    assert!((load.largest_opening - moved).abs() < 1e-12);
    assert_eq!(load.largest_press, 0.0);
    assert!((load.tie_displacement(sliding.settings.law) - moved).abs() < 1e-12);
    let open = touching.load(&x)?;
    assert_eq!((open.largest_gap, open.largest_press, open.largest_opening), (0.0, 0.0, 0.0));
    assert_eq!(open.tie_displacement(touching.settings.law), 0.0);
    // Into it: a press of the same size, which `largest_gap` reads alike.
    x[3].z = -moved;
    let load = sliding.load(&x)?;
    assert!((load.largest_gap - moved).abs() < 1e-12);
    assert!((load.largest_press - moved).abs() < 1e-12);
    assert_eq!(load.largest_opening, 0.0);
    let pressed = touching.load(&x)?;
    assert!((pressed.largest_press - moved).abs() < 1e-12);
    assert_eq!(pressed.tie_displacement(touching.settings.law), 0.0);
    Ok(())
}
