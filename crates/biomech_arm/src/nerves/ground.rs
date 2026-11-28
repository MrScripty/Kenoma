//! The bed's ground moving with the tissue round the nerve (nerves round 3).
//!
//! In rounds 1 and 2 the bed a nerve slides against is carried by the bones:
//! its stations are on the bones, and between two stations the bed stretches
//! evenly. Where the tissue model has bodies round a nerve, the loose tissue
//! the nerve slides in moves with those bodies instead, and the muscles
//! slide along the bones as they shorten. So the bed's **ground** at a node
//! is taken from the tissue:
//!
//! - **binding** ([`TissueBinding`]), in the atlas pose the tissue's bodies
//!   are built in (the arm's reference pose): each node the bed grips is
//!   bound to the surface points of every body within the nerve's radius
//!   plus [`TISSUE_REACH`] of it, the rule the deep veins' wall reading uses
//!   (`crate::veins`, `VeinBinding`);
//! - **motion** ([`TissueMotion`]): in a later shape of the tissue, the
//!   node's ground moves by the mean displacement of its points since the
//!   atlas pose. Its component along the nerve's present course, measured
//!   from where the bone-carried bed puts the node, is the node's **ground
//!   offset** ([`super::bed::Layout::solve`]);
//! - a node with no body within reach keeps the bone-carried ground: the
//!   tissue model has no body there (the plexus, the forearm beyond the
//!   elbow's muscles, the hand).
//!
//! Between two recorded shapes the displacement is taken linearly over the
//! motion's steps (judgement: the recorded frames are 50 ms apart, a few
//! degrees of elbow motion). From the reference pose to a recording's first
//! frame the displacement grows linearly from nothing, since the bodies are
//! built in the reference pose.
//!
//! Still one-way: the nerves read the tissue and push nothing back.
//!
//! **What it does on the recorded curl** (`tests/nerves.rs`,
//! `the_bed_moves_with_the_tissue_on_the_recorded_curl`). The ground offsets
//! reach −61 to +31 mm, largest where a node is bound only to the belly of
//! the short head of biceps, which slides 3–6 cm up the humerus as it
//! shortens; nodes bound to brachialis move a few millimetres. In the living
//! bed (*f* = 0.05 N/m) that changes the excursions by at most 0.25 mm and
//! the peak strains by at most 0.1 %. Whether a sliding muscle belly is the
//! nerve's bed is a judgement the data do not settle: the median nerve at
//! the elbow moves and strains with neck motion while the biceps beside it
//! does not (`buenogracia2022`, abstract, 9 fresh-frozen limbs), so the two
//! slide on each other, but no measurement gives how far a muscle drags the
//! nerve's sheath.

use nalgebra::{DVector, Vector3};

use super::bed::NodePlace;
use super::{Beds, LineBed, NerveError, NerveSet, NerveState};
use crate::tissue_definition::TissueDefinition;
use crate::tissue_recording::Recording;
use crate::Arm;

/// How far beyond the nerve's own radius a body's surface still counts as
/// the nerve's bed, m: the 0.5 mm sheath of loose tissue round each bundle
/// (`volume-rules.toml`, `sheath_mm`, R14f 4.1, assumed) and 2 mm, about two
/// voxels of the volume (judgement), as the deep veins' wall reading has it
/// (`crate::veins::SHEATH` and `crate::veins::REACH`).
pub const TISSUE_REACH: f64 = 2.5e-3;

/// One node bound to the tissue.
#[derive(Clone, Debug, PartialEq)]
struct Bound {
    /// The surface points (body, vertex) within reach.
    points: Vec<(usize, usize)>,
    /// Their mean position in the atlas pose, world m.
    start: Vector3<f64>,
    /// The node's own position in the atlas pose, world m.
    at: Vector3<f64>,
}

/// The nodes of a set of nerve lines bound to the surfaces of the tissue's
/// bodies in the atlas pose.
#[derive(Clone, Debug, PartialEq)]
pub struct TissueBinding {
    /// One entry per node of the bed's layout.
    nodes: Vec<Option<Bound>>,
    /// The vertex count of each body's surface.
    vertices: Vec<usize>,
    /// For each line, the nodes the bed grips and how many are bound.
    counts: Vec<(String, usize, usize)>,
}

/// The tissue's displacement at each bound node in one shape of the tissue.
#[derive(Clone, Debug, PartialEq)]
pub struct TissueMotion {
    /// Each node's position in the atlas pose, where it is bound.
    at: Vec<Option<Vector3<f64>>>,
    /// Each bound node's tissue displacement since the atlas pose, world m.
    displacement: Vec<Option<Vector3<f64>>>,
}

impl TissueMotion {
    /// The displacement a fraction `t` of the way from `from` (the last
    /// pose's; none: nothing yet) to this one.
    pub(super) fn from(
        &self,
        from: &[Option<Vector3<f64>>],
        t: f64,
    ) -> Result<Vec<Option<Vector3<f64>>>, NerveError> {
        if from.len() != self.displacement.len() {
            return Err(NerveError::Tissue(format!(
                "a tissue motion of {} nodes for {}",
                self.displacement.len(),
                from.len()
            )));
        }
        Ok(self
            .displacement
            .iter()
            .zip(from)
            .map(|(target, last)| {
                target.map(|d| {
                    let last = last.unwrap_or_else(Vector3::zeros);
                    last + (d - last) * t
                })
            })
            .collect())
    }

    /// The largest displacement of any bound node, m.
    pub fn largest(&self) -> f64 {
        self.displacement
            .iter()
            .flatten()
            .fold(0.0, |a: f64, d| a.max(d.norm()))
    }
}

/// A node's position and unit tangent along its line, world m.
type NodePosition = (Vector3<f64>, Vector3<f64>);

/// A line's polyline with the chord arc of each station along it.
struct Course<'b> {
    polyline: &'b [Vector3<f64>],
    cumulative: Vec<f64>,
    stations: Vec<f64>,
}

impl<'b> Course<'b> {
    fn new(bed: &'b LineBed) -> Result<Self, NerveError> {
        let polyline = bed.polyline.as_slice();
        if polyline.len() < 2 {
            return Err(NerveError::Tissue("a line's course has no length".into()));
        }
        let mut cumulative = vec![0.0];
        for pair in polyline.windows(2) {
            let last = cumulative.last().copied().unwrap_or(0.0);
            cumulative.push(last + (pair[1] - pair[0]).norm());
        }
        // Each station is a vertex of the polyline; find them in order.
        let mut stations = Vec::with_capacity(bed.stations.len());
        let mut from = 0;
        for x in &bed.stations {
            let nearest = (from..polyline.len())
                .min_by(|&a, &b| {
                    let (da, db) = ((polyline[a] - x).norm(), (polyline[b] - x).norm());
                    da.total_cmp(&db)
                })
                .ok_or_else(|| NerveError::Tissue("a station lies off its line".into()))?;
            let exact = (from..polyline.len()).find(|&j| (polyline[j] - x).norm() < 1e-9);
            let j = exact.unwrap_or(nearest);
            stations.push(cumulative[j]);
            from = j;
        }
        Ok(Self {
            polyline,
            cumulative,
            stations,
        })
    }

    /// The point and unit tangent at a fraction of the way along span
    /// `span`.
    fn at(&self, span: usize, fraction: f64) -> Option<(Vector3<f64>, Vector3<f64>)> {
        let (a, b) = (*self.stations.get(span)?, *self.stations.get(span + 1)?);
        let chord = a + fraction * (b - a);
        let i = self
            .cumulative
            .partition_point(|&c| c <= chord)
            .clamp(1, self.cumulative.len() - 1);
        // The segment holding the point, stepping past any of no length.
        let mut k = i;
        while k + 1 < self.cumulative.len() && self.cumulative[k] - self.cumulative[k - 1] <= 0.0 {
            k += 1;
        }
        let (c0, c1) = (self.cumulative[k - 1], self.cumulative[k]);
        let (p0, p1) = (self.polyline[k - 1], self.polyline[k]);
        let length = c1 - c0;
        if length <= 0.0 {
            return None;
        }
        let t = ((chord - c0) / length).clamp(0.0, 1.0);
        Some((p0 + (p1 - p0) * t, (p1 - p0) / length))
    }
}

impl NerveSet {
    /// Each node's position and unit tangent where the bone-carried bed puts
    /// it, in the pose `beds` was taken in.
    fn node_positions(
        &self,
        beds: &Beds,
        places: &[Option<NodePlace>],
    ) -> Result<Vec<Option<NodePosition>>, NerveError> {
        let courses: Vec<Course> = beds.iter().map(Course::new).collect::<Result<_, _>>()?;
        let line_of: Vec<Option<usize>> = {
            let chains = self
                .lines
                .iter()
                .map(|l| l.chain)
                .max()
                .map_or(0, |c| c + 1);
            let mut map = vec![None; chains];
            for (i, line) in self.lines.iter().enumerate() {
                map[line.chain] = Some(i);
            }
            map
        };
        Ok(places
            .iter()
            .map(|place| {
                let p = (*place)?;
                let line = (*line_of.get(p.chain)?)?;
                courses.get(line)?.at(p.span, p.fraction)
            })
            .collect())
    }

    /// Each node's ground offset: the tissue's displacement `now` along the
    /// line's present course, measured from where the bone-carried bed puts
    /// the node. Zero where no tissue holds the node.
    pub(super) fn ground_offsets(
        &self,
        beds: &Beds,
        tissue: &TissueMotion,
        now: &[Option<Vector3<f64>>],
    ) -> Result<Vec<f64>, NerveError> {
        let places = self.layout.places();
        if tissue.at.len() != places.len() || now.len() != places.len() {
            return Err(NerveError::Tissue(
                "the tissue motion was bound to other nerve lines".into(),
            ));
        }
        let positions = self.node_positions(beds, &places)?;
        Ok((0..places.len())
            .map(|i| match (tissue.at[i], now[i], positions[i]) {
                (Some(x0), Some(d), Some((p, t))) => (x0 + d - p).dot(&t),
                _ => 0.0,
            })
            .collect())
    }

    /// The arm's pose in each frame of `recording`: the recorded coordinates
    /// set by name, the others at the reference pose.
    pub fn recording_poses(
        arm: &Arm,
        recording: &Recording,
    ) -> Result<Vec<DVector<f64>>, NerveError> {
        let index: Vec<usize> = recording
            .header
            .coordinates
            .iter()
            .map(|c| {
                arm.coordinate(c).ok_or_else(|| {
                    NerveError::Tissue(format!("the arm has no coordinate `{c}` of the recording"))
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(recording
            .frames
            .iter()
            .map(|f| {
                let mut q = arm.reference_pose();
                for (&i, &v) in index.iter().zip(&f.q) {
                    q[i] = v;
                }
                q
            })
            .collect())
    }

    /// The nerves followed from the reference pose through every frame of a
    /// recorded tissue run, with the bed's ground moving with the tissue
    /// round them (the default for a motion with tissue states, nerves
    /// round 3). `definition` is the tissue the run was made with, whose
    /// bodies are built in the atlas pose.
    pub fn follow_recording(
        &self,
        arm: &Arm,
        recording: &Recording,
        definition: &TissueDefinition,
    ) -> Result<Vec<NerveState>, NerveError> {
        let surfaces = reference_surfaces(definition, recording)?;
        let binding = TissueBinding::new(self, arm, &surfaces)?;
        let mut motion = self.motion();
        Self::recording_poses(arm, recording)?
            .iter()
            .zip(&recording.frames)
            .map(|(q, frame)| motion.move_with_tissue(arm, q, &binding.motion(&frame.surfaces)?))
            .collect()
    }

    /// As [`NerveSet::follow_recording`] with the bed's ground carried by
    /// the bones (rounds 1 and 2), for comparison.
    pub fn follow_recording_on_bones(
        &self,
        arm: &Arm,
        recording: &Recording,
    ) -> Result<Vec<NerveState>, NerveError> {
        let mut motion = self.motion();
        Self::recording_poses(arm, recording)?
            .iter()
            .map(|q| motion.move_to(arm, q))
            .collect()
    }
}

/// The surfaces of the bodies of `definition` in the atlas pose, checked
/// against the bodies `recording` names (each by name and vertex count).
pub fn reference_surfaces(
    definition: &TissueDefinition,
    recording: &Recording,
) -> Result<Vec<Vec<Vector3<f64>>>, NerveError> {
    recording
        .header
        .bodies
        .iter()
        .map(|body| {
            let muscle = definition.muscle(&body.name).ok_or_else(|| {
                NerveError::Tissue(format!(
                    "the tissue definition has no body `{}` of the recording",
                    body.name
                ))
            })?;
            if muscle.surface.vertices.len() != body.vertices {
                return Err(NerveError::Tissue(format!(
                    "body `{}` has {} vertices in the definition and {} in the recording",
                    body.name,
                    muscle.surface.vertices.len(),
                    body.vertices
                )));
            }
            Ok(muscle
                .surface
                .vertices
                .iter()
                .map(|v| Vector3::new(v[0], v[1], v[2]))
                .collect())
        })
        .collect()
}

impl TissueBinding {
    /// Binds every node the bed grips of `nerves` on `arm` to the bodies'
    /// `surfaces` in the atlas pose (the arm's reference pose), body by
    /// body, world m.
    pub fn new(
        nerves: &NerveSet,
        arm: &Arm,
        surfaces: &[Vec<Vector3<f64>>],
    ) -> Result<Self, NerveError> {
        let beds = nerves.beds(arm, &nerves.reference)?;
        let places = nerves.layout.places();
        let positions = nerves.node_positions(&beds, &places)?;
        let mut counts: Vec<(String, usize, usize)> = nerves
            .lines
            .iter()
            .map(|l| (l.file.name.clone(), 0, 0))
            .collect();
        let mut nodes = vec![None; places.len()];
        for (i, place) in places.iter().enumerate() {
            let (Some(place), Some((x, _))) = (place, positions[i]) else {
                continue;
            };
            if !nerves.layout.grips(i) {
                continue;
            }
            let Some(line) = nerves.lines.iter().position(|l| l.chain == place.chain) else {
                continue;
            };
            let Some(area) = nerves.lines[line].area else {
                continue;
            };
            counts[line].1 += 1;
            let reach = (area / std::f64::consts::PI).sqrt() + TISSUE_REACH;
            let points: Vec<(usize, usize)> = surfaces
                .iter()
                .enumerate()
                .flat_map(|(b, s)| {
                    s.iter()
                        .enumerate()
                        .filter(move |(_, p)| (*p - x).norm() <= reach)
                        .map(move |(v, _)| (b, v))
                })
                .collect();
            if points.is_empty() {
                continue;
            }
            let start = points
                .iter()
                .map(|&(b, v)| surfaces[b][v])
                .sum::<Vector3<f64>>()
                / points.len() as f64;
            counts[line].2 += 1;
            nodes[i] = Some(Bound {
                points,
                start,
                at: x,
            });
        }
        Ok(Self {
            nodes,
            vertices: surfaces.iter().map(Vec::len).collect(),
            counts,
        })
    }

    /// For each line: its name, the nodes the bed grips, and how many of
    /// them have tissue within reach.
    pub fn counts(&self) -> &[(String, usize, usize)] {
        &self.counts
    }

    /// The tissue's displacement at each bound node when the bodies'
    /// surfaces are at `surfaces` (as recorded in a frame).
    pub fn motion(&self, surfaces: &[Vec<Vector3<f64>>]) -> Result<TissueMotion, NerveError> {
        let shapes: Vec<usize> = surfaces.iter().map(Vec::len).collect();
        if shapes != self.vertices {
            return Err(NerveError::Tissue(
                "the surfaces are not those the nerves were bound to".into(),
            ));
        }
        let displacement = self
            .nodes
            .iter()
            .map(|node| {
                node.as_ref().map(|b| {
                    let now = b
                        .points
                        .iter()
                        .map(|&(body, v)| surfaces[body][v])
                        .sum::<Vector3<f64>>()
                        / b.points.len() as f64;
                    now - b.start
                })
            })
            .collect();
        Ok(TissueMotion {
            at: self
                .nodes
                .iter()
                .map(|n| n.as_ref().map(|b| b.at))
                .collect(),
            displacement,
        })
    }
}
