//! The arm's deep veins as compressible channels coupled to the tissue
//! (vessels round 3, `docs/plans/accurate-arm-baseline/reports/vessels-round3.md`
//! section 3; the law and the channel are `biomech::vessel::tube_law` and
//! `biomech::vessel::channel`).
//!
//! **Which veins.** The six venae comitantes of the repaired vessel set
//! (`models/atlas/bodyparts3d/vessels_interim/centrelines.json`): the
//! brachial, radial and ulnar pairs, one of each pair the atlas's own vein
//! moved beside its artery, the other generated (vessels round 2), the
//! brachial pair at the measured calibre (vessels round 3). Each station
//! every 5 mm along the centreline is a channel station with the area of
//! its round cross-section, taken as the vein's area at the reference
//! pressure (the resting supine venous pressure; judgement: the sizes are
//! measured in resting adults). The superficial veins lie in the
//! subcutaneous fat, which the tissue model does not have (R18b 4.3).
//!
//! **Vessels round 4: the channels' walls** ([`VeinBinding::from_walls`],
//! [`WallReader`], `veins/walls.rs`). On the labelled volume's bodies
//! (`surfaces=volume`) the veins have channels of their own and a station
//! with a wall reads the pressure with which its walls hold the vein: the
//! interstitial pressure while the channel has room for the free lumen,
//! the tube law's holding pressure once the walls close below it. That is
//! the default reading. The atlas's bodies (`tissue.json`) have no channel
//! walls: there every station reads the interstitial pressure.
//!
//! **Vessels round 3's reading** (kept for comparison,
//! [`VeinBinding::new`], [`VeinBinding::read`]), in the atlas pose where the
//! bodies are built:
//! - a station inside a body (in a cube of its lattice more than half
//!   tissue) reads that body's recovered pressure there (`−tr σ / 3`,
//!   positive in compression), interpolated from the lattice's nodes;
//! - otherwise a station within [`REACH`] of the vein's wall (its radius,
//!   the 0.5 mm sheath of the volume rules, and 2 mm, judgement) of any
//!   body's surface reads the mean recovered pressure at those surface
//!   points: the tissue pressure against the channel's wall;
//! - otherwise the interstitial pressure, [`INTERSTITIAL`] (2.03 mmHg,
//!   `ryder1944`, full; 0 mmHg by `wiig1983`'s wick before neurovascular
//!   round 3).
//!
//! The tissue's recovered pressure stands for the interstitial pressure
//! about the vein: in a near-incompressible solid the mean stress is the
//! pressure the fluid of the tissue carries (judgement; intramuscular
//! pressure is measured as that fluid's pressure, `sejersted1984`).
//!
//! **Venous pressure.** Posture's pressure at heart level
//! ([`biomech::vessel::channel::VenousPressure`]) plus the blood column down
//! to the station, with heart level taken at the shoulder's centre of
//! rotation, as `cappelletti2022` did (judgement). Each station is carried
//! by the tissue it reads (its cube, or the mean displacement of its
//! surface points); a station reading nothing stays where it is.
//!
//! **One-way by default.** The veins read the tissue; the tissue is not
//! changed, and a run with the veins is the same, bit for bit, as one
//! without. The largest pressure a squeezed vein pushes back with is its
//! venous pressure and a few mmHg (`biomech::vessel::channel::
//! holding_pressure`). **Two-way** ([`Veins::TwoWay`], staged; vessels
//! round 5, `reports/neurovascular-volume-2.md`): each wall station's
//! channel, with its vein filling it, is a term of the tissue's balance
//! ([`WallReader::channels`] into `biomech::tissue::coupled::CoupledTissue::
//! set_channels`: the vein's stored energy `L ∫ p dA`, its force on the
//! walls and its stiffness, booked in the energy ledger with the contact);
//! measured in static states, through the curl's angles included
//! (`tests/veins.rs`). The curl's own steps do not set it yet.
//!
//! **Toggle.** `veins=channels` (the default, vessels round 4), `veins=two-way`
//! or `veins=off`, in a list such as the measurements' `TISSUE_PATH`
//! ([`Veins::from_items`]). Vessels round 3's reading of the recovered mean
//! stress near the veins, −2,300 to +240 mmHg at rest on the 8 mm lattice
//! against a few mmHg measured, is no longer used for the default; the
//! report is `docs/plans/accurate-arm-baseline/reports/neurovascular-volume.md`.

use nalgebra::Vector3;
use serde::Deserialize;

use biomech::tissue::lattice::EmbeddedPoint;
use biomech::tissue::stress::Quantity;
use biomech::vessel::channel::{Channel, ChannelError, ChannelState, Station, VenousPressure};
use biomech::vessel::hydrostatic::MMHG;
use biomech::vessel::tube_law::VenousTubeLaw;

use crate::tissue_arm::TissueArm;
use crate::tissue_stress::{BodyStress, RECORDED};

mod walls;
pub use walls::{
    carrying_bone, held_pressure, held_vein, StationIndex, WallReader, WallReading, WallStation,
};

/// The repaired vessels' centrelines and stations.
pub const VESSEL_CENTRELINES_JSON: &str =
    include_str!("../../../models/atlas/bodyparts3d/vessels_interim/centrelines.json");

/// The atlas landmarks (for the shoulder's centre).
pub const ATLAS_LANDMARKS_JSON: &str =
    include_str!("../../../models/atlas/bodyparts3d/landmarks.json");

/// The deep veins: file of the vessel set, and name.
pub const DEEP_VEINS: [(&str, &str); 6] = [
    ("FJ2341_medial_brachial_vein.obj", "brachial vein, medial"),
    ("VC_brachial_vein_lateral.obj", "brachial vein, lateral"),
    ("FJ2296_radial_vein.obj", "radial vein, medial"),
    ("VC_radial_vein_lateral.obj", "radial vein, lateral"),
    ("FJ2312_ulnar_vein.obj", "ulnar vein, lateral"),
    ("VC_ulnar_vein_medial.obj", "ulnar vein, medial"),
];

/// The sheath of loose tissue round each bundle (`volume-rules.toml`,
/// `sheath_mm`, R14f 4.1, assumed).
pub const SHEATH: f64 = 0.5e-3;

/// How far beyond the vein's wall and sheath a body's surface still counts
/// as the channel's wall (judgement: about two voxels of the volume).
pub const REACH: f64 = 2.0e-3;

/// A lattice cube at least this full of tissue holds a station inside the
/// body (judgement).
pub const INSIDE_FILL: f64 = 0.5;

/// The interstitial pressure outside the bodies, Pa: the tissue pressure
/// about an arm vein, 2.03 mmHg, measured in a collapsed forearm vein
/// (`ryder1944`, full, 36 readings in normal individuals, supine;
/// [`biomech::vessel::tube_law::TISSUE_PRESSURE`], whose value the tube
/// law's axis also takes, so that it cancels wherever a vein is open).
/// Neurovascular round 3; before it 0.0 mmHg by wick (`wiig1983`, abstract
/// only; −3.1 mmHg by micropuncture).
pub const INTERSTITIAL: f64 = biomech::vessel::tube_law::TISSUE_PRESSURE;

#[derive(Debug, thiserror::Error)]
pub enum VeinError {
    #[error("the vessel file is not valid: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("the vessel file has no vein `{0}`")]
    Missing(String),
    #[error("the landmarks have no `{0}`")]
    Landmark(String),
    #[error(transparent)]
    Channel(#[from] ChannelError),
    #[error("the stress frame has {found} bodies for {expected}")]
    Frame { expected: usize, found: usize },
    #[error(
        "body {0}'s stress has no recorded lattice: record it with `StressRecorder::with_lattice`"
    )]
    NoLattice(usize),
    #[error("veins={0}: channels or off")]
    Setting(String),
    #[error("a vein's channel wall: {0}")]
    Wall(String),
}

#[derive(Deserialize)]
struct CentrelineFile {
    files: std::collections::BTreeMap<String, VesselLine>,
}

#[derive(Deserialize)]
struct VesselLine {
    stations: Vec<StationFile>,
}

#[derive(Deserialize)]
struct StationFile {
    s_mm: f64,
    point_mm: [f64; 3],
    diameter_mm: f64,
}

#[derive(Deserialize)]
struct LandmarkFile {
    landmarks: Vec<LandmarkEntry>,
}

#[derive(Deserialize)]
struct LandmarkEntry {
    bone: String,
    landmark: String,
    release4_mesh_m: [f64; 3],
}

/// A position in the atlas frame (mm; x to the subject's left, y back, z
/// up) in the model's world frame (m; x forward, y up, z to the right):
/// `arm_builder`'s `world = (−y, z, −x)`.
pub fn atlas_mm_to_world(atlas: [f64; 3]) -> Vector3<f64> {
    Vector3::new(-atlas[1] * 1e-3, atlas[2] * 1e-3, -atlas[0] * 1e-3)
}

/// One deep vein: its channel and its stations' places in the atlas pose.
#[derive(Clone, Debug)]
pub struct Vein {
    pub file: String,
    pub channel: Channel,
    /// Each station's centre, world frame, m.
    pub positions: Vec<Vector3<f64>>,
    /// Each station's reference radius, m.
    pub radii: Vec<f64>,
}

/// The deep veins with their law and posture.
#[derive(Clone, Debug)]
pub struct VeinSet {
    pub veins: Vec<Vein>,
    pub law: VenousTubeLaw,
    pub venous: VenousPressure,
    /// Height of heart level (the shoulder's centre of rotation), world y, m.
    pub heart_height: f64,
}

impl VeinSet {
    /// The six deep veins of the repaired vessel set, upright (the tissue
    /// model's arm hangs).
    pub fn atlas() -> Result<Self, VeinError> {
        let file: CentrelineFile = serde_json::from_str(VESSEL_CENTRELINES_JSON)?;
        let landmarks: LandmarkFile = serde_json::from_str(ATLAS_LANDMARKS_JSON)?;
        let head = landmarks
            .landmarks
            .iter()
            .find(|l| l.bone == "humerus" && l.landmark == "humeral_head_centre")
            .ok_or_else(|| VeinError::Landmark("humerus humeral_head_centre".into()))?;
        let heart_height = atlas_mm_to_world(head.release4_mesh_m.map(|c| c * 1e3)).y;
        let mut veins = Vec::with_capacity(DEEP_VEINS.len());
        for (key, name) in DEEP_VEINS {
            let line = file
                .files
                .get(key)
                .ok_or_else(|| VeinError::Missing(key.into()))?;
            let n = line.stations.len();
            let stations = (0..n)
                .map(|i| {
                    let s = &line.stations[i];
                    let before = if i > 0 {
                        line.stations[i - 1].s_mm
                    } else {
                        s.s_mm
                    };
                    let after = if i + 1 < n {
                        line.stations[i + 1].s_mm
                    } else {
                        s.s_mm
                    };
                    let r = 0.5e-3 * s.diameter_mm;
                    Station {
                        reference_area: std::f64::consts::PI * r * r,
                        length: 0.5e-3 * (after - before).max(1e-6),
                    }
                })
                .collect();
            veins.push(Vein {
                file: key.into(),
                channel: Channel::new(name, stations)?,
                positions: line
                    .stations
                    .iter()
                    .map(|s| atlas_mm_to_world(s.point_mm))
                    .collect(),
                radii: line
                    .stations
                    .iter()
                    .map(|s| 0.5e-3 * s.diameter_mm)
                    .collect(),
            });
        }
        Ok(Self {
            veins,
            law: VenousTubeLaw::oue2017_brachial(),
            venous: VenousPressure::upright(),
            heart_height,
        })
    }

    /// The same set in another posture.
    pub fn with_venous(self, venous: VenousPressure) -> Self {
        Self { venous, ..self }
    }

    /// Every vein's lumen with the outside pressure from `outside` (one list
    /// per vein, one value per station, Pa) and the stations at `positions`
    /// (the same shape).
    pub fn states(
        &self,
        positions: &[Vec<Vector3<f64>>],
        outside: &[Vec<f64>],
    ) -> Result<Vec<ChannelState>, VeinError> {
        self.veins
            .iter()
            .zip(positions.iter().zip(outside))
            .map(|(vein, (x, out))| {
                let venous: Vec<f64> = x
                    .iter()
                    .map(|p| self.venous.at_depth(self.heart_height - p.y))
                    .collect();
                Ok(vein.channel.state(&self.law, &venous, out)?)
            })
            .collect()
    }

    /// The lumen with nothing outside but the interstitial pressure, the
    /// stations where the atlas has them.
    pub fn free(&self) -> Result<Vec<ChannelState>, VeinError> {
        let positions: Vec<Vec<Vector3<f64>>> =
            self.veins.iter().map(|v| v.positions.clone()).collect();
        let outside: Vec<Vec<f64>> = self
            .veins
            .iter()
            .map(|v| vec![INTERSTITIAL; v.positions.len()])
            .collect();
        self.states(&positions, &outside)
    }
}

/// What tissue a station reads.
#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    /// Inside body `body`, at `point` of its lattice.
    Inside { body: usize, point: EmbeddedPoint },
    /// Against the surface points `points` of the bodies (body, point),
    /// whose positions were `start` (their mean) when bound.
    Wall {
        points: Vec<(usize, usize)>,
        start: Vector3<f64>,
    },
    /// Vessels round 4: on the channel wall made of the faces `faces`
    /// (body, triangle of its surface) of the volume's bodies, whose centres'
    /// mean was `start` when bound ([`VeinBinding::from_walls`],
    /// [`WallReader`]).
    Walls {
        faces: Vec<(usize, usize)>,
        start: Vector3<f64>,
    },
    /// No tissue: the interstitial pressure.
    Free,
}

/// The deep veins tied to a tissue arm's bodies.
#[derive(Clone, Debug)]
pub struct VeinBinding {
    /// `readings[vein][station]`.
    pub readings: Vec<Vec<Reading>>,
}

/// Each vein's station positions (world frame, m) and outside pressures (Pa),
/// one list per vein.
pub type StationReadings = (Vec<Vec<Vector3<f64>>>, Vec<Vec<f64>>);

/// Counts of how the stations read the tissue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BindingCounts {
    pub inside: usize,
    pub wall: usize,
    /// Stations on a channel wall of the volume's bodies (vessels round 4).
    pub walls: usize,
    pub free: usize,
}

impl VeinBinding {
    /// Binds every station of `veins` to the bodies of `arm` in their
    /// present shape, which must be the shape they were built in (the atlas
    /// pose, before the first solve).
    pub fn new(veins: &VeinSet, arm: &TissueArm) -> Self {
        let surfaces: Vec<Vec<Vector3<f64>>> = (0..arm.bodies.len())
            .map(|b| arm.tissue.surface_positions(b))
            .collect();
        let readings = veins
            .veins
            .iter()
            .map(|vein| {
                vein.positions
                    .iter()
                    .zip(&vein.radii)
                    .map(|(x, r)| {
                        for b in 0..arm.bodies.len() {
                            let Some(touch) =
                                arm.tissue.body(b).and_then(|body| body.touch.as_ref())
                            else {
                                continue;
                            };
                            if let Some(point) = touch.lattice.embed(x) {
                                let full = touch
                                    .lattice
                                    .cells()
                                    .get(point.cell)
                                    .is_some_and(|cell| cell.fill >= INSIDE_FILL);
                                if full {
                                    return Reading::Inside { body: b, point };
                                }
                            }
                        }
                        let reach = r + SHEATH + REACH;
                        let points: Vec<(usize, usize)> = surfaces
                            .iter()
                            .enumerate()
                            .flat_map(|(b, s)| {
                                s.iter()
                                    .enumerate()
                                    .filter(move |(_, p)| (*p - x).norm() <= reach)
                                    .map(move |(i, _)| (b, i))
                            })
                            .collect();
                        if points.is_empty() {
                            Reading::Free
                        } else {
                            let start = points
                                .iter()
                                .map(|&(b, i)| surfaces[b][i])
                                .sum::<Vector3<f64>>()
                                / points.len() as f64;
                            Reading::Wall { points, start }
                        }
                    })
                    .collect()
            })
            .collect();
        Self { readings }
    }

    /// How many stations read the inside of a body, a body's wall, or
    /// nothing.
    pub fn counts(&self) -> BindingCounts {
        let mut counts = BindingCounts::default();
        for reading in self.readings.iter().flatten() {
            match reading {
                Reading::Inside { .. } => counts.inside += 1,
                Reading::Wall { .. } => counts.wall += 1,
                Reading::Walls { .. } => counts.walls += 1,
                Reading::Free => counts.free += 1,
            }
        }
        counts
    }

    /// The stations' positions and outside pressures in the arm's present
    /// shape, from `frame` (its stress, recorded with the lattice).
    pub fn read(
        &self,
        veins: &VeinSet,
        arm: &TissueArm,
        frame: &[BodyStress],
    ) -> Result<StationReadings, VeinError> {
        if frame.len() != arm.bodies.len() {
            return Err(VeinError::Frame {
                expected: arm.bodies.len(),
                found: frame.len(),
            });
        }
        let channel = RECORDED
            .iter()
            .position(|q| *q == Quantity::Pressure)
            .unwrap_or(0);
        let surfaces: Vec<Vec<Vector3<f64>>> = (0..arm.bodies.len())
            .map(|b| arm.tissue.surface_positions(b))
            .collect();
        let mut positions = Vec::with_capacity(veins.veins.len());
        let mut outside = Vec::with_capacity(veins.veins.len());
        for (vein, readings) in veins.veins.iter().zip(&self.readings) {
            let mut x = Vec::with_capacity(readings.len());
            let mut out = Vec::with_capacity(readings.len());
            for (reference, reading) in vein.positions.iter().zip(readings) {
                match reading {
                    Reading::Inside { body, point } => {
                        let solid = &arm
                            .tissue
                            .body(*body)
                            .ok_or(VeinError::NoLattice(*body))?
                            .solid;
                        let nodal = frame[*body]
                            .volume
                            .as_ref()
                            .and_then(|v| v.nodal.get(channel))
                            .ok_or(VeinError::NoLattice(*body))?;
                        let element = &solid.elements()[point.cell];
                        let weights = point.weights();
                        out.push(
                            element
                                .nodes
                                .iter()
                                .zip(weights)
                                .map(|(&n, w)| nodal[n] * w)
                                .sum(),
                        );
                        let touch = arm.tissue.body(*body).and_then(|b| b.touch.as_ref());
                        x.push(touch.map_or(*reference, |t| {
                            t.lattice.position(point, arm.tissue.positions(*body))
                        }));
                    }
                    Reading::Wall { points, start } => {
                        let n = points.len() as f64;
                        out.push(
                            points
                                .iter()
                                .map(|&(b, i)| frame[b].channels[channel][i])
                                .sum::<f64>()
                                / n,
                        );
                        let now = points
                            .iter()
                            .map(|&(b, i)| surfaces[b][i])
                            .sum::<Vector3<f64>>()
                            / n;
                        x.push(reference + (now - start));
                    }
                    Reading::Free => {
                        out.push(INTERSTITIAL);
                        x.push(*reference);
                    }
                    Reading::Walls { .. } => {
                        return Err(VeinError::Wall(
                            "a station on a channel wall is read by WallReader".into(),
                        ))
                    }
                }
            }
            positions.push(x);
            outside.push(out);
        }
        Ok((positions, outside))
    }

    /// Every vein's lumen in the arm's present shape.
    pub fn states(
        &self,
        veins: &VeinSet,
        arm: &TissueArm,
        frame: &[BodyStress],
    ) -> Result<Vec<ChannelState>, VeinError> {
        let (positions, outside) = self.read(veins, arm, frame)?;
        veins.states(&positions, &outside)
    }
}

/// A line of the veins' summary: name, volume against reference, the
/// share of stations under half their reference area, the outside pressure
/// range (mmHg).
pub fn summary(veins: &VeinSet, states: &[ChannelState]) -> Vec<String> {
    veins
        .veins
        .iter()
        .zip(states)
        .map(|(vein, s)| {
            let out: Vec<f64> = s
                .transmural
                .iter()
                .map(|t| t / MMHG)
                .collect();
            let lo = out.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = out.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            format!(
                "{}: volume {:.3} of reference ({:.0} mm³), {:.0} % of stations under half their area, \
                 transmural {:.1} to {:.1} mmHg",
                vein.channel.name,
                s.volume / s.reference_volume,
                s.reference_volume * 1e9,
                100.0 * s.narrowed_below(0.5, &vein.channel),
                lo,
                hi
            )
        })
        .collect()
}

/// Whether the veins are coupled to a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Veins {
    /// The deep veins as compressible channels held by their walls, read
    /// one way from each solved state (the default since vessels round 4:
    /// the resting lumen and the hanging arm's distension meet the
    /// measurements, `tests/veins.rs`).
    #[default]
    Channels,
    /// As `Channels`, with the walls carrying the veins' push back (staged:
    /// static states only).
    TwoWay,
    /// Not read.
    Off,
}

impl Veins {
    /// Reads `veins=channels|two-way|off` from a list of named options (as
    /// `TISSUE_PATH` gives them), returning the choice and the other items.
    pub fn from_items<'a>(
        items: impl IntoIterator<Item = &'a str>,
    ) -> Result<(Self, Vec<&'a str>), VeinError> {
        let mut choice = Self::default();
        let mut others = Vec::new();
        for item in items {
            match item.split_once('=') {
                Some(("veins", "channels")) => choice = Self::Channels,
                Some(("veins", "two-way")) => choice = Self::TwoWay,
                Some(("veins", "off")) => choice = Self::Off,
                Some(("veins", other)) => return Err(VeinError::Setting(other.into())),
                _ => others.push(item),
            }
        }
        Ok((choice, others))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_is_read_from_the_list_and_channels_are_the_default() -> Result<(), VeinError> {
        let (choice, others) = Veins::from_items(["nd", "veins=off", "lm=100"])?;
        assert_eq!(choice, Veins::Off);
        assert_eq!(others, vec!["nd", "lm=100"]);
        assert_eq!(Veins::from_items(["nd"])?.0, Veins::Channels);
        assert_eq!(Veins::from_items(["veins=two-way"])?.0, Veins::TwoWay);
        assert!(Veins::from_items(["veins=rigid"]).is_err());
        Ok(())
    }

    /// The six deep veins load with their measured sizes: the brachial pair
    /// at 2.82 mm 5 cm above the elbow (vessels round 3), the generated
    /// radial vein at `leclerc2026`'s 1.30 mm; the shoulder is above all.
    #[test]
    fn the_deep_veins_load_at_their_measured_sizes() -> Result<(), VeinError> {
        let set = VeinSet::atlas()?;
        assert_eq!(set.veins.len(), 6);
        let lateral = &set.veins[1];
        let d: Vec<f64> = lateral.radii.iter().map(|r| 2e3 * r).collect();
        assert!(d.iter().all(|d| (d - 2.82).abs() < 0.1), "{d:?}");
        let radial = &set.veins[3];
        let median = {
            let mut d: Vec<f64> = radial.radii.iter().map(|r| 2e3 * r).collect();
            d.sort_by(f64::total_cmp);
            d[d.len() / 2]
        };
        assert!((median - 1.30).abs() < 0.05, "{median}");
        for vein in &set.veins {
            assert!(vein.positions.iter().all(|p| p.y < set.heart_height));
        }
        Ok(())
    }

    /// Upright with the arm hanging and nothing outside, the deep veins are
    /// filled by the blood column: the forearm's, lower, more than the
    /// brachial pair, and all of them more than the upright pressure at
    /// heart level alone would fill them; supine at heart level, each at its
    /// reference size.
    #[test]
    fn the_hanging_arm_fills_its_deep_veins() -> Result<(), VeinError> {
        let set = VeinSet::atlas()?;
        let ratios: Vec<f64> = set
            .free()?
            .iter()
            .map(|s| s.volume / s.reference_volume)
            .collect();
        let at_heart = set.law.area_ratio(set.venous.at_heart_level - INTERSTITIAL);
        assert!(
            ratios.iter().all(|r| *r > at_heart && *r < 1.6),
            "{ratios:?}"
        );
        assert!(
            ratios[2..].iter().all(|r| *r > ratios[0].max(ratios[1])),
            "{ratios:?}"
        );
        let supine = set.clone().with_venous(VenousPressure::supine());
        // supine the arm lies at heart level: the column is the posture's, so
        // put every station at heart height
        let at_heart: Vec<Vec<Vector3<f64>>> = supine
            .veins
            .iter()
            .map(|v| {
                v.positions
                    .iter()
                    .map(|p| Vector3::new(p.x, supine.heart_height, p.z))
                    .collect()
            })
            .collect();
        let outside: Vec<Vec<f64>> = supine
            .veins
            .iter()
            .map(|v| vec![INTERSTITIAL; v.positions.len()])
            .collect();
        for state in supine.states(&at_heart, &outside)? {
            assert!((state.volume / state.reference_volume - 1.0).abs() < 1e-9);
        }
        Ok(())
    }
}
