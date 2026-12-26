//! The arm moved at its joints.
//!
//! The bones go where the model's joints put them, with the shoulder blade
//! and the collar bone turning as the arm is raised
//! ([`biomech_arm::girdle`]). Each muscle the model has follows the line the
//! model pulls it along: the line's length in the pose is the muscle's, and
//! the muscle takes up the change where it is thickest (its belly) and
//! hardly at all where it is thin (its tendons), growing thicker as it
//! shortens so that its volume stays. Each slice across it turns as one piece
//! with the line, which is eased round a corner tighter than the muscle is
//! thick there, and where it is attached to a bone it goes with the bone.
//! Everything else is carried by what it lies on: ligaments and the other muscles by the bones they join, and
//! vessels, nerves, fat, fascia and skin by the muscles and bones under
//! them, evened out so that they spread over two muscles that slide past each
//! other, and the fascia, fat and skin are then laid over it all
//! ([`super::drape`]).
//!
//! So where a muscle goes, how long it is and which way it pulls are the
//! model's. Its outline is a drawing: nothing here is pressed aside, and
//! neighbours may run into each other in a bent joint.
//!
//! The atlas was drawn with the shoulder blade and the collar bone higher
//! and further back than living people hold them at rest. The model holds
//! them where they were measured, so the arm stands a little lower at rest
//! here than in the atlas's pose.

// Bodies, samples, nodes and vertices are numbered by lists built here.
#![allow(clippy::indexing_slicing)]

use std::collections::HashSet;
use std::ops::Range;
use std::sync::Arc;

use biomech::model::Tendon;
use biomech::multibody::Multibody;
use biomech::path::MusclePath;
use biomech_arm::{Arm, Girdle};
use glam::{Quat, Vec3, Vec4};
use nalgebra::{DVector, Rotation3, UnitQuaternion, Vector3};

use super::ball::Ball;
use super::catalogue::{levers, CatalogueError, Lever, Region, Structure, System, TUBE_SIDES};
use super::drape::Drape;
use super::film::Film;
use super::near::Near;

/// Spacing of the places along a muscle's line that carry it, metres.
const SAMPLE_STEP: f32 = 0.005;
/// How gradually a point passes from one place on a line to the next, metres.
const LINE_SPREAD: f32 = 0.010;
/// Spacing of the places on muscles and bones that carry what lies on them.
const NODE_STEP: f32 = 0.008;
/// How gradually a point of a layer passes from one of those to the next.
const NODE_SPREAD: f32 = 0.006;
/// The same for vessels and nerves: wider than they are, so that all sides
/// of one go the same way.
const CORD_SPREAD: f32 = 0.014;
/// Over what length a nerve of the shoulder passes from the plexus it leaves
/// to its own muscles and the bones, and from those to the muscle it ends in,
/// metres.
const LEAVING: f32 = 0.030;
/// A share this small of the largest is none.
const LEAST_SHARE: f32 = 0.05;
/// Distance from a bone within which a point is as good as on it, metres.
const ON_BONE: f32 = 0.002;
/// Distance from a bone it is attached to at which a muscle is free of it.
const OFF_BONE: f32 = 0.012;
/// Most bodies that carry one point together.
const MOST_CARRIERS: usize = 4;
/// The share of a capsule's strand, from the blade, over which the blade's
/// hold on it lets go.
const HELD: f32 = 0.1;
/// The lip of the shoulder's socket, which the capsule goes round.
const LABRUM: &str = "glenoid_labrum";
/// Most threads used at once.
const MOST_THREADS: usize = 8;

/// One of the joint movements the model has.
#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    /// The model's name for it.
    pub id: String,
    pub label: &'static str,
    /// Degrees; the least and the most the model's joint reaches.
    pub range: [f32; 2],
}

/// What a muscle unit does in a pose.
#[derive(Clone, Debug)]
pub struct UnitPose {
    /// Its path's length, metres, and in the resting pose.
    pub length: f64,
    pub rest_length: f64,
    /// The length of its relaxed fibres as a multiple of their best length.
    pub fibres: f64,
    pub levers: Vec<Lever>,
}

/// A turn and then a shift.
#[derive(Clone, Copy, Debug)]
struct Place {
    turn: Quat,
    shift: Vec3,
}

/// The shares of the bodies that carry a point; unused ones are zero.
type Carriers = [(u8, f32); MOST_CARRIERS];

/// For each point, a run of places that carry it, with their shares.
#[derive(Default)]
pub(super) struct Shares {
    ends: Vec<u32>,
    of: Vec<(u32, f32)>,
}

impl Shares {
    pub(super) fn push(&mut self, found: &[(u32, f32)]) {
        let whole: f32 = found.iter().map(|f| f.1).sum();
        self.of.extend(found.iter().map(|(k, w)| (*k, w / whole)));
        self.ends.push(self.of.len() as u32);
    }

    pub(super) fn run(&self, point: usize) -> &[(u32, f32)] {
        let start = point.checked_sub(1).map_or(0, |k| self.ends[k] as usize);
        &self.of[start..self.ends[point] as usize]
    }
}

/// What carries a structure.
enum Carried {
    /// The trunk, which stays.
    Still,
    Body(usize),
    /// Several bodies, each point by those it is near.
    Bodies(Vec<Carriers>),
    /// The bones a ligament joins. Its fibres run straight between them, so
    /// a point goes to the straight line between where each would take it.
    Between(Vec<Carriers>),
    /// The capsule of a joint and its ligaments, which go round the ball: the
    /// two bones, how far each reaches from the ball's middle (of the first
    /// only the lip of its socket), and how far each point is from the first
    /// to the second. A point is turned about the ball's middle that much of
    /// the way, and lies on them if that would take it inside.
    Round([usize; 2], Arc<[Ball; 2]>, Vec<f32>),
    /// The lines of a muscle, or of the tendons in a sheath, and for each
    /// point the bone it is attached to and how firmly (0 to 1).
    Line(Shares, Vec<(u8, f32)>),
    /// The muscles and bones under it.
    Under(Shares),
}

/// A place on a muscle's line in the atlas's pose.
#[derive(Clone, Copy)]
struct Sample {
    at: Vec3,
    along: Vec3,
    /// How thick the muscle is there: the mean square distance of its
    /// surface from the line.
    thickness: f32,
    /// How readily it shortens, against the line's other places.
    yields: f32,
    /// The bodies it turns with.
    carriers: Carriers,
}

/// A line of one of the model's muscle units: its path, or one of the strands
/// that share its pull where it fans out, as pectoralis major does over the
/// chest.
struct Line {
    /// The unit's number in the model.
    muscle: usize,
    /// Which of the path's parts it is; `None` for the path's own line.
    strand: Option<usize>,
    samples: Range<usize>,
    step: f32,
    /// How many times it is eased, and how much each time at each place: a
    /// muscle's bulk does not follow a corner tighter than the muscle is
    /// thick there, but its tendon does.
    ease: (usize, Vec<f32>),
    /// The bodies its ends are attached to.
    ends: [usize; 2],
}

/// A place on a muscle's or bone's surface that carries what lies on it.
#[derive(Clone, Copy)]
struct Node {
    structure: u32,
    point: u32,
}

/// How each structure is carried when the joints move.
pub struct Motion {
    arm: Arm,
    joints: Vec<Joint>,
    /// Every surface as the atlas has it.
    rest: Vec<Vec<[f32; 3]>>,
    carried: Vec<Carried>,
    samples: Vec<Sample>,
    lines: Vec<Line>,
    nodes: Vec<Node>,
    /// How the coverings lie over what they cover.
    drape: Option<Drape>,
    /// The coverings, which settle where they are drawn out.
    films: Vec<Option<Film>>,
    /// The bodies that carry the points of the limb's line.
    axis: Vec<(Vec3, usize)>,
    rest_lengths: Vec<f64>,
}

/// Everything that depends on the joints' angles.
pub struct Pose {
    places: Vec<Place>,
    /// Where the slice at each sample goes, and how much thicker the muscle
    /// is there.
    samples: Vec<(Place, f32)>,
    nodes: Vec<(Vec3, Quat)>,
    /// How far each place on the deep fascia is lifted.
    lifts: Vec<Vec3>,
    /// Where each of them then is, and how it is turned.
    sheet: Vec<(Vec3, Quat)>,
    units: Vec<(String, UnitPose)>,
    /// The line through the limb.
    pub axis: Vec<Vec3>,
}

impl Pose {
    /// What the model's muscle `name` does in the pose.
    pub fn unit(&self, name: &str) -> Option<&UnitPose> {
        self.units.iter().find(|(n, _)| n == name).map(|(_, u)| u)
    }
}

fn model(error: impl std::fmt::Display) -> CatalogueError {
    CatalogueError::Model(error.to_string())
}

fn joint_label(id: &str) -> Option<&'static str> {
    Some(match id {
        "shoulder_flexion" => "Arm forwards",
        "shoulder_abduction" => "Arm sideways",
        "shoulder_rotation" => "Arm turned inwards",
        "elbow_flexion" => "Elbow bent",
        "forearm_pronation" => "Palm turned down",
        "wrist_flexion" => "Wrist bent to the palm",
        "wrist_deviation" => "Hand tilted to the little finger",
        _ => return None,
    })
}

fn vec(v: &Vector3<f64>) -> Vec3 {
    Vec3::new(v.x as f32, v.y as f32, v.z as f32)
}

/// Runs `work` over `0..count` on a few threads; results in order.
pub(super) fn shared_out<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(MOST_THREADS);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut done: Vec<(usize, T)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if index >= count {
                            return mine;
                        }
                        mine.push((index, work(index)));
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| match worker.join() {
                Ok(mine) => mine,
                // A panic in a worker is a panic here.
                Err(panic) => std::panic::resume_unwind(panic),
            })
            .collect()
    });
    done.sort_unstable_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, value)| value).collect()
}

/// Runs `work` over `0..count`, many at a time, on a few threads.
pub(super) fn each<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    /// How many one thread takes at a time.
    const BATCH: usize = 1024;
    let batches = shared_out(count.div_ceil(BATCH), |batch| {
        let start = batch * BATCH;
        let end = (start + BATCH).min(count);
        (start..end).map(&work).collect::<Vec<T>>()
    });
    batches.into_iter().flatten().collect()
}

/// The points at the distances `at` (in order) along a line through `points`.
fn along(points: &[Vec3], at: impl Iterator<Item = f32>) -> Vec<Vec3> {
    let mut span = 0;
    let mut before = 0.0;
    at.map(|wanted| loop {
        let (from, to) = (points[span], points[span + 1]);
        let length = from.distance(to);
        if wanted <= before + length || span + 2 == points.len() {
            return from.lerp(to, ((wanted - before) / length.max(f32::EPSILON)).min(1.0));
        }
        before += length;
        span += 1;
    })
    .collect()
}

fn length(points: &[Vec3]) -> f32 {
    points
        .windows(2)
        .map(|ends| ends[0].distance(ends[1]))
        .sum()
}

/// How far a line's samples lie along it when its length changes by
/// `change`, and how much longer it has become at each: the change is shared
/// out by thickness.
fn stretch(thickness: &[f32], step: f32, change: f32) -> Vec<(f32, f32)> {
    let spans = || thickness.windows(2).map(|ends| (ends[0] + ends[1]) * 0.5);
    let most = thickness.iter().copied().fold(0.0, f32::max);
    let mut rate = change / (spans().sum::<f32>() * step);
    let mut even = 0.0;
    // Where the thickest part alone cannot give way enough, or nothing is
    // known of the thickness, all of the line does alike.
    if !rate.is_finite() || rate * most < -0.9 {
        even = change / (step * (thickness.len() - 1) as f32);
        rate = 0.0;
    }
    let stretch = |thickness: f32| 1.0 + even + rate * thickness;
    let mut reached = 0.0;
    let mut found = vec![(0.0, stretch(thickness[0]))];
    for (span, end) in spans().zip(&thickness[1..]) {
        reached += step * stretch(span);
        found.push((reached, stretch(*end)));
    }
    found
}

/// An average of places in the making (dual quaternions, so that what
/// crosses a turned joint, or a twist, is not pinched).
#[derive(Default)]
struct Mean {
    turn: Vec4,
    shift: Vec4,
}

impl Mean {
    fn add(&mut self, place: Place, share: f32) {
        let turn = Vec4::from(place.turn);
        let half = Quat::from_vec4((place.shift * 0.5).extend(0.0)) * place.turn;
        self.turn += turn * share;
        self.shift += Vec4::from(half) * share;
    }

    fn place(self) -> Place {
        let size = self.turn.length();
        let turn = Quat::from_vec4(self.turn / size);
        let shift = Quat::from_vec4(self.shift / size) * turn.conjugate() * 2.0;
        Place {
            turn,
            shift: Vec3::new(shift.x, shift.y, shift.z),
        }
    }
}

/// The bodies' places averaged by `carriers`.
fn blend(places: &[Place], carriers: &Carriers) -> Place {
    let mut mean = Mean::default();
    for &(body, share) in carriers.iter().filter(|c| c.1 > 0.0) {
        mean.add(places[usize::from(body)], share);
    }
    mean.place()
}

/// How far down the limb a body is. A muscle passes every body between its
/// ends; the collar bone and the shoulder blade lie side by side.
fn rank(body: &str) -> u8 {
    match body {
        "thorax" => 0,
        "clavicle" | "scapula" => 1,
        "humerus" => 2,
        "ulna" => 3,
        "radius" => 4,
        "proximal_row" | "pisiform" => 5,
        _ => 6,
    }
}

/// Reads the arm's bones as places to be near to.
struct Bones(Vec<Near>);

impl Bones {
    /// The bone each point of a muscle is attached to, and how firmly.
    ///
    /// The model's paths end at the middle of the area of attachment, so
    /// the area reaches as far along the muscle from there as the muscle
    /// goes on beyond it. Further along, a muscle only passes its bone.
    ///
    /// What a muscle has beyond the end of its path goes with the bone the
    /// path ends on, near it or not: palmaris longus is pulled along a line
    /// to the edge of the palm, and its sheet goes on for 6 cm over the
    /// tendons there. The line has nothing to say about that part.
    fn held(&self, muscle: &Structure, units: &[&Line], samples: &[Sample]) -> Vec<(u8, f32)> {
        let mut held = vec![(0, 0.0); muscle.positions.len()];
        let points: Vec<Vec3> = muscle
            .positions
            .iter()
            .map(|p| Vec3::from_array(*p))
            .collect();
        // Which unit each point belongs to.
        let unit_of: Vec<Option<usize>> = points
            .iter()
            .map(|point| {
                let off = |unit: &&Line| {
                    let slices = samples[unit.samples.clone()].iter();
                    slices
                        .map(|s| s.at.distance_squared(*point))
                        .fold(f32::INFINITY, f32::min)
                };
                let offs = units.iter().map(off).enumerate();
                offs.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(k, _)| k)
            })
            .collect();
        for (number, unit) in units.iter().enumerate() {
            let (first, last) = (samples[unit.samples.start], samples[unit.samples.end - 1]);
            for (end, body, onwards) in [
                (first.at, unit.ends[0], -first.along),
                (last.at, unit.ends[1], last.along),
            ] {
                let near: Vec<(usize, f32, f32)> = (0..points.len())
                    .filter(|k| unit_of[*k] == Some(number))
                    .filter_map(|k| {
                        let off = self.0[body].nearest(points[k])?.1.sqrt();
                        (off < OFF_BONE).then(|| (k, off, (points[k] - end).dot(onwards)))
                    })
                    .collect();
                let reach = near.iter().map(|n| n.2).fold(0.0, f32::max);
                for (k, off, beyond) in near {
                    let firmly = fade(off, ON_BONE, OFF_BONE)
                        * fade(-beyond, reach, reach + OFF_BONE - ON_BONE);
                    if firmly > held[k].1 {
                        held[k] = (body as u8, firmly);
                    }
                }
                // Beyond is where the end is the nearest of the whole path: the
                // long head of biceps turns over the shoulder, and its belly
                // lies behind the place it starts from.
                let slices = &samples[unit.samples.clone()];
                for k in (0..points.len()).filter(|k| unit_of[*k] == Some(number)) {
                    let square = end.distance_squared(points[k]);
                    let nearest = |s: &Sample| s.at.distance_squared(points[k]) >= square;
                    if !slices.iter().all(nearest) {
                        continue;
                    }
                    let beyond = (points[k] - end).dot(onwards);
                    let firmly = 1.0 - fade(beyond, 0.0, LINE_SPREAD);
                    if firmly > held[k].1 {
                        held[k] = (body as u8, firmly);
                    }
                }
            }
        }
        held
    }

    /// The shares of `bodies` in carrying `point`: the nearer its bone, the
    /// more, and on a bone that bone alone.
    fn carriers(&self, bodies: &[usize], point: Vec3) -> Carriers {
        let mut found: Vec<(u8, f32)> = bodies
            .iter()
            .filter_map(|body| {
                let (_, square) = self.0[*body].nearest(point)?;
                let near = square + ON_BONE * ON_BONE;
                Some((*body as u8, 1.0 / (near * near)))
            })
            .collect();
        found.sort_by(|a, b| b.1.total_cmp(&a.1));
        found.truncate(MOST_CARRIERS);
        let whole: f32 = found.iter().map(|f| f.1).sum();
        let mut carriers = [(0, 0.0); MOST_CARRIERS];
        for (slot, (body, share)) in carriers.iter_mut().zip(found) {
            *slot = (body, share / whole);
        }
        carriers
    }
}

impl Motion {
    /// Works out what carries each of the catalogue's structures. `axis` is
    /// the line through the limb.
    pub fn of(structures: &[Structure], axis: &[Vec3]) -> Result<Self, CatalogueError> {
        let arm = Arm::atlas_with(Tendon::Rigid, Girdle::Rhythm).map_err(model)?;
        let body = |name: &str| {
            arm.bodies
                .iter()
                .position(|b| b.name == name)
                .ok_or_else(|| model(format!("the arm has no body `{name}`")))
        };
        let joints = arm
            .coordinates
            .iter()
            .map(|coordinate| {
                Ok(Joint {
                    id: coordinate.name.clone(),
                    label: joint_label(&coordinate.name).ok_or_else(|| {
                        model(format!("the view does not know `{}`", coordinate.name))
                    })?,
                    range: coordinate.range.map(|angle| angle.to_degrees() as f32),
                })
            })
            .collect::<Result<Vec<_>, CatalogueError>>()?;
        let (thorax, humerus) = (body("thorax")?, body("humerus")?);
        let (ulna, radius, hand) = (body("ulna")?, body("radius")?, body("hand")?);

        // The later bodies take the collar bone and the blade off the trunk.
        let bone_of = |structure: &Structure| {
            arm.bodies
                .iter()
                .rposition(|b| b.meshes.contains(&structure.id))
                .unwrap_or(if structure.region == Region::Hand {
                    hand
                } else {
                    thorax
                })
        };
        let skeleton = |s: &Structure| !s.lifts();
        let mut surfaces: Vec<Vec<Vec3>> = vec![Vec::new(); arm.bodies.len()];
        for structure in structures.iter().filter(|s| skeleton(s)) {
            surfaces[bone_of(structure)]
                .extend(structure.positions.iter().map(|p| Vec3::from_array(*p)));
        }
        let bones = Bones(shared_out(surfaces.len(), |k| {
            Near::new(surfaces[k].iter().copied())
        }));

        // The lines as they lie in the atlas's pose: the model with its
        // shoulder blade where the atlas has it.
        let drawn = Arm::atlas_as_drawn(Tendon::Rigid).map_err(model)?;
        let pose = drawn.reference_pose();
        let mut samples = Vec::new();
        let mut lines = Vec::new();
        let mut line_of =
            |muscle: usize, strand: Option<usize>| -> Result<Option<usize>, CatalogueError> {
                let unit = &arm.model.muscles()[muscle].name;
                let was = drawn.model.muscles().iter().position(|m| &m.name == unit);
                let points: Vec<Vec3> = if let Some(was) = was {
                    let path = &drawn.model.muscles()[was].path;
                    strand_points(path, strand, drawn.model.skeleton(), &pose)?
                } else {
                    // The drawn arm has no muscles of the shoulder blade. Where
                    // one runs straight its points are enough; one that runs
                    // round the ribs is left for the bones to carry.
                    let path = &arm.model.muscles()[muscle].path;
                    if !path.wraps().is_empty() {
                        return Ok(None);
                    }
                    let points = path.points().iter().filter_map(|point| {
                        let body = arm.bodies.iter().rfind(|b| b.link == point.link)?;
                        Some(vec(&(body.reference_origin + point.location)))
                    });
                    points.collect()
                };
                let path = strand_of(&arm.model.muscles()[muscle].path, strand).points();
                let whole = length(&points);
                let spans = (whole / SAMPLE_STEP).ceil().max(1.0);
                let step = whole / spans;
                let places = along(&points, (0..=spans as usize).map(|k| k as f32 * step));
                let start = samples.len();
                for k in 0..places.len() {
                    let (before, after) = (k.saturating_sub(1), (k + 1).min(places.len() - 1));
                    samples.push(Sample {
                        at: places[k],
                        along: (places[after] - places[before]).normalize_or(Vec3::NEG_Y),
                        thickness: 0.0,
                        yields: 0.0,
                        carriers: [(0, 0.0); MOST_CARRIERS],
                    });
                }
                let mut ends = [path.first(), path.last()].map(|point| {
                    let link = point.map(|p| p.link);
                    let body = arm.bodies.iter().rposition(|b| Some(b.link) == link);
                    body.unwrap_or(thorax)
                });
                if strand.is_some() {
                    ends.reverse();
                }
                lines.push(Line {
                    muscle,
                    strand,
                    samples: start..samples.len(),
                    step,
                    ease: (0, Vec::new()),
                    ends,
                });
                Ok(Some(lines.len() - 1))
            };
        let lines_of: Vec<Vec<usize>> = structures
            .iter()
            .map(|structure| {
                let muscles = arm.model.muscles();
                let units = structure.units.iter();
                units
                    .filter_map(|unit| muscles.iter().position(|m| m.name == unit.muscle))
                    .flat_map(|muscle| {
                        let parts = muscles[muscle].path.parts().iter().enumerate();
                        // A negative share takes some of the pull off the
                        // path's own line, or rides on another tendon.
                        let strands = parts.filter(|(_, part)| part.share > 0.0);
                        std::iter::once(None)
                            .chain(strands.map(|(k, _)| Some(k)))
                            .map(move |strand| (muscle, strand))
                    })
                    .filter_map(|(muscle, strand)| line_of(muscle, strand).transpose())
                    .collect()
            })
            .collect::<Result<_, _>>()?;

        let order: Vec<u8> = arm.bodies.iter().map(|b| rank(&b.name)).collect();
        // The bodies a muscle unit runs over, and those between its ends.
        let bodies_of = |structure: &Structure| -> Vec<usize> {
            let mut over: Vec<usize> = Vec::new();
            for unit in &structure.units {
                let muscles = arm.model.muscles();
                for muscle in muscles.iter().filter(|m| m.name == unit.muscle) {
                    let points = muscle.path.points().iter().map(|p| p.link);
                    let links = points.chain(muscle.path.wraps().iter().map(|w| w.link));
                    over.extend(links.filter_map(|l| arm.bodies.iter().rposition(|b| b.link == l)));
                }
            }
            let ends = over.iter().map(|b| order[*b]);
            if let (Some(first), Some(last)) = (ends.clone().min(), ends.max()) {
                over.extend(
                    (0..order.len()).filter(|b| order[*b] > first.max(1) && order[*b] < last),
                );
            }
            over.sort_unstable();
            over.dedup();
            over
        };
        for (structure, lines_here) in structures.iter().zip(&lines_of) {
            let numbers: Vec<usize> = lines_here
                .iter()
                .flat_map(|line| lines[*line].samples.clone())
                .collect();
            thicken(structure, &mut samples, &numbers);
            for line in lines_here {
                let line = &mut lines[*line];
                let slices = &mut samples[line.samples.clone()];
                let thickest = slices.iter().map(|s| s.thickness).fold(0.0, f32::max);
                line.ease = (
                    (2.0 * thickest / (line.step * line.step)).round() as usize,
                    slices
                        .iter()
                        .map(|s| s.thickness / thickest.max(f32::MIN_POSITIVE))
                        .collect(),
                );
                // The flesh beyond an end cannot shorten with the line, so
                // the line gives way less and less towards that end.
                let (first, last) = (slices[0], slices[slices.len() - 1]);
                let over = [(first.at, -first.along), (last.at, last.along)]
                    .map(|(end, onwards)| overhang(structure, slices, end, onwards));
                let whole = slices.len() - 1;
                for (k, slice) in slices.iter_mut().enumerate() {
                    let from = |count: usize, over: f32| {
                        1.0 - fade(count as f32 * line.step, 0.0, 2.0 * over.max(line.step))
                    };
                    slice.yields = slice.thickness * from(k, over[0]).min(from(whole - k, over[1]));
                }
                let mut places: Vec<Vec3> = slices.iter().map(|s| s.at).collect();
                ease(&mut places, &line.ease);
                for (k, slice) in slices.iter_mut().enumerate() {
                    slice.at = places[k];
                    slice.along = heading(&places, k).unwrap_or(slice.along);
                }
            }
            let bodies = bodies_of(structure);
            for number in numbers {
                let slice = &mut samples[number];
                slice.carriers = bones.carriers(&bodies, slice.at);
                // Between the elbow and the wrist the flesh is wrung: it
                // turns with the radius the more, the nearer the wrist,
                // whichever of the two bones it lies on.
                let (elbow, wrist) = (axis[1], axis[2]);
                let down = (slice.at - elbow).dot(wrist - elbow) / elbow.distance_squared(wrist);
                let down = down.clamp(0.0, 1.0);
                let two = [ulna as u8, radius as u8];
                let forearm = slice.carriers.iter().filter(|c| two.contains(&c.0));
                let whole: f32 = forearm.map(|c| c.1).sum();
                let others = slice.carriers.iter().filter(|c| !two.contains(&c.0));
                let mut shared: Vec<(u8, f32)> = others.copied().filter(|c| c.1 > 0.0).collect();
                shared.sort_by(|a, b| b.1.total_cmp(&a.1));
                shared.truncate(MOST_CARRIERS - 2);
                shared.push((two[0], whole * (1.0 - down)));
                shared.push((two[1], whole * down));
                shared.resize(MOST_CARRIERS, (0, 0.0));
                slice.carriers.copy_from_slice(&shared);
            }
        }
        let middle = vec(&arm.bodies[humerus].reference_origin);
        let reach_of = |found: Option<&Structure>| match found {
            Some(of) => Ok(Ball::new(middle, &of.positions, &of.triangles)),
            None => Err(model("the view lacks a part of the shoulder joint")),
        };
        let balls = Arc::new([
            reach_of(structures.iter().find(|s| s.id == LABRUM))?,
            reach_of(
                structures
                    .iter()
                    .find(|s| s.system == System::Bone && bone_of(s) == humerus),
            )?,
        ]);
        let carried: Vec<Carried> = shared_out(structures.len(), |index| {
            let structure = &structures[index];
            let by = |bodies: &[usize]| -> Vec<Carriers> {
                let points = structure.positions.iter();
                points
                    .map(|p| bones.carriers(bodies, Vec3::from_array(*p)))
                    .collect()
            };
            if skeleton(structure) {
                return match bone_of(structure) {
                    body if body == thorax => Carried::Still,
                    body => Carried::Body(body),
                };
            }
            if let Some(joins) = &structure.joins {
                if !joins.wraps.is_empty() {
                    // A sheath goes as its tendons do.
                    let held = structures.iter().zip(&lines_of);
                    let numbers: Vec<usize> = held
                        .filter(|(tendon, _)| joins.wraps.contains(&tendon.id))
                        .flat_map(|(_, of)| of.iter().flat_map(|l| lines[*l].samples.clone()))
                        .collect();
                    let free = vec![(0, 0.0); structure.positions.len()];
                    return Carried::Line(on_line(structure, &samples, &numbers), free);
                }
                let on = |name: &String| arm.bodies.iter().rposition(|b| &b.name == name);
                return match [&joins.bones[0], &joins.bones[1]].map(on) {
                    [Some(one), Some(other)] if one != other && other == humerus => {
                        Carried::Round([one, other], Arc::clone(&balls), joins.along.clone())
                    }
                    // A band across a joint, not from bone to bone.
                    [Some(one), Some(other)] if one != other && joins.along.is_empty() => {
                        Carried::Bodies(by(&[ulna, one, other]))
                    }
                    [Some(one), Some(other)] if one != other => {
                        let shared = joins.along.iter().map(|&far| {
                            let mut carriers = [(0, 0.0); MOST_CARRIERS];
                            carriers[0] = (one as u8, 1.0 - far);
                            carriers[1] = (other as u8, far);
                            carriers
                        });
                        Carried::Between(shared.collect())
                    }
                    [Some(one), _] => Carried::Body(one),
                    _ => Carried::Still,
                };
            }
            match (structure.system, structure.region) {
                (System::Muscle, _) if !structure.units.is_empty() => {
                    let numbers: Vec<usize> = lines_of[index]
                        .iter()
                        .flat_map(|line| lines[*line].samples.clone())
                        .collect();
                    if numbers.is_empty() {
                        Carried::Bodies(by(&bodies_of(structure)))
                    } else {
                        let units: Vec<&Line> =
                            lines_of[index].iter().map(|line| &lines[*line]).collect();
                        Carried::Line(
                            on_line(structure, &samples, &numbers),
                            bones.held(structure, &units, &samples),
                        )
                    }
                }
                (System::Muscle | System::Ligament, Region::Hand) => Carried::Body(hand),
                (System::Muscle, Region::Trunk) => Carried::Still,
                (System::Muscle, _) => Carried::Bodies(by(&[humerus, ulna, radius, hand])),
                (System::Ligament, _) => Carried::Between(by(&[humerus, ulna, radius, hand])),
                (System::Cartilage, _) => {
                    let near = bones.carriers(&[humerus, ulna, radius], structure.centre);
                    Carried::Body(usize::from(near[0].0))
                }
                _ => Carried::Under(Shares::default()),
            }
        });
        let mut motion = Self {
            axis: axis
                .iter()
                .copied()
                .zip([humerus, ulna, hand, hand])
                .collect(),
            rest: structures.iter().map(|s| s.positions.clone()).collect(),
            nodes: nodes_on(structures, &carried),
            drape: Drape::of(structures),
            films: shared_out(structures.len(), |k| {
                let structure = &structures[k];
                let covers = matches!(
                    structure.system,
                    System::Skin | System::Fat | System::Fascia
                );
                (covers && structure.region == Region::Along)
                    .then(|| Film::of(&structure.positions, &structure.triangles))
            }),
            rest_lengths: Vec::new(),
            arm,
            joints,
            carried,
            samples,
            lines,
        };
        motion.lie_on_nodes(structures);
        let resting = motion.arm.reference_pose();
        motion.rest_lengths = motion
            .arm
            .model
            .muscles()
            .iter()
            .map(|m| {
                let state = m.path.state(motion.arm.model.skeleton(), &resting);
                state.map(|s| s.length).map_err(model)
            })
            .collect::<Result<_, _>>()?;
        Ok(motion)
    }

    /// The nodes that a nerve of the shoulder keeps to: those on the muscles
    /// it drives and on the bones; and of them those on the muscle it ends
    /// in. The muscles it only passes slide over it, as latissimus dorsi does
    /// over the long thoracic nerve.
    fn own_nodes(&self, structures: &[Structure], nerve: usize) -> Option<[Vec<u32>; 2]> {
        let nerve = &structures[nerve];
        nerve.leaves.as_ref()?;
        let end = nerve.positions.last().copied().map(Vec3::from)?;
        let on = |node: &Node| &structures[node.structure as usize];
        let away = |node: &Node| {
            let at = Vec3::from(on(node).positions[node.point as usize]);
            at.distance_squared(end)
        };
        let driven = self.nodes.iter().filter(|n| on(n).driven_by(&nerve.id));
        let last = driven.min_by(|a, b| away(a).total_cmp(&away(b)))?;
        let numbers = |keep: &dyn Fn(&Node) -> bool| -> Vec<u32> {
            let nodes = self.nodes.iter().zip(0..);
            nodes.filter(|(n, _)| keep(n)).map(|(_, k)| k).collect()
        };
        Some([
            numbers(&|n| on(n).system == System::Bone || on(n).driven_by(&nerve.id)),
            numbers(&|n| n.structure == last.structure),
        ])
    }

    /// Finds the nodes under every point of the coverings, vessels and
    /// nerves.
    fn lie_on_nodes(&mut self, structures: &[Structure]) {
        let place = |node: &Node| {
            Vec3::from_array(structures[node.structure as usize].positions[node.point as usize])
        };
        let near = Near::new(self.nodes.iter().map(place));
        let bound = shared_out(self.carried.len(), |index| {
            let Carried::Under(_) = self.carried[index] else {
                return None;
            };
            let spread = match structures[index].system {
                System::Skin | System::Fat | System::Fascia | System::Sheath => NODE_SPREAD,
                _ => CORD_SPREAD,
            };
            let reach = -2.0 * spread * spread * LEAST_SHARE.ln();
            // The places of `among` near a point, their shares adding up to
            // `whole`.
            let find = |among: &Near, point: Vec3, whole: f32, found: &mut Vec<(u32, f32)>| {
                let first = found.len();
                let nearest = among.nearest(point).map_or(0.0, |n| n.1);
                among.within(point, nearest + reach, |node, square| {
                    found.push((node, share(square - nearest, spread)));
                });
                let sum: f32 = found[first..].iter().map(|f| f.1).sum();
                for (_, share) in &mut found[first..] {
                    *share *= whole / sum;
                }
            };
            let own = self.own_nodes(structures, index).map(|sets| {
                sets.map(|numbers| {
                    let places = numbers.iter().map(|k| place(&self.nodes[*k as usize]));
                    (Near::new(places), numbers)
                })
            });
            // A bursa is fused to its floor and slides under its roof.
            let floor = &structures[index].lies_on;
            let floor: Vec<u32> = self
                .nodes
                .iter()
                .zip(0..)
                .filter(|(n, _)| floor.contains(&structures[n.structure as usize].id))
                .map(|(_, k)| k)
                .collect();
            let under = Near::new(floor.iter().map(|k| place(&self.nodes[*k as usize])));
            let positions = &structures[index].positions;
            let start = positions.first().copied().map_or(Vec3::ZERO, Vec3::from);
            let end = positions.last().copied().map_or(Vec3::ZERO, Vec3::from);
            let mut shares = Shares::default();
            let (mut found, mut more) = (Vec::new(), Vec::new());
            // A nerve is a tube, and does not stretch across: every ring of
            // it is carried whole, by what its middle lies on.
            // A nail is stiff, and goes whole with the skin it lies in.
            let ring = match structures[index].system {
                System::Nerve => TUBE_SIDES as usize,
                System::Skin if structures[index].region == Region::Hand => positions.len(),
                _ => 1,
            };
            for ring in positions.chunks(ring) {
                let middle: Vec3 = ring.iter().map(|&p| Vec3::from(p)).sum();
                let point = middle / ring.len() as f32;
                found.clear();
                let free = match &own {
                    None => 1.0,
                    Some(_) => fade(point.distance(start), 0.0, LEAVING),
                };
                if !floor.is_empty() {
                    find(&under, point, free, &mut found);
                    for (k, _) in &mut found {
                        *k = floor[*k as usize];
                    }
                } else if free > 0.0 {
                    find(&near, point, free, &mut found);
                }
                let tied = (1.0 - free) * fade(point.distance(end), 0.0, LEAVING);
                let wholes = [1.0 - free - tied, tied];
                for ((among, numbers), whole) in own.iter().flatten().zip(wholes) {
                    if whole > 0.0 {
                        more.clear();
                        find(among, point, whole, &mut more);
                        found.extend(more.iter().map(|(k, w)| (numbers[*k as usize], *w)));
                    }
                }
                for _ in ring {
                    shares.push(&found);
                }
            }
            Some(shares)
        });
        for (carried, bound) in self.carried.iter_mut().zip(bound) {
            if let Some(shares) = bound {
                *carried = Carried::Under(shares);
            }
        }
    }

    pub fn joints(&self) -> &[Joint] {
        &self.joints
    }

    /// The angles of the arm hanging at rest, degrees.
    pub fn resting(&self) -> Vec<f32> {
        let pose = self.arm.reference_pose();
        pose.iter().map(|angle| angle.to_degrees() as f32).collect()
    }

    /// The pose with the joints at `degrees`, one for each of
    /// [`Self::joints`].
    pub fn pose(&self, degrees: &[f32]) -> Result<Pose, CatalogueError> {
        let q = DVector::from_iterator(
            degrees.len(),
            degrees.iter().map(|angle| f64::from(*angle).to_radians()),
        );
        let skeleton = self.arm.model.skeleton();
        let kinematics = skeleton.kinematics(&q).map_err(model)?;
        let mut bodies = self
            .arm
            .bodies
            .iter()
            .map(|body| {
                let turn = kinematics.rotation(body.link).map_err(model)?;
                let origin = kinematics.origin(body.link).map_err(model)?;
                let shift = origin - turn * body.reference_origin;
                let turn =
                    UnitQuaternion::from_rotation_matrix(&Rotation3::from_matrix_unchecked(*turn));
                Ok(Place {
                    turn: Quat::from_xyzw(
                        turn.i as f32,
                        turn.j as f32,
                        turn.k as f32,
                        turn.w as f32,
                    )
                    .normalize(),
                    shift: vec(&shift),
                })
            })
            .collect::<Result<Vec<_>, CatalogueError>>()?;

        // A turn can be written two ways, and an average goes the short way
        // between those it is given. Down the limb each bone is written as
        // like its neighbour's as can be, so that a bent elbow and a turned
        // palm together do not pass for a turn the other way.
        for [upper, lower] in [
            ["thorax", "clavicle"],
            ["clavicle", "scapula"],
            ["scapula", "humerus"],
            ["humerus", "ulna"],
            ["ulna", "radius"],
            ["radius", "proximal_row"],
            ["radius", "pisiform"],
            ["radius", "hand"],
        ] {
            let number = |name| self.arm.bodies.iter().position(|b| b.name == name);
            if let (Some(upper), Some(lower)) = (number(upper), number(lower)) {
                if bodies[upper].turn.dot(bodies[lower].turn) < 0.0 {
                    bodies[lower].turn = -bodies[lower].turn;
                }
            }
        }

        let muscles = self.arm.model.muscles();
        let mut samples = Vec::with_capacity(self.samples.len());
        for line in &self.lines {
            let path = &muscles[line.muscle].path;
            let points = strand_points(path, line.strand, skeleton, &q)?;
            let thickness: Vec<f32> = self.samples[line.samples.clone()]
                .iter()
                .map(|s| s.yields)
                .collect();
            let rest = line.step * (thickness.len() - 1) as f32;
            let stretched = stretch(&thickness, line.step, length(&points) - rest);
            let mut places = along(&points, stretched.iter().map(|s| s.0));
            ease(&mut places, &line.ease);
            let slices = &self.samples[line.samples.clone()];
            let mut turns: Vec<Vec4> = slices
                .iter()
                .map(|slice| Vec4::from(blend(&bodies, &slice.carriers).turn))
                .collect();
            for k in 1..turns.len() {
                let sign = 1.0_f32.copysign(turns[k].dot(turns[k - 1]));
                turns[k] *= sign;
            }
            ease(&mut turns, &line.ease);
            for (k, (slice, (_, longer))) in slices.iter().zip(&stretched).enumerate() {
                // Turned with the bones, then as little more as lays the
                // slice square to the line again.
                let turn = Quat::from_vec4(turns[k].normalize());
                let was = (turn * slice.along).normalize();
                let square = Quat::from_rotation_arc(was, heading(&places, k).unwrap_or(was));
                let turn = (square * turn).normalize();
                let shift = places[k] - turn * slice.at;
                samples.push((Place { turn, shift }, longer.sqrt().recip()));
            }
        }

        let mut pose = Pose {
            axis: self
                .axis
                .iter()
                .map(|(at, body)| bodies[*body].turn * *at + bodies[*body].shift)
                .collect(),
            places: bodies,
            samples,
            nodes: Vec::new(),
            lifts: Vec::new(),
            sheet: Vec::new(),
            units: self.units(&q)?,
        };
        pose.nodes = self
            .nodes
            .iter()
            .map(|node| self.carry(node.structure as usize, node.point as usize, &pose))
            .collect();
        if let Some(drape) = &self.drape {
            (pose.lifts, pose.sheet) = self.lay(drape, &pose);
        }
        Ok(pose)
    }

    /// How far each place on the deep fascia is lifted for the muscles and
    /// bones not to come through; and where it then is, and how turned.
    fn lay(&self, drape: &Drape, pose: &Pose) -> (Vec<Vec3>, Vec<(Vec3, Quat)>) {
        let carried: Vec<(Vec3, Quat)> = each(drape.places.len(), |k| {
            let place = &drape.places[k];
            let (at, _) = self.carry(drape.fascia, place.point, pose);
            let Carried::Under(shares) = &self.carried[drape.fascia] else {
                return (at, Quat::IDENTITY);
            };
            let mut sum = Vec4::ZERO;
            for (node, share) in shares.run(place.point) {
                let turn = Vec4::from(pose.nodes[*node as usize].1);
                // A turn can be written two ways; all as the first is.
                let like = if sum.dot(turn) < 0.0 { -*share } else { *share };
                sum += turn * like;
            }
            (at, Quat::from_vec4(sum.normalize_or(Vec4::W)))
        });
        let mut carried = carried;
        drape.even_out(&mut carried);
        let places: Vec<(Vec3, Vec3)> = carried
            .iter()
            .zip(&drape.places)
            .map(|((at, turn), place)| (*at, *turn * place.up))
            .collect();
        let under = each(drape.under.len(), |k| {
            let (index, point) = drape.under[k];
            let (at, turn) = self.carry(index as usize, point as usize, pose);
            (at, turn * drape.under_out[k])
        });
        let lifts = drape.lifts(&places, &under);
        let lifted = carried.iter().zip(&lifts);
        let sheet = lifted.map(|((at, turn), lift)| (*at + *lift, *turn));
        let sheet = sheet.collect();
        (lifts, sheet)
    }

    /// What every muscle does with the joints at `q`.
    fn units(&self, q: &DVector<f64>) -> Result<Vec<(String, UnitPose)>, CatalogueError> {
        let mut levers = levers(&self.arm, q)?;
        let found = self.arm.model.muscles().iter().zip(&self.rest_lengths);
        found
            .map(|(muscle, rest_length)| {
                let state = muscle.path.state(self.arm.model.skeleton(), q);
                let length = state.map_err(model)?.length;
                let of = &muscle.parameters;
                // The fibres slant so that the muscle keeps its thickness.
                let across = of.optimal_fiber_length * of.pennation_at_optimal.sin();
                let fibres = (length - of.tendon_slack_length).hypot(across);
                Ok((
                    muscle.name.clone(),
                    UnitPose {
                        length,
                        rest_length: *rest_length,
                        fibres: fibres / of.optimal_fiber_length,
                        levers: levers.remove(&muscle.name).unwrap_or_default(),
                    },
                ))
            })
            .collect()
    }

    /// Where a point of structure `index` goes, and how it is turned.
    fn carry(&self, index: usize, point: usize, pose: &Pose) -> (Vec3, Quat) {
        let at = Vec3::from_array(self.rest[index][point]);
        let by = |place: Place| (place.turn * at + place.shift, place.turn);
        match &self.carried[index] {
            Carried::Still => (at, Quat::IDENTITY),
            Carried::Body(body) => by(pose.places[*body]),
            Carried::Bodies(carriers) => by(blend(&pose.places, &carriers[point])),
            Carried::Between(carriers) => {
                let of = carriers[point].iter().filter(|c| c.1 > 0.0);
                let to = of.map(|c| by(pose.places[usize::from(c.0)]).0 * c.1);
                (to.sum(), blend(&pose.places, &carriers[point]).turn)
            }
            Carried::Round(bones, balls, along) => {
                let ends = bones.map(|body| pose.places[body]);
                let far = along[point];
                let middle = balls[1].middle;
                let middles = ends.map(|p| p.turn * middle + p.shift);
                let turn = ends[0].turn.slerp(ends[1].turn, far);
                let carried = |at: Vec3| middles[0].lerp(middles[1], far) + turn * (at - middle);
                // The sheet's two faces are held apart: both go out as far as
                // the inner one must, and no further than they already were
                // in the atlas. An end that is fixed to the blade stays.
                let rest = &self.rest[index];
                let half = rest.len() / 2;
                let mut need = 0.0_f32;
                for face in [point % half, point % half + half] {
                    let face = Vec3::from_array(rest[face]);
                    for (ball, (end, middle_now)) in balls.iter().zip(ends.iter().zip(middles)) {
                        let sunk = |off: Vec3| ball.reach(off) - off.length();
                        let there = end.turn.inverse() * (carried(face) - middle_now);
                        need = need.max(sunk(there) - sunk(face - middle).max(0.0));
                    }
                }
                let place = carried(at);
                let out = (place - middles[1]).normalize_or_zero() * need;
                (place + out * (1.0 - fade(far, 0.0, HELD)), turn)
            }
            Carried::Line(shares, held) => {
                let (bone, firmly) = held[point];
                let (mut mean, mut swollen) = (Mean::default(), Vec3::ZERO);
                for &(sample, share) in shares.run(point) {
                    let from = self.samples[sample as usize];
                    let (place, thicker) = pose.samples[sample as usize];
                    let off = at - from.at;
                    let across = off.reject_from_normalized(from.along);
                    swollen += (at + across * (thicker - 1.0)) * share;
                    mean.add(place, share * (1.0 - firmly));
                }
                if firmly > 0.0 {
                    mean.add(pose.places[usize::from(bone)], firmly);
                }
                let place = mean.place();
                let from = swollen.lerp(at, firmly);
                (place.turn * from + place.shift, place.turn)
            }
            Carried::Under(shares) => {
                let mut sum = Vec3::ZERO;
                for &(node, share) in shares.run(point) {
                    let from = self.nodes[node as usize];
                    let from = self.rest[from.structure as usize][from.point as usize];
                    let (to, turn) = pose.nodes[node as usize];
                    sum += (to + turn * (at - Vec3::from_array(from))) * share;
                }
                (sum, Quat::IDENTITY)
            }
        }
    }

    /// The surfaces of the structures `wanted` in `pose`, or as the atlas
    /// has them.
    pub fn surfaces(&self, wanted: &[usize], pose: Option<&Pose>) -> Vec<Vec<[f32; 3]>> {
        shared_out(wanted.len(), |k| {
            let index = wanted[k];
            match pose {
                None => self.rest[index].clone(),
                Some(pose) => {
                    let moved = (0..self.rest[index].len()).map(|point| {
                        let at = self.carry(index, point, pose).0;
                        let to = match &self.drape {
                            Some(drape) if drape.along[index] => {
                                let was = Vec3::from_array(self.rest[index][point]);
                                drape.along((index, point), was, at, &pose.sheet)
                            }
                            _ => at,
                        };
                        to.to_array()
                    });
                    let mut moved: Vec<[f32; 3]> = moved.collect();
                    if let (Some(film), Some(drape)) = (&self.films[index], &self.drape) {
                        film.settle(
                            &mut moved,
                            |k| drape.out((index, k), &pose.sheet),
                            |k| drape.lift(index, k, &pose.lifts).length(),
                        );
                    }
                    moved
                }
            }
        })
    }
}

/// A share that falls off with a squared distance and is nothing where it
/// would be small, so that no point's carriers change at a stroke.
pub(super) fn share(square: f32, spread: f32) -> f32 {
    ((-0.5 * square / (spread * spread)).exp() - LEAST_SHARE).max(0.0)
}

/// One up to `whole`, nothing from `none` on, and smoothly between.
pub(super) fn fade(x: f32, whole: f32, none: f32) -> f32 {
    let t = ((x - whole) / (none - whole)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// The path of one strand of a muscle, or its own line without the others.
fn strand_of(path: &MusclePath, strand: Option<usize>) -> &MusclePath {
    strand.map_or(path, |k| &path.parts()[k].path)
}

/// Where a strand runs, from the muscle's origin to its insertion. The
/// model's state of a path with parts draws them one after another, out and
/// back; a part itself is laid from the insertion.
fn strand_points(
    path: &MusclePath,
    strand: Option<usize>,
    skeleton: &Multibody,
    q: &DVector<f64>,
) -> Result<Vec<Vec3>, CatalogueError> {
    let alone = strand_of(path, strand).clone().with_parts(Vec::new());
    let state = alone.state(skeleton, q).map_err(model)?;
    let mut points: Vec<Vec3> = state.points.iter().map(vec).collect();
    if strand.is_some() {
        points.reverse();
    }
    Ok(points)
}

/// Which way a line goes at its place `k`.
fn heading(places: &[Vec3], k: usize) -> Option<Vec3> {
    let after = places[(k + 1).min(places.len() - 1)];
    (after - places[k.saturating_sub(1)]).try_normalize()
}

/// Rounds the corners of a row of evenly spaced values, `times` over, each
/// value by its own rate (0 to 1). The ends stay.
fn ease<T>(row: &mut [T], (times, rates): &(usize, Vec<f32>))
where
    T: Copy + std::ops::Add<Output = T> + std::ops::Mul<f32, Output = T>,
{
    for _ in 0..*times {
        let Some(mut before) = row.first().copied() else {
            return;
        };
        for k in 1..row.len().saturating_sub(1) {
            let now = row[k];
            let rate = 0.5 * rates[k];
            row[k] = (before + row[k + 1]) * (0.5 * rate) + now * (1.0 - rate);
            before = now;
        }
    }
}

/// Which of the samples `numbers` carry each point of a muscle.
fn on_line(structure: &Structure, samples: &[Sample], numbers: &[usize]) -> Shares {
    let mut shares = Shares::default();
    let mut found = Vec::new();
    for point in &structure.positions {
        let point = Vec3::from_array(*point);
        let square = |k: &usize| samples[*k].at.distance_squared(point);
        let nearest = numbers.iter().map(square).fold(f32::INFINITY, f32::min);
        found.clear();
        found.extend(numbers.iter().filter_map(|k| {
            let share = share(square(k) - nearest, LINE_SPREAD);
            (share > 0.0).then_some((*k as u32, share))
        }));
        shares.push(&found);
    }
    shares
}

/// Measures how thick a muscle is at each of its samples.
fn thicken(structure: &Structure, samples: &mut [Sample], numbers: &[usize]) {
    let mut sums = vec![(0.0_f32, 0_u32); numbers.len()];
    for point in &structure.positions {
        let point = Vec3::from_array(*point);
        let square = |k: usize| samples[numbers[k]].at.distance_squared(point);
        let nearest = (0..numbers.len()).min_by(|a, b| square(*a).total_cmp(&square(*b)));
        if let Some(nearest) = nearest {
            let sample = samples[numbers[nearest]];
            let off = point - sample.at;
            sums[nearest].0 += off.reject_from_normalized(sample.along).length_squared();
            sums[nearest].1 += 1;
        }
    }
    for (number, (sum, count)) in numbers.iter().zip(sums) {
        if count > 0 {
            samples[*number].thickness = sum / count as f32;
        }
    }
}

/// How far a muscle goes on beyond an `end` of its line.
fn overhang(structure: &Structure, slices: &[Sample], end: Vec3, onwards: Vec3) -> f32 {
    let points = structure.positions.iter().map(|p| Vec3::from_array(*p));
    let beyond = points.filter(|point| {
        let square = end.distance_squared(*point);
        slices
            .iter()
            .all(|s| s.at.distance_squared(*point) >= square)
    });
    beyond
        .map(|point| (point - end).dot(onwards))
        .fold(0.0, f32::max)
}

/// Places spread over the muscles and bones: one in every small cube that a
/// surface passes through.
fn nodes_on(structures: &[Structure], carried: &[Carried]) -> Vec<Node> {
    let mut nodes = Vec::new();
    for (index, (structure, carried)) in structures.iter().zip(carried).enumerate() {
        let carries = matches!(structure.system, System::Muscle | System::Bone);
        if !carries || matches!(carried, Carried::Under(_)) {
            continue;
        }
        let mut taken: HashSet<[i32; 3]> = HashSet::new();
        for (point, at) in structure.positions.iter().enumerate() {
            if taken.insert(at.map(|x| (x / NODE_STEP).floor() as i32)) {
                nodes.push(Node {
                    structure: index as u32,
                    point: point as u32,
                });
            }
        }
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_gives_way_where_it_is_thick() {
        let thickness = [0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0];
        let found = stretch(&thickness, 0.01, -0.012);
        let places: Vec<f32> = found.iter().map(|f| f.0).collect();
        assert!((places[6] - 0.048).abs() < 1e-6, "{places:?}");
        // The thin ends keep their length; the middle takes it all up.
        assert!((places[1] - 0.01).abs() < 1e-6 && found[0].1 == 1.0);
        assert!((places[6] - places[5] - 0.01).abs() < 1e-6);
        assert!(found[3].1 < 0.7);
        // With nothing thick, all of it does alike.
        let even = stretch(&[0.0; 5], 0.01, 0.02);
        assert!((even[2].0 - 0.03).abs() < 1e-6 && (even[2].1 - 1.5).abs() < 1e-6);
    }

    #[test]
    fn a_point_between_two_bodies_turns_half_as_far() {
        let turned = Place {
            turn: Quat::from_rotation_z(1.0),
            shift: Vec3::ZERO,
        };
        let still = Place {
            turn: Quat::IDENTITY,
            shift: Vec3::ZERO,
        };
        let none = (0, 0.0);
        let place = blend(&[still, turned], &[(0, 0.5), (1, 0.5), none, none]);
        let (axis, angle) = place.turn.to_axis_angle();
        assert!((axis - Vec3::Z).length() < 1e-5 && (angle - 0.5).abs() < 1e-5);
        assert!(place.shift.length() < 1e-6);
        // A shift is shared out too.
        let moved = Place {
            shift: Vec3::new(0.0, 0.2, 0.0),
            ..still
        };
        let place = blend(&[still, moved], &[(0, 0.75), (1, 0.25), none, none]);
        assert!((place.shift - Vec3::new(0.0, 0.05, 0.0)).length() < 1e-6);
    }
}
