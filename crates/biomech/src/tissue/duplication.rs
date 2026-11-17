//! One copy of a lattice cube for each separate piece of material in it.
//!
//! A lattice whose cubes share their corners glues together everything
//! that lies in one cube. Two pieces of tissue closer together than a cube,
//! such as the two lips of a groove, then move as one: "topologically
//! distant parts" become "mechanically connected" (`nesme2009-composite`,
//! section 4.3). The cure, used by `teran2005` (section VI) for "the
//! concavity between the two heads of the bicep" and by
//! `nesme2009-composite` on hexahedral grids, is to give each connected
//! piece of material inside a cube its own copy of the cube and of its
//! corners, and to join copies of neighbouring cubes at their shared
//! corners only where the material runs on across the face between them.
//!
//! This module builds such a lattice for a body given by an inside test,
//! with the pieces found from sample points on a regular grid inside each
//! cube. It serves the book's laboratory on the idea; the lattices of the
//! arm's bodies ([`super::lattice::Lattice`]) are built without it.

use nalgebra::Vector3;

/// One copy of a cube: the cube, the piece of material it carries, its
/// corner nodes and its filled fraction.
#[derive(Clone, Debug, PartialEq)]
pub struct CubeCopy {
    /// Position of the cube in the grid, counted in cubes from the origin.
    pub index: [usize; 3],
    /// Which piece of the cube's material this copy carries, counted from 0
    /// within the cube.
    pub piece: usize,
    /// Corner nodes, ordered by the bits of the corner number (x, then y,
    /// then z), as [`super::solid::Element::nodes`].
    pub nodes: [usize; 8],
    /// Share of the cube's sample points that belong to this piece: the
    /// copy's filled fraction.
    pub fill: f64,
}

/// A lattice of cube copies.
#[derive(Clone, Debug, PartialEq)]
pub struct SplitLattice {
    origin: Vector3<f64>,
    spacing: f64,
    samples: usize,
    /// Each node's position before any motion, in metres. Copies of one
    /// cube have their own corner nodes at the same positions.
    pub reference: Vec<Vector3<f64>>,
    pub copies: Vec<CubeCopy>,
    /// For each sample point inside the body, the copy that carries it, by
    /// the point's global sample index (see [`Self::sample_index`]).
    owners: Vec<Option<usize>>,
    counts: [usize; 3],
}

/// Why a split lattice could not be built.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SplitError {
    #[error("the lattice needs a positive, finite spacing")]
    Spacing,
    #[error("each cube needs at least one sample point along each axis")]
    Samples,
    #[error("no sample point of the lattice lies inside the body")]
    Empty,
}

/// Neighbours of a sample point that share a face with it.
const FACE_STEPS: [[isize; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

/// Disjoint sets of corner slots, by path halving.
struct Sets(Vec<usize>);

impl Sets {
    fn find(&mut self, mut a: usize) -> usize {
        while self.0[a] != a {
            self.0[a] = self.0[self.0[a]];
            a = self.0[a];
        }
        a
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.0[a.max(b)] = a.min(b);
        }
    }
}

impl SplitLattice {
    /// The lattice of `counts` cubes of edge `spacing` from `origin`, with
    /// `samples` sample points along each edge of each cube (at the centres
    /// of equal sub-cubes). A sub-cube whose centre `inside` accepts is
    /// material. With `duplicate`, a cube gets one copy for each piece of
    /// its material that is connected through shared faces of sub-cubes, and
    /// two copies of face-neighbouring cubes share the four corners of that
    /// face where a sub-cube of one touches a sub-cube of the other across
    /// it. Without `duplicate`, each cube with any material is one copy and
    /// all copies share corners by position, as in an ordinary lattice.
    pub fn new(
        origin: Vector3<f64>,
        spacing: f64,
        counts: [usize; 3],
        samples: usize,
        inside: impl Fn(&Vector3<f64>) -> bool,
        duplicate: bool,
    ) -> Result<Self, SplitError> {
        if !(spacing.is_finite() && spacing > 0.0) {
            return Err(SplitError::Spacing);
        }
        if samples == 0 {
            return Err(SplitError::Samples);
        }
        let grid = counts.map(|count| count * samples);
        let total = grid[0] * grid[1] * grid[2];
        let flat = |p: [usize; 3]| p[0] + grid[0] * (p[1] + grid[1] * p[2]);
        let step = spacing / samples as f64;
        let mut material = vec![false; total];
        for k in 0..grid[2] {
            for j in 0..grid[1] {
                for i in 0..grid[0] {
                    let centre = origin
                        + Vector3::new(i as f64 + 0.5, j as f64 + 0.5, k as f64 + 0.5) * step;
                    material[flat([i, j, k])] = inside(&centre);
                }
            }
        }
        // The pieces of each cube, by flood fill within the cube.
        let mut owners: Vec<Option<usize>> = vec![None; total];
        let mut copies: Vec<CubeCopy> = Vec::new();
        let per_cube = samples * samples * samples;
        for ck in 0..counts[2] {
            for cj in 0..counts[1] {
                for ci in 0..counts[0] {
                    let cube = [ci, cj, ck];
                    let start = cube.map(|c| c * samples);
                    let mut pieces = 0;
                    for local in 0..per_cube {
                        let offset = [
                            local % samples,
                            (local / samples) % samples,
                            local / (samples * samples),
                        ];
                        let seed = [0, 1, 2].map(|a| start[a] + offset[a]);
                        let seed = flat(seed);
                        if !material[seed] || owners[seed].is_some() {
                            continue;
                        }
                        // A new piece, unless every piece of the cube is one.
                        let copy = if duplicate || pieces == 0 {
                            copies.push(CubeCopy {
                                index: cube,
                                piece: pieces,
                                nodes: [0; 8],
                                fill: 0.0,
                            });
                            pieces += 1;
                            copies.len() - 1
                        } else {
                            copies.len() - 1
                        };
                        let mut stack = vec![seed];
                        owners[seed] = Some(copy);
                        while let Some(at) = stack.pop() {
                            copies[copy].fill += 1.0 / per_cube as f64;
                            let p = [
                                at % grid[0],
                                (at / grid[0]) % grid[1],
                                at / (grid[0] * grid[1]),
                            ];
                            for delta in FACE_STEPS {
                                let mut q = [0; 3];
                                let mut within = true;
                                for a in 0..3 {
                                    let value = p[a] as isize + delta[a];
                                    if value < start[a] as isize
                                        || value >= (start[a] + samples) as isize
                                    {
                                        within = false;
                                        break;
                                    }
                                    q[a] = value as usize;
                                }
                                if !within {
                                    continue;
                                }
                                let q = flat(q);
                                if material[q] && owners[q].is_none() {
                                    owners[q] = Some(copy);
                                    stack.push(q);
                                }
                            }
                        }
                    }
                }
            }
        }
        if copies.is_empty() {
            return Err(SplitError::Empty);
        }
        // Corner slots, eight per copy, joined where the copies share them.
        let node_grid = counts.map(|count| count + 1);
        let node_at = |p: [usize; 3]| p[0] + node_grid[0] * (p[1] + node_grid[1] * p[2]);
        let corner_of =
            |copy: &CubeCopy, corner: usize| [0, 1, 2].map(|a| copy.index[a] + ((corner >> a) & 1));
        let mut sets = Sets((0..8 * copies.len()).collect());
        if duplicate {
            // A sub-cube on one side of a cube face and its neighbour on the
            // other side, both material: their copies share that face.
            for at in 0..total {
                let Some(a) = owners[at] else { continue };
                let p = [
                    at % grid[0],
                    (at / grid[0]) % grid[1],
                    at / (grid[0] * grid[1]),
                ];
                for axis in 0..3 {
                    if p[axis] % samples != samples - 1 || p[axis] + 1 >= grid[axis] {
                        continue;
                    }
                    let mut q = p;
                    q[axis] += 1;
                    let Some(b) = owners[flat(q)] else { continue };
                    // The four corners on the face between the two cubes.
                    for corner in 0..8 {
                        if (corner >> axis) & 1 == 1 {
                            let other = corner & !(1 << axis);
                            sets.join(8 * a + corner, 8 * b + other);
                        }
                    }
                }
            }
        } else {
            let mut first: Vec<Option<usize>> =
                vec![None; node_grid[0] * node_grid[1] * node_grid[2]];
            for (index, copy) in copies.iter().enumerate() {
                for corner in 0..8 {
                    let node = node_at(corner_of(copy, corner));
                    match first[node] {
                        Some(slot) => sets.join(slot, 8 * index + corner),
                        None => first[node] = Some(8 * index + corner),
                    }
                }
            }
        }
        let mut numbers: Vec<Option<usize>> = vec![None; 8 * copies.len()];
        let mut reference = Vec::new();
        for (index, copy) in copies.iter_mut().enumerate() {
            for corner in 0..8 {
                let root = sets.find(8 * index + corner);
                let number = match numbers[root] {
                    Some(number) => number,
                    None => {
                        let c = corner_of(copy, corner);
                        reference.push(
                            origin + Vector3::new(c[0] as f64, c[1] as f64, c[2] as f64) * spacing,
                        );
                        numbers[root] = Some(reference.len() - 1);
                        reference.len() - 1
                    }
                };
                copy.nodes[corner] = number;
            }
        }
        Ok(Self {
            origin,
            spacing,
            samples,
            reference,
            copies,
            owners,
            counts: grid,
        })
    }

    /// The global index of the sample point `p` sub-cubes from the origin
    /// along each axis, or `None` outside the lattice.
    pub fn sample_index(&self, p: [usize; 3]) -> Option<usize> {
        (p[0] < self.counts[0] && p[1] < self.counts[1] && p[2] < self.counts[2])
            .then(|| p[0] + self.counts[0] * (p[1] + self.counts[1] * p[2]))
    }

    /// Sample points along each axis of the whole lattice.
    pub fn sample_counts(&self) -> [usize; 3] {
        self.counts
    }

    /// Edge of one sub-cube, in metres.
    pub fn sample_spacing(&self) -> f64 {
        self.spacing / self.samples as f64
    }

    /// The copy that carries sample point `p`, or `None` where there is no
    /// material.
    pub fn owner(&self, p: [usize; 3]) -> Option<usize> {
        self.sample_index(p).and_then(|index| self.owners[index])
    }

    /// The position of the point `point` (in metres, before any motion)
    /// within the cube of copy `copy`, from 0 to 1 along each axis.
    pub fn local(&self, copy: usize, point: &Vector3<f64>) -> Vector3<f64> {
        let index = self.copies[copy].index;
        Vector3::from_fn(|axis, _| {
            (point[axis] - self.origin[axis]) / self.spacing - index[axis] as f64
        })
    }

    /// Number of cubes that hold material, each counted once.
    pub fn cube_count(&self) -> usize {
        self.copies.iter().filter(|copy| copy.piece == 0).count()
    }

    /// Number of cubes whose material is in more than one piece.
    pub fn split_cube_count(&self) -> usize {
        self.copies.iter().filter(|copy| copy.piece == 1).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A U: two prongs 8 mm wide with a 4 mm slot between them, on a base,
    /// in cubes of 8 mm so that the slot runs through the middle column.
    fn u_shape(p: &Vector3<f64>) -> bool {
        let x = p.x * 1000.0;
        let z = p.z * 1000.0;
        let across = (2.0..22.0).contains(&x);
        let base = (2.0..14.0).contains(&z);
        let prong = (14.0..78.0).contains(&z) && !(10.0..14.0).contains(&x);
        across && (base || prong)
    }

    fn lattice(duplicate: bool) -> Result<SplitLattice, SplitError> {
        SplitLattice::new(Vector3::zeros(), 0.008, [3, 2, 10], 4, u_shape, duplicate)
    }

    #[test]
    fn the_slotted_column_gets_two_copies_and_the_fills_are_kept() -> Result<(), SplitError> {
        let plain = lattice(false)?;
        let split = lattice(true)?;
        assert_eq!(plain.cube_count(), split.cube_count());
        assert_eq!(plain.split_cube_count(), 0);
        // The slot runs through the middle column above the base: layers 2
        // to 9, two cubes deep.
        assert_eq!(split.split_cube_count(), 16);
        assert!(split.reference.len() > plain.reference.len());
        let total = |l: &SplitLattice| l.copies.iter().map(|c| c.fill).sum::<f64>();
        assert!((total(&plain) - total(&split)).abs() < 1e-12);
        Ok(())
    }

    #[test]
    fn without_a_slot_duplication_changes_nothing() -> Result<(), SplitError> {
        let solid = |p: &Vector3<f64>| p.x < 0.02;
        let plain = SplitLattice::new(Vector3::zeros(), 0.008, [3, 2, 2], 4, solid, false)?;
        let split = SplitLattice::new(Vector3::zeros(), 0.008, [3, 2, 2], 4, solid, true)?;
        assert_eq!(plain, split);
        Ok(())
    }

    #[test]
    fn the_two_lips_of_the_slot_have_their_own_nodes() -> Result<(), SplitError> {
        let split = lattice(true)?;
        let top: Vec<&CubeCopy> = split
            .copies
            .iter()
            .filter(|c| c.index == [1, 0, 9])
            .collect();
        assert_eq!(top.len(), 2);
        let shared = top[0]
            .nodes
            .iter()
            .filter(|n| top[1].nodes.contains(n))
            .count();
        assert_eq!(shared, 0);
        Ok(())
    }
}
