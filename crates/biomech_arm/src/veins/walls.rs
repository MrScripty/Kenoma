//! Vessels rounds 4 and 5: the deep veins read from their channels' walls
//! (`docs/plans/accurate-arm-baseline/reports/neurovascular-volume.md` and
//! `neurovascular-volume-2.md`;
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
//! - the channel's **room** now: `π (r + sheath)²` in the resting balance
//!   ([`WallReader::settle`]; the atlas's built shape is not a balance),
//!   less the walls' movement onto the channel since then (minus each
//!   face's movement along its normal then, times its area then, over the
//!   station's length), measured in the frame of the bone that carries the
//!   vein ([`carrying_bone`]; vessels round 5): a body that moves with that
//!   bone leaves the room as it was, one that moves onto the channel
//!   relative to it closes it (`biomech::tissue::coupled::WallChannel`).
//!   The rest of the channel's round, where no body borders it (filler,
//!   fat, septum, bone), is taken as carried by the bone (judgement).
//!   That room is linear in the walls' nodes, valid for small wall motion
//!   only: at 60° of flexion it ran to −14 times the free lumen (NV3
//!   section 3). Neurovascular round 4: a motion is followed in parts with
//!   the room re-based between them ([`WallReader::rebase`]: the walls'
//!   present normals and areas, `WallChannel::rebased`), and the room read
//!   is not below nought (walls that have met leave none);
//! - the vein's **free lumen**: its tube law at its venous pressure with
//!   only the interstitial pressure outside;
//! - while the room is at least the free lumen the walls do not touch the
//!   vein (the sheath's loose tissue gives way, R14f row 9: it loses half
//!   its area at about 1 kPa), and the vein reads the interstitial
//!   pressure; once the walls close the room below it, they hold the vein
//!   at the room's area, with the pressure
//!   `biomech::vessel::channel::holding_pressure` gives (the venous
//!   pressure less the tube law's transmural pressure at that share): the
//!   vein's contact pressure on its walls (`biomech::vessel::channel::
//!   HeldVein`). Two way, that is a term of the balance
//!   ([`WallReader::channels`]), and the walls' own traction is then that
//!   pressure by equilibrium.
//!
//! **Why not the stress recovered at the wall.** Vessels round 3 read the
//! recovered mean stress near the veins: −2,300 to +240 mmHg at rest. The
//! normal traction recovered at the walls themselves, `−n·σ·n` from the
//! lattice's nodal Cauchy stress, must be nil on a free surface; it is a
//! root mean square of 196 mmHg on the arm's 8 mm cubes and does not fall
//! as the walled bodies' cubes shrink (vessels round 5,
//! `tests/veins.rs`). Against Lamé's closed form for a channel through a
//! tube (`biomech/tests/tissue_channel_walls.rs`), the recovery's error on
//! a free channel wall falls with the cubes (0.15 of the load on 0.75 mm
//! cubes, 4.7 to the channel's radius) only where the body's outer nodes
//! are unknowns; with them tied to the whole cubes beside them, as the
//! arm's bodies are, it stays at 0.36–0.43 of the load from 1.5 mm down. It
//! is kept as a diagnostic ([`WallStation::traction`]).
//!
//! A station without a wall (where no body of the model borders the vein:
//! most of the forearm, whose muscles are line muscles) reads the
//! interstitial pressure, as before.

use std::sync::Arc;

use nalgebra::{Matrix3, Vector3};

use biomech::multibody::Kinematics;
use biomech::tissue::coupled::{ChannelLaw, WallChannel, WallFace};
use biomech::tissue::stress::{self, Recovery};
use biomech::vessel::channel::HeldVein;
use biomech::vessel::tube_law::VenousTubeLaw;

use super::{Reading, StationReadings, VeinBinding, VeinError, VeinSet};
use crate::tissue_arm::TissueArm;
use crate::tissue_definition::ChannelWallDefinition;
use crate::Arm;

/// The bone each deep vein's channel is carried by, whose frame its room is
/// measured in: the brachial veins run with the brachial artery in the
/// medial bicipital groove along the medial intermuscular septum, which is
/// fixed to the humerus (`gray1918`; `volume-rules.toml`); the radial and
/// ulnar veins with their arteries along the radius and the ulna
/// (`gray1918`; which bone holds a forearm vein's bed is a judgement).
pub fn carrying_bone(vein: &str) -> &'static str {
    if vein.contains("brachial") {
        "humerus"
    } else if vein.contains("radial") {
        "radius"
    } else {
        "ulna"
    }
}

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
    /// Diagnostic: the area-weighted root mean square of the faces'
    /// recovered normal traction, Pa, and of its two parts: the recovered
    /// pressure (the bricks' volume law) and the deviator's normal part
    /// (`traction = pressure − n·s·n`).
    pub rms: f64,
    pub pressure_rms: f64,
    pub deviator_rms: f64,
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
/// vein (judgement). The held vein's own term pushes with this less the
/// interstitial pressure (`biomech::vessel::channel::HeldVein`), which is
/// added back here.
pub fn held_pressure(law: &VenousTubeLaw, venous: f64, reference: f64, room: f64) -> f64 {
    held_vein(law, venous, reference).at(room).pressure.max(0.0) + super::INTERSTITIAL
}

/// The vein of reference area `reference` at venous pressure `venous` as
/// the law of its channel's contents (`biomech::vessel::channel::HeldVein`,
/// whose pressure [`held_pressure`] is).
pub fn held_vein(law: &VenousTubeLaw, venous: f64, reference: f64) -> HeldVein {
    HeldVein {
        law: *law,
        reference,
        venous,
        outside: super::INTERSTITIAL,
    }
}

/// The corners of face `triangle` of body `body`, as indices of its surface
/// points.
fn corners(arm: &TissueArm, body: usize, triangle: usize) -> Option<[usize; 3]> {
    let touch = arm.tissue.body(body)?.touch.as_ref()?;
    touch.triangles.get(triangle).map(|t| t.map(|v| v as usize))
}

/// The faces `faces` (body, triangle) as walls of a channel: each corner
/// with the nodes of its cube and their weights.
fn wall_faces(arm: &TissueArm, faces: &[(usize, usize)]) -> Result<Vec<WallFace>, VeinError> {
    faces
        .iter()
        .map(|&(body, triangle)| {
            let touch = arm
                .tissue
                .body(body)
                .and_then(|b| b.touch.as_ref())
                .ok_or(VeinError::NoLattice(body))?;
            let c = corners(arm, body, triangle).ok_or(VeinError::NoLattice(body))?;
            let corner = |i: usize| -> Vec<(usize, f64)> {
                let point = &touch.surface.points[c[i]];
                let cell = &touch.lattice.cells()[point.cell];
                cell.nodes
                    .iter()
                    .zip(point.weights())
                    .map(|(&node, w)| (node, w))
                    .collect()
            };
            Ok(WallFace {
                body,
                corners: [corner(0), corner(1), corner(2)],
            })
        })
        .collect()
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

/// A station of a vein set: (vein, station).
pub type StationIndex = (usize, usize);

/// Reads the veins' walls.
pub struct WallReader {
    /// The stress recovery of each body that has a wall.
    recoveries: Vec<Option<Recovery>>,
    /// Every body's surface points in the shape the bodies were built in.
    built: Vec<Vec<Vector3<f64>>>,
    /// Each wall station's channel, its room measured in its carrying
    /// bone's frame from the shape [`Self::settle`] took (`None` before it
    /// and for a station without a wall).
    channels: Vec<Vec<Option<WallChannel>>>,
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
        Ok(Self {
            recoveries,
            built,
            channels: Vec::new(),
        })
    }

    /// Takes the arm's present shape as the channels' measured one: the
    /// resting balanced shape, where the veins have their measured size
    /// (the atlas's built shape is not a balance: the first balance moves
    /// the walls by millimetres; judgement, see the report). Returns each
    /// station's room in the present shape as a share of its built room
    /// (1 where a station has no wall), before it is reset.
    ///
    /// Each wall station's channel is made here: its room, `π (r + sheath)²`
    /// in this shape, is measured from then on in the frame of the vein's
    /// carrying bone ([`carrying_bone`], a link of `skeleton_arm` in pose
    /// `kinematics`), so that a body that moves with that bone leaves it
    /// as it is and one that moves onto the channel relative to it closes it
    /// (`biomech::tissue::coupled::WallChannel`).
    pub fn settle(
        &mut self,
        veins: &VeinSet,
        binding: &VeinBinding,
        arm: &TissueArm,
        skeleton_arm: &Arm,
        kinematics: &Kinematics,
    ) -> Result<Vec<Vec<f64>>, VeinError> {
        let changes = Self::area_changes(veins, binding, arm, &self.built)?;
        let mut channels = Vec::with_capacity(veins.veins.len());
        for (vein, readings) in veins.veins.iter().zip(&binding.readings) {
            let bone = carrying_bone(&vein.file);
            let link = skeleton_arm
                .body(bone)
                .ok_or_else(|| VeinError::Wall(format!("no bone {bone} for {}", vein.file)))?
                .link;
            let mut list = Vec::with_capacity(readings.len());
            for ((reading, station), r) in
                readings.iter().zip(&vein.channel.stations).zip(&vein.radii)
            {
                let Reading::Walls { faces, .. } = reading else {
                    list.push(None);
                    continue;
                };
                let reach = r + super::SHEATH;
                let room = std::f64::consts::PI * reach * reach;
                let faces = wall_faces(arm, faces)?;
                // the law is set when the channel is used (the venous
                // pressure at the station's height then)
                let law: Arc<dyn ChannelLaw> = Arc::new(held_vein(
                    &veins.law,
                    veins.venous.at_heart_level,
                    station.reference_area,
                ));
                list.push(Some(
                    WallChannel::new(
                        &arm.tissue,
                        kinematics,
                        link,
                        station.length,
                        room,
                        &faces,
                        law,
                    )
                    .map_err(|e| VeinError::Wall(e.to_string()))?,
                ));
            }
            channels.push(list);
        }
        self.channels = channels;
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

    /// Measures every wall station's channel afresh in the arm's present
    /// shape, with the skeleton in pose `kinematics`: its room now (not
    /// below nought) along its walls' present normals and areas
    /// (`biomech::tissue::coupled::WallChannel::rebased`). Following a large
    /// motion in parts with a re-base between them keeps the room valid
    /// where the walls turn or slide round the channel (the module
    /// description). Re-basing before the reader is settled is an error.
    pub fn rebase(&mut self, arm: &TissueArm, kinematics: &Kinematics) -> Result<(), VeinError> {
        if self.channels.is_empty() {
            return Err(VeinError::Wall(
                "the wall reader re-bases once it is settled (WallReader::settle)".into(),
            ));
        }
        for channel in self.channels.iter_mut().flatten().flatten() {
            *channel = channel
                .rebased(&arm.tissue, kinematics)
                .map_err(|e| VeinError::Wall(e.to_string()))?;
        }
        Ok(())
    }

    /// Every station's position and outside pressure in the arm's present
    /// shape, the bodies at `activations` (one per body, as the solve took
    /// them): a station with a wall reads the pressure its walls hold the
    /// vein with (the module description), carried by its walls' mean
    /// movement; the others the interstitial pressure where they are (a
    /// station bound by vessels round 3's rule, inside a body or to its
    /// surface points, is an error here). The venous pressure is the
    /// set's posture's at each station's height now.
    ///
    /// The room is the channel's from [`Self::settle`], in the skeleton's
    /// pose `kinematics`; reading before the reader is settled is an error.
    pub fn read(
        &self,
        veins: &VeinSet,
        binding: &VeinBinding,
        arm: &TissueArm,
        activations: &[f64],
        kinematics: &Kinematics,
    ) -> Result<WallReading, VeinError> {
        if self.channels.len() != veins.veins.len() {
            return Err(VeinError::Wall(
                "the wall reader reads once it is settled (WallReader::settle)".into(),
            ));
        }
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
        let mut positions = Vec::with_capacity(veins.veins.len());
        let mut outside = Vec::with_capacity(veins.veins.len());
        let mut walls = Vec::with_capacity(veins.veins.len());
        for ((vein, readings), channels) in veins
            .veins
            .iter()
            .zip(&binding.readings)
            .zip(&self.channels)
        {
            let mut x = Vec::with_capacity(readings.len());
            let mut out = Vec::with_capacity(readings.len());
            let mut on_wall = Vec::with_capacity(readings.len());
            for (((reference, reading), station), channel) in vein
                .positions
                .iter()
                .zip(readings)
                .zip(&vein.channel.stations)
                .zip(channels)
            {
                match (reading, channel) {
                    (Reading::Walls { faces, start }, Some(channel)) => {
                        let mut wall = self.wall(arm, &surfaces, &nodal, faces)?;
                        let at = reference + (mean_centre(arm, &surfaces, faces) - start);
                        let venous = veins.venous.at_depth(veins.heart_height - at.y);
                        // below nought the walls have met (the module
                        // description)
                        wall.room = channel
                            .room(&arm.tissue, kinematics)
                            .map_err(|e| VeinError::Wall(e.to_string()))?
                            .max(0.0);
                        let vein = held_vein(&veins.law, venous, station.reference_area);
                        wall.free = vein.free();
                        wall.pressure = vein.at(wall.room).pressure.max(0.0) + super::INTERSTITIAL;
                        out.push(wall.pressure);
                        x.push(at);
                        on_wall.push(Some(wall));
                    }
                    (Reading::Free, _) => {
                        out.push(super::INTERSTITIAL);
                        x.push(*reference);
                        on_wall.push(None);
                    }
                    (Reading::Walls { .. }, None) => {
                        return Err(VeinError::Wall(
                            "a wall station without its channel: settle the reader on the same \
                             binding"
                                .into(),
                        ))
                    }
                    (Reading::Inside { .. } | Reading::Wall { .. }, _) => {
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

    /// The two-way coupling (neurovascular round 2): every wall station's
    /// channel, with the vein filling it at its venous pressure at its
    /// height in `reading` (the stations' positions [`Self::read`] gave), as
    /// the channels to set on the tissue
    /// (`biomech::tissue::coupled::CoupledTissue::set_channels`), and for
    /// each the (vein, station) it is. The vein then presses on its walls
    /// as a term of each balance, with the force and stiffness of its stored
    /// energy, instead of a load held from the last one.
    pub fn channels(
        &self,
        veins: &VeinSet,
        reading: &WallReading,
    ) -> Result<(Vec<WallChannel>, Vec<StationIndex>), VeinError> {
        if self.channels.len() != veins.veins.len() {
            return Err(VeinError::Wall(
                "the wall reader gives its channels once it is settled".into(),
            ));
        }
        let mut list = Vec::new();
        let mut places = Vec::new();
        for (v, (vein, channels)) in veins.veins.iter().zip(&self.channels).enumerate() {
            for (s, channel) in channels.iter().enumerate() {
                let Some(channel) = channel else { continue };
                let at = reading
                    .stations
                    .0
                    .get(v)
                    .and_then(|x| x.get(s))
                    .ok_or_else(|| VeinError::Wall(format!("no station {s} of {}", vein.file)))?;
                let venous = veins.venous.at_depth(veins.heart_height - at.y);
                let reference = vein.channel.stations[s].reference_area;
                let mut channel = channel.clone();
                channel.law = Arc::new(held_vein(&veins.law, venous, reference));
                list.push(channel);
                places.push((v, s));
            }
        }
        Ok((list, places))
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
        let (mut squares, mut pressure_squares, mut deviator_squares) = (0.0, 0.0, 0.0);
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
            if a.is_nan() || a <= 0.0 {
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
            // the volume law's part: the pressure, −tr σ / 3
            let pressure = -s.trace() / 3.0;
            weighted += traction * a;
            squares += traction * traction * a;
            pressure_squares += pressure * pressure * a;
            deviator_squares += (traction - pressure).powi(2) * a;
            area += a;
            lowest = lowest.min(traction);
            highest = highest.max(traction);
        }
        if area.is_nan() || area <= 0.0 {
            return Ok(WallStation::default());
        }
        Ok(WallStation {
            traction: weighted / area,
            lowest,
            highest,
            rms: (squares / area).sqrt(),
            pressure_rms: (pressure_squares / area).sqrt(),
            deviator_rms: (deviator_squares / area).sqrt(),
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
        let free = reference * law.area_ratio(venous - super::super::INTERSTITIAL);
        assert_eq!(
            held_pressure(&law, venous, reference, free),
            super::super::INTERSTITIAL
        );
        assert_eq!(
            held_pressure(&law, venous, reference, 2.0 * free),
            super::super::INTERSTITIAL
        );
        let mut last = 0.0;
        for share in [0.95, 0.8, 0.5, 0.2] {
            let p = held_pressure(&law, venous, reference, share * free);
            assert!(p > last, "{share}: {p}");
            assert!(p < venous + 5.0 * MMHG, "{share}: {p}");
            last = p;
        }
    }
}
