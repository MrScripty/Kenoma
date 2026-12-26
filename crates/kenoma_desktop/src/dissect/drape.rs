//! The coverings laid over what they cover.
//!
//! The deep fascia is a sheet wrapped round the muscles, the fat lies on it
//! and the skin on the fat. Carried along with what is under them, the three
//! go where it goes on average, evened out along the sheet so that two
//! muscles that slide past each other do not tear it, and nothing keeps a muscle that thickens, or
//! a bone that comes round a joint, from coming through. So wherever a
//! muscle or a bone stands less than the fascia's thickness under the
//! fascia's outside, the fascia is lifted straight out until it does not,
//! and the fat, the skin and the veins that lie on the fascia there are
//! lifted with it. The layers keep their thicknesses. Between the places
//! that must be lifted the fascia goes as a taut sheet would, each place to
//! the mean of those round it, drawn back towards where it was; how strongly
//! is a choice of drawing, not a measured stiffness.

// Places on the fascia, structures and their points are numbered by lists
// built here.
#![allow(clippy::indexing_slicing)]

use std::collections::{HashMap, HashSet};

use glam::{Quat, Vec3, Vec4};

use super::catalogue::{Region, Structure, System};
use super::motion::{each, fade, share, shared_out, Shares};
use super::near::Near;

/// Thickness of the deep fascia, metres: 0.60 to 0.80 mm round the upper
/// arm, 0.71 mm round the forearm (`pirri2021`).
const FASCIA: f32 = 0.0007;
/// Spacing of the places on the fascia, metres.
const SPACING: f32 = 0.004;
/// How gradually a point passes from one of those to the next.
const SPREAD: f32 = 0.0025;
/// Places this near each other pull on each other, metres.
const BESIDE_EACH_OTHER: f32 = 0.0075;
/// What is left of the mean lift round a place where nothing stands out: a
/// lift falls to a third within about 2 cm.
const KEPT: f32 = 0.97;
/// Most rounds of pulling the sheet taut, and the change, metres, below
/// which it is.
const ROUNDS: usize = 60;
const TAUT: f32 = 2e-5;
/// How often the motion of each place is evened out with that of those round
/// it. The muscles under the sheet slide past each other by a centimetre and
/// more when the forearm turns; the sheet spans them, and twists by degrees.
/// How far such a slide spreads in living skin was not found measured, so
/// this is a choice of drawing: about 3 cm. With half as much the turned
/// forearm's muscles come through; with more, those of a sharply bent elbow.
const EVENED: usize = 40;
/// From this far past the fascia's edge its lift counts for less, and from
/// the second on for nothing.
const PAST: [f32; 2] = [0.020, 0.040];
/// How far to the side of a place on the fascia it still covers a point.
/// Beyond, the point lies past the fascia's edge.
const BESIDE: f32 = 0.005;
/// How far through the fascia something is looked for.
const THROUGH: f32 = 0.025;
/// What lies deeper than this in the atlas's pose does not come through.
const DEEP: f32 = 0.025;
/// How far along the fascia a point under it comes to lie from the place it
/// is under in the atlas's pose, at most: in the crook of a bent elbow the
/// forearm's fascia comes near the upper arm's muscles, which it does not
/// cover.
const OWN: f32 = 0.030;
/// How far a point stands through the fascia in the atlas's pose at most:
/// the fascia was laid round these same shapes, and its surface is smoothed
/// over about 2 mm. What stands further out lies past the fascia's edge.
const DRAWN: f32 = 0.002;
/// A point comes through only a stretch of the fascia that faces as it does
/// (the cosine between the two): not the far side of a thin fold.
const FACING: f32 = 0.3;
/// The same between the parts of one place, below which it has no way out.
const EVEN: f32 = 0.7;

/// A place on the outside of the deep fascia.
pub(super) struct Place {
    /// Its number among the points of the fascia.
    pub point: usize,
    at: Vec3,
    /// The way out.
    pub up: Vec3,
}

pub(super) struct Drape {
    /// The deep fascia's number among the structures.
    pub fascia: usize,
    pub places: Vec<Place>,
    /// Which of the places lie on a finger. The view does not bend the
    /// fingers, so nothing slides or swells there, and their layers are drawn
    /// clear of what they cover: nothing lifts them of itself.
    still: Vec<bool>,
    /// The places round each place.
    beside: Vec<Vec<u32>>,
    /// The points under the fascia that may come through, by structure and
    /// point, and where they are in the atlas's pose.
    pub under: Vec<(u32, u32)>,
    under_at: Vec<Vec3>,
    /// The place each of them is under there.
    under_place: Vec<Vec3>,
    /// The way each of them faces there.
    pub under_out: Vec<Vec3>,
    /// For each structure that is lifted: the places each of its points goes
    /// with, and how much of their lift it takes.
    lifted: Vec<Option<(Shares, Vec<f32>)>>,
    /// Which of the structures go with the fascia as well as over it: the
    /// skin and the fat, and the vessels and nerves that lie on it.
    pub along: Vec<bool>,
}

fn points(structure: &Structure) -> impl Iterator<Item = Vec3> + '_ {
    structure.positions.iter().map(|p| Vec3::from_array(*p))
}

/// Places on the outside of the fascia, a few millimetres apart: its points
/// that are the fat's as well.
fn places_on(fascia: &Structure, fat: &Structure) -> Vec<Place> {
    let bits = |p: &[f32; 3]| p.map(f32::to_bits);
    let shared: HashSet<[u32; 3]> = fat.positions.iter().map(bits).collect();
    let outside: Vec<bool> = fascia
        .positions
        .iter()
        .map(|p| shared.contains(&bits(p)))
        .collect();
    // Each cell's place is its first point; the way out is the mean of the
    // cell's.
    let cell = |p: Vec3| (p / SPACING).floor().as_ivec3();
    let mut cells: HashMap<glam::IVec3, usize> = HashMap::new();
    let mut places: Vec<Place> = Vec::new();
    let mut areas: Vec<f32> = Vec::new();
    for triangle in &fascia.triangles {
        let corners = triangle.map(|k| k as usize);
        if !corners.iter().all(|k| outside[*k]) {
            continue;
        }
        let [a, b, c] = corners.map(|k| Vec3::from_array(fascia.positions[k]));
        let out = (b - a).cross(c - a);
        for (point, at) in corners.into_iter().zip([a, b, c]) {
            let place = *cells.entry(cell(at)).or_insert_with(|| {
                let up = Vec3::ZERO;
                places.push(Place { point, at, up });
                areas.push(0.0);
                places.len() - 1
            });
            places[place].up += out;
            areas[place] += out.length();
        }
    }
    let mut found = Vec::with_capacity(places.len());
    for (mut place, area) in places.into_iter().zip(areas) {
        if place.up.length() > EVEN * area {
            place.up = place.up.normalize();
            found.push(place);
        }
    }
    found
}

/// The way out at every point of a structure.
fn ways_out(structure: &Structure) -> Vec<Vec3> {
    let mut out = vec![Vec3::ZERO; structure.positions.len()];
    for triangle in &structure.triangles {
        let corners = triangle.map(|k| k as usize);
        let [a, b, c] = corners.map(|k| Vec3::from_array(structure.positions[k]));
        for k in corners {
            out[k] += (b - a).cross(c - a);
        }
    }
    out.iter().map(|out| out.normalize_or_zero()).collect()
}

/// The place nearest to `at` of those near it that face as `out` does and
/// that `may` be it.
fn covering(
    near: &Near,
    ups: impl Fn(usize) -> Vec3,
    (at, out): (Vec3, Vec3),
    within: f32,
    may: impl Fn(usize) -> bool,
) -> Option<usize> {
    let found = near.nearest_that(at, within * within, |place| {
        ups(place as usize).dot(out) > FACING && may(place as usize)
    });
    found.map(|(place, _)| place as usize)
}

/// How far `at` stands out over a place on the fascia, and how far to its
/// side.
fn over(at: Vec3, place: Vec3, up: Vec3) -> (f32, f32) {
    let off = at - place;
    let height = off.dot(up);
    (height, (off - up * height).length())
}

impl Drape {
    /// `None` when there is no fascia or no fat over it.
    pub fn of(structures: &[Structure]) -> Option<Self> {
        let number = |id: &str| structures.iter().position(|s| s.id == id);
        let (fascia, fat) = (number("deep_fascia")?, number("subcutaneous_fat")?);
        let places = places_on(&structures[fascia], &structures[fat]);
        if places.is_empty() {
            return None;
        }
        let near = Near::new(places.iter().map(|place| place.at));
        let still = {
            let bones = structures.iter().filter(|s| s.system == System::Bone);
            let bones = bones.flat_map(|s| points(s).map(|at| (at, s.name.contains("phalanx"))));
            let (at, finger): (Vec<Vec3>, Vec<bool>) = bones.unzip();
            let bones = Near::new(at);
            each(places.len(), |k| {
                let nearest = bones.nearest(places[k].at);
                nearest.is_some_and(|(bone, _)| finger[bone as usize])
            })
        };

        let beside = each(places.len(), |k| {
            let mut found = Vec::new();
            let reach = BESIDE_EACH_OTHER * BESIDE_EACH_OTHER;
            near.within(places[k].at, reach, |other, _| {
                let other_up = places[other as usize].up;
                if other as usize != k && other_up.dot(places[k].up) > FACING {
                    found.push(other);
                }
            });
            found
        });

        let mut under = Vec::new();
        let mut under_at = Vec::new();
        let mut under_place = Vec::new();
        let mut under_out = Vec::new();
        for (index, structure) in structures.iter().enumerate() {
            let solid = matches!(structure.system, System::Muscle | System::Bone);
            if !solid {
                continue;
            }
            let ways = ways_out(structure);
            for (point, at) in points(structure).enumerate() {
                let ups = |k: usize| places[k].up;
                let found = covering(&near, ups, (at, ways[point]), DEEP, |_| true);
                let Some(place) = found.map(|k| &places[k]) else {
                    continue;
                };
                let (height, side) = over(at, place.at, place.up);
                if height < DRAWN && side < BESIDE {
                    under.push((index as u32, point as u32));
                    under_at.push(at);
                    under_place.push(place.at);
                    under_out.push(ways[point]);
                }
            }
        }

        let reach = 6.0 * SPREAD * SPREAD;
        let lifted = shared_out(structures.len(), |index| {
            let structure = &structures[index];
            let layer = match structure.system {
                // The skin, and the nails in it.
                System::Skin => true,
                System::Fat | System::Fascia => structure.region == Region::Along,
                System::Vein | System::Artery | System::Nerve if !structure.deep => false,
                _ => return None,
            };
            let mut shares = Shares::default();
            let mut taken = Vec::with_capacity(structure.positions.len());
            let mut found = Vec::new();
            // A nail is stiff, and goes whole, as the skin about its middle.
            let count = structure.positions.len();
            let middle = points(structure).sum::<Vec3>() / count as f32;
            let nail = structure.system == System::Skin && structure.region == Region::Hand;
            for at in points(structure).map(|at| if nail { middle } else { at }) {
                let (nearest, square) = near.nearest(at)?;
                found.clear();
                near.within(at, square + reach, |place, away| {
                    found.push((place, share(away - square, SPREAD)));
                });
                shares.push(&found);
                let place = &places[nearest as usize];
                let (height, side) = over(at, place.at, place.up);
                // The layers go whole; of the rest, what lies on the fascia.
                let lies = if layer {
                    1.0
                } else {
                    1.0 - fade(height, -0.002, 0.0)
                };
                taken.push(lies * fade(side, PAST[0], PAST[1]));
            }
            Some((shares, taken))
        });
        let goes_along = lifted.iter().map(Option::is_some).collect();
        Some(Self {
            along: goes_along,
            fascia,
            places,
            still,
            beside,
            under,
            under_at,
            under_place,
            under_out,
            lifted,
        })
    }

    /// The places' motions, evened out over the sheet. Each is a turn and
    /// where the place comes to; what is averaged is where each neighbour's
    /// motion would take the place, so a stretch that moves as one stays as
    /// it is, however far it turns.
    pub fn even_out(&self, sheet: &mut Vec<(Vec3, Quat)>) {
        for _ in 0..EVENED {
            *sheet = each(sheet.len(), |k| {
                let (own, turn) = sheet[k];
                let (mut to, mut turns) = (own, Vec4::from(turn));
                for other in &self.beside[k] {
                    let (there, turned) = sheet[*other as usize];
                    let off = self.places[k].at - self.places[*other as usize].at;
                    to += there + turned * off;
                    // A turn can be written two ways; all as the first is.
                    let turned = Vec4::from(turned);
                    let like = if turns.dot(turned) < 0.0 { -1.0 } else { 1.0 };
                    turns += turned * like;
                }
                let count = self.beside[k].len() as f32 + 1.0;
                (to / count, Quat::from_vec4(turns.normalize_or(Vec4::W)))
            });
        }
    }

    /// How far every place on the fascia is lifted when the places are at
    /// `places` and the points under them at `under`, each with the way out
    /// there.
    pub fn lifts(&self, places: &[(Vec3, Vec3)], under: &[(Vec3, Vec3)]) -> Vec<Vec3> {
        let near = Near::new(places.iter().map(|place| place.0));
        let short = each(under.len(), |k| {
            let own = |place: usize| {
                let square = self.places[place].at.distance_squared(self.under_place[k]);
                square < OWN * OWN
            };
            let ups = |place: usize| places[place].1;
            let place = covering(&near, ups, under[k], THROUGH, own)?;
            let (height, side) = over(under[k].0, places[place].0, ups(place));
            (!self.still[place] && side < BESIDE && height > -FASCIA)
                .then_some((place, height + FASCIA))
        });
        let mut most = vec![0.0_f32; places.len()];
        for (place, height) in short.into_iter().flatten() {
            most[place] = most[place].max(height);
        }
        // What lies between two places is as high as the higher needs.
        let least: Vec<f32> = (0..places.len())
            .map(|k| {
                let round = self.beside[k].iter().map(|other| most[*other as usize]);
                round.fold(most[k], f32::max)
            })
            .collect();
        let mut lifts = least.clone();
        for _ in 0..ROUNDS {
            // Each place takes up what those before it have just come to.
            let mut most = 0.0_f32;
            for (k, beside) in self.beside.iter().enumerate() {
                let sum: f32 = beside.iter().map(|other| lifts[*other as usize]).sum();
                let lift = least[k].max(KEPT * sum / beside.len().max(1) as f32);
                most = most.max((lift - lifts[k]).abs());
                lifts[k] = lift;
            }
            if most < TAUT {
                break;
            }
        }
        let lifts = lifts.into_iter().zip(places);
        lifts.map(|(lift, place)| place.1 * lift).collect()
    }

    /// Where a point of a covering, vessel or nerve goes that would go to
    /// `alone` by itself: what lies on the fascia goes with it. `sheet` has where each
    /// place on the fascia goes, lifted, and how it is turned.
    pub fn along(
        &self,
        (index, point): (usize, usize),
        at: Vec3,
        alone: Vec3,
        sheet: &[(Vec3, Quat)],
    ) -> Vec3 {
        let Some((shares, taken)) = &self.lifted[index] else {
            return alone;
        };
        if taken[point] == 0.0 {
            return alone;
        }
        let of = shares.run(point).iter();
        let carried: Vec3 = of
            .map(|(place, share)| {
                let (to, turn) = sheet[*place as usize];
                (to + turn * (at - self.places[*place as usize].at)) * *share
            })
            .sum();
        alone.lerp(carried, taken[point])
    }

    /// The way out of the body at a point of a covering, by the places on the
    /// fascia it goes with.
    pub fn out(&self, (index, point): (usize, usize), sheet: &[(Vec3, Quat)]) -> Vec3 {
        let Some((shares, _)) = &self.lifted[index] else {
            return Vec3::ZERO;
        };
        let of = shares.run(point).iter();
        let sum: Vec3 = of
            .map(|(place, share)| {
                sheet[*place as usize].1 * self.places[*place as usize].up * *share
            })
            .sum();
        sum.normalize_or_zero()
    }

    /// How far a point of structure `index` is lifted.
    pub fn lift(&self, index: usize, point: usize, lifts: &[Vec3]) -> Vec3 {
        let Some((shares, taken)) = &self.lifted[index] else {
            return Vec3::ZERO;
        };
        let of = shares.run(point).iter();
        let whole: Vec3 = of
            .map(|(place, share)| lifts[*place as usize] * *share)
            .sum();
        whole * taken[point]
    }

    /// Lays the coverings over the structures as they stand.
    pub fn settle(&self, structures: &mut [Structure]) {
        let places: Vec<(Vec3, Vec3)> = self.places.iter().map(|p| (p.at, p.up)).collect();
        let ways = self
            .under_at
            .iter()
            .copied()
            .zip(self.under_out.iter().copied());
        let lifts = self.lifts(&places, &ways.collect::<Vec<_>>());
        for (index, structure) in structures.iter_mut().enumerate() {
            if self.lifted[index].is_some() {
                let lifted = points(structure).enumerate();
                let lifted = lifted.map(|(k, at)| (at + self.lift(index, k, &lifts)).to_array());
                let lifted = lifted.collect();
                structure.reshape(lifted);
            }
        }
    }
}
