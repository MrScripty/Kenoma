//! The load on each section of a bone in one state of a run.
//!
//! At a station the segment is cut in two. The distal part (the rest of the
//! segment's bones beyond the plane and every body further from the trunk)
//! is a free body. Newton–Euler for it, with d'Alembert's inertial force
//! `−m a` on each piece of mass, gives the force and moment the proximal
//! part must exert across the cut:
//!
//! ```text
//! F_cut = − Σ (F_muscle + m (g − a)),   M_cut = − Σ (p − c) × (F_muscle + m (g − a)),
//! ```
//!
//! summed over everything on the distal part. Muscle forces enter where the
//! muscle's path touches a bone: its fixed points and the tangent points of
//! the surfaces it wraps round ([`path_point_forces`]). A muscle with both
//! ends on the distal part pulls it equally both ways and drops out.
//!
//! The mass of each of the segment's own links is spread along a line
//! parallel to the segment's axis through the link's centre of mass, with a
//! density that changes linearly along the bone so that the mass and the
//! centre of mass are the link's exactly. That line has the wrong inertia:
//! a body's mass (bone and the soft tissue that turns with it) is not
//! spread evenly along the bone, nor gathered on one line. The difference
//! between the link's own second moment of mass and the line's is added as
//! a zero-mass set of points at each slice, in proportion to the slice's
//! mass ([`second_moment_set`]). Such a set has no weight and no net
//! inertial force; it adds only the couple `−(ΔI α + ω × ΔI ω)` that makes
//! the link's inertia exact, spread along the bone like its mass. Bodies
//! beyond the segment keep
//! their whole rotational inertia: each is replaced by six equal point
//! masses on its principal axes that have the same mass, centre of mass and
//! inertia (an *equimomental* set), whose inertial forces are then exactly
//! the body's.
//!
//! Accelerations come from the skeleton's kinematics alone, by central
//! differences along the motion: `a = J q̈ + q̇ᵀ (∂²p/∂q²) q̇`, the first term
//! from the positions at `q ± h q̈` and the second from those at `q ± h q̇`.

use nalgebra::{DVector, Matrix3, Vector3};

use super::beam::{
    deflection, deflection_with_twist, joined_station_strain, reference_point, station_strain,
    BeamSettings, Deflection,
};
use super::beam::{SectionLoad, StationStrain};
use super::section::SegmentGeometry;
use super::BoneError;
use crate::inertia::principal;
use crate::model::Model;
use crate::multibody::{Kinematics, Multibody};
use crate::path::{MusclePath, PathError};
use crate::wrap::{wrap, wrap_sequence};

/// A force applied at a point of a link; world frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointLoad {
    pub link: usize,
    pub point: Vector3<f64>,
    pub force: Vector3<f64>,
}

/// Where unit tension in `path` pulls on the skeleton: at every fixed point,
/// and at the two tangent points of every surface the path wraps round,
/// each pulled towards its neighbours along the path. Summed link by link
/// these are [`MusclePath::unit_tension_forces`] (without sheath friction).
pub fn path_point_forces(
    path: &MusclePath,
    kinematics: &Kinematics,
) -> Result<Vec<PointLoad>, PathError> {
    let points = path.points();
    let world: Vec<Vector3<f64>> = points
        .iter()
        .map(|point| kinematics.point(point.link, &point.location))
        .collect::<Result<_, _>>()?;
    let mut loads = Vec::new();
    let mut straight =
        |from: &Vector3<f64>, a: usize, to: &Vector3<f64>, b: usize| -> Result<(), PathError> {
            let span = to - from;
            let distance = span.norm();
            if distance <= f64::EPSILON {
                return Err(PathError::CoincidentPoints);
            }
            let towards = span / distance;
            loads.push(PointLoad {
                link: a,
                point: *from,
                force: towards,
            });
            loads.push(PointLoad {
                link: b,
                point: *to,
                force: -towards,
            });
            Ok(())
        };
    for index in 0..world.len().saturating_sub(1) {
        let (a, b) = (points[index].link, points[index + 1].link);
        let (from, to) = (world[index], world[index + 1]);
        let items: Vec<_> = path
            .wraps()
            .iter()
            .filter(|item| item.after_point == index)
            .collect();
        let wrapped: Vec<(usize, crate::wrap::Wrapped)> = match items.as_slice() {
            [] => Vec::new(),
            [item] => wrap(&from, &to, &MusclePath::world_obstacle(item, kinematics)?)?
                .map(|found| (item.link, found))
                .into_iter()
                .collect(),
            several => {
                let obstacles = several
                    .iter()
                    .map(|item| MusclePath::world_obstacle(item, kinematics))
                    .collect::<Result<Vec<_>, _>>()?;
                several
                    .iter()
                    .zip(wrap_sequence(&from, &to, &obstacles)?)
                    .filter_map(|(item, found)| found.map(|found| (item.link, found)))
                    .collect()
            }
        };
        let (mut at, mut link) = (from, a);
        for (surface_link, found) in wrapped {
            straight(&at, link, &found.first, surface_link)?;
            (at, link) = (found.second, surface_link);
        }
        straight(&at, link, &to, b)?;
    }
    // A cam's pull on the point after its spool, and its opposite on the
    // spool's link there (hand H2b).
    for cam in path.cams() {
        let pull = path.cam_pull(cam, kinematics)?;
        loads.push(PointLoad {
            link: pull.child,
            point: pull.point,
            force: pull.force,
        });
        loads.push(PointLoad {
            link: pull.parent,
            point: pull.point,
            force: -pull.force,
        });
    }
    // The parts in their shares.
    for part in path.parts() {
        for load in path_point_forces(&part.path, kinematics)? {
            loads.push(PointLoad {
                force: load.force * part.share,
                ..load
            });
        }
    }
    Ok(loads)
}

/// Where the muscles of `model` pull on the skeleton at tensions `tensions`
/// (newtons, one per muscle, in the model's order).
pub fn muscle_point_loads(
    model: &Model,
    kinematics: &Kinematics,
    tensions: &[f64],
) -> Result<Vec<PointLoad>, BoneError> {
    if tensions.len() != model.muscles().len() {
        return Err(BoneError::WrongLength {
            expected: model.muscles().len(),
            found: tensions.len(),
        });
    }
    let mut loads = Vec::new();
    for (muscle, &tension) in model.muscles().iter().zip(tensions) {
        if tension == 0.0 {
            continue;
        }
        for load in path_point_forces(&muscle.path, kinematics)? {
            loads.push(PointLoad {
                force: load.force * tension,
                ..load
            });
        }
    }
    Ok(loads)
}

/// Six equal point masses on the principal axes of a body, `± r_k` from its
/// centre of mass, with the body's mass, centre of mass and inertia: for
/// each axis `k`, `r_k² = 3 P_k / m`, with `P_k = tr(I)/2 − I_k` the second
/// moment of mass along that axis. In the body's frame.
pub fn equimomental(
    mass: f64,
    com: &Vector3<f64>,
    inertia_about_com: &Matrix3<f64>,
) -> Vec<(f64, Vector3<f64>)> {
    if mass <= 0.0 {
        return Vec::new();
    }
    let (moments, axes) = principal(inertia_about_com);
    let half_trace = 0.5 * moments.sum();
    let mut points = Vec::with_capacity(6);
    for k in 0..3 {
        let spread = (half_trace - moments[k]).max(0.0);
        let reach = (3.0 * spread / mass).sqrt();
        let axis = axes.column(k).into_owned();
        for sign in [1.0, -1.0] {
            points.push((mass / 6.0, com + axis * (reach * sign)));
        }
    }
    points
}

/// Points of zero total mass and zero first moment about `centre` whose
/// second moment of mass about it is `moment` (symmetric, any signs; in the
/// frame of `centre`), scaled so that each point's mass is `± share / 6` of
/// `mass` along a principal direction with a non-zero value. For each
/// principal value `λ_k` of `moment` with direction `e_k`: two points at
/// `centre ± r_k e_k`, each of mass `μ_k = sign(λ_k) share / 6`, with
/// `r_k² = 3 |λ_k| / mass` (so that `2 μ_k r_k² = share λ_k / mass`), and
/// one point of mass `−2 μ_k` at `centre`.
///
/// On a rigid link, gravity on the set is zero force and zero moment, and
/// its inertial force is zero; its inertial moment is that of a body of
/// inertia `share / mass · (tr(P) 1 − P)` with `P = moment`.
pub fn second_moment_set(
    mass: f64,
    share: f64,
    centre: &Vector3<f64>,
    moment: &Matrix3<f64>,
) -> Vec<(f64, Vector3<f64>)> {
    if mass <= 0.0 || share == 0.0 {
        return Vec::new();
    }
    let eigen = moment.symmetric_eigen();
    let mut points = Vec::with_capacity(7);
    let mut middle = 0.0;
    for k in 0..3 {
        let value = eigen.eigenvalues[k];
        if value == 0.0 {
            continue;
        }
        let reach = (3.0 * value.abs() / mass).sqrt();
        let piece = value.signum() * share / 6.0;
        let direction = eigen.eigenvectors.column(k).into_owned();
        for sign in [1.0, -1.0] {
            points.push((piece, centre + direction * (reach * sign)));
        }
        middle -= 2.0 * piece;
    }
    if !points.is_empty() {
        points.push((middle, *centre));
    }
    points
}

/// Second moment of mass `Σ m (p − c)(p − c)ᵀ` of a body with inertia
/// `inertia` about its centre: `tr(I)/2 · 1 − I`.
fn second_moment(inertia: &Matrix3<f64>) -> Matrix3<f64> {
    Matrix3::identity() * (0.5 * inertia.trace()) - inertia
}

/// Link poses at a state, and the accelerations of points fixed to links.
#[derive(Clone, Debug)]
pub struct Accelerations {
    base: Kinematics,
    /// Poses at `q ± h_v q̇` and `q ± h_a q̈`, with their steps; `None` where
    /// the speed or acceleration is zero.
    speed: Option<(Kinematics, Kinematics, f64)>,
    acceleration: Option<(Kinematics, Kinematics, f64)>,
}

/// Largest joint turn, radians, of the difference steps.
const DIFFERENCE_STEP: f64 = 1e-4;

impl Accelerations {
    pub fn new(
        skeleton: &Multibody,
        q: &DVector<f64>,
        qd: &DVector<f64>,
        qdd: &DVector<f64>,
    ) -> Result<Self, BoneError> {
        let base = skeleton.kinematics(q)?;
        let pair =
            |direction: &DVector<f64>| -> Result<Option<(Kinematics, Kinematics, f64)>, BoneError> {
                let size = direction.amax();
                if size == 0.0 {
                    return Ok(None);
                }
                let h = DIFFERENCE_STEP / size;
                Ok(Some((
                    skeleton.kinematics(&(q + direction * h))?,
                    skeleton.kinematics(&(q - direction * h))?,
                    h,
                )))
            };
        Ok(Self {
            speed: pair(qd)?,
            acceleration: pair(qdd)?,
            base,
        })
    }

    pub fn kinematics(&self) -> &Kinematics {
        &self.base
    }

    /// World acceleration of the point `local` of link `link`.
    pub fn of(&self, link: usize, local: &Vector3<f64>) -> Result<Vector3<f64>, BoneError> {
        let mut a = Vector3::zeros();
        if let Some((plus, minus, h)) = &self.acceleration {
            a += (plus.point(link, local)? - minus.point(link, local)?) / (2.0 * h);
        }
        if let Some((plus, minus, h)) = &self.speed {
            let middle = self.base.point(link, local)?;
            a += (plus.point(link, local)? - middle * 2.0 + minus.point(link, local)?) / (h * h);
        }
        Ok(a)
    }
}

/// Which links make up a segment and which lie beyond it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentLinks {
    /// The link carrying each member bone, in the members' order; the first
    /// is the segment's reference: its geometry is in that link's frame.
    pub members: Vec<usize>,
    /// Every link further from the trunk than the segment.
    pub distal: Vec<usize>,
}

/// A piece of mass fixed to a link.
#[derive(Clone, Copy, Debug, PartialEq)]
struct MassPoint {
    link: usize,
    local: Vector3<f64>,
    mass: f64,
    /// For a point of a [`second_moment_set`]: the place along the axis of
    /// its slice, so that a cut never divides the set.
    slice: Option<f64>,
}

/// A long bone (or bones side by side) whose section loads, strains and
/// deflection can be found in any state of the skeleton.
#[derive(Clone, Debug)]
pub struct BoneSegment {
    pub name: String,
    /// In the frame of the reference link (`links.members[0]`).
    pub geometry: SegmentGeometry,
    pub links: SegmentLinks,
    masses: Vec<MassPoint>,
    /// Pose of each member link in the reference link's frame, as built.
    relative: Vec<(Matrix3<f64>, Vector3<f64>)>,
}

/// One state of a segment.
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentState {
    /// At each station, in the segment's frame.
    pub loads: Vec<SectionLoad>,
    pub strains: Vec<StationStrain>,
    /// The force and moment across the proximal joint (the cut before the
    /// segment, moment about [`SegmentGeometry::origin`]), in the segment's
    /// frame: the joint's reaction, muscles excluded.
    pub joint: SectionLoad,
    /// At each station, the internal torque about the axis (as
    /// [`StationStrain::torque`]) split by what carries the loads beyond the
    /// cut onto the segment: one entry per member link, in the members'
    /// order, then one for the links beyond the segment. They sum to the
    /// station's torque. A frame of the members (`super::frame`) takes its
    /// torques from them (bone round 3).
    pub carried_torques: Vec<Vec<f64>>,
    /// Of the target point, in the segment's frame, if one was asked for.
    pub deflection: Option<Deflection>,
    /// The same displacement and rotation in the world frame.
    pub world_displacement: Vector3<f64>,
    pub world_rotation: Vector3<f64>,
}

fn pose(kinematics: &Kinematics, link: usize) -> Result<(Matrix3<f64>, Vector3<f64>), BoneError> {
    Ok((*kinematics.rotation(link)?, *kinematics.origin(link)?))
}

impl BoneSegment {
    /// A segment of `geometry` on `links`, with the mass of each member link
    /// spread along the bone in `slices` pieces, each carrying its share of
    /// the rest of the link's inertia. `kinematics` is a pose in
    /// which the geometry's frame is the reference link's frame and the
    /// members are in place (the reference pose).
    pub fn new(
        name: &str,
        geometry: SegmentGeometry,
        links: SegmentLinks,
        skeleton: &Multibody,
        kinematics: &Kinematics,
        slices: usize,
    ) -> Result<Self, BoneError> {
        let reference = *links.members.first().ok_or(BoneError::TooFew)?;
        if links.members.len() != geometry.spans.len() || slices == 0 {
            return Err(BoneError::WrongLength {
                expected: geometry.spans.len(),
                found: links.members.len(),
            });
        }
        let (r0, o0) = pose(kinematics, reference)?;
        let mut masses = Vec::new();
        let mut relative = Vec::new();
        for (&link, span) in links.members.iter().zip(&geometry.spans) {
            let (r, o) = pose(kinematics, link)?;
            relative.push((r0.transpose() * r, r0.transpose() * (o - o0)));
            let props = skeleton.mass_properties(link)?;
            if props.mass <= 0.0 {
                continue;
            }
            // Centre of mass in the segment's frame.
            let com = r0.transpose() * (o + r * props.com - o0);
            let along = (com - geometry.origin).dot(&geometry.axis);
            let length = span[1] - span[0];
            let middle = 0.5 * (span[0] + span[1]);
            let offset = along - middle;
            if offset.abs() > length / 6.0 {
                return Err(BoneError::MassOffCentre { link });
            }
            let mean = props.mass / length;
            let slope = 12.0 * props.mass * offset / length.powi(3);
            let piece = length / slices as f64;
            let mut line = Vec::with_capacity(slices);
            for k in 0..slices {
                let t = span[0] + (k as f64 + 0.5) * piece;
                let at = com + geometry.axis * (t - along);
                let world = o0 + r0 * at;
                line.push((t, (mean + slope * (t - middle)) * piece));
                masses.push(MassPoint {
                    link,
                    local: r.transpose() * (world - o),
                    mass: (mean + slope * (t - middle)) * piece,
                    slice: None,
                });
            }
            // What the line leaves out of the link's second moment of mass,
            // in the link's frame, shared among the slices by their mass.
            let axis = r.transpose() * r0 * geometry.axis;
            let spread: f64 = line.iter().map(|(t, m)| m * (t - along).powi(2)).sum();
            let missing =
                second_moment(&props.inertia_about_com) - axis * axis.transpose() * spread;
            for (k, &(t, m)) in line.iter().enumerate() {
                let centre = masses[masses.len() - slices + k].local;
                for (mass, local) in second_moment_set(props.mass, m, &centre, &missing) {
                    masses.push(MassPoint {
                        link,
                        local,
                        mass,
                        slice: Some(t),
                    });
                }
            }
        }
        for &link in &links.distal {
            let props = skeleton.mass_properties(link)?;
            for (mass, local) in equimomental(props.mass, &props.com, &props.inertia_about_com) {
                masses.push(MassPoint {
                    link,
                    local,
                    mass,
                    slice: None,
                });
            }
        }
        Ok(Self {
            name: name.into(),
            geometry,
            links,
            masses,
            relative,
        })
    }

    /// Total mass the segment and everything beyond it carry, kg.
    pub fn carried_mass(&self) -> f64 {
        self.masses
            .iter()
            .filter(|m| m.slice.is_none())
            .map(|m| m.mass)
            .sum()
    }

    /// Section loads, strains and the deflection of `target` (a link and a
    /// point in its frame) in the state of `motion`, with `loads` (muscle
    /// pulls; loads on links outside the segment and beyond it are ignored)
    /// and the skeleton's `gravity`.
    pub fn analyse(
        &self,
        motion: &Accelerations,
        gravity: &Vector3<f64>,
        loads: &[PointLoad],
        settings: &BeamSettings,
        target: Option<(usize, Vector3<f64>)>,
    ) -> Result<SegmentState, BoneError> {
        let kinematics = motion.kinematics();
        let reference = self.links.members[0];
        let (r0, o0) = pose(kinematics, reference)?;
        for (&link, (rotation, origin)) in self.links.members.iter().zip(&self.relative) {
            let (r, o) = pose(kinematics, link)?;
            let moved = (r0.transpose() * r - rotation).amax()
                + (r0.transpose() * (o - o0) - origin).amax();
            if moved > 1e-9 {
                return Err(BoneError::MembersMoved { by: moved });
            }
        }
        let geometry = &self.geometry;
        let to_segment = |p: &Vector3<f64>| r0.transpose() * (p - o0);
        // Every force on the segment and beyond, with its place along the
        // axis (infinite for links beyond the segment) and what carries it:
        // the member it is on, or `members.len()` for links beyond.
        let beyond = self.links.members.len();
        let mut items: Vec<(f64, Vector3<f64>, Vector3<f64>, usize)> = Vec::new();
        let place = |link: usize, world: &Vector3<f64>| -> Option<(f64, usize)> {
            if let Some(member) = self.links.members.iter().position(|&m| m == link) {
                Some((
                    (to_segment(world) - geometry.origin).dot(&geometry.axis),
                    member,
                ))
            } else if self.links.distal.contains(&link) {
                Some((f64::INFINITY, beyond))
            } else {
                None
            }
        };
        for mass in &self.masses {
            let world = kinematics.point(mass.link, &mass.local)?;
            let acceleration = motion.of(mass.link, &mass.local)?;
            if let Some((t, carrier)) = place(mass.link, &world) {
                items.push((
                    mass.slice.unwrap_or(t),
                    world,
                    (gravity - acceleration) * mass.mass,
                    carrier,
                ));
            }
        }
        for load in loads {
            if let Some((t, carrier)) = place(load.link, &load.point) {
                items.push((t, load.point, load.force, carrier));
            }
        }
        items.sort_by(|a, b| b.0.total_cmp(&a.0));
        // Sums from the far end: force, and moment about the world origin;
        // and the moment of each carrier's share.
        let section_load = |cut: f64, about: &Vector3<f64>| {
            let world_about = o0 + r0 * about;
            let (mut force, mut moment) = (Vector3::zeros(), Vector3::zeros());
            let mut shares = vec![Vector3::zeros(); beyond + 1];
            for (t, point, f, carrier) in &items {
                if *t <= cut {
                    break;
                }
                force += f;
                let turn = (point - world_about).cross(f);
                moment += turn;
                shares[*carrier] += turn;
            }
            (
                SectionLoad {
                    force: -(r0.transpose() * force),
                    moment: -(r0.transpose() * moment),
                },
                shares
                    .iter()
                    .map(|share| (r0.transpose() * share).dot(&geometry.axis))
                    .collect::<Vec<f64>>(),
            )
        };
        let mut section_loads = Vec::with_capacity(geometry.stations.len());
        let mut strains = Vec::with_capacity(geometry.stations.len());
        let mut carried_torques = Vec::with_capacity(geometry.stations.len());
        for station in &geometry.stations {
            let about = reference_point(station).ok_or(BoneError::Singular)?;
            let (load, torques) = section_load(station.position, &about);
            strains.push(station_strain(geometry, station, &load, settings)?);
            section_loads.push(load);
            carried_torques.push(torques);
        }
        let (joint, _) = section_load(f64::NEG_INFINITY, &geometry.origin);
        let (deflection, world_displacement, world_rotation) = match target {
            Some((link, local)) => {
                let point = to_segment(&kinematics.point(link, &local)?);
                let found = deflection(geometry, &strains, &point)?;
                (Some(found), r0 * found.displacement, r0 * found.rotation)
            }
            None => (None, Vector3::zeros(), Vector3::zeros()),
        };
        Ok(SegmentState {
            loads: section_loads,
            strains,
            joint,
            carried_torques,
            deflection,
            world_displacement,
            world_rotation,
        })
    }

    /// Recomputes `state`'s strains with the members joined as a frame
    /// (`super::frame`, bone round 4): at each station, each member's own
    /// load `own[station][member]` takes the place of its share of the
    /// torque ([`joined_station_strain`]). The section loads and the shared
    /// bending are as [`Self::analyse`] gave them.
    pub fn strain_as_joined(
        &self,
        state: &mut SegmentState,
        own: &[Vec<Option<SectionLoad>>],
        settings: &BeamSettings,
    ) -> Result<(), BoneError> {
        let stations = &self.geometry.stations;
        if own.len() != stations.len() || state.loads.len() != stations.len() {
            return Err(BoneError::WrongLength {
                expected: stations.len(),
                found: own.len().min(state.loads.len()),
            });
        }
        state.strains = stations
            .iter()
            .zip(&state.loads)
            .zip(own)
            .map(|((station, load), own)| {
                joined_station_strain(&self.geometry, station, load, own, settings)
            })
            .collect::<Result<_, _>>()?;
        Ok(())
    }

    /// Recomputes `state`'s deflection of `target` (as [`Self::analyse`]
    /// gave it, in the state of `motion`) with the twist about the axis at
    /// each station taken from `twist` (rad) in place of the parallel
    /// tubes' ([`deflection_with_twist`]).
    pub fn redeflect(
        &self,
        motion: &Accelerations,
        state: &mut SegmentState,
        target: (usize, Vector3<f64>),
        twist: &[f64],
    ) -> Result<(), BoneError> {
        let kinematics = motion.kinematics();
        let (r0, o0) = pose(kinematics, self.links.members[0])?;
        let point = r0.transpose() * (kinematics.point(target.0, &target.1)? - o0);
        let found = deflection_with_twist(&self.geometry, &state.strains, &point, Some(twist))?;
        state.deflection = Some(found);
        state.world_displacement = r0 * found.displacement;
        state.world_rotation = r0 * found.rotation;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inertia::solid_box;

    #[test]
    fn an_equimomental_set_has_the_bodys_mass_centre_and_inertia() {
        let rotation =
            crate::spatial::rotation_about(&Vector3::new(1.0, 2.0, 3.0).normalize(), 0.7);
        let inertia =
            rotation * solid_box(2.5, &Vector3::new(0.1, 0.3, 0.05)) * rotation.transpose();
        let centre = Vector3::new(0.1, -0.2, 0.3);
        let points = equimomental(2.5, &centre, &inertia);
        let mass: f64 = points.iter().map(|p| p.0).sum();
        let com = points.iter().map(|p| p.1 * p.0).sum::<Vector3<f64>>() / mass;
        let found: Matrix3<f64> = points
            .iter()
            .map(|(m, p)| {
                let r = p - com;
                (Matrix3::identity() * r.norm_squared() - r * r.transpose()) * *m
            })
            .sum();
        assert!((mass - 2.5).abs() < 1e-12);
        assert!((com - centre).amax() < 1e-12);
        assert!((found - inertia).amax() < 1e-12);
    }

    #[test]
    fn a_second_moment_set_has_no_mass_and_the_asked_second_moment() {
        // An indefinite second moment, as when a line spreads a body's mass
        // further along the bone than the body does.
        let rotation =
            crate::spatial::rotation_about(&Vector3::new(-2.0, 1.0, 0.5).normalize(), 1.1);
        let wanted = rotation
            * Matrix3::from_diagonal(&Vector3::new(4e-3, -6e-3, 1e-3))
            * rotation.transpose();
        let centre = Vector3::new(0.02, 0.1, -0.05);
        let (body, share) = (1.8, 0.03);
        let points = second_moment_set(body, share, &centre, &wanted);
        let mass: f64 = points.iter().map(|p| p.0).sum();
        let first: Vector3<f64> = points.iter().map(|(m, p)| (p - centre) * *m).sum();
        let found: Matrix3<f64> = points
            .iter()
            .map(|(m, p)| (p - centre) * (p - centre).transpose() * *m)
            .sum();
        assert!(mass.abs() < 1e-15);
        assert!(first.amax() < 1e-15);
        assert!((found - wanted * (share / body)).amax() < 1e-15);
        for (m, _) in &points[..6] {
            assert!((m.abs() - share / 6.0).abs() < 1e-15);
        }
    }
}
