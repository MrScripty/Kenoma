//! Round V2: the muscles grow into the gap by measured share, not by
//! distance alone.
//!
//! Each `[[share]]` group of the rules names muscles with a measured volume
//! (or volume fraction). A member's target is its share of the group's sum:
//!
//! - basis `atlas`: of the members' atlas-surface volumes. A member above
//!   its target gives voxels (never its tendon's) to the members below
//!   theirs, along the interface between them, so a muscle the atlas draws
//!   too large loses to its neighbour what the neighbour lacks (P22 3.5:
//!   the biceps–brachialis interface moves). A member below grows into the
//!   gap too.
//! - basis `space`: of the members' voxels plus the space they may grow into
//!   in the group's levels. A member below its target grows up to it; none
//!   gives voxels.
//!
//! The growth is one front from every muscle that may still grow, nearest
//! voxel first. Into the gap, beyond a margin (the tendon rule's 3 mm, so
//! that a tendon drawn short of its bone still reaches it), only a muscle's
//! fleshy part grows, and only within the levels of its belly: muscle does
//! not form round a tendon. Into a member that gives, any fleshy voxel of
//! the taker grows (the geodesic distance through the space it grows into, as
//! in round P13). In each section the muscles take the gap only until the
//! measured share of filler is left. A muscle with no share grows as in
//! P13. A voxel of the gap that no muscle below its share can reach is
//! taken by the nearest muscle at all (logged as `unshared`), so the budget
//! still holds.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};

use crate::grid::Grid;
use crate::label::{ArmLevels, GrowthLayer, Label};
use crate::rules::{Kind, ShareBasis, ShareRule};
use crate::VolumeError;

/// What the growth needs from the labelling.
pub struct Space<'a> {
    /// The gap voxels of the grow-to-budget levels.
    pub to_grow: &'a [usize],
    pub envelope: &'a [bool],
    /// Voxels that are tendon by the tendon rule (never given away).
    pub thin: &'a [bool],
    pub filler_label: u8,
    /// The filler's share of the inside of the fascia, per section.
    pub budget: f64,
    pub levels: &'a ArmLevels,
    /// Each body's atlas-surface volume, in voxels.
    pub atlas_voxels: &'a BTreeMap<u8, f64>,
    /// How far (mm) any part of a muscle, its tendon too, may grow into the
    /// gap; beyond it only its belly grows (see [`by_share`]).
    pub margin_mm: f64,
    /// Per z layer, the voxels the neurovascular bundles keep as filler
    /// (tissue round 17, [`crate::bundles`]): they count toward the
    /// budget's share of the section.
    pub reserved: &'a [usize],
    /// Per label, the voxels the bundles displaced from it (tissue round
    /// 18): a member of a `space` group keeps them in its target, so that
    /// it grows its measured volume back elsewhere; an `atlas` group's
    /// total leaves them out, since the atlas drew its muscle over the
    /// vessel there (its measured shares are of muscle).
    pub displaced: &'a [usize],
}

/// One member as grown, for the report.
#[derive(Clone, Debug)]
pub struct ShareLog {
    pub group: String,
    pub labels: Vec<String>,
    pub fixed: bool,
    /// Its share of the group (%), measured.
    pub share: f64,
    /// Atlas-surface volume, voxels before the growth, target and final
    /// (voxels; the target is `None` for a fixed member).
    pub atlas: f64,
    pub before: usize,
    pub target: Option<f64>,
    pub after: usize,
    /// Voxels it took from the gap, took from other members, gave.
    pub from_gap: usize,
    pub from_members: usize,
    pub given: usize,
}

pub struct Grown {
    pub layers: Vec<GrowthLayer>,
    pub shares: Vec<ShareLog>,
    pub unshared: usize,
}

#[derive(Clone, Copy, PartialEq)]
struct Entry {
    distance: f64,
    index: usize,
    source: u8,
}

impl Eq for Entry {}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .distance
            .total_cmp(&self.distance)
            .then_with(|| other.index.cmp(&self.index))
            .then_with(|| other.source.cmp(&self.source))
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct Member {
    group: usize,
    basis: ShareBasis,
    fixed: bool,
    target: f64,
    count: usize,
    /// Per layer, how many voxels it may still give: in its belly (the
    /// layers where its section is at least a quarter of its largest, the
    /// tissue builder's rule) its surplus shared in proportion to the
    /// section, so that it shrinks evenly along its length and keeps the
    /// shape of its profile; none elsewhere, so that its tendons and their
    /// attachments stay.
    allowance: Vec<usize>,
    /// Its section in each layer of its belly (0 elsewhere).
    belly: Vec<usize>,
}

const STEPS: usize = 26;

fn steps() -> [([i64; 3], f64); STEPS] {
    let mut out = [([0i64; 3], 0.0); STEPS];
    let mut n = 0;
    for dz in -1i64..=1 {
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                out[n] = ([dx, dy, dz], ((dx * dx + dy * dy + dz * dz) as f64).sqrt());
                n += 1;
            }
        }
    }
    out
}

#[inline]
fn step(grid: &Grid, ijk: [usize; 3], d: [i64; 3]) -> Option<usize> {
    let mut out = [0usize; 3];
    for axis in 0..3 {
        let v = ijk[axis] as i64 + d[axis];
        if v < 0 || v >= grid.n[axis] as i64 {
            return None;
        }
        out[axis] = v as usize;
    }
    Some(grid.index(out[0], out[1], out[2]))
}

/// Grows the muscles into the gap by the share rules; see the module
/// documentation.
pub fn by_share(
    grid: &Grid,
    labels: &mut [u8],
    table: &[Label],
    space: &Space<'_>,
    rules: &[ShareRule],
) -> Result<Grown, VolumeError> {
    let h = grid.h;
    let layer_size = grid.n[0] * grid.n[1];
    let len = labels.len();
    let is_muscle: Vec<bool> = table.iter().map(|l| l.kind == Kind::Muscle).collect();
    let mut counts = vec![0usize; table.len()];
    for &l in labels.iter() {
        counts[l as usize] += 1;
    }
    let mut growable = vec![false; len];
    for &at in space.to_grow {
        growable[at] = true;
    }
    // The gap each section may lose to the muscles.
    let inside: Vec<usize> = (0..grid.n[2])
        .map(|k| {
            let base = k * layer_size;
            (base..base + layer_size)
                .filter(|&a| space.envelope[a])
                .count()
        })
        .collect();
    let mut gap = vec![0usize; grid.n[2]];
    for &at in space.to_grow {
        gap[at / layer_size] += 1;
    }
    let quota: Vec<usize> = (0..grid.n[2])
        .map(|k| {
            let keep = ((space.budget * inside[k] as f64).round() as usize)
                .saturating_sub(space.reserved.get(k).copied().unwrap_or(0));
            gap[k].saturating_sub(keep)
        })
        .collect();
    let z_of = |k: usize| grid.origin[2] + (k as f64 + 0.5) * h;

    // The members and their targets.
    let mut member_of: Vec<Option<usize>> = vec![None; table.len()];
    let mut members: Vec<Member> = Vec::new();
    let mut logs: Vec<ShareLog> = Vec::new();
    for (g, rule) in rules.iter().enumerate() {
        let mut ids: Vec<Vec<u8>> = Vec::new();
        for m in &rule.members {
            let mut list = Vec::new();
            for name in &m.labels {
                let id = table.iter().position(|l| &l.name == name).ok_or_else(|| {
                    VolumeError::Rules(format!("share `{}` names `{name}`, no label", rule.name))
                })?;
                if !is_muscle[id] {
                    return Err(VolumeError::Rules(format!(
                        "share `{}`: `{name}` is not a muscle",
                        rule.name
                    )));
                }
                if member_of[id].is_some() {
                    return Err(VolumeError::Rules(format!(
                        "`{name}` is a member of two shares"
                    )));
                }
                member_of[id] = Some(members.len() + ids.len());
                list.push(id as u8);
            }
            ids.push(list);
        }
        let measured: f64 = rule.members.iter().map(|m| m.measured.value).sum();
        let voxels = |list: &[u8]| list.iter().map(|&l| counts[l as usize]).sum::<usize>();
        let atlas = |list: &[u8]| {
            list.iter()
                .map(|l| space.atlas_voxels.get(l).copied().unwrap_or(0.0))
                .sum::<f64>()
        };
        // The voxels the bundles displaced from the members (tissue round
        // 18): the atlas drew muscle over its own vessels there, so they
        // are not muscle in an `atlas` group's total.
        let displaced = |list: &[u8]| {
            list.iter()
                .map(|&l| space.displaced.get(l as usize).copied().unwrap_or(0))
                .sum::<usize>()
        };
        let total = match rule.basis {
            ShareBasis::Atlas => ids
                .iter()
                .map(|l| atlas(l) - displaced(l) as f64)
                .sum::<f64>(),
            ShareBasis::Space => {
                let room: usize = (0..grid.n[2])
                    .filter(|&k| {
                        let level = space.levels.level(z_of(k));
                        rule.levels.iter().any(|r| level >= r[0] && level < r[1])
                    })
                    .map(|k| quota[k])
                    .sum();
                ids.iter().map(|l| voxels(l)).sum::<usize>() as f64 + room as f64
            }
        };
        for (m, list) in rule.members.iter().zip(&ids) {
            let share = m.measured.value / measured;
            let before = voxels(list);
            let wanted = share * total;
            // What the member had before the bundles displaced any of it.
            let undisplaced = before + displaced(list);
            let target = match rule.basis {
                ShareBasis::Atlas => wanted,
                ShareBasis::Space => wanted.max(undisplaced as f64),
            };
            let mut areas = vec![0usize; grid.n[2]];
            for (at, &l) in labels.iter().enumerate() {
                if list.contains(&l) {
                    areas[at / layer_size] += 1;
                }
            }
            let largest = areas.iter().copied().max().unwrap_or(0);
            let belly: Vec<usize> = areas
                .iter()
                .map(|&a| if 4 * a >= largest { a } else { 0 })
                .collect();
            members.push(Member {
                group: g,
                basis: rule.basis,
                fixed: m.fixed,
                target,
                count: before,
                allowance: Vec::new(),
                belly,
            });
            logs.push(ShareLog {
                group: rule.name.clone(),
                labels: m.labels.clone(),
                fixed: m.fixed,
                share: 100.0 * share,
                atlas: atlas(list),
                before,
                target: (!m.fixed).then_some(target),
                after: before,
                from_gap: 0,
                from_members: 0,
                given: 0,
            });
        }
    }

    // What each member above its share may give, layer by layer, over its
    // belly in proportion to its section.
    let allowances: Vec<Vec<usize>> = members
        .iter()
        .map(|giver| {
            let surplus = (giver.count as f64 - giver.target).max(0.0);
            if giver.basis != ShareBasis::Atlas || giver.fixed || surplus <= 0.0 {
                return vec![0; grid.n[2]];
            }
            let open = &giver.belly;
            let total: usize = open.iter().sum();
            open.iter()
                .map(|&a| {
                    if total == 0 {
                        0
                    } else {
                        (surplus * a as f64 / total as f64).ceil() as usize
                    }
                })
                .collect()
        })
        .collect();
    for (member, allowance) in members.iter_mut().zip(allowances) {
        member.allowance = allowance;
    }

    // May `source` still grow? Any muscle with no share may.
    let can_grow = |members: &[Member], source: u8| match member_of[source as usize] {
        None => true,
        Some(m) => !members[m].fixed && (members[m].count as f64) < members[m].target,
    };
    // May the voxel `at` go from its member to `source`?
    let can_give = |members: &[Member], at: usize, labels: &[u8], source: u8| {
        let (Some(d), Some(r)) = (member_of[labels[at] as usize], member_of[source as usize])
        else {
            return false;
        };
        let giver = &members[d];
        d != r
            && giver.basis == ShareBasis::Atlas
            && !giver.fixed
            && members[r].group == giver.group
            && !space.thin[at]
            && giver.allowance[at / layer_size] > 0
            && (giver.count as f64) > giver.target
    };

    // Each muscle grows only from its fleshy part and only within the levels
    // of its belly (the layers where its section is at least a quarter of
    // its largest, the tissue builder's rule): muscle does not form round a
    // tendon, and a tendon grown fat would become belly in the builder.
    let mut sections = vec![vec![0usize; grid.n[2]]; table.len()];
    for (at, &l) in labels.iter().enumerate() {
        if is_muscle[l as usize] {
            sections[l as usize][at / layer_size] += 1;
        }
    }
    let fleshy: Vec<Vec<bool>> = sections
        .iter()
        .map(|areas| {
            let largest = areas.iter().copied().max().unwrap_or(0);
            areas.iter().map(|&a| a > 0 && 4 * a >= largest).collect()
        })
        .collect();
    drop(sections);
    let in_belly = |source: u8, at: usize| fleshy[source as usize][at / layer_size];
    let margin = space.margin_mm;
    let neighbours = steps();
    let mut done = vec![false; len];
    let mut heap = BinaryHeap::new();
    let mut taken = vec![0usize; grid.n[2]];
    let mut reach = vec![0.0f64; grid.n[2]];
    // Seeds: every voxel of the gap or of a giving member next to a muscle
    // that may take it.
    for at in 0..len {
        let open = growable[at] || member_of[labels[at] as usize].is_some();
        if !open {
            continue;
        }
        let ijk = grid.ijk(at);
        for (d, length) in &neighbours {
            let Some(next) = step(grid, ijk, *d) else {
                continue;
            };
            let source = labels[next];
            // Into the gap: from the belly, or within the margin; from
            // another member: from any of the muscle's fleshy voxels.
            let allowed = if growable[at] {
                (!space.thin[next] && in_belly(source, at)) || length * h <= margin
            } else {
                !space.thin[next]
            };
            if source == labels[at]
                || !is_muscle[source as usize]
                || !allowed
                || !can_grow(&members, source)
            {
                continue;
            }
            if growable[at] || can_give(&members, at, labels, source) {
                heap.push(Entry {
                    distance: length * h,
                    index: at,
                    source,
                });
            }
        }
    }
    while let Some(Entry {
        distance,
        index,
        source,
    }) = heap.pop()
    {
        if done[index] || !can_grow(&members, source) {
            continue;
        }
        let k = index / layer_size;
        if growable[index] {
            if taken[k] >= quota[k] {
                continue;
            }
            taken[k] += 1;
            reach[k] = reach[k].max(distance);
            if let Some(m) = member_of[source as usize] {
                logs[m].from_gap += 1;
            }
        } else {
            if !can_give(&members, index, labels, source) {
                continue;
            }
            let Some(d) = member_of[labels[index] as usize] else {
                continue;
            };
            members[d].count -= 1;
            members[d].allowance[k] -= 1;
            logs[d].given += 1;
            if let Some(m) = member_of[source as usize] {
                logs[m].from_members += 1;
            }
        }
        done[index] = true;
        labels[index] = source;
        if let Some(m) = member_of[source as usize] {
            members[m].count += 1;
        }
        let ijk = grid.ijk(index);
        for (d, length) in &neighbours {
            let Some(next) = step(grid, ijk, *d) else {
                continue;
            };
            let through = distance + length * h;
            if done[next] || (growable[next] && !in_belly(source, next) && through > margin) {
                continue;
            }
            if growable[next] || can_give(&members, next, labels, source) {
                heap.push(Entry {
                    distance: through,
                    index: next,
                    source,
                });
            }
        }
    }

    // The gap left above the budget: the nearest muscle at all.
    let mut unshared = 0;
    let mut fill: BinaryHeap<Entry> = BinaryHeap::new();
    for &at in space.to_grow {
        if done[at] || taken[at / layer_size] >= quota[at / layer_size] {
            continue;
        }
        let ijk = grid.ijk(at);
        for (d, length) in &neighbours {
            if let Some(next) = step(grid, ijk, *d) {
                if is_muscle[labels[next] as usize]
                    && !growable[next]
                    && ((!space.thin[next] && in_belly(labels[next], at)) || length * h <= margin)
                {
                    fill.push(Entry {
                        distance: length * h,
                        index: at,
                        source: labels[next],
                    });
                }
            }
        }
    }
    while let Some(Entry {
        distance,
        index,
        source,
    }) = fill.pop()
    {
        let k = index / layer_size;
        if done[index] || taken[k] >= quota[k] {
            continue;
        }
        done[index] = true;
        taken[k] += 1;
        reach[k] = reach[k].max(distance);
        labels[index] = source;
        unshared += 1;
        if let Some(m) = member_of[source as usize] {
            members[m].count += 1;
            logs[m].from_gap += 1;
        }
        let ijk = grid.ijk(index);
        for (d, length) in &neighbours {
            if let Some(next) = step(grid, ijk, *d) {
                if growable[next]
                    && !done[next]
                    && (in_belly(source, next) || distance + length * h <= margin)
                {
                    fill.push(Entry {
                        distance: distance + length * h,
                        index: next,
                        source,
                    });
                }
            }
        }
    }

    // The rest of the gap is filler.
    let mut filler = vec![0usize; grid.n[2]];
    for &at in space.to_grow {
        if !done[at] {
            labels[at] = space.filler_label;
            filler[at / layer_size] += 1;
        }
    }
    let mut layers = Vec::new();
    for k in 0..grid.n[2] {
        if gap[k] == 0 {
            continue;
        }
        layers.push(GrowthLayer {
            z: z_of(k),
            inside: inside[k] as f64 * h * h,
            gap: gap[k] as f64 * h * h,
            filler: filler[k] as f64 * h * h,
            reach: reach[k],
            bundles: space.reserved.get(k).copied().unwrap_or(0) as f64 * h * h,
        });
    }
    for (log, member) in logs.iter_mut().zip(&members) {
        log.after = member.count;
    }
    Ok(Grown {
        layers,
        shares: logs,
        unshared,
    })
}
