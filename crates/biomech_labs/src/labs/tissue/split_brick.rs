//! Two prongs of a U closer together than a brick: on an ordinary lattice
//! the bricks that hold both glue them together; with one copy of each
//! brick for each piece of material in it they come apart.

use biomech::tissue::duplication::SplitLattice;
use biomech::tissue::lattice::trilinear_weights;
use biomech::tissue::outer_faces::{edges, outer_faces};
use biomech::tissue::solid::{equilibrium, Element, Material, Solid};
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{model_error, point};
use super::{
    arrow, label, model_series, newton_options, plot_spec, readout, ruler_mm, source,
    upright_ruler_mm, MUSCLE_SHEAR_MODULUS,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// Edge of a brick, in metres.
const SPACING: f64 = 0.008;
/// Bricks across (x), up (y) and deep (z).
const BRICKS: [usize; 3] = [3, 10, 3];
/// Sample points along each edge of a brick: sub-cubes of 2 mm.
const SAMPLES: usize = 4;
/// The U, in millimetres: its left and right edges, the slot between the
/// prongs, the base, and the top of the prongs.
const LEFT: f64 = 2.0;
const RIGHT: f64 = 22.0;
const SLOT: (f64, f64) = (10.0, 14.0);
const BASE: (f64, f64) = (2.0, 14.0);
const TOP: f64 = 78.0;
/// Bulk modulus ÷ shear modulus of the lab's soft tissue.
const BULK_RATIO: f64 = 1000.0;
/// The pull is applied in this many equal parts, each balanced in turn.
const PARTS: usize = 4;
/// Largest unbalanced force the search leaves, in newtons.
const FORCE_TOLERANCE: f64 = 1e-7;

fn in_u(p: &Vector3<f64>) -> bool {
    let x = 1000.0 * p.x;
    let y = 1000.0 * p.y;
    let across = (LEFT..RIGHT).contains(&x);
    let base = (BASE.0..BASE.1).contains(&y);
    let prong = (BASE.1..TOP).contains(&y) && !(SLOT.0..SLOT.1).contains(&x);
    across && (base || prong)
}

/// One built lattice and its solid.
struct Body {
    lattice: SplitLattice,
    solid: Solid,
    /// The faces of the 2 mm sub-cubes on the surface of the U, each corner
    /// as (copy, position within the copy's brick).
    faces: Vec<[(usize, Vector3<f64>); 4]>,
    edges: Vec<[usize; 2]>,
    /// Nodes held at the foot, and the nodes of the right prong's top.
    foot: Vec<usize>,
    pulled: Vec<usize>,
    /// Corners of sub-cube faces on the left prong's top, and on the two
    /// sides of the slot at the top.
    left_top: Vec<usize>,
    slot_left: Vec<usize>,
    slot_right: Vec<usize>,
}

impl Body {
    fn new(duplicate: bool) -> Result<Self, LabError> {
        let lattice =
            SplitLattice::new(Vector3::zeros(), SPACING, BRICKS, SAMPLES, in_u, duplicate)
                .map_err(|error| LabError::Model(error.to_string()))?;
        let elements: Vec<Element> = lattice
            .copies
            .iter()
            .map(|copy| Element {
                nodes: copy.nodes,
                material: 0,
                fibre: Vector3::x(),
                activation_group: 0,
                fill: copy.fill,
            })
            .collect();
        let material = Material {
            shear_modulus: MUSCLE_SHEAR_MODULUS,
            bulk_modulus: BULK_RATIO * MUSCLE_SHEAR_MODULUS,
            fibre_law: None,
        };
        let solid =
            Solid::new(lattice.reference.clone(), elements, vec![material]).map_err(model_error)?;
        let bricks: Vec<[usize; 8]> = lattice.copies.iter().map(|copy| copy.nodes).collect();
        let edges = edges(&outer_faces(&bricks));

        let h = lattice.sample_spacing();
        let counts = lattice.sample_counts();
        let mut faces = Vec::new();
        let mut corners: Vec<Vector3<f64>> = Vec::new();
        let mut left_top = Vec::new();
        let mut slot_left = Vec::new();
        let mut slot_right = Vec::new();
        for k in 0..counts[2] {
            for j in 0..counts[1] {
                for i in 0..counts[0] {
                    let Some(owner) = lattice.owner([i, j, k]) else {
                        continue;
                    };
                    for axis in 0..3 {
                        for side in [0usize, 1] {
                            let mut q = [i as isize, j as isize, k as isize];
                            q[axis] += if side == 1 { 1 } else { -1 };
                            let neighbour = (q.iter().all(|&v| v >= 0))
                                .then(|| [q[0] as usize, q[1] as usize, q[2] as usize])
                                .and_then(|q| lattice.owner(q));
                            if neighbour.is_some() {
                                continue;
                            }
                            // The face's four corners, in the order that keeps
                            // its outward side counter-clockwise.
                            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                            let mut quad = [(owner, Vector3::zeros()); 4];
                            let order = if side == 1 {
                                [(0, 0), (1, 0), (1, 1), (0, 1)]
                            } else {
                                [(0, 0), (0, 1), (1, 1), (1, 0)]
                            };
                            for (slot, (du, dv)) in quad.iter_mut().zip(order) {
                                let mut c = [i as f64, j as f64, k as f64];
                                c[axis] += side as f64;
                                c[u] += du as f64;
                                c[v] += dv as f64;
                                let position = Vector3::new(c[0], c[1], c[2]) * h;
                                slot.1 = lattice.local(owner, &position);
                                corners.push(position);
                            }
                            let first = 4 * faces.len();
                            let top_face =
                                axis == 1 && side == 1 && 1000.0 * (j + 1) as f64 * h > TOP - 1.0;
                            let x_mm = 1000.0 * (i as f64 + 0.5) * h;
                            if top_face && x_mm < SLOT.0 {
                                left_top.extend(first..first + 4);
                            }
                            let high = 1000.0 * (j as f64 + 0.5) * h > TOP - 2.0 * 1000.0 * h;
                            if axis == 0 && high {
                                if side == 1 && x_mm < SLOT.0 {
                                    slot_left.extend(first..first + 4);
                                }
                                if side == 0 && x_mm > SLOT.1 {
                                    slot_right.extend(first..first + 4);
                                }
                            }
                            faces.push(quad);
                        }
                    }
                }
            }
        }
        let top = SPACING * BRICKS[1] as f64;
        let foot = (0..lattice.reference.len())
            .filter(|&n| lattice.reference[n].y < 1e-9)
            .collect();
        let mut pulled: Vec<usize> = lattice
            .copies
            .iter()
            .filter(|copy| copy.index[0] == BRICKS[0] - 1 && copy.index[1] == BRICKS[1] - 1)
            .flat_map(|copy| copy.nodes)
            .filter(|&n| (lattice.reference[n].y - top).abs() < 1e-9)
            .collect();
        pulled.sort_unstable();
        pulled.dedup();
        Ok(Self {
            lattice,
            solid,
            faces,
            edges,
            foot,
            pulled,
            left_top,
            slot_left,
            slot_right,
        })
    }

    /// Where each corner of the surface faces is when the nodes are at `x`.
    fn surface(&self, x: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
        self.faces
            .iter()
            .flat_map(|quad| {
                quad.iter().map(|(copy, local)| {
                    let nodes = self.lattice.copies[*copy].nodes;
                    trilinear_weights(local)
                        .iter()
                        .zip(nodes)
                        .map(|(w, n)| x[n] * *w)
                        .sum::<Vector3<f64>>()
                })
            })
            .collect()
    }

    fn mean_x(points: &[Vector3<f64>], chosen: &[usize]) -> f64 {
        chosen.iter().map(|&i| points[i].x).sum::<f64>() / chosen.len().max(1) as f64
    }
}

pub(crate) struct SplitBrickLab {
    panel: Panel,
    body: Body,
    x: Vec<Vector3<f64>>,
    /// Movement of the left prong's top against the pull, in millimetres,
    /// for each way of building the lattice: (without, with) duplication.
    curves: [Vec<[f64; 2]>; 2],
    /// Seconds the lab has run; the shape is a balance, so nothing changes with it.
    time: f64,
}

impl SplitBrickLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice(
                "copies",
                "Bricks that hold two pieces",
                &["one brick, shared", "one copy for each piece"],
                0,
            )
            .range(
                "pull",
                "Pull on the right prong's top",
                "mm",
                (0.0, 6.0, 0.5),
                4.0,
                true,
            );
        let body = Body::new(false)?;
        let x = body.lattice.reference.clone();
        let mut lab = Self {
            panel,
            body,
            x,
            curves: [Vec::new(), Vec::new()],
            time: 0.0,
        };
        lab.solve()?;
        Ok(lab)
    }

    fn duplicate(&self) -> bool {
        self.panel.get("copies") > 0.5
    }

    fn solve(&mut self) -> Result<(), LabError> {
        let duplicate = self.duplicate();
        self.body = Body::new(duplicate)?;
        let body = &self.body;
        let count = body.solid.node_count();
        let mut held: Vec<Held> = vec![[false; 3]; count];
        for &n in body.foot.iter().chain(&body.pulled) {
            held[n] = [true; 3];
        }
        let loads = vec![Vector3::zeros(); count];
        let pull = 0.001 * self.panel.get("pull");
        let reference = body.lattice.reference.clone();
        let mut x = reference.clone();
        let start = Body::mean_x(&body.surface(&x), &body.left_top);
        let mut curve = vec![[0.0, 0.0]];
        let options = newton_options(FORCE_TOLERANCE, 80);
        for part in 1..=PARTS {
            let reached = pull * part as f64 / PARTS as f64;
            for &n in &body.pulled {
                x[n] = reference[n] + Vector3::new(reached, 0.0, 0.0);
            }
            let report = equilibrium(&body.solid, &mut x, &held, &loads, &[0.0], &options)
                .map_err(model_error)?;
            if !report.converged {
                return Err(LabError::Model(format!(
                    "the search for the balanced shape stopped with {:.2e} N unbalanced",
                    report.residual
                )));
            }
            let moved = Body::mean_x(&body.surface(&x), &body.left_top) - start;
            curve.push([1000.0 * reached, 1000.0 * moved]);
        }
        self.x = x;
        self.curves[usize::from(duplicate)] = curve;
        Ok(())
    }

    fn left_moved(&self) -> f64 {
        let reference = self.body.surface(&self.body.lattice.reference);
        let now = self.body.surface(&self.x);
        Body::mean_x(&now, &self.body.left_top) - Body::mean_x(&reference, &self.body.left_top)
    }

    fn slot_width(&self) -> f64 {
        let now = self.body.surface(&self.x);
        Body::mean_x(&now, &self.body.slot_right) - Body::mean_x(&now, &self.body.slot_left)
    }
}

impl Lab for SplitBrickLab {
    fn describe(&self) -> Description {
        Description {
            name: "split-brick".into(),
            title: "Two pieces in one brick".into(),
            summary: "A U of soft tissue, its two prongs 4 mm apart, laid on bricks of 8 mm. \
                      The middle column of bricks holds the side of each prong and the slot \
                      between them. The foot is held, and the top of the right prong is \
                      pulled to the right; the left prong is free. Choose whether a brick \
                      that holds two pieces stays one brick, shared by both, or is given one \
                      copy, with its own corners, for each piece. The surface is drawn from \
                      sub-cubes of 2 mm carried by the bricks they lie in; the thin lines are \
                      the bricks' edges. Left out: the pieces are found from sample points \
                      2 mm apart, so a gap narrower than that is not seen, and nothing stops \
                      the two sides of the slot from passing through each other."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "follow",
                "How far the left prong's top follows the pull",
                "pull on the right prong (mm)",
                "left prong's top moved (mm)",
            )],
            sources: vec![
                source(
                    "teran2005",
                    "Coarse elements duplicated once for each connected piece of material in \
                     them, for the concavity between the two heads of the biceps (section VI).",
                ),
                source(
                    "nesme2009-composite",
                    "The same duplication on hexahedral grids, so that topologically distant \
                     parts are not mechanically connected (section 4.3).",
                ),
                source(
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle, 5.2 kPa (Table 1), rounded to \
                     5 kPa.",
                ),
            ],
            camera: Camera {
                target: [0.014, 0.038, 0.012],
                extent: [0.08, 0.12],
                azimuth: 18.0,
                elevation: 12.0,
            },
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.solve()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        // The shape was found when the settings were made; a failure now
        // would leave the last good shape on show.
        self.time = 0.0;
        let _ = self.solve();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let body = &self.body;
        let surface = body.surface(&self.x);
        let vertices: Vec<[f64; 3]> = surface.iter().map(point).collect();
        let triangles = (0..body.faces.len() as u32)
            .flat_map(|f| [[4 * f, 4 * f + 1, 4 * f + 2], [4 * f, 4 * f + 2, 4 * f + 3]])
            .collect();
        let mut scene = vec![Item::Mesh {
            vertices,
            triangles,
            role: Role::Muscle,
        }];
        scene.extend(body.edges.iter().map(|&[a, b]| Item::Line {
            points: vec![point(&self.x[a]), point(&self.x[b])],
            role: Role::Guide,
        }));
        let pull = self.panel.get("pull");
        let top = SPACING * BRICKS[1] as f64;
        let depth = SPACING * BRICKS[2] as f64;
        let pulled_at = Vector3::new(0.001 * (RIGHT + pull), top, depth);
        scene.push(arrow(
            point(&pulled_at),
            point(&(pulled_at + Vector3::new(0.012, 0.0, 0.0))),
            Role::Load,
            format!("pulled {pull:.1} mm"),
        ));
        scene.push(Item::Box {
            center: [0.012, -0.0015, 0.5 * depth],
            half_extents: [0.016, 0.0015, 0.5 * depth + 0.002],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            role: Role::Bone,
        });
        scene.push(ruler_mm(-0.004, 0.036, -0.012, depth, 0.002, 5));
        scene.push(upright_ruler_mm(-0.006, 0.0, top, depth, 0.004, 5));
        let moved = self.left_moved();
        let width = self.slot_width();
        scene.push(label(
            [-0.004, top + 0.014, depth],
            format!("left top moved {:.2} mm", 1000.0 * moved),
        ));
        scene.push(label(
            [0.012, top - 0.010, depth + 0.002],
            format!("slot {:.2} mm", 1000.0 * width),
        ));
        scene.push(label([0.03, -0.004, depth], "foot held"));
        let lattice = &body.lattice;
        Frame {
            time: self.time,
            readouts: vec![
                readout("Bricks that hold tissue", lattice.cube_count() as f64, ""),
                readout(
                    "Bricks whose tissue is in two pieces",
                    lattice.split_cube_count() as f64,
                    "",
                ),
                readout(
                    "Bricks solved for, copies included",
                    lattice.copies.len() as f64,
                    "",
                ),
                readout("Nodes", lattice.reference.len() as f64, ""),
                readout("Pull on the right prong's top", pull, "mm"),
                readout("Left prong's top moved", 1000.0 * moved, "mm"),
                readout("Width of the slot at the top", 1000.0 * width, "mm"),
            ],
            scene,
            plots: vec![PlotData {
                name: "follow".into(),
                series: vec![
                    model_series("one brick, shared", self.curves[0].clone()),
                    model_series("one copy for each piece", self.curves[1].clone()),
                ],
                cursor: Some([pull, 1000.0 * moved]),
            }],
            notice: String::new(),
        }
    }
}
