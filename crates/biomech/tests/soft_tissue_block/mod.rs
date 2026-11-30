//! A block of skin, fat and muscle on a rigid, bonded bone, built of the
//! solver's own soft-tissue parts (soft-tissue round ST4; R47a section
//! 4.4, stage A): the fat and the muscle as layers of wedges
//! ([`biomech::tissue::prism`]), the skin as a pre-stretched tension-field
//! membrane on the fat's outer face ([`biomech::tissue::skin`]), and the
//! layers held to each other by permanent interfaces
//! ([`biomech::tissue::interface`]) where they slide.
//!
//! x runs across the limb, y along it, z outward from the bone. The probe's
//! face is `2a` across by `2b` along, centred on x = y = 0, with its long
//! axis along the limb (R25b: the image plane runs along the limb).
//!
//! **Sections.**
//! - [`Section::Full`]: the whole block. The skin's fibres lie at an angle
//!   to the limb, so the block has no mirror symmetry (a reflection turns
//!   the fibres the other way); only the full block is exact.
//! - [`Section::PlaneStrain`]: one cell deep in y, every node held in y,
//!   the whole width in x: the section of ST3's strip (R25b's plane-strain
//!   model of the probe), built with the same parts and the same mesh
//!   rules, so that the two differ only by the third dimension.
//!
//! **Fat.** One layer (ST3: its inner face sliding on the muscle by S T1),
//! or two (ST4, R47a 2.4): the superficial fat (SAT) bonded to the skin,
//! sliding by the membranous layer's law on the deep fat (DAT), which is
//! bonded to the muscle's fascia.
//!
//! Each cell of a face is cut into four triangles about a centre node (as
//! ST3's strip), so that the mesh is symmetric about each cell's middle.
//! Spacing is `fine` near the probe's edges and ends and grows by
//! [`GROWTH`] away from them, out to the block's edge; inside the probe's
//! face along the limb it may coarsen to `along`.

#![allow(dead_code)]

use biomech::tissue::contact::ContactPoint;
use biomech::tissue::fallback::{Continuation, FallbackOptions};
use biomech::tissue::interface::{
    InterfaceLaw, InterfacePatch, InterfaceSettings, SharedInterface,
};
use biomech::tissue::mesh_contact::SamplePoint;
use biomech::tissue::near_balance::NearBalanceOptions;
use biomech::tissue::newton::{
    minimise_with, Factorisation, LinearSolver, PathOptions, ShiftMetric,
};
use biomech::tissue::prism::{layer_between, PrismLayer, FAT_BULK_RATIO};
use biomech::tissue::skin::{SkinLaw, SkinSheet, SkinTriangle};
use biomech::tissue::solid::{Curvature, NewtonOptions, Solid};
use biomech::tissue::system::System;
use nalgebra::Vector3;

/// The growth of the spacing away from the probe.
pub const GROWTH: f64 = 1.3;

/// Which part of the block is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// The whole block.
    Full,
    /// One cell deep along the limb, held there.
    PlaneStrain,
}

/// How the skin's far edges are held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinEdges {
    /// Held at the block's edge, as every layer is (ST3).
    Held,
    /// Free to draw in, pulled outward by a dead load equal to the skin's
    /// pre-tension (R47a 4.4's second bracket).
    DeadLoad,
}

/// What the block is made of; lengths in metres, moduli in pascals.
#[derive(Clone, Copy, Debug)]
pub struct BlockSpec {
    pub muscle: f64,
    pub fat: f64,
    /// The skin's thickness as measured (built), metres; 0 for no skin.
    pub skin: f64,
    /// The superficial fat's share of the fat, when the fat is two layers.
    pub superficial_share: Option<f64>,
    pub muscle_shear: f64,
    /// The superficial (or only) fat's shear modulus.
    pub fat_shear: f64,
    /// The deep fat's shear modulus (two layers only).
    pub deep_fat_shear: f64,
    pub skin_law: SkinLaw,
    /// The skin's fibres' angle to y (the limb's axis), radians.
    pub fibre_angle: f64,
    /// The skin's pre-stretch along and across its fibres.
    pub prestretch: (f64, f64),
    /// How the (deep) fat's inner face is held to the muscle.
    pub fat_on_muscle: InterfaceLaw,
    /// How the superficial fat is held to the deep (two layers only).
    pub membranous: InterfaceLaw,
    /// Half the probe's width across the limb (x) and half its length
    /// along it (y).
    pub half_width: f64,
    pub half_length: f64,
    /// Finest spacing, near the probe's edges and ends.
    pub fine: f64,
    /// Spacing along the limb inside the probe's face, away from its ends.
    pub along: f64,
    /// Wedges per metre through the fat.
    pub fat_per_metre: f64,
    /// The muscle's top cell (at the fat) and the growth of its cells
    /// toward the bone.
    pub muscle_top_cell: f64,
    pub muscle_growth: f64,
    /// The block's half extent across, beyond the probe, in bulk
    /// thicknesses (and in multiples of the probe's half-width), and its
    /// half extent along beyond the probe's end in bulk thicknesses.
    pub across_extent: (f64, f64),
    pub along_extent: f64,
    pub section: Section,
    pub skin_edges: SkinEdges,
    /// Each cell cut into four triangles about a centre node (ST3's strip),
    /// or into two along diagonals alternating cell by cell.
    pub crossed: bool,
    /// The probe's edge radius, metres: 0 holds the face's nodes flat (a
    /// sharp-edged flat probe, ST3); above 0 the probe is a rigid, flat,
    /// frictionless body with rounded edges pressed on the skin by a penalty
    /// contact (R47a 4.4: about 1 mm, judged).
    pub edge_radius: f64,
}

/// Node positions along one axis, from 0 outward: `fine` within `band` of
/// `edge` on both sides, growing by [`GROWTH`] toward 0 up to `inside`
/// (never past it) and away from the edge out to `extent`.
fn axis(edge: f64, extent: f64, fine: f64, inside: f64) -> Vec<f64> {
    let band = (2e-3_f64).max(4.0 * fine);
    let mut points = vec![edge];
    // Inward from the edge.
    let mut p = edge;
    let mut h = fine;
    let mut walked = 0.0;
    while p > 1e-12 {
        if walked >= band - 1e-12 {
            h = (h * GROWTH).min(inside.max(fine));
        }
        let next = p - h;
        p = if next < 0.5 * h { 0.0 } else { next };
        walked += h;
        points.push(p);
    }
    // Outward from the edge.
    let mut p = edge;
    let mut h = fine;
    let mut walked = 0.0;
    while p < extent - 1e-12 {
        if walked >= band - 1e-12 {
            h *= GROWTH;
        }
        p = (p + h).min(extent);
        walked += h;
        points.push(p);
    }
    points.sort_by(f64::total_cmp);
    points.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    points
}

/// The whole axis about 0 from its half.
fn mirrored(half: &[f64]) -> Vec<f64> {
    half.iter()
        .rev()
        .filter(|v| **v > 0.0)
        .map(|v| -v)
        .chain(half.iter().copied())
        .collect()
}

/// One layer's faces: the node numbers of each face, from inner to outer.
struct Faces {
    ids: Vec<Vec<usize>>,
}

/// A built block.
pub struct Block {
    pub spec: BlockSpec,
    pub x: Vec<Vector3<f64>>,
    pub built: Vec<Vector3<f64>>,
    pub muscle: PrismLayer,
    /// The fat's layers: the only one, or the deep then the superficial.
    pub fat: Vec<PrismLayer>,
    pub skin: Option<SkinSheet>,
    pub interfaces: Vec<SharedInterface>,
    pub held: Vec<[bool; 3]>,
    /// Constant loads (the skin's dead load at its free edges).
    pub loads: Vec<Vector3<f64>>,
    /// The top face's nodes with their built (x, y).
    pub top: Vec<(usize, f64, f64)>,
    /// The area each top node stands for, square metres (same order).
    pub top_areas: Vec<f64>,
    /// On the line x = y = 0: the muscle's top node, the (deep) fat's
    /// bottom node, the superficial fat's bottom and the deep fat's top
    /// (two layers; otherwise both the fat's bottom), and the top node.
    pub centre: Centre,
    /// The fat's nodes on the line x = y = 0, from its inner face to its
    /// outer, by layer.
    pub fat_column: Vec<usize>,
    /// The built height of the top face.
    pub surface: f64,
    /// Nodes per face, faces, and the counts of wedges.
    pub per_face: usize,
    pub faces: usize,
    /// The direct solver's analysis, kept from one balance to the next.
    pub factorisation: Factorisation,
    /// The interfaces' pairings the kept analysis was made with: a pairing
    /// changed by a renewal or by a restore changes the stiffness's
    /// pattern, which the direct solver's reuse test does not always see
    /// (its block counts can stay the same), so the analysis is redone.
    pub analysed_with: Option<Vec<SharedInterface>>,
    /// Newton iterations and balances so far (the solver's cost by counts).
    pub iterations: usize,
    pub balances: usize,
}

/// Nodes on the probe's centre line.
#[derive(Clone, Copy, Debug)]
pub struct Centre {
    pub muscle_top: usize,
    pub fat_bottom: usize,
    pub deep_top: usize,
    pub superficial_bottom: usize,
    pub top: usize,
}

/// Thicknesses on the centre line, metres.
#[derive(Clone, Copy, Debug, Default)]
pub struct Column {
    pub muscle: f64,
    pub fat: f64,
    pub deep: f64,
    pub superficial: f64,
}

impl Block {
    pub fn build(spec: &BlockSpec) -> Result<Self, String> {
        let bulk = spec.muscle + spec.fat + spec.skin;
        let across = (spec.across_extent.1 * spec.half_width + spec.across_extent.0 * bulk)
            .max(spec.half_width + 4.0 * bulk.min(10e-3));
        let xs = mirrored(&axis(spec.half_width, across, spec.fine, spec.fine));
        let ys = match spec.section {
            Section::Full => mirrored(&axis(
                spec.half_length,
                spec.half_length + spec.along_extent * bulk,
                spec.fine,
                spec.along,
            )),
            Section::PlaneStrain => vec![0.0, spec.fine],
        };
        let (nx, ny) = (xs.len(), ys.len());
        let ix0 = xs.iter().position(|v| v.abs() < 1e-15).ok_or("no x = 0")?;
        let iy0 = ys.iter().position(|v| v.abs() < 1e-15).ok_or("no y = 0")?;
        let crossed = spec.crossed;
        let per_face = nx * ny + if crossed { (nx - 1) * (ny - 1) } else { 0 };
        let face_points = |z: f64| -> Vec<Vector3<f64>> {
            let mut points = Vec::with_capacity(per_face);
            for &y in &ys {
                for &x in &xs {
                    points.push(Vector3::new(x, y, z));
                }
            }
            if crossed {
                for j in 0..ny - 1 {
                    for i in 0..nx - 1 {
                        points.push(Vector3::new(
                            0.5 * (xs[i] + xs[i + 1]),
                            0.5 * (ys[j] + ys[j + 1]),
                            z,
                        ));
                    }
                }
            }
            points
        };
        let mut triangles = Vec::with_capacity(4 * (nx - 1) * (ny - 1));
        for j in 0..ny - 1 {
            for i in 0..nx - 1 {
                let a = j * nx + i;
                let b = a + 1;
                let c = a + nx + 1;
                let d = a + nx;
                if crossed {
                    let m = nx * ny + j * (nx - 1) + i;
                    triangles.extend([[a, b, m], [b, c, m], [c, d, m], [d, a, m]]);
                } else if (i + j) % 2 == 0 {
                    // Diagonals alternating cell by cell, so that the mesh
                    // leans neither way overall.
                    triangles.extend([[a, b, c], [a, c, d]]);
                } else {
                    triangles.extend([[a, b, d], [b, c, d]]);
                }
            }
        }
        let centre_vertex = iy0 * nx + ix0;

        // Face heights.
        let mut muscle_z = vec![spec.muscle];
        let mut h = spec.muscle_top_cell.min(spec.muscle);
        while *muscle_z.last().unwrap_or(&0.0) > 1e-12 {
            let last = *muscle_z.last().unwrap_or(&0.0);
            let next = last - h;
            muscle_z.push(if next < 0.5 * h { 0.0 } else { next });
            h *= spec.muscle_growth;
        }
        muscle_z.reverse();
        let uniform = |from: f64, thickness: f64| -> Vec<f64> {
            let n = ((thickness * spec.fat_per_metre).ceil() as usize).max(1);
            (0..=n)
                .map(|k| from + thickness * k as f64 / n as f64)
                .collect()
        };
        let (deep_z, superficial_z) = match spec.superficial_share {
            Some(share) => {
                let deep = spec.fat * (1.0 - share);
                (
                    uniform(spec.muscle, deep),
                    Some(uniform(spec.muscle + deep, spec.fat * share)),
                )
            }
            None => (uniform(spec.muscle, spec.fat), None),
        };

        let mut x: Vec<Vector3<f64>> = Vec::new();
        let new_face = |x: &mut Vec<Vector3<f64>>, z: f64| -> Vec<usize> {
            let start = x.len();
            x.extend(face_points(z));
            (start..start + per_face).collect()
        };
        let layer_faces =
            |x: &mut Vec<Vector3<f64>>, heights: &[f64], first: Option<Vec<usize>>| {
                let mut faces = Vec::new();
                for (k, &z) in heights.iter().enumerate() {
                    if k == 0 {
                        if let Some(ids) = &first {
                            faces.push(ids.clone());
                            continue;
                        }
                    }
                    faces.push(new_face(x, z));
                }
                Faces { ids: faces }
            };
        let muscle_faces = layer_faces(&mut x, &muscle_z, None);
        let muscle_top = muscle_faces.ids.last().cloned().unwrap_or_default();
        let deep_bonded = matches!(spec.fat_on_muscle, InterfaceLaw::Bonded);
        let deep_faces = layer_faces(&mut x, &deep_z, deep_bonded.then(|| muscle_top.clone()));
        let deep_top = deep_faces.ids.last().cloned().unwrap_or_default();
        let superficial_faces = superficial_z.as_ref().map(|heights| {
            let bonded = matches!(spec.membranous, InterfaceLaw::Bonded);
            layer_faces(&mut x, heights, bonded.then(|| deep_top.clone()))
        });
        let top = superficial_faces
            .as_ref()
            .and_then(|f| f.ids.last().cloned())
            .unwrap_or_else(|| deep_top.clone());

        let wedges_of = |faces: &Faces| -> Vec<[usize; 6]> {
            let mut wedges = Vec::new();
            for pair in faces.ids.windows(2) {
                let (w, extra) = layer_between(&triangles, &pair[0], &pair[1], &[], &[], 1, 0);
                debug_assert!(extra.is_empty());
                wedges.extend(w);
            }
            wedges
        };
        let layer = |faces: &Faces, shear: f64, name: &str| -> Result<PrismLayer, String> {
            PrismLayer::new(&x, wedges_of(faces), shear, shear * FAT_BULK_RATIO)
                .map_err(|(i, e)| format!("{name} wedge {i}: {e}"))
        };
        let muscle = layer(&muscle_faces, spec.muscle_shear, "muscle")?;
        let mut fat = Vec::new();
        match &superficial_faces {
            Some(sup) => {
                fat.push(layer(&deep_faces, spec.deep_fat_shear, "deep fat")?);
                fat.push(layer(sup, spec.fat_shear, "superficial fat")?);
            }
            None => fat.push(layer(&deep_faces, spec.fat_shear, "fat")?),
        }
        let skin = (spec.skin > 0.0).then(|| {
            let fibre = Vector3::new(spec.fibre_angle.sin(), spec.fibre_angle.cos(), 0.0);
            let triangles = triangles
                .iter()
                .filter_map(|t| {
                    let nodes = t.map(|v| top[v]);
                    SkinTriangle::new(
                        nodes.map(|n| x[n]),
                        nodes,
                        &fibre,
                        spec.prestretch,
                        spec.skin,
                    )
                })
                .collect();
            SkinSheet {
                law: spec.skin_law,
                triangles,
            }
        });

        // Interfaces: samples on the upper face's nodes, the patch the lower
        // face's triangles.
        let face = face_points(0.0);
        let mut areas = vec![0.0; per_face];
        for t in &triangles {
            let area = 0.5
                * (face[t[1]] - face[t[0]])
                    .cross(&(face[t[2]] - face[t[0]]))
                    .norm();
            for &v in t {
                areas[v] += area / 3.0;
            }
        }
        let interface = |upper: &[usize],
                         lower: &[usize],
                         law: InterfaceLaw,
                         stiffness: f64,
                         x: &[Vector3<f64>]| {
            let samples: Vec<SamplePoint> = upper
                .iter()
                .zip(&areas)
                .map(|(&n, &area)| SamplePoint {
                    nodes: vec![(n, 1.0)],
                    area,
                })
                .collect();
            let patch = InterfacePatch {
                vertices: lower
                    .iter()
                    .map(|&n| ContactPoint {
                        nodes: [n; 8],
                        weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                        area: 0.0,
                    })
                    .collect(),
                triangles: triangles.iter().map(|t| t.map(|v| v as u32)).collect(),
                closed: false,
            };
            let mut interface = SharedInterface::pair(
                &samples,
                patch,
                x,
                InterfaceSettings {
                    law,
                    stiffness,
                    reach: 1e-3,
                },
            )
            .map_err(|e| format!("{e}"))?;
            interface.renew(x).map_err(|e| format!("{e}"))?;
            Ok::<_, String>(interface)
        };
        let mut interfaces = Vec::new();
        // A penalty a thousand times the fat's stiffness over its
        // thickness: the normal gap under the probe stays microns (ST3).
        let penalty = 1e3 * spec.fat_shear / spec.fat.max(1e-4);
        if !deep_bonded {
            interfaces.push(interface(
                &deep_faces.ids[0],
                &muscle_top,
                spec.fat_on_muscle,
                penalty,
                &x,
            )?);
        }
        if let Some(sup) = &superficial_faces {
            if !matches!(spec.membranous, InterfaceLaw::Bonded) {
                interfaces.push(interface(
                    &sup.ids[0],
                    &deep_top,
                    spec.membranous,
                    penalty,
                    &x,
                )?);
            }
        }

        // Holds: the bone face whole; the block's edges in their normal;
        // plane strain in y throughout.
        let x_edge = xs.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let y_edge = ys.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let mut held = vec![[false; 3]; x.len()];
        for &n in &muscle_faces.ids[0] {
            held[n] = [true; 3];
        }
        for (n, p) in x.iter().enumerate() {
            if (p.x.abs() - x_edge).abs() < 1e-12 {
                held[n][0] = true;
            }
            if spec.section == Section::PlaneStrain || (p.y.abs() - y_edge).abs() < 1e-12 {
                held[n][1] = true;
            }
        }
        let mut loads = vec![Vector3::zeros(); x.len()];
        if spec.skin_edges == SkinEdges::DeadLoad {
            if let Some(sheet) = &skin {
                let solid =
                    Solid::new(x.clone(), Vec::new(), Vec::new()).map_err(|e| format!("{e}"))?;
                let mut system = System::new();
                system.add_body(&solid, &[], None);
                let term = sheet.term(0);
                system.add_term(&term);
                let evaluation = system
                    .evaluate(&x, None, Curvature::Exact)
                    .map_err(|e| format!("{e}"))?;
                for &n in &top {
                    let p = x[n];
                    let on_x = (p.x.abs() - x_edge).abs() < 1e-12;
                    let on_y = spec.section == Section::Full && (p.y.abs() - y_edge).abs() < 1e-12;
                    if on_x || on_y {
                        // Balance the skin's pull at its built shape.
                        let g = evaluation.gradient[n];
                        if on_x {
                            held[n][0] = false;
                            loads[n].x = g.x;
                        }
                        if on_y {
                            held[n][1] = false;
                            loads[n].y = g.y;
                        }
                        if spec.section == Section::Full {
                            if !on_x {
                                loads[n].x = g.x;
                            }
                            if !on_y {
                                loads[n].y = g.y;
                            }
                        }
                    }
                }
            }
        }
        let top_list = top.iter().map(|&n| (n, x[n].x, x[n].y)).collect();
        let superficial_bottom = superficial_faces
            .as_ref()
            .map_or(deep_faces.ids[0][centre_vertex], |f| {
                f.ids[0][centre_vertex]
            });
        let deep_top_node = deep_top[centre_vertex];
        let mut fat_column: Vec<usize> = deep_faces.ids.iter().map(|f| f[centre_vertex]).collect();
        if let Some(sup) = &superficial_faces {
            fat_column.extend(sup.ids.iter().map(|f| f[centre_vertex]));
            fat_column.dedup();
        }
        let faces = muscle_faces.ids.len()
            + deep_faces.ids.len()
            + superficial_faces.as_ref().map_or(0, |f| f.ids.len());
        let surface = spec.muscle + spec.fat;
        Ok(Self {
            spec: *spec,
            built: x.clone(),
            x,
            muscle,
            fat,
            skin,
            interfaces,
            held,
            loads,
            top: top_list,
            top_areas: areas.clone(),
            centre: Centre {
                muscle_top: muscle_top[centre_vertex],
                fat_bottom: deep_faces.ids[0][centre_vertex],
                deep_top: deep_top_node,
                superficial_bottom,
                top: top[centre_vertex],
            },
            fat_column,
            surface,
            per_face,
            faces,
            factorisation: Factorisation::default(),
            analysed_with: None,
            iterations: 0,
            balances: 0,
        })
    }

    /// Nodes in the block.
    pub fn node_count(&self) -> usize {
        self.x.len()
    }

    /// The layers' thicknesses on the centre line.
    pub fn column(&self) -> Column {
        let c = self.centre;
        let z = |n: usize| self.x[n].z;
        Column {
            muscle: z(c.muscle_top),
            fat: z(c.top) - z(c.fat_bottom),
            deep: z(c.deep_top) - z(c.fat_bottom),
            superficial: z(c.top) - z(c.superficial_bottom),
        }
    }

    /// The probe's nodes: the top face's within its face.
    pub fn probe_nodes(&self) -> Vec<usize> {
        let (a, b) = (self.spec.half_width, self.spec.half_length);
        self.top
            .iter()
            .filter(|(_, x, y)| {
                x.abs() <= a + 1e-12
                    && (self.spec.section == Section::PlaneStrain || y.abs() <= b + 1e-12)
            })
            .map(|&(n, _, _)| n)
            .collect()
    }

    /// The rounded probe's contact at face height `level`: the top nodes
    /// within reach of its face.
    pub fn contact(&self, level: f64) -> ProbeContact {
        let (a, b, r) = (
            self.spec.half_width,
            self.spec.half_length,
            self.spec.edge_radius,
        );
        let plane = self.spec.section == Section::PlaneStrain;
        let nodes = self
            .top
            .iter()
            .zip(&self.top_areas)
            .filter(|((_, x, y), _)| {
                x.abs() <= a + self.spec.fine && (plane || y.abs() <= b + self.spec.fine)
            })
            .map(|((n, _, _), area)| (*n, *area))
            .collect();
        ProbeContact {
            nodes,
            level,
            inner: (a - r, if plane { f64::INFINITY } else { b - r }),
            radius: r,
            // A thousand times the fat's stiffness over the finest spacing:
            // the skin enters the probe by microns.
            stiffness: 1e3 * self.spec.fat_shear.max(self.spec.muscle_shear) / self.spec.fine,
        }
    }

    /// The probe's face area (the whole probe's; a plane-strain section
    /// stands for its whole length).
    pub fn probe_area(&self) -> f64 {
        4.0 * self.spec.half_width * self.spec.half_length
    }

    /// Solves with the probe's nodes held at `push` below the built surface
    /// (frictionless: free in-plane), and, when `slide` is given, also held
    /// moved by it from their built place (stuck, as R25b's sheet or a
    /// tilted probe). Returns the probe's force (normal, and tangential
    /// along x and y), in newtons, of the whole probe.
    pub fn load(
        &mut self,
        push: f64,
        slide: Option<Vector3<f64>>,
        options: &NewtonOptions,
    ) -> Result<(f64, f64, f64), String> {
        let level = self.surface - push;
        let rounded = self.spec.edge_radius > 0.0 && slide.is_none();
        let probe = if rounded {
            Vec::new()
        } else {
            self.probe_nodes()
        };
        let contact = rounded.then(|| self.contact(level));
        let mut held = self.held.clone();
        for &n in &probe {
            held[n][2] = true;
            if slide.is_some() {
                held[n][0] = true;
                held[n][1] = true;
            }
        }
        for &n in &probe {
            self.x[n].z = level;
            if let Some(s) = slide {
                self.x[n].x = self.built[n].x + s.x;
                self.x[n].y = self.built[n].y + s.y;
            }
        }
        let solid =
            Solid::new(self.built.clone(), Vec::new(), Vec::new()).map_err(|e| format!("{e}"))?;
        // Solve, pair the sliding faces again where they moved off their
        // triangles, and solve once more (`ST4_SOLVES`, 2 by default; the
        // last balance is read with the pairing it was found with).
        let solves = std::env::var("ST4_SOLVES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2_usize)
            .max(1);
        for round in 0..solves {
            if self.analysed_with.as_ref() != Some(&self.interfaces) {
                self.factorisation = Factorisation::default();
                self.analysed_with = Some(self.interfaces.clone());
            }
            let report = {
                let terms = Terms::of(&self.muscle, &self.fat, self.skin.as_ref());
                let mut system = assemble(&solid, &terms, &self.interfaces);
                if let Some(c) = &contact {
                    system.add_term(c);
                }
                // A nested-dissection order suits the block's three
                // dimensions (round P3); the answer is the same to rounding.
                // `ST4_LINEAR=multigrid` solves each step by multigrid
                // conjugate gradients instead (round P4; inexact steps).
                let linear_solver = if std::env::var("ST4_LINEAR").as_deref() == Ok("multigrid") {
                    LinearSolver::Multigrid
                } else {
                    LinearSolver::Direct
                };
                // Options, each off unless asked: `ST4_ENERGY_STOP` (J)
                // stops a search when a Newton step promises less than that
                // (round P16, as the tissue arm's searches); `ST4_FALLBACK`
                // steps through indefinite stiffness by conjugate gradients
                // with a continuation shift (round P11, the arm's).
                let energy_stop: Option<f64> = std::env::var("ST4_ENERGY_STOP")
                    .ok()
                    .and_then(|v| v.parse().ok());
                let fallback = if std::env::var("ST4_FALLBACK").is_ok() {
                    FallbackOptions {
                        newton_cg: true,
                        continuation: Some(Continuation {
                            metric: ShiftMetric::Identity,
                            size: 100.0,
                        }),
                        ..FallbackOptions::default()
                    }
                } else {
                    FallbackOptions::default()
                };
                let path = PathOptions {
                    nested_dissection: true,
                    linear_solver,
                    near: NearBalanceOptions {
                        energy_stop,
                        ..NearBalanceOptions::default()
                    },
                    fallback,
                    ..PathOptions::default()
                };
                let started = std::time::Instant::now();
                let report = minimise_with(
                    &system,
                    &mut self.x,
                    &held,
                    &self.loads,
                    options,
                    &path,
                    &mut self.factorisation,
                )
                .map_err(|e| format!("{e}"))?;
                if std::env::var("ST4_VERBOSE").is_ok() {
                    eprintln!(
                        "  balance at push {:.3} mm: {} iterations, residual {:.1e} N, {:.1} s",
                        push * 1e3,
                        report.iterations,
                        report.residual,
                        started.elapsed().as_secs_f64()
                    );
                }
                self.iterations += report.iterations;
                self.balances += 1;
                report
            };
            if !report.converged {
                return Err(format!("no balance at push {push}: {report:?}"));
            }
            if round + 1 == solves {
                break;
            }
            let mut changed = 0;
            let positions = self.x.clone();
            for interface in &mut self.interfaces {
                changed += interface.renew(&positions).map_err(|e| format!("{e}"))?.0;
            }
            if changed == 0 {
                break;
            }
        }
        let terms = Terms::of(&self.muscle, &self.fat, self.skin.as_ref());
        let system = assemble(&solid, &terms, &self.interfaces);
        let evaluation = system
            .evaluate(&self.x, None, Curvature::Exact)
            .map_err(|e| format!("{e}"))?;
        let mut force = Vector3::zeros();
        for &n in &probe {
            force -= evaluation.gradient[n] - self.loads[n];
        }
        if let Some(c) = &contact {
            force += c.force(&self.x);
        }
        let scale = match self.spec.section {
            Section::Full => 1.0,
            // The section stands for the probe's whole length.
            Section::PlaneStrain => 2.0 * self.spec.half_length / self.spec.fine,
        };
        Ok((force.z * scale, force.x * scale, force.y * scale))
    }

    /// A first guess that keeps every wedge right side out (ST3's strip):
    /// a change of push `change` spread down each column in proportion to
    /// its built height, fading beyond the probe's edges over the block's
    /// thickness.
    pub fn spread(&mut self, change: f64) {
        let (a, b) = (self.spec.half_width, self.spec.half_length);
        let surface = self.surface;
        let plane = self.spec.section == Section::PlaneStrain;
        for (n, p) in self.x.iter_mut().enumerate() {
            if self.held[n][2] {
                continue;
            }
            let q = self.built[n];
            let beyond = |v: f64, edge: f64| (v.abs() - edge).max(0.0);
            let fade =
                (-(beyond(q.x, a) + if plane { 0.0 } else { beyond(q.y, b) }) / surface).exp();
            p.z -= change * (q.z / surface).clamp(0.0, 1.0) * fade;
        }
    }

    /// A first guess for the next balance: the free nodes moved on along
    /// their last step, scaled to the next push.
    pub fn predict(&mut self, last: &[Vector3<f64>], ratio: f64) {
        for (n, p) in self.x.iter_mut().enumerate() {
            let step = *p - last[n];
            for k in 0..3 {
                if !self.held[n][k] {
                    p[k] += step[k] * ratio;
                }
            }
        }
    }

    /// The displacement along x, from its built place, of the point at
    /// `depth` below the skin's outer surface on the centre line, in the
    /// fat (depth in the built shape; the skin's built thickness above the
    /// fat), interpolated between the fat's nodes there. Where the depth
    /// falls on the membranous layer, the superficial side's node is read
    /// (the side the column is walked from, top down).
    pub fn slip_at_depth(&self, depth: f64) -> Option<f64> {
        let target = self.surface + self.spec.skin - depth;
        let column: Vec<usize> = self.fat_column.iter().rev().copied().collect();
        for pair in column.windows(2) {
            let (hi, lo) = (self.built[pair[0]].z, self.built[pair[1]].z);
            if target <= hi + 1e-12 && target >= lo - 1e-12 {
                let t = if hi > lo {
                    (hi - target) / (hi - lo)
                } else {
                    0.0
                };
                let u = |n: usize| self.x[n].x - self.built[n].x;
                return Some(u(pair[0]) * (1.0 - t) + u(pair[1]) * t);
            }
        }
        None
    }

    /// The displacement along x of a node, from its built place.
    pub fn slip_of(&self, node: usize) -> f64 {
        self.x[node].x - self.built[node].x
    }

    /// Reference volume of the fat, cubic metres.
    pub fn fat_volume(&self) -> f64 {
        self.fat.iter().map(PrismLayer::volume).sum()
    }
}

/// A rigid, flat, frictionless probe with rounded edges, pressed on the
/// top face's nodes by a penalty: its solid is every point within `radius`
/// of the rectangle `|x| ≤ a − radius`, `|y| ≤ b − radius` (no limit in y
/// for a plane-strain section) at height `level + radius`, so that its face
/// lies at `level`, `2a` by `2b` across its rounded edges. A node at
/// distance `ρ` from the rectangle's nearest point stores
/// `½ k A min(0, ρ − radius)²`; the force is along the line to that point,
/// so the face carries no shear (gel).
pub struct ProbeContact {
    nodes: Vec<(usize, f64)>,
    level: f64,
    inner: (f64, f64),
    radius: f64,
    stiffness: f64,
}

impl ProbeContact {
    /// The gap (negative inside the probe) and the unit direction from the
    /// probe's inner rectangle to the point.
    fn gap(&self, p: &Vector3<f64>) -> (f64, Vector3<f64>) {
        let c = Vector3::new(
            p.x.clamp(-self.inner.0, self.inner.0),
            p.y.clamp(-self.inner.1, self.inner.1),
            self.level + self.radius,
        );
        let d = p - c;
        let rho = d.norm();
        let n = if rho > 1e-15 { d / rho } else { -Vector3::z() };
        (rho - self.radius, n)
    }

    /// The force the tissue puts on the probe (newtons).
    pub fn force(&self, x: &[Vector3<f64>]) -> Vector3<f64> {
        let mut f = Vector3::zeros();
        for &(node, area) in &self.nodes {
            let (g, n) = self.gap(&x[node]);
            if g < 0.0 {
                f += n * (self.stiffness * area * g);
            }
        }
        f
    }
}

impl biomech::tissue::system::EnergyTerm for ProbeContact {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut biomech::tissue::sparse::BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, biomech::tissue::solid::SolidError> {
        let mut energy = 0.0;
        for &(node, area) in &self.nodes {
            let (g, n) = self.gap(&x[node]);
            if g >= 0.0 {
                continue;
            }
            let k = self.stiffness * area;
            energy += 0.5 * k * g * g;
            gradient[node] += n * (k * g);
            if let Some(matrix) = stiffness.as_deref_mut() {
                // The normal part only (positive semi-definite; the
                // curvature of the rounded edge is left out).
                matrix.add(node, node, &(n * n.transpose() * k));
            }
        }
        Ok(energy)
    }
}

/// The block's terms, borrowed for one system.
struct Terms<'a> {
    muscle: biomech::tissue::prism::PrismTerm<'a>,
    fat: Vec<biomech::tissue::prism::PrismTerm<'a>>,
    skin: Option<biomech::tissue::skin::SkinTerm<'a>>,
}

impl<'a> Terms<'a> {
    fn of(muscle: &'a PrismLayer, fat: &'a [PrismLayer], skin: Option<&'a SkinSheet>) -> Self {
        Self {
            muscle: muscle.term(0),
            fat: fat.iter().map(|f| f.term(0)).collect(),
            skin: skin.map(|s| s.term(0)),
        }
    }
}

/// The block's system: its nodes, its layers and its interfaces.
fn assemble<'a>(
    solid: &'a Solid,
    terms: &'a Terms<'a>,
    interfaces: &'a [SharedInterface],
) -> System<'a> {
    let mut system = System::new();
    system.add_body(solid, &[], None);
    system.add_term(&terms.muscle);
    for term in &terms.fat {
        system.add_term(term);
    }
    if let Some(term) = &terms.skin {
        system.add_term(term);
    }
    for interface in interfaces {
        system.add_term(interface);
    }
    system
}

/// Each layer's compliance (thinning on the centre line over the probe's
/// pressure, regressed through zero from the preloaded state, mm/MPa), as
/// R25b read the trials (`indent_table.py`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Compliance {
    pub fat: f64,
    pub deep: f64,
    pub superficial: f64,
    pub muscle: f64,
    /// Fat and muscle together (T-F3's "bulk" without the skin).
    pub bulk: f64,
    /// Points regressed.
    pub points: usize,
    /// The push at the preload and at the peak, metres.
    pub preload_push: f64,
    pub peak_push: f64,
    /// The probe's side force over its normal force (above the preload) at
    /// the peak, when a side load is applied.
    pub side_ratio: f64,
}

/// How the probe is loaded.
#[derive(Clone, Copy, Debug)]
pub struct Loading {
    /// Force on the probe before the readings start, newtons (MULTIS's first
    /// analysed frame, R47a 4.2).
    pub preload: f64,
    /// Force above the preload at the peak, newtons.
    pub peak: f64,
    /// Steps from the preload to the peak.
    pub steps: usize,
    /// A side load across the limb, as a share of the normal force above
    /// the preload (the probe stuck to the skin and moved across), or none
    /// (frictionless gel).
    pub side: Option<f64>,
    /// Wall-clock budget, seconds.
    pub budget: f64,
}

/// Where the press has got to: the balance before the last step (for the
/// next step's first guess), the push and force now and before.
struct Path {
    before: Vec<Vector3<f64>>,
    push: f64,
    push_before: f64,
    force: f64,
    /// The probe's shift across the limb (side load only).
    shift: f64,
}

/// One balance at `push` from a first guess carried on along the last
/// step. With a side load (`share`), the probe, stuck to the skin, is also
/// moved across until its side force is `share` of its normal force above
/// `preload`. Returns the normal and the side force; on failure the block
/// is left as it was.
fn balance(
    block: &mut Block,
    path: &mut Path,
    push: f64,
    share: Option<f64>,
    preload: f64,
    options: &NewtonOptions,
) -> Result<(f64, f64), String> {
    let saved = (block.x.clone(), block.interfaces.clone());
    let span = path.push - path.push_before;
    if span > 0.0 {
        block.predict(&path.before, ((push - path.push) / span).clamp(0.0, 1.0));
    }
    let attempt = |block: &mut Block, shift: f64| {
        let slide = share.map(|_| Vector3::new(shift, 0.0, 0.0));
        block.load(push, slide, options)
    };
    let result = (|| {
        let first = match attempt(block, path.shift) {
            Ok(forces) => forces,
            Err(_) => {
                // Again from the last balance, with the column guess.
                (block.x, block.interfaces) = saved.clone();
                block.spread(push - path.push);
                attempt(block, path.shift)?
            }
        };
        let (mut normal, mut side, _) = first;
        if let Some(share) = share {
            // Secant on the shift for the side force.
            let mut shift = path.shift;
            let mut previous: Option<(f64, f64)> = None;
            for _ in 0..10 {
                let target = share * (normal - preload).max(0.0);
                if (side - target).abs() <= 0.02 * target.abs().max(1e-3) {
                    break;
                }
                let next = match previous {
                    Some((s0, f0)) if (side - f0).abs() > 1e-12 => {
                        shift + (target - side) * (shift - s0) / (side - f0)
                    }
                    _ => shift + 1e-5 * (target - side).signum(),
                };
                previous = Some((shift, side));
                shift = next;
                (normal, side, _) = attempt(block, shift)?;
            }
            path.shift = shift;
        }
        Ok::<_, String>((normal, side))
    })();
    match result {
        Ok(forces) => {
            path.before = saved.0;
            path.push_before = path.push;
            path.push = push;
            path.force = forces.0;
            Ok(forces)
        }
        Err(error) => {
            (block.x, block.interfaces) = saved;
            Err(error)
        }
    }
}

/// Presses `block`'s probe through `loading` and reads each layer's
/// compliance.
pub fn indent(
    block: &mut Block,
    loading: &Loading,
    options: &NewtonOptions,
) -> Result<Compliance, String> {
    let started = std::time::Instant::now();
    let over = || started.elapsed().as_secs_f64() > loading.budget;
    let area = block.probe_area();
    let mut path = Path {
        before: block.x.clone(),
        push: 0.0,
        push_before: 0.0,
        force: 0.0,
        shift: 0.0,
    };
    // A first small push gives the starting stiffness.
    let small = 0.02e-3;
    balance(block, &mut path, small, None, 0.0, options)?;
    let mut stiffness = (path.force / small).max(1e-6);
    // The preload, by secant on the push, never more than doubling it.
    for _ in 0..16 {
        if (path.force - loading.preload).abs() <= 0.01 * loading.preload {
            break;
        }
        if over() {
            return Err("over the budget before the preload".into());
        }
        let mut next = (path.push + (loading.preload - path.force) / stiffness)
            .clamp(0.5 * path.push, 2.0 * path.push);
        let (push0, force0) = (path.push, path.force);
        let mut tries = 0;
        while let Err(e) = balance(block, &mut path, next, None, 0.0, options) {
            tries += 1;
            if tries > 5 {
                return Err(format!("to the preload: {e}"));
            }
            next = 0.5 * (push0 + next);
        }
        stiffness = ((path.force - force0) / (path.push - push0))
            .abs()
            .max(1e-6);
    }
    let preload_push = path.push;
    let preload_force = path.force;
    let start = block.column();
    // Steps to the peak; a step that fails is taken again in halves.
    let target = preload_force + loading.peak;
    let mut points: Vec<(f64, Column)> = Vec::new();
    let mut step = (loading.peak / stiffness) / loading.steps as f64;
    let mut side_ratio = 0.0;
    let mut halvings = 0;
    while points.len() < 4 * loading.steps {
        if over() {
            return Err(format!("over the budget at {} points", points.len()));
        }
        let (push0, force0) = (path.push, path.force);
        let next = push0 + step;
        let forces = match balance(block, &mut path, next, loading.side, preload_force, options) {
            Ok(forces) => forces,
            Err(e) => {
                halvings += 1;
                if halvings > 5 {
                    return Err(e);
                }
                step *= 0.5;
                continue;
            }
        };
        if forces.0 > target {
            // Close on the peak and stop.
            let back = push0 + (next - push0) * (target - force0) / (forces.0 - force0);
            let forces = balance(block, &mut path, back, loading.side, preload_force, options)?;
            points.push(((forces.0 - preload_force) / area, block.column()));
            side_ratio = forces.1 / (forces.0 - preload_force).max(1e-12);
            break;
        }
        points.push(((forces.0 - preload_force) / area, block.column()));
        side_ratio = forces.1 / (forces.0 - preload_force).max(1e-12);
        stiffness = ((forces.0 - force0) / step).abs().max(1e-6);
        if points.len() >= loading.steps / 2 {
            // Aim the remaining steps at the peak.
            let remaining = loading.steps.saturating_sub(points.len()).max(1);
            step = ((target - forces.0) / stiffness / remaining as f64).max(0.25 * step);
        }
    }
    let through_zero = |read: &dyn Fn(&Column) -> f64| -> f64 {
        let (mut sxy, mut sxx) = (0.0, 0.0);
        for (p, c) in &points {
            let y = read(&start) - read(c);
            sxy += p * y;
            sxx += p * p;
        }
        // Metres per pascal into mm per MPa.
        sxy / sxx * 1e9
    };
    Ok(Compliance {
        fat: through_zero(&|c| c.fat),
        deep: through_zero(&|c| c.deep),
        superficial: through_zero(&|c| c.superficial),
        muscle: through_zero(&|c| c.muscle),
        bulk: through_zero(&|c| c.fat + c.muscle),
        points: points.len(),
        preload_push,
        peak_push: path.push,
        side_ratio,
    })
}
