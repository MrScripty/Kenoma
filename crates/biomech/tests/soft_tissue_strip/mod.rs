//! A section through skin, fat and muscle on a rigid bone, built of the
//! solver's own soft-tissue parts (soft-tissue rounds ST2/ST3): the fat and
//! the muscle as layers of wedges ([`biomech::tissue::prism`]), the skin as
//! a tension-field membrane on the fat's outer face
//! ([`biomech::tissue::skin`]), and the fat's inner face held to the
//! muscle's outer face by a permanent interface
//! ([`biomech::tissue::interface`]).
//!
//! The section is a strip in x (across) and z (depth, outward), one cell
//! deep in y, with every node held in y: plane strain, as R25b's model of
//! the MULTIS probe (`tools/research/r25b/layer_indent_fe.py`). Each cell
//! of the strip's face is cut into four triangles about a centre node, so
//! that the mesh is symmetric about the cell's middle plane in y and the
//! two faces move alike. The bone is bonded at z = 0; the strip is held
//! in x at x = 0 (the symmetry plane under the probe's centre) and at its
//! far end.

#![allow(dead_code)]

use biomech::tissue::contact::ContactPoint;
use biomech::tissue::interface::{
    InterfaceLaw, InterfacePatch, InterfaceSettings, SharedInterface,
};
use biomech::tissue::mesh_contact::SamplePoint;
use biomech::tissue::newton::minimise;
use biomech::tissue::prism::{layer_between, PrismLayer, FAT_BULK_RATIO};
use biomech::tissue::skin::{SkinLaw, SkinSheet, SkinTriangle};
use biomech::tissue::solid::{Curvature, NewtonOptions, Solid};
use biomech::tissue::system::System;
use nalgebra::Vector3;

/// What the strip is made of; lengths in metres, moduli in pascals.
#[derive(Clone, Copy, Debug)]
pub struct StripSpec {
    pub muscle: f64,
    pub fat: f64,
    /// The skin's thickness as measured (built), metres.
    pub skin: f64,
    pub muscle_shear: f64,
    pub fat_shear: f64,
    pub skin_law: SkinLaw,
    /// The skin's fibres' angle to y (the limb's axis), radians.
    pub fibre_angle: f64,
    /// The skin's pre-stretch along and across its fibres.
    pub prestretch: (f64, f64),
    /// How the fat's inner face is held to the muscle.
    pub fat_on_muscle: InterfaceLaw,
    /// Half the probe's width (the strip's loaded length from x = 0).
    pub half_width: f64,
    /// Finest spacing across, near the probe.
    pub fine: f64,
    /// Wedges per metre through the muscle and through the fat.
    pub muscle_per_metre: f64,
    pub fat_per_metre: f64,
    /// The whole strip about x = 0 (for a load that is not symmetric),
    /// instead of its half from the symmetry plane.
    pub full_width: bool,
}

/// A built strip.
pub struct Strip {
    pub x: Vec<Vector3<f64>>,
    pub muscle: PrismLayer,
    pub fat: PrismLayer,
    pub skin: Option<SkinSheet>,
    pub interface: Option<SharedInterface>,
    pub held: Vec<[bool; 3]>,
    /// The nodes of the fat's outer face (where the skin lies), with x.
    pub top: Vec<(usize, f64)>,
    /// Nodes on the line x = 0, y = 0: the muscle's outer face, the fat's
    /// inner face and the fat's outer face.
    pub centre: (usize, usize, usize),
    /// The nodes on the line x = 0, y = 0 through the fat, from its inner
    /// face to its outer, with their built heights.
    pub fat_column: Vec<usize>,
    /// Strip depth in y.
    pub depth: f64,
    /// Whether the strip is whole about x = 0.
    pub full_width: bool,
    /// The built height of the fat's outer face.
    pub surface: f64,
}

/// Columns across: `fine` up to `a` + max(4 mm, 2 fine), then growing by
/// 1.2 to `width`, with the probe's edge on a node.
fn columns(a: f64, width: f64, fine: f64) -> Vec<f64> {
    let edge = (a + (4e-3_f64).max(2.0 * fine)).min(width);
    let mut xs = Vec::new();
    let mut x = 0.0;
    while x < edge - 1e-12 {
        xs.push(x);
        x += fine;
    }
    xs.push(edge);
    let mut h = fine;
    while *xs.last().unwrap_or(&width) < width - 1e-12 {
        h *= 1.2;
        let last = *xs.last().unwrap_or(&0.0);
        xs.push((last + h).min(width));
    }
    xs.push(a);
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|p, q| (*p - *q).abs() < 0.3 * fine);
    // Keep the probe's edge exactly.
    if let Some(near) = xs
        .iter_mut()
        .min_by(|p, q| (**p - a).abs().total_cmp(&(**q - a).abs()))
    {
        *near = a;
    }
    xs
}

impl Strip {
    pub fn build(spec: &StripSpec) -> Result<Self, String> {
        let total = spec.muscle + spec.fat + spec.skin;
        let width = (60e-3_f64).max(8.0 * spec.half_width + 4.0 * total);
        let half = columns(spec.half_width, width, spec.fine);
        let xs: Vec<f64> = if spec.full_width {
            half.iter()
                .rev()
                .filter(|x| **x > 0.0)
                .map(|x| -x)
                .chain(half.iter().copied())
                .collect()
        } else {
            half
        };
        let c0 = xs.iter().position(|x| x.abs() < 1e-15).unwrap_or(0);
        let depth = spec.fine;
        let nx = xs.len();
        // Per face: 2 nx edge nodes (y = 0 then y = depth) and nx − 1 centres.
        let per_face = 2 * nx + (nx - 1);
        let face_point = |z: f64| -> Vec<Vector3<f64>> {
            let mut points = Vec::with_capacity(per_face);
            for &x in &xs {
                points.push(Vector3::new(x, 0.0, z));
            }
            for &x in &xs {
                points.push(Vector3::new(x, depth, z));
            }
            for i in 0..nx - 1 {
                points.push(Vector3::new(0.5 * (xs[i] + xs[i + 1]), 0.5 * depth, z));
            }
            points
        };
        // Triangles of a face, by local index, anticlockwise seen from +z.
        let mut triangles = Vec::new();
        for i in 0..nx - 1 {
            let a = i;
            let b = i + 1;
            let c = nx + i + 1;
            let d = nx + i;
            let m = 2 * nx + i;
            triangles.extend([[a, b, m], [b, c, m], [c, d, m], [d, a, m]]);
        }
        let levels =
            |thickness: f64, per_metre: f64| ((thickness * per_metre).ceil() as usize).max(1);
        let n_muscle = levels(spec.muscle, spec.muscle_per_metre);
        let n_fat = levels(spec.fat, spec.fat_per_metre);

        let mut x: Vec<Vector3<f64>> = Vec::new();
        // Muscle: faces 0 (bone) and n_muscle (its outer face); the wedge
        // builder adds the faces between.
        let inner_m: Vec<usize> = (0..per_face).collect();
        x.extend(face_point(0.0));
        let outer_m: Vec<usize> = (per_face..2 * per_face).collect();
        x.extend(face_point(spec.muscle));
        let inner_x = face_point(0.0);
        let outer_x = face_point(spec.muscle);
        let first = x.len();
        let (muscle_wedges, extra) = layer_between(
            &triangles, &inner_m, &outer_m, &inner_x, &outer_x, n_muscle, first,
        );
        x.extend(extra);
        // Fat: its own inner face on the muscle's outer one.
        let bonded = matches!(spec.fat_on_muscle, InterfaceLaw::Bonded);
        let inner_f: Vec<usize> = if bonded {
            outer_m.clone()
        } else {
            let start = x.len();
            x.extend(face_point(spec.muscle));
            (start..start + per_face).collect()
        };
        let start = x.len();
        x.extend(face_point(spec.muscle + spec.fat));
        let outer_f: Vec<usize> = (start..start + per_face).collect();
        let first = x.len();
        let fat_first = first;
        let (fat_wedges, extra) = layer_between(
            &triangles,
            &inner_f,
            &outer_f,
            &face_point(spec.muscle),
            &face_point(spec.muscle + spec.fat),
            n_fat,
            first,
        );
        x.extend(extra);
        let muscle = PrismLayer::new(
            &x,
            muscle_wedges,
            spec.muscle_shear,
            spec.muscle_shear * FAT_BULK_RATIO,
        )
        .map_err(|(i, e)| format!("muscle wedge {i}: {e}"))?;
        let fat = PrismLayer::new(
            &x,
            fat_wedges,
            spec.fat_shear,
            spec.fat_shear * FAT_BULK_RATIO,
        )
        .map_err(|(i, e)| format!("fat wedge {i}: {e}"))?;
        let skin = (spec.skin > 0.0).then(|| {
            let fibre = Vector3::new(spec.fibre_angle.sin(), spec.fibre_angle.cos(), 0.0);
            let triangles = triangles
                .iter()
                .filter_map(|t| {
                    let nodes = t.map(|v| outer_f[v]);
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
        let interface = if bonded {
            None
        } else {
            // Each node stands for a third of its triangles' areas.
            let mut areas = vec![0.0; per_face];
            let face = face_point(spec.muscle);
            for t in &triangles {
                let area = 0.5
                    * (face[t[1]] - face[t[0]])
                        .cross(&(face[t[2]] - face[t[0]]))
                        .norm();
                for &v in t {
                    areas[v] += area / 3.0;
                }
            }
            let samples: Vec<SamplePoint> = inner_f
                .iter()
                .zip(&areas)
                .map(|(&n, &area)| SamplePoint {
                    nodes: vec![(n, 1.0)],
                    area,
                })
                .collect();
            let patch = InterfacePatch {
                vertices: outer_m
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
            // A penalty a thousand times the fat's stiffness over its
            // thickness: the normal gap under the probe stays microns.
            let stiffness = 1e3 * spec.fat_shear / spec.fat.max(1e-4);
            let mut interface = SharedInterface::pair(
                &samples,
                patch,
                &x,
                InterfaceSettings {
                    law: spec.fat_on_muscle,
                    stiffness,
                    reach: 1e-3,
                },
            )
            .map_err(|e| format!("{e}"))?;
            interface.renew(&x).map_err(|e| format!("{e}"))?;
            Some(interface)
        };
        let mut held = vec![[false, true, false]; x.len()];
        for &n in &inner_m {
            held[n] = [true; 3];
        }
        for (n, p) in x.iter().enumerate() {
            let symmetry = !spec.full_width && p.x.abs() < 1e-12;
            if symmetry || (p.x.abs() - width).abs() < 1e-12 {
                held[n][0] = true;
            }
        }
        let top = outer_f.iter().map(|&n| (n, x[n].x)).collect();
        let mut fat_column = vec![inner_f[c0]];
        for level in 1..n_fat {
            fat_column.push(fat_first + c0 * (n_fat - 1) + (level - 1));
        }
        fat_column.push(outer_f[c0]);
        Ok(Self {
            x,
            muscle,
            fat,
            skin,
            interface,
            held,
            top,
            centre: (outer_m[c0], inner_f[c0], outer_f[c0]),
            fat_column,
            depth,
            full_width: spec.full_width,
            surface: spec.muscle + spec.fat,
        })
    }

    /// The fat's, the muscle's and the whole section's thickness on the
    /// probe's centre line.
    pub fn thicknesses(&self) -> (f64, f64) {
        let (m, fi, fo) = self.centre;
        (self.x[fo].z - self.x[fi].z, self.x[m].z)
    }

    /// Solves with the probe's nodes (the outer face's nodes at x ≤ a)
    /// pushed down by `push` from their built place. Returns the probe's
    /// pressure (its force over its face, `a` times the strip's depth).
    pub fn press(&mut self, push: f64, a: f64, options: &NewtonOptions) -> Result<f64, String> {
        self.load(push, None, a, options)
    }

    /// As [`Self::press`], the nodes under the probe (a sheet that holds the
    /// skin) also moved by `slide` along x from their built place.
    pub fn load(
        &mut self,
        push: f64,
        slide: Option<f64>,
        a: f64,
        options: &NewtonOptions,
    ) -> Result<f64, String> {
        let probe: Vec<usize> = self
            .top
            .iter()
            .filter(|(_, x)| x.abs() <= a + 1e-12)
            .map(|&(n, _)| n)
            .collect();
        let mut held = self.held.clone();
        for &n in &probe {
            held[n][2] = true;
            if slide.is_some() {
                held[n][0] = true;
            }
        }
        let solid =
            Solid::new(self.x.clone(), Vec::new(), Vec::new()).map_err(|e| format!("{e}"))?;
        let probe_level = self.surface - push;
        // A first guess that keeps every wedge right side out: the change
        // of push spread down each column in proportion to height, fading
        // beyond the probe's edge over the section's thickness.
        let change = probe_level - probe.first().map_or(probe_level, |&n| self.x[n].z);
        if change != 0.0 {
            let surface = self.surface;
            for (n, p) in self.x.iter_mut().enumerate() {
                if self.held[n][2] {
                    continue;
                }
                let along = if p.x.abs() <= a {
                    1.0
                } else {
                    (-(p.x.abs() - a) / surface).exp()
                };
                p.z += change * (p.z / surface).clamp(0.0, 1.0) * along;
            }
        }
        for &n in &probe {
            self.x[n].z = probe_level;
        }
        if let Some(slide) = slide {
            let built: std::collections::HashMap<usize, f64> = self.top.iter().copied().collect();
            let change = probe
                .first()
                .map_or(0.0, |&n| built[&n] + slide - self.x[n].x);
            let surface = self.surface;
            for (n, p) in self.x.iter_mut().enumerate() {
                if held[n][0] {
                    continue;
                }
                let along = if p.x.abs() <= a {
                    1.0
                } else {
                    (-(p.x.abs() - a) / surface).exp()
                };
                p.x += change * (p.z / surface).clamp(0.0, 1.0) * along;
            }
            for &n in &probe {
                self.x[n].x = built[&n] + slide;
            }
        }
        let loads = vec![Vector3::zeros(); self.x.len()];
        // Solve, pair the sliding face again, and solve once more.
        for _ in 0..3 {
            let mut system = System::new();
            system.add_body(&solid, &[], None);
            let muscle = self.muscle.term(0);
            let fat = self.fat.term(0);
            system.add_term(&muscle);
            system.add_term(&fat);
            let skin_term = self.skin.as_ref().map(|s| s.term(0));
            if let Some(term) = &skin_term {
                system.add_term(term);
            }
            if let Some(interface) = &self.interface {
                system.add_term(interface);
            }
            let report = minimise(&system, &mut self.x, &held, &loads, options)
                .map_err(|e| format!("{e}"))?;
            if !report.converged {
                return Err(format!("no balance at push {push}: {report:?}"));
            }
            let Some(interface) = self.interface.as_mut() else {
                break;
            };
            let (changed, _) = interface.renew(&self.x).map_err(|e| format!("{e}"))?;
            if changed == 0 {
                break;
            }
        }
        // The probe's force: the energy's slope at its held nodes.
        let mut system = System::new();
        system.add_body(&solid, &[], None);
        let muscle = self.muscle.term(0);
        let fat = self.fat.term(0);
        system.add_term(&muscle);
        system.add_term(&fat);
        let skin_term = self.skin.as_ref().map(|s| s.term(0));
        if let Some(term) = &skin_term {
            system.add_term(term);
        }
        if let Some(interface) = &self.interface {
            system.add_term(interface);
        }
        let evaluation = system
            .evaluate(&self.x, None, Curvature::Exact)
            .map_err(|e| format!("{e}"))?;
        let force: f64 = probe.iter().map(|&n| -evaluation.gradient[n].z).sum();
        let width = if self.full_width { 2.0 * a } else { a };
        Ok(force / (width * self.depth))
    }
}

impl Strip {
    /// The displacement along x, from its built place, of the point at
    /// `depth` below the skin's outer surface on the line x = 0 in the fat,
    /// interpolated between the fat's nodes there (depth measured in the
    /// built shape; the skin's built thickness `skin` above the fat).
    pub fn slip_at_depth(&self, built: &[Vector3<f64>], depth: f64, skin: f64) -> Option<f64> {
        let target = self.surface + skin - depth;
        let column = &self.fat_column;
        for pair in column.windows(2) {
            let (lo, hi) = (built[pair[0]].z, built[pair[1]].z);
            if target >= lo - 1e-12 && target <= hi + 1e-12 {
                let t = if hi > lo {
                    (target - lo) / (hi - lo)
                } else {
                    0.0
                };
                let u = |n: usize| self.x[n].x - built[n].x;
                return Some(u(pair[0]) * (1.0 - t) + u(pair[1]) * t);
            }
        }
        None
    }
}
