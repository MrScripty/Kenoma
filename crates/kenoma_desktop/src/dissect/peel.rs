//! The order in which structures can be lifted off, outermost first.
//!
//! Nothing here knows any anatomy. The surfaces are looked at from many
//! directions all round; along each line of sight the structures it meets
//! are listed in order. A structure is *exposed* where nothing that is still
//! there lies in front of it, and its exposure is the share of its outline,
//! over all directions, that is exposed. The most exposed structure is
//! lifted off, which bares what it covered, and so on until only the bones
//! are left. So the order follows from the shapes, and a mistake in it is a
//! mistake in the shapes.

// Structures, cells and hits are numbered by this module itself.
#![allow(clippy::indexing_slicing)]

use std::collections::HashMap;

use glam::{Vec2, Vec3};

/// Spacing of the lines of sight, metres: finer than the thinnest nerve is
/// wide.
const SPACING: f32 = 0.002;
/// Axes looked along, each both ways.
const AXES: u32 = 16;
/// Most threads used at once.
const MOST_THREADS: usize = 8;
/// Most structures a [`Set`] can hold.
pub const MOST: usize = 1024;

/// A set of structures.
type Set = [u64; MOST / 64];

fn insert(set: &mut Set, member: usize) {
    set[member / 64] |= 1 << (member % 64);
}

fn contains(set: &Set, member: usize) -> bool {
    set[member / 64] & (1 << (member % 64)) != 0
}

/// A surface to look at.
#[derive(Clone, Copy, Debug)]
pub struct Piece<'a> {
    pub positions: &'a [[f32; 3]],
    pub triangles: &'a [[u32; 3]],
    /// Whether it can be lifted off (a bone cannot).
    pub lifts: bool,
    /// Whether it covers what lies behind it. Fat packed between other
    /// structures gives way to them, and holds none of them back.
    pub covers: bool,
}

/// One structure lifted off, and how much of it was exposed when it was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub piece: usize,
    /// 0 to 1.
    pub exposure: f32,
}

/// Directions spread evenly over half the sphere (a Fibonacci lattice).
fn axes() -> impl Iterator<Item = Vec3> {
    let golden = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());
    (0..AXES).map(move |k| {
        let y = 1.0 - (k as f32 + 0.5) / AXES as f32;
        let ring = (1.0 - y * y).sqrt();
        let turn = golden * k as f32;
        Vec3::new(ring * turn.cos(), y, ring * turn.sin())
    })
}

/// Where the lines of sight along `axis` meet the pieces: line, depth and
/// piece, sorted.
fn hits(pieces: &[Piece<'_>], axis: Vec3) -> Vec<((i32, i32), f32, usize)> {
    let across = axis.any_orthonormal_vector();
    let up = axis.cross(across);
    let mut found = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        for triangle in piece.triangles {
            let corner = |i: u32| {
                let p = Vec3::from_array(*piece.positions.get(i as usize)?);
                Some((Vec2::new(p.dot(across), p.dot(up)) / SPACING, p.dot(axis)))
            };
            let [Some(a), Some(b), Some(c)] = triangle.map(corner) else {
                continue;
            };
            let twice = (b.0 - a.0).perp_dot(c.0 - a.0);
            if twice.abs() < 1e-9 {
                continue;
            }
            let low = a.0.min(b.0).min(c.0).ceil();
            let high = a.0.max(b.0).max(c.0).floor();
            for y in low.y as i32..=high.y as i32 {
                for x in low.x as i32..=high.x as i32 {
                    let at = Vec2::new(x as f32, y as f32);
                    let v = (at - a.0).perp_dot(c.0 - a.0) / twice;
                    let w = (b.0 - a.0).perp_dot(at - a.0) / twice;
                    let u = 1.0 - v - w;
                    if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                        found.push(((x, y), u * a.1 + v * b.1 + w * c.1, index));
                    }
                }
            }
        }
    }
    found.sort_by(|p, q| p.0.cmp(&q.0).then(p.1.total_cmp(&q.1)).then(p.2.cmp(&q.2)));
    found
}

/// How many lines of sight reach each piece from behind each set of others.
type Views = HashMap<(usize, Set), u32>;

fn views_along(pieces: &[Piece<'_>], axis: Vec3) -> Views {
    let mut views = Views::new();
    let mut look = |line: &mut dyn Iterator<Item = usize>| {
        let mut passed = Set::default();
        for piece in line {
            if !contains(&passed, piece) {
                *views.entry((piece, passed)).or_insert(0) += 1;
                if pieces[piece].covers {
                    insert(&mut passed, piece);
                }
            }
        }
    };
    let hits = hits(pieces, axis);
    for line in hits.chunk_by(|p, q| p.0 == q.0) {
        look(&mut line.iter().map(|hit| hit.2));
        look(&mut line.iter().rev().map(|hit| hit.2));
    }
    views
}

/// The views along every axis, shared among a few threads. They are counts,
/// so the sum does not depend on which thread finishes first.
fn views(pieces: &[Piece<'_>]) -> Views {
    let axes: Vec<Vec3> = axes().collect();
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let share = axes.len().div_ceil(threads.min(MOST_THREADS));
    let mut total = Views::new();
    std::thread::scope(|scope| {
        let workers: Vec<_> = axes
            .chunks(share)
            .map(|axes| {
                scope.spawn(move || {
                    axes.iter()
                        .map(|axis| views_along(pieces, *axis))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for worker in workers {
            match worker.join() {
                Ok(found) => {
                    for (view, count) in found.into_iter().flatten() {
                        *total.entry(view).or_insert(0) += count;
                    }
                }
                // A panic in a worker is a panic here.
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
    });
    total
}

/// Works out the order. `None` when there are more than [`MOST`] pieces.
pub fn order(pieces: &[Piece<'_>]) -> Option<Vec<Step>> {
    if pieces.len() > MOST {
        return None;
    }
    let views = views(pieces);
    let mut seen = vec![0_u64; pieces.len()];
    let mut clear = vec![0_u64; pieces.len()];
    // For each view, how many of the pieces in front are still there; for
    // each piece, the views it stands in front of.
    let mut left = Vec::with_capacity(views.len());
    let mut hides: Vec<Vec<usize>> = vec![Vec::new(); pieces.len()];
    for ((piece, front), count) in views {
        let blockers = (0..pieces.len()).filter(|k| contains(&front, *k));
        let mut standing = 0_u32;
        for blocker in blockers {
            hides[blocker].push(left.len());
            standing += 1;
        }
        seen[piece] += u64::from(count);
        if standing == 0 {
            clear[piece] += u64::from(count);
        }
        left.push((piece, standing, count));
    }

    let mut waiting: Vec<usize> = (0..pieces.len()).filter(|k| pieces[*k].lifts).collect();
    let mut steps = Vec::with_capacity(waiting.len());
    while !waiting.is_empty() {
        let exposure = |k: usize| clear[k] as f64 / seen[k].max(1) as f64;
        let mut best = 0;
        for slot in 1..waiting.len() {
            if exposure(waiting[slot]) > exposure(waiting[best]) {
                best = slot;
            }
        }
        let piece = waiting.remove(best);
        steps.push(Step {
            piece,
            exposure: exposure(piece) as f32,
        });
        for view in &hides[piece] {
            let (behind, standing, count) = &mut left[*view];
            *standing -= 1;
            if *standing == 0 {
                clear[*behind] += u64::from(*count);
            }
        }
    }
    Some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A closed box about the origin, `half` metres from middle to face.
    fn cube(half: f32) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let positions = (0..8)
            .map(|n| [0, 1, 2].map(|bit| if n >> bit & 1 == 1 { half } else { -half }))
            .collect();
        let faces = [
            [0, 4, 6, 2],
            [1, 3, 7, 5],
            [0, 1, 5, 4],
            [2, 6, 7, 3],
            [0, 2, 3, 1],
            [4, 5, 7, 6],
        ];
        let triangles = faces
            .iter()
            .flat_map(|&[a, b, c, d]| [[a, b, c], [a, c, d]])
            .collect();
        (positions, triangles)
    }

    #[test]
    fn nested_boxes_come_off_from_the_outside_and_the_core_stays() {
        // Listed inside out, so the order cannot come from the list.
        let boxes = [0.01, 0.02, 0.03, 0.04].map(cube);
        let pieces: Vec<Piece<'_>> = boxes
            .iter()
            .enumerate()
            .map(|(k, (positions, triangles))| Piece {
                positions,
                triangles,
                lifts: k > 0,
                covers: true,
            })
            .collect();
        let steps = order(&pieces).unwrap_or_default();
        let lifted: Vec<usize> = steps.iter().map(|s| s.piece).collect();
        assert_eq!(lifted, [3, 2, 1]);
        for step in steps {
            assert_eq!(step.exposure, 1.0, "{step:?}");
        }
    }

    #[test]
    fn what_covers_nothing_holds_nothing_back() {
        let boxes = [0.01, 0.02, 0.03].map(cube);
        let mut pieces: Vec<Piece<'_>> = boxes
            .iter()
            .map(|(positions, triangles)| Piece {
                positions,
                triangles,
                lifts: true,
                covers: true,
            })
            .collect();
        pieces[1].covers = false;
        let steps = order(&pieces).unwrap_or_default();
        // With the outermost gone both of the others are wholly exposed.
        assert_eq!(steps.first().map(|s| s.piece), Some(2));
        assert!(steps.iter().all(|s| s.exposure == 1.0), "{steps:?}");
    }

    #[test]
    fn too_many_pieces_are_refused() {
        let (positions, triangles) = cube(0.01);
        let piece = Piece {
            positions: &positions,
            triangles: &triangles,
            lifts: true,
            covers: true,
        };
        assert!(order(&vec![piece; MOST + 1]).is_none());
    }
}
