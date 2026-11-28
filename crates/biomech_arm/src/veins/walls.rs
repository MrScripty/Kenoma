//! Vessels round 4: the deep veins read from their channels' walls
//! (`docs/plans/accurate-arm-baseline/reports/neurovascular-volume.md`;
//! the design is vessels round 3's section 4).
//!
//! On the labelled volume's bodies (`surfaces=volume`), the six venae
//! comitantes have channels of their own (`vein_channel`: each station's
//! radius and the bundles' 0.5 mm sheath of loose tissue), and the faces of
//! the bodies round each channel are listed by vein station in the tissue
//! definition ([`ChannelWallDefinition`], `tissue-volume.json`).
//!
//! **The wall's normal pressure on the vein.** A channel's wall is a free
//! surface of its body: it carries no load until it closes on what fills
//! the channel. So a station reads the pressure with which its walls hold
//! the vein, as a contact does:
//!
//! - the channel's **room** now: its built area, `π (r + sheath)²`, plus
//!   the area its walls have moved out by since the reference shape (minus
//!   each face's movement along its normal then, times its area then,
//!   over the station's length: [`WallReader::area_changes`]). The
//!   reference is the bodies' built shape unless [`WallReader::settle`]
//!   takes the resting balance instead, which the measurements do: the
//!   first balance moves walls that border one side of a channel by
//!   millimetres, and such a wall cannot tell a squeeze from the body's
//!   own shift. In a motion the same holds for a body carried by the
//!   forearm, so the reading is validated in static states only; the
//!   rest of the channel's round, where no body borders it (filler, fat,
//!   septum, bone), is taken as still (judgement; the share of the round
//!   the bodies make is printed by the measurement);
//! - the vein's **free lumen**: its tube law at its venous pressure with
//!   only the interstitial pressure outside;
//! - while the room is at least the free lumen the walls do not touch the
//!   vein (the sheath's loose tissue gives way, R14f row 9: it loses half
//!   its area at about 1 kPa), and the vein reads the interstitial
//!   pressure; once the walls close the room below it, they hold the vein
//!   at the room's area, with the pressure
//!   `biomech::vessel::channel::holding_pressure` gives (the venous
//!   pressure less the tube law's transmural pressure at that share).
//!
//! **Why not the stress at the wall.** Vessels round 3 read the recovered
//! mean stress near the veins: −2,300 to +240 mmHg at rest. The normal
//! traction recovered at the walls themselves, `−n·σ·n` from the lattice's
//! nodal Cauchy stress, is still −580 to +400 mmHg on single faces at rest
//! on the 8 mm lattice, where it must be nil (a free surface): the
//! recovery's error at a surface that cuts its cubes, not a pressure. It is
//! kept as a diagnostic ([`WallStation::traction`]).
//!
//! A station without a wall (where no body of the model borders the vein:
//! most of the forearm, whose muscles are line muscles) reads the
//! interstitial pressure, as before.

use nalgebra::{Matrix3, Vector3};

use biomech::tissue::stress::{self, Recovery};
use biomech::vessel::channel::holding_pressure;
use biomech::vessel::tube_law::VenousTubeLaw;

use super::{Reading, StationReadings, VeinBinding, VeinError, VeinSet};
use crate::tissue_arm::TissueArm;
use crate::tissue_definition::ChannelWallDefinition;

/// What one station's wall gave in one shape.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WallStation {
    /// The pressure the walls hold the vein with, Pa: the interstitial
    /// pressure while the channel has room for the free lumen.
    pub pressure: f64,
    /// The channel's room now and the vein's free lumen, m².
    pub room: f64,
    pub free: f64,
    /// Diagnostic: the area-weighted mean normal traction recovered at the
    /// wall's faces, Pa (positive pressing on the channel), and the least
    /// and greatest of the faces'.
    pub traction: f64,
    pub lowest: f64,
    pub highest: f64,
    /// The wall's area now, m².
    pub area: f64,
}

/// The veins' stations read from their walls in one shape: positions and
/// outside pressures (as [`VeinBinding::read`] gives them), and each
/// station's wall (`None` for a station without one).
#[derive(Clone, Debug)]
pub struct WallReading {
    pub stations: StationReadings,
    pub walls: Vec<Vec<Option<WallStation>>>,
}

impl VeinBinding {
    /// Binds the stations of `veins` to the channel walls `walls` (from the
    /// tissue definition `arm` was built from), in the bodies' built shape;
    /// a station without a wall reads the interstitial pressure. A wall on a
    /// body `arm` does not have (one left out of the run) is skipped.
    pub fn from_walls(
        veins: &VeinSet,
        arm: &TissueArm,
        walls: &[ChannelWallDefinition],
    ) -> Result<Self, VeinError> {
        let mut readings: Vec<Vec<Reading>> = veins
            .veins
            .iter()
            .map(|v| vec![Reading::Free; v.positions.len()])
            .collect();
        for wall in walls {
            let vein = veins
                .veins
                .iter()
                .position(|v| v.file == wall.vein)
                .ok_or_else(|| VeinError::Missing(wall.vein.clone()))?;
            let Some(body) = arm.bodies.iter().position(|b| b.name == wall.muscle) else {
                continue;
            };
            let count = arm
                .tissue
                .body(body)
                .and_then(|b| b.touch.as_ref())
                .map_or(0, |t| t.triangles.len());
            if let Some(&t) = wall.triangles.iter().find(|&&t| t as usize >= count) {
                return Err(VeinError::Wall(format!(
                    "{}'s wall at station {} of {} names triangle {t} of {count}",
                    wall.muscle, wall.station, wall.vein
                )));
            }
            let slot = readings[vein].get_mut(wall.station).ok_or_else(|| {
                VeinError::Wall(format!("{} has no station {}", wall.vein, wall.station))
            })?;
            let faces = wall.triangles.iter().map(|&t| (body, t as usize));
            match slot {
                Reading::Walls { faces: list, .. } => list.extend(faces),
                _ => {
                    *slot = Reading::Walls {
                        faces: faces.collect(),
                        start: Vector3::zeros(),
                    }
                }
            }
        }
        let surfaces: Vec<Vec<Vector3<f64>>> = (0..arm.bodies.len())
            .map(|b| arm.tissue.surface_positions(b))
            .collect();
        for reading in readings.iter_mut().flatten() {
            if let Reading::Walls { faces, start } = reading {
                *start = mean_centre(arm, &surfaces, faces);
            }
        }
        Ok(Self { readings })
    }
}

/// The pressure (Pa) with which a channel's walls hold a vein of reference
/// area `reference` (m²) at venous pressure `venous` (Pa) when the channel
/// has `room` (m²): the interstitial pressure while the room is at least the
/// vein's free lumen (its tube law with the interstitial pressure outside),
/// else the pressure that holds the vein at the room's share of its
/// reference area (`holding_pressure`: the venous pressure less the tube
/// law's transmural pressure there). Once the room is below a tenth of the
/// vein's zero-pressure lumen, vessels round 3's reading of "fully
/// compressed" (`thalhammer2007`), the vein is shut and the pressure is
/// held there: the walls then meet each other, which is contact, not the
/// vein (judgement).
pub fn held_pressure(law: &VenousTubeLaw, venous: f64, reference: f64, room: f64) -> f64 {
    let free = reference * law.area_ratio(venous - super::INTERSTITIAL);
    if room >= free {
        return super::INTERSTITIAL;
    }
    let shut = 0.1 * law.area(0.0) / law.area(law.reference_pressure);
    let share = (room / reference).max(shut);
    holding_pressure(law, venous, share)
        .unwrap_or(super::INTERSTITIAL)
        .max(super::INTERSTITIAL)
}

/// The corners of face `triangle` of body `body`, as indices of its surface
/// points.
fn corners(arm: &TissueArm, body: usize, triangle: usize) -> Option<[usize; 3]> {
    let touch = arm.tissue.body(body)?.touch.as_ref()?;
    touch
        .triangles
        .get(triangle)
        .map(|t| t.map(|v| v as usize))
}

fn mean_centre(
    arm: &TissueArm,
    surfaces: &[Vec<Vector3<f64>>],
    faces: &[(usize, usize)],
) -> Vector3<f64> {
    let mut sum = Vector3::zeros();
    let mut n = 0.0;
    for &(body, triangle) in faces {
        if let Some(c) = corners(arm, body, triangle) {
            sum += (surfaces[body][c[0]] + surfaces[body][c[1]] + surfaces[body][c[2]]) / 3.0;
            n += 1.0;
        }
    }
    if n > 0.0 {
        sum / n
    } else {
        sum
    }
}

/// Reads the veins' walls.
pub struct WallReader {
    /// The stress recovery of each body that has a wall.
    recoveries: Vec<Option<Recovery>>,
    /// Every body's surface points in the shape the bodies were built in.
    built: Vec<Vec<Vector3<f64>>>,
}

impl WallReader {
    /// The reader of the walls `binding` holds, made on `arm` in the shape
    /// its bodies were built in (before the first solve), which is the
    /// channels' built shape.
    pub fn new(arm: &TissueArm, binding: &VeinBinding) -> Result<Self, VeinError> {
        let mut wanted = vec![false; arm.bodies.len()];
        for reading in binding.readings.iter().flatten() {
            if let Reading::Walls { faces, .. } = reading {
                for &(body, _) in faces {
                    wanted[body] = true;
                }
            }
        }
        let recoveries = wanted
            .iter()
            .enumerate()
            .map(|(b, &want)| -> Result<Option<Recovery>, VeinError> {
                if !want {
                    return Ok(None);
                }
                let body = arm.tissue.body(b).ok_or(VeinError::NoLattice(b))?;
                Ok(Some(
                    Recovery::new(&body.solid).map_err(|e| VeinError::Wall(e.to_string()))?,
                ))
            })
            .collect::<Result<_, _>>()?;
        let built = (0..arm.bodies.len())
            .map(|b| arm.tissue.surface_positions(b))
            .collect();
        Ok(Self { recoveries, built })
    }

    /// Takes the arm's present shape as the channels' measured one: the
    /// resting balanced shape, where the veins have their measured size
    /// (the atlas's built shape is not a balance: the first balance moves
    /// the walls by millimetres; judgement, see the report). Returns each
    /// station's room in the present shape as a share of its built room
    /// (1 where a station has no wall), before it is reset.
    pub fn settle(
        &mut self,
        veins: &VeinSet,
        binding: &VeinBinding,
        arm: &TissueArm,
    ) -> Result<Vec<Vec<f64>>, VeinError> {
        let changes = Self::area_changes(veins, binding, arm, &self.built)?;
        let shares = veins
            .veins
            .iter()
            .zip(&changes)
            .map(|(vein, changes)| {
                vein.radii
                    .iter()
                    .zip(changes)
                    .map(|(r, change)| {
                        let reach = r + super::SHEATH;
                        let built = std::f64::consts::PI * reach * reach;
                        (built + change) / built
                    })
                    .collect()
            })
            .collect();
        self.built = (0..arm.bodies.len())
            .map(|b| arm.tissue.surface_positions(b))
            .collect();
        Ok(shares)
    }

    /// Every station's position and outside pressure in the arm's present
    /// shape, the bodies at `activations` (one per body, as the solve took
    /// them): a station with a wall reads the pressure its walls hold the
    /// vein with (the module description), carried by its walls' mean
    /// movement; the others the interstitial pressure where they are (a
    /// station bound by vessels round 3's rule, inside a body or to its
    /// surface points, is an error here). The venous pressure is the
    /// set's posture's at each station's height now.
    pub fn read(
        &self,
        veins: &VeinSet,
        binding: &VeinBinding,
        arm: &TissueArm,
        activations: &[f64],
    ) -> Result<WallReading, VeinError> {
        if activations.len() != arm.bodies.len() {
            return Err(VeinError::Frame {
                expected: arm.bodies.len(),
                found: activations.len(),
            });
        }
        let groups = arm.activations(activations);
        // The Cauchy stress at each node of each body with a wall.
        let mut nodal: Vec<Option<Vec<Matrix3<f64>>>> = Vec::with_capacity(arm.bodies.len());
        for (b, recovery) in self.recoveries.iter().enumerate() {
            let Some(recovery) = recovery else {
                nodal.push(None);
                continue;
            };
            let body = arm.tissue.body(b).ok_or(VeinError::NoLattice(b))?;
            let x = arm.tissue.positions(b);
            let history = match arm.tissue.earlier_positions(b) {
                Some((earlier, step)) => Some(
                    body.solid
                        .fibre_history(earlier, step)
                        .map_err(|e| VeinError::Wall(e.to_string()))?,
                ),
                None => None,
            };
            let sampled = stress::sample(&body.solid, x, &groups[b], history.as_ref())
                .map_err(|e| VeinError::Wall(e.to_string()))?;
            let recovered = recovery
                .recover(&sampled)
                .map_err(|e| VeinError::Wall(e.to_string()))?;
            nodal.push(Some(recovered.cauchy));
        }
        let surfaces: Vec<Vec<Vector3<f64>>> = (0..arm.bodies.len())
            .map(|b| arm.tissue.surface_positions(b))
            .collect();
        let changes = Self::area_changes(veins, binding, arm, &self.built)?;
        let mut positions = Vec::with_capacity(veins.veins.len());
        let mut outside = Vec::with_capacity(veins.veins.len());
        let mut walls = Vec::with_capacity(veins.veins.len());
        for ((vein, readings), changes) in veins.veins.iter().zip(&binding.readings).zip(&changes)
        {
            let mut x = Vec::with_capacity(readings.len());
            let mut out = Vec::with_capacity(readings.len());
            let mut on_wall = Vec::with_capacity(readings.len());
            for (((reference, reading), (station, r)), change) in vein
                .positions
                .iter()
                .zip(readings)
                .zip(vein.channel.stations.iter().zip(&vein.radii))
                .zip(changes)
            {
                match reading {
                    Reading::Walls { faces, start } => {
                        let mut wall = self.wall(arm, &surfaces, &nodal, faces)?;
                        let at = reference + (mean_centre(arm, &surfaces, faces) - start);
                        let venous = veins.venous.at_depth(veins.heart_height - at.y);
                        let reach = r + super::SHEATH;
                        wall.room = std::f64::consts::PI * reach * reach + change;
                        wall.free = station.reference_area
                            * veins.law.area_ratio(venous - super::INTERSTITIAL);
                        wall.pressure =
                            held_pressure(&veins.law, venous, station.reference_area, wall.room);
                        out.push(wall.pressure);
                        x.push(at);
                        on_wall.push(Some(wall));
                    }
                    Reading::Free => {
                        out.push(super::INTERSTITIAL);
                        x.push(*reference);
                        on_wall.push(None);
                    }
                    Reading::Inside { .. } | Reading::Wall { .. } => {
                        return Err(VeinError::Wall(
                            "a station bound by vessels round 3's rule needs a stress frame \
                             (VeinBinding::read)"
                                .into(),
                        ))
                    }
                }
            }
            positions.push(x);
            outside.push(out);
            walls.push(on_wall);
        }
        Ok(WallReading {
            stations: (positions, outside),
            walls,
        })
    }

    /// The two-way coupling's load: the force on each node of each body
    /// (`None` for a body without a wall) when every station's wall carries
    /// the pressure `pressures[vein][station]` (Pa, positive pushing the
    /// wall away from the channel), in the arm's present shape. Each face
    /// takes `−p a n` (`n` its normal out of the body, into the channel; `a`
    /// its area now), a third at each corner, spread over the corner's cube
    /// by its weights. Set with `biomech::tissue::coupled::CoupledTissue::
    /// set_node_loads`; it is held fixed through the next balance.
    pub fn wall_loads(
        &self,
        veins: &VeinSet,
        binding: &VeinBinding,
        arm: &TissueArm,
        pressures: &[Vec<f64>],
    ) -> Result<Vec<Option<Vec<Vector3<f64>>>>, VeinError> {
        let mut loads: Vec<Option<Vec<Vector3<f64>>>> = self
            .recoveries
            .iter()
            .enumerate()
            .map(|(b, r)| {
                r.as_ref()
                    .map(|_| vec![Vector3::zeros(); arm.tissue.positions(b).len()])
            })
            .collect();
        let surfaces: Vec<Vec<Vector3<f64>>> = (0..arm.bodies.len())
            .map(|b| arm.tissue.surface_positions(b))
            .collect();
        for ((vein, readings), list) in veins.veins.iter().zip(&binding.readings).zip(pressures) {
            if list.len() != readings.len() {
                return Err(VeinError::Wall(format!(
                    "{}: {} pressures for {} stations",
                    vein.channel.name,
                    list.len(),
                    readings.len()
                )));
            }
            for (reading, &p) in readings.iter().zip(list) {
                let Reading::Walls { faces, .. } = reading else {
                    continue;
                };
                for &(body, triangle) in faces {
                    let touch = arm
                        .tissue
                        .body(body)
                        .and_then(|b| b.touch.as_ref())
                        .ok_or(VeinError::NoLattice(body))?;
                    let c = corners(arm, body, triangle).ok_or(VeinError::NoLattice(body))?;
                    let x = c.map(|i| surfaces[body][i]);
                    // `cross` is twice the area along the outward normal
                    let cross = (x[1] - x[0]).cross(&(x[2] - x[0]));
                    let force = -0.5 * p * cross;
                    let nodes = loads
                        .get_mut(body)
                        .and_then(Option::as_mut)
                        .ok_or(VeinError::NoLattice(body))?;
                    for &corner in &c {
                        let point = &touch.surface.points[corner];
                        let cell = &touch.lattice.cells()[point.cell];
                        for (&node, w) in cell.nodes.iter().zip(point.weights()) {
                            nodes[node] += force * (w / 3.0);
                        }
                    }
                }
            }
        }
        Ok(loads)
    }

    /// The channel's area change at each station since the shape `then`
    /// (each body's surface positions then, as `CoupledTissue::
    /// surface_positions` gives them): minus the walls' movement along
    /// their normals then, times their areas then, over the station's
    /// length (m²; positive when the walls have moved away from the
    /// channel). Only the walls the bodies make move: the rest of a
    /// channel's round (filler, fat and bone in the volume) is taken as
    /// still (see the report).
    pub fn area_changes(
        veins: &VeinSet,
        binding: &VeinBinding,
        arm: &TissueArm,
        then: &[Vec<Vector3<f64>>],
    ) -> Result<Vec<Vec<f64>>, VeinError> {
        let surfaces: Vec<Vec<Vector3<f64>>> = (0..arm.bodies.len())
            .map(|b| arm.tissue.surface_positions(b))
            .collect();
        let mut out = Vec::with_capacity(veins.veins.len());
        for (vein, readings) in veins.veins.iter().zip(&binding.readings) {
            let mut changes = Vec::with_capacity(readings.len());
            for (reading, station) in readings.iter().zip(&vein.channel.stations) {
                let Reading::Walls { faces, .. } = reading else {
                    changes.push(0.0);
                    continue;
                };
                let mut swept = 0.0;
                for &(body, triangle) in faces {
                    let c = corners(arm, body, triangle).ok_or(VeinError::NoLattice(body))?;
                    let before = then.get(body).ok_or(VeinError::NoLattice(body))?;
                    let x0 = c.map(|i| before[i]);
                    let x1 = c.map(|i| surfaces[body][i]);
                    let cross = (x0[1] - x0[0]).cross(&(x0[2] - x0[0]));
                    let moved = (x1[0] + x1[1] + x1[2] - x0[0] - x0[1] - x0[2]) / 3.0;
                    swept += 0.5 * moved.dot(&cross);
                }
                changes.push(-swept / station.length);
            }
            out.push(changes);
        }
        Ok(out)
    }

    /// The recovered normal traction on one station's wall (a diagnostic).
    fn wall(
        &self,
        arm: &TissueArm,
        surfaces: &[Vec<Vector3<f64>>],
        nodal: &[Option<Vec<Matrix3<f64>>>],
        faces: &[(usize, usize)],
    ) -> Result<WallStation, VeinError> {
        let mut weighted = 0.0;
        let mut area = 0.0;
        let (mut lowest, mut highest) = (f64::INFINITY, f64::NEG_INFINITY);
        for &(body, triangle) in faces {
            let touch = arm
                .tissue
                .body(body)
                .and_then(|b| b.touch.as_ref())
                .ok_or(VeinError::NoLattice(body))?;
            let sigma = nodal
                .get(body)
                .and_then(Option::as_ref)
                .ok_or(VeinError::NoLattice(body))?;
            let c = corners(arm, body, triangle).ok_or(VeinError::NoLattice(body))?;
            let p = c.map(|i| surfaces[body][i]);
            let cross = (p[1] - p[0]).cross(&(p[2] - p[0]));
            let a = 0.5 * cross.norm();
            if !(a > 0.0) {
                continue;
            }
            let n = cross / cross.norm();
            let mut s = Matrix3::zeros();
            for &corner in &c {
                let point = &touch.surface.points[corner];
                let cell = &touch.lattice.cells()[point.cell];
                for (&node, w) in cell.nodes.iter().zip(point.weights()) {
                    s += sigma[node] * (w / 3.0);
                }
            }
            let traction = -(n.transpose() * s * n)[(0, 0)];
            weighted += traction * a;
            area += a;
            lowest = lowest.min(traction);
            highest = highest.max(traction);
        }
        if !(area > 0.0) {
            return Ok(WallStation::default());
        }
        Ok(WallStation {
            traction: weighted / area,
            lowest,
            highest,
            area,
            ..WallStation::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use biomech::vessel::hydrostatic::MMHG;

    /// A channel with room for the free lumen holds nothing; one closed
    /// below it holds the vein, more the further it closes, and, down to a
    /// fifth of the free lumen, never more than a few mmHg above the venous
    /// pressure (Shapiro's collapse branch rises steeply only as the lumen
    /// shuts).
    #[test]
    fn the_walls_hold_a_vein_only_once_they_close_on_it() {
        let law = VenousTubeLaw::oue2017_brachial();
        let reference = std::f64::consts::PI * 1.41e-3_f64.powi(2);
        let venous = 27.6 * MMHG;
        let free = reference * law.area_ratio(venous);
        assert_eq!(held_pressure(&law, venous, reference, free), 0.0);
        assert_eq!(held_pressure(&law, venous, reference, 2.0 * free), 0.0);
        let mut last = 0.0;
        for share in [0.95, 0.8, 0.5, 0.2] {
            let p = held_pressure(&law, venous, reference, share * free);
            assert!(p > last, "{share}: {p}");
            assert!(p < venous + 5.0 * MMHG, "{share}: {p}");
            last = p;
        }
    }
}
