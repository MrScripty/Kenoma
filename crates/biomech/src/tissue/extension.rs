//! Nodes whose positions follow the whole cubes beside them: the aggregated
//! unfitted finite element method of Badia, Verdugo & Martín (2018), *The
//! aggregated unfitted finite element method for elliptic problems*,
//! Computer Methods in Applied Mechanics and Engineering 336, 533–553
//! (`badia2018-aggregated-unfitted`).
//!
//! # Why
//!
//! A body on a lattice ([`super::lattice`]) has cubes the surface cuts. The
//! corners of a cut cube that lie outside the body belong to no cube wholly
//! inside it; they are held only by the little tissue the cut cubes hold.
//! Along a muscle's fibres such corners form strands that end, where the
//! body tapers, with nothing beyond them: a free end carries no tension, so
//! the strand slides until the fibres beside it are slack, and a layer about
//! a cube thick pulls little. That is an error in proportion to the size of
//! the cubes, and it was measured as such (`tests/tissue_belly.rs`).
//!
//! # The method
//!
//! Cubes are *interior* when they lie wholly inside the body (filled
//! fraction 1), *cut* otherwise. The paper's Algorithm 2.1 joins every cut
//! cube to an interior one, its *root*, growing one layer of cubes at a time
//! through shared faces: in each round, a cube not yet joined takes the root
//! of the joined face neighbour whose root is nearest (the paper's "the
//! aggregate containing the closest interior cell"). The *outer* nodes are
//! the corners that belong to no interior cube. Each outer node is given to
//! one of the cubes that hold it (the paper leaves the choice free; here the
//! cube whose root is nearest the node, which keeps the extrapolation
//! shortest), and its position is the root's trilinear interpolation
//! continued outward to the node (the paper's equation 1):
//!
//! `x_b = Σ_a φ_a(X_b) x_a`, over the eight corners `a` of the root cube,
//!
//! with `φ_a` the root's shape functions evaluated at the node's reference
//! position `X_b`, which lies outside the root, so some weights are negative.
//! The weights sum to one and reproduce any affine map exactly: a uniform
//! deformation of the body is still represented exactly. The outer nodes are
//! not unknowns; forces on them are carried to the corners of their roots by
//! the same weights, and stiffness by `Eᵀ K E` ([`Extension::carry`],
//! [`Extension::reduce`]).
//!
//! # Where this departs from the paper
//!
//! - The paper solves a linear problem for a scalar; here the same linear
//!   constraint is put on the node positions of a nonlinear solid. Because
//!   it is linear and reproduces affine maps, the reference shape satisfies
//!   it, and so does every shape a Newton step or line search reaches from a
//!   shape that does.
//! - Aggregation runs through every pair of cubes that share a face, rather
//!   than only faces that meet the body, which would need the surface; on
//!   the lattices here a face between two cubes that both hold tissue meets
//!   the body except in rare thin wedges.
//! - The paper's Lemma 2.2 bounds the aggregates when every cut cube reaches
//!   an interior cube in at most `γ_max` face steps, and takes `γ_max = 3` in
//!   three dimensions (every cut cube shares a corner with an interior one);
//!   cubes that would break the bound are to be eliminated. Here the bound
//!   is two face steps ([`MAX_AGGREGATION_STEPS`]): a cube that shares an
//!   edge with a whole cube is reached, one that shares only a corner is
//!   not. The reason is measured, not taken from the paper. The farther a
//!   node lies from its root, the larger the root's shape functions are
//!   there: up to 4 in size two steps out, up to 8 three steps out (the
//!   paper's constants grow with the norm of this extension, its Lemma 5.1).
//!   With three steps, the relaxed brachioradialis on 8 mm cubes pressing on
//!   bone at 86° of elbow flexion left 14 to 53 N unbalanced after 150
//!   iterations, however small the turn was made; with two steps, or with
//!   the bones taken away, it balanced in a few iterations. The spindle of
//!   `tests/tissue_belly.rs` pulls the same with two steps as with three, to
//!   within 0.01 of its line muscle on every lattice. Two steps do not
//!   remove the cause, they move it: the same body, relaxed, stopped at
//!   101–102° after 150 iterations (15 to 24 N unbalanced). A surface point
//!   pressed on bone in a cube whose outer corners are tied can only move
//!   as its root's map carries it, so the contact pushes on the whole root
//!   through large weights; with the outer nodes free the same turns
//!   balance. Traced iteration by iteration, that search was not stuck: its
//!   energy fell at every step, from 0.073 to −0.083 J over the 150
//!   iterations, nodes moving up to 10 mm, almost every step taken with the
//!   positive stiffness because the exact one is not positive definite
//!   there. Left to run, it balances after 261 iterations, and the body then
//!   turns on to 130° in a few iterations a degree; the arm's searches are
//!   now allowed 400 (`biomech_arm::tissue_arm::SolveSettings`). Leaving
//!   the contact's curvature out of the exact stiffness did not change this
//!   (it still stopped, at 101.5°).
//! - Tissue cannot be eliminated: a cube further than
//!   [`MAX_AGGREGATION_STEPS`] from any interior cube (a tendon thinner than
//!   a cube, the thin end of a belly) keeps its corners free, as without the
//!   method, and so do outer nodes that only such cubes hold.
//! - Nodes the caller names as *independent* (the nodes a body is bound by,
//!   which are held where a bone puts them) are never tied, outer or not:
//!   the paper imposes boundary values weakly, by Nitsche's method, which
//!   this code does not use.

use nalgebra::{Matrix3, Vector3};

use super::lattice::{trilinear_weights, Lattice};
use super::sparse::{BlockMatrix, Pattern};

/// A cube counts as interior when its filled fraction is at least this: the
/// paper's `K ⊂ Ω`, with room for rounding in the measured fraction.
pub const INTERIOR_FILL: f64 = 1.0 - 1e-9;

/// Most face steps from a cut cube to its root: the paper's `γ_max`, taken
/// as two rather than its three; see the module description.
pub const MAX_AGGREGATION_STEPS: usize = 2;

/// Why an extension could not be built.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ExtensionError {
    #[error("node {node} is named, but there are {count} nodes")]
    UnknownNode { node: usize, count: usize },
    #[error("node {node} is tied more than once")]
    TiedTwice { node: usize },
    #[error("node {node} is tied to node {master}, which is itself tied")]
    MasterTied { node: usize, master: usize },
    #[error("the weights of node {node} must be finite and sum to one")]
    InvalidWeights { node: usize },
}

/// A node whose position is a weighted sum of the positions of others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TiedNode {
    pub node: usize,
    /// The nodes it follows: the corners of its root cube.
    pub masters: [usize; 8],
    /// The root's shape functions at the node; they sum to one.
    pub weights: [f64; 8],
}

/// Tied nodes of a body (or of a system of bodies): which nodes follow
/// others, and how.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extension {
    node_count: usize,
    tied: Vec<TiedNode>,
    /// Index in `tied` of each node's entry, or `u32::MAX` for a node that
    /// is an unknown.
    slot: Vec<u32>,
}

impl Extension {
    /// No node of `node_count` is tied.
    pub fn none(node_count: usize) -> Self {
        Self {
            node_count,
            tied: Vec::new(),
            slot: vec![u32::MAX; node_count],
        }
    }

    /// The nodes `tied` follow their masters among `node_count` nodes. No
    /// master may itself be tied, and no node be tied twice.
    pub fn new(node_count: usize, tied: Vec<TiedNode>) -> Result<Self, ExtensionError> {
        let mut slot = vec![u32::MAX; node_count];
        let known = |node: usize| {
            if node < node_count {
                Ok(())
            } else {
                Err(ExtensionError::UnknownNode {
                    node,
                    count: node_count,
                })
            }
        };
        for (index, entry) in tied.iter().enumerate() {
            known(entry.node)?;
            if slot[entry.node] != u32::MAX {
                return Err(ExtensionError::TiedTwice { node: entry.node });
            }
            slot[entry.node] = index as u32;
            let sum: f64 = entry.weights.iter().sum();
            if !entry.weights.iter().all(|w| w.is_finite()) || (sum - 1.0).abs() > 1e-9 {
                return Err(ExtensionError::InvalidWeights { node: entry.node });
            }
        }
        for entry in &tied {
            for &master in &entry.masters {
                known(master)?;
                if slot[master] != u32::MAX {
                    return Err(ExtensionError::MasterTied {
                        node: entry.node,
                        master,
                    });
                }
            }
        }
        Ok(Self {
            node_count,
            tied,
            slot,
        })
    }

    pub fn node_count(&self) -> usize {
        self.node_count
    }

    pub fn tied(&self) -> &[TiedNode] {
        &self.tied
    }

    /// Whether no node is tied.
    pub fn is_empty(&self) -> bool {
        self.tied.is_empty()
    }

    /// Whether `node` follows others. A node beyond the count is not tied.
    pub fn is_tied(&self, node: usize) -> bool {
        self.slot.get(node).is_some_and(|&slot| slot != u32::MAX)
    }

    /// Adds the nodes of `other` after this extension's nodes.
    pub(super) fn append(&mut self, other: &Extension) {
        let offset = self.node_count;
        let shift = self.tied.len() as u32;
        self.slot.extend(other.slot.iter().map(|&slot| {
            if slot == u32::MAX {
                u32::MAX
            } else {
                slot + shift
            }
        }));
        self.tied.extend(other.tied.iter().map(|entry| TiedNode {
            node: entry.node + offset,
            masters: entry.masters.map(|master| master + offset),
            weights: entry.weights,
        }));
        self.node_count += other.node_count;
    }

    /// Puts every tied node where its masters put it. The same map carries a
    /// step of the unknowns to a step of every node. `values` must hold one
    /// entry per node; fewer is a programming error and panics.
    pub fn place(&self, values: &mut [Vector3<f64>]) {
        for entry in &self.tied {
            let mut at = Vector3::zeros();
            for (master, weight) in entry.masters.iter().zip(&entry.weights) {
                at += values[*master] * *weight;
            }
            values[entry.node] = at;
        }
    }

    /// Carries the force on every tied node to its masters, by the same
    /// weights, and leaves zero on the tied node: the derivative of an
    /// energy with respect to the unknowns, from its derivative with respect
    /// to every node. The total force is kept, and so is its moment about
    /// any point, because a tied node is at the weighted mean of its masters.
    /// `forces` must hold one entry per node.
    pub fn carry(&self, forces: &mut [Vector3<f64>]) {
        for entry in &self.tied {
            let force = forces[entry.node];
            forces[entry.node] = Vector3::zeros();
            for (master, weight) in entry.masters.iter().zip(&entry.weights) {
                forces[*master] += force * *weight;
            }
        }
    }

    /// The unknowns `node` stands for, with their weights: the node itself
    /// with weight one, or the masters of a tied node.
    pub(super) fn targets(&self, node: usize) -> ([usize; 8], [f64; 8], usize) {
        match self.slot.get(node) {
            Some(&slot) if slot != u32::MAX => {
                let entry = &self.tied[slot as usize];
                (entry.masters, entry.weights, 8)
            }
            _ => {
                let mut nodes = [0; 8];
                let mut weights = [0.0; 8];
                nodes[0] = node;
                weights[0] = 1.0;
                (nodes, weights, 1)
            }
        }
    }

    /// Each group of nodes with every tied node replaced by its masters: the
    /// couplings of the reduced matrix ([`Self::reduce`]).
    pub fn map_groups<'a>(
        &'a self,
        groups: impl IntoIterator<Item = &'a [usize]> + 'a,
    ) -> impl Iterator<Item = Vec<usize>> + 'a {
        groups.into_iter().map(move |group| {
            let mut out = Vec::with_capacity(group.len());
            for &node in group {
                let (nodes, _, count) = self.targets(node);
                out.extend_from_slice(&nodes[..count]);
            }
            out.sort_unstable();
            out.dedup();
            out
        })
    }

    /// Adds `Eᵀ K E` to `out`, with `K` the matrix `full` over every node
    /// and `E` the map from the unknowns to every node. The rows and columns
    /// of tied nodes are left empty; a solver must treat them as held.
    pub fn reduce(&self, full: &BlockMatrix, out: &mut BlockMatrix) {
        for (row, column, block) in full.blocks() {
            self.spread(row, column, block, out);
        }
    }

    /// Adds the part of `Eᵀ K E` that block `(row, column)` of `K` makes.
    pub(super) fn spread(
        &self,
        row: usize,
        column: usize,
        block: &Matrix3<f64>,
        out: &mut BlockMatrix,
    ) {
        let (rows, row_weights, row_count) = self.targets(row);
        let (columns, column_weights, column_count) = self.targets(column);
        for a in 0..row_count {
            for b in 0..column_count {
                out.add(
                    rows[a],
                    columns[b],
                    &(block * (row_weights[a] * column_weights[b])),
                );
            }
        }
    }

    /// Where each block of a matrix with the pattern of `full` goes when
    /// reduced into a matrix with the pattern of `out`
    /// ([`Reduction::reduce`]).
    pub fn reduction(&self, full: &BlockMatrix, out: &BlockMatrix) -> Reduction {
        let out_blocks = out.pattern_block_count();
        // Each part of the reduction in the order [`Self::reduce`] adds it:
        // the full matrix's blocks in the order of its slots, each spread
        // over its row's and column's unknowns in turn.
        let parts = |visit: &mut dyn FnMut(usize, usize, usize, f64)| {
            for (source, (row, column)) in full.pattern_entries().enumerate() {
                let (rows, row_weights, row_count) = self.targets(row);
                let (columns, column_weights, column_count) = self.targets(column);
                for a in 0..row_count {
                    for b in 0..column_count {
                        visit(
                            source,
                            rows[a],
                            columns[b],
                            row_weights[a] * column_weights[b],
                        );
                    }
                }
            }
        };
        let mut start = vec![0_usize; out_blocks + 1];
        let mut outside = Vec::new();
        parts(
            &mut |source, row, column, weight| match out.slot(row, column) {
                Some(slot) => start[slot + 1] += 1,
                None => outside.push((source, row, column, weight)),
            },
        );
        for slot in 0..out_blocks {
            start[slot + 1] += start[slot];
        }
        let mut sources = vec![0_u32; start[out_blocks]];
        let mut weights = vec![0.0; start[out_blocks]];
        let mut next = start.clone();
        parts(&mut |source, row, column, weight| {
            if let Some(slot) = out.slot(row, column) {
                sources[next[slot]] = source as u32;
                weights[next[slot]] = weight;
                next[slot] += 1;
            }
        });
        Reduction {
            full: full.pattern(),
            out: out.pattern(),
            start,
            sources,
            weights,
            outside,
        }
    }
}

/// How a matrix over every node is reduced to the unknowns, `Eᵀ K E`, for
/// matrices of one pattern reduced into matrices of another, worked out
/// once ([`Extension::reduction`]).
///
/// [`Extension::reduce`] spreads every block of the full matrix over the
/// unknowns its row and column stand for, finding each target block by a
/// search. Here each block of the reduced pattern instead knows which blocks
/// of the full pattern reach it, with which weights, in the order
/// [`Extension::reduce`] adds them; it is then the same sum, formed in the
/// same order from zero, and so the same bit for bit, and the blocks can be
/// formed side by side (with the `parallel` feature). The parts that fall
/// outside the reduced pattern, and the full matrix's blocks outside its own
/// pattern (contact between bodies), are added afterwards in the same order
/// as there.
#[derive(Clone, Debug)]
pub struct Reduction {
    /// The patterns the reduction was worked out for.
    full: Pattern,
    out: Pattern,
    /// The parts of reduced slot `s` are `start[s]..start[s + 1]`.
    start: Vec<usize>,
    /// The full matrix's slot and the weight of each part.
    sources: Vec<u32>,
    weights: Vec<f64>,
    /// Parts of the full pattern that fall outside the reduced pattern, in
    /// order: full slot, row, column, weight.
    outside: Vec<(usize, usize, usize, f64)>,
}

/// Reduced blocks given to one task when they are formed on several
/// threads.
#[cfg(feature = "parallel")]
const BLOCKS_PER_TASK: usize = 512;

/// Bands of rows the parts outside the patterns are added in, side by side
/// ([`BlockMatrix::add_in_bands`]): enough to keep every thread busy.
#[cfg(feature = "parallel")]
const BANDS: usize = 64;

#[cfg(feature = "parallel")]
impl Reduction {
    /// The parts outside the reduced pattern and the full matrix's blocks
    /// outside its own pattern, added in bands of the reduced matrix's rows
    /// side by side. Each band adds, of every part, what falls in its rows,
    /// in the order [`Reduction::reduce`] adds the parts one after another,
    /// so every block is the same sum. `None`, and nothing added, when `out`
    /// already holds blocks outside its pattern.
    fn spread_in_bands(
        &self,
        extension: &Extension,
        full: &BlockMatrix,
        out: &mut BlockMatrix,
    ) -> Option<()> {
        let blocks = full.pattern_blocks();
        let extras: Vec<(usize, usize, &Matrix3<f64>)> = full.extra_entries().collect();
        out.add_in_bands(BANDS, |band| {
            let rows = band.rows();
            for &(source, row, column, weight) in &self.outside {
                if rows.contains(&row) {
                    band.add(row, column, &(blocks[source] * weight));
                }
            }
            for &(row, column, block) in &extras {
                let (targets, row_weights, row_count) = extension.targets(row);
                let (columns, column_weights, column_count) = extension.targets(column);
                for a in 0..row_count {
                    if !rows.contains(&targets[a]) {
                        continue;
                    }
                    for b in 0..column_count {
                        band.add(
                            targets[a],
                            columns[b],
                            &(block * (row_weights[a] * column_weights[b])),
                        );
                    }
                }
            }
        })
    }
}

impl Reduction {
    /// Each reduced block's parts, in compressed rows: block `s` is
    /// `Σ weights[p] · full block sources[p]` over `p` in `start[s] ..
    /// start[s + 1]`, in that order (to check the GPU's plan of it, feature
    /// `cuda`).
    #[cfg(all(test, feature = "cuda", not(target_arch = "wasm32")))]
    pub(super) fn parts(&self) -> (&[usize], &[u32], &[f64]) {
        (&self.start, &self.sources, &self.weights)
    }

    /// The reduction of `full`'s pattern into `out`'s with the parts `start`,
    /// `sources` and `weights` (in compressed rows: block `s`'s parts are
    /// `start[s] .. start[s + 1]`), every part inside `out`'s pattern: the GPU back end's
    /// plan (feature `cuda`), which holds [`Extension::reduction`]'s parts in
    /// its order bit for bit, given to the CPU's reduction too so that it
    /// need not be worked out again. `None` when the lists do not fit the
    /// patterns.
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    pub(super) fn from_parts(
        full: &BlockMatrix,
        out: &BlockMatrix,
        start: &[u32],
        sources: Vec<u32>,
        weights: Vec<f64>,
    ) -> Option<Self> {
        let start: Vec<usize> = start.iter().map(|&value| value as usize).collect();
        let fits = start.len() == out.pattern_block_count() + 1
            && start.last() == Some(&sources.len())
            && weights.len() == sources.len()
            && sources
                .iter()
                .all(|&source| (source as usize) < full.pattern_block_count());
        fits.then(|| Self {
            full: full.pattern(),
            out: out.pattern(),
            start,
            sources,
            weights,
            outside: Vec::new(),
        })
    }

    /// Whether the reduction was worked out for matrices with the patterns
    /// of `full` and `out`.
    pub fn fits(&self, full: &BlockMatrix, out: &BlockMatrix) -> bool {
        self.full.matches(full) && self.out.matches(out)
    }

    /// Overwrites `out` with `Eᵀ K E`, `K` being `full`, exactly as
    /// [`Extension::reduce`] adds it to a cleared matrix. `extension` must
    /// be the one the reduction was worked out with, and the matrices must
    /// have its patterns ([`Self::fits`]); otherwise the reduction is done
    /// by [`Extension::reduce`].
    pub fn reduce(&self, extension: &Extension, full: &BlockMatrix, out: &mut BlockMatrix) {
        out.clear();
        if !self.fits(full, out) {
            extension.reduce(full, out);
            return;
        }
        let blocks = full.pattern_blocks();
        let form = |(slot, value): (usize, &mut Matrix3<f64>)| {
            let mut sum = Matrix3::zeros();
            for part in self.start[slot]..self.start[slot + 1] {
                sum += blocks[self.sources[part] as usize] * self.weights[part];
            }
            *value = sum;
        };
        #[cfg(feature = "parallel")]
        {
            use rayon::prelude::*;
            out.pattern_blocks_mut()
                .par_iter_mut()
                .enumerate()
                .with_min_len(BLOCKS_PER_TASK)
                .for_each(form);
        }
        #[cfg(not(feature = "parallel"))]
        out.pattern_blocks_mut()
            .iter_mut()
            .enumerate()
            .for_each(form);
        #[cfg(feature = "parallel")]
        if self.spread_in_bands(extension, full, out).is_some() {
            return;
        }
        for &(source, row, column, weight) in &self.outside {
            out.add(row, column, &(blocks[source] * weight));
        }
        for (row, column, block) in full.extra_entries() {
            extension.spread(row, column, block, out);
        }
    }
}

/// Every cube of a lattice joined to an interior cube, and the outer nodes
/// tied to the roots ([`Aggregation::of`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Aggregation {
    /// The root of each cube's aggregate (itself for an interior cube), or
    /// `None` for a cube further than [`MAX_AGGREGATION_STEPS`] from any
    /// interior cube.
    pub roots: Vec<Option<usize>>,
    /// The outer nodes, tied to their roots.
    pub extension: Extension,
    /// Outer nodes left free: held only by cubes no root reaches, or named
    /// independent.
    pub free_outer: Vec<usize>,
}

impl Aggregation {
    /// Aggregates the cubes of `lattice` and ties its outer nodes, leaving
    /// `independent` (the nodes the body is bound by) untied.
    pub fn of(lattice: &Lattice, independent: &[usize]) -> Result<Self, ExtensionError> {
        Self::with_root_fill(lattice, independent, INTERIOR_FILL)
    }

    /// As [`Self::of`], with every cube whose filled fraction is at least
    /// `root_fill` a root: the paper's threshold `η₀` (section 2), which it
    /// offers as a variant and does not analyse. [`Self::of`] takes the
    /// paper's analysed case, whole cubes only.
    pub fn with_root_fill(
        lattice: &Lattice,
        independent: &[usize],
        root_fill: f64,
    ) -> Result<Self, ExtensionError> {
        let cells = lattice.cells();
        let nodes = lattice.nodes();
        let h = lattice.spacing();
        let centre = |cell: usize| lattice.cell_corner(cell) + Vector3::repeat(0.5 * h);
        let mut roots: Vec<Option<usize>> = cells
            .iter()
            .enumerate()
            .map(|(index, cell)| (cell.fill >= root_fill).then_some(index))
            .collect();
        // Algorithm 2.1: one layer of cubes per round.
        for _ in 0..MAX_AGGREGATION_STEPS {
            let before = roots.clone();
            let mut changed = false;
            for (index, cell) in cells.iter().enumerate() {
                if before[index].is_some() {
                    continue;
                }
                let mut best: Option<(f64, usize)> = None;
                for axis in 0..3 {
                    for side in [-1_i64, 1] {
                        let mut at = cell.index.map(|i| i as i64);
                        at[axis] += side;
                        if at[axis] < 0 {
                            continue;
                        }
                        let Some(neighbour) = lattice.cell_at(at.map(|i| i as usize)) else {
                            continue;
                        };
                        let Some(root) = before[neighbour] else {
                            continue;
                        };
                        let distance = (centre(index) - centre(root)).norm_squared();
                        let better = match best {
                            None => true,
                            Some((d, r)) => distance < d || (distance == d && root < r),
                        };
                        if better {
                            best = Some((distance, root));
                        }
                    }
                }
                if let Some((_, root)) = best {
                    roots[index] = Some(root);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        let mut interior_node = vec![false; nodes.len()];
        let mut cells_of_node: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
        for (index, cell) in cells.iter().enumerate() {
            for &node in &cell.nodes {
                cells_of_node[node].push(index);
                if roots[index] == Some(index) {
                    interior_node[node] = true;
                }
            }
        }
        let mut keep = vec![false; nodes.len()];
        for &node in independent {
            let flag = keep.get_mut(node).ok_or(ExtensionError::UnknownNode {
                node,
                count: nodes.len(),
            })?;
            *flag = true;
        }
        let mut tied = Vec::new();
        let mut free_outer = Vec::new();
        for (node, position) in nodes.iter().enumerate() {
            if interior_node[node] {
                continue;
            }
            if keep[node] {
                free_outer.push(node);
                continue;
            }
            // The cube holding the node whose root is nearest it.
            let mut best: Option<(f64, usize)> = None;
            for &cell in &cells_of_node[node] {
                let Some(root) = roots[cell] else {
                    continue;
                };
                let distance = (position - centre(root)).norm_squared();
                let better = match best {
                    None => true,
                    Some((d, r)) => distance < d || (distance == d && root < r),
                };
                if better {
                    best = Some((distance, root));
                }
            }
            match best {
                Some((_, root)) => {
                    let local = (position - lattice.cell_corner(root)) / h;
                    tied.push(TiedNode {
                        node,
                        masters: cells[root].nodes,
                        weights: trilinear_weights(&local),
                    });
                }
                None => free_outer.push(node),
            }
        }
        Ok(Self {
            roots,
            extension: Extension::new(nodes.len(), tied)?,
            free_outer,
        })
    }

    /// Number of roots: the interior cubes (or, with
    /// [`Self::with_root_fill`], the cubes at least that full).
    pub fn interior_count(&self) -> usize {
        self.roots
            .iter()
            .enumerate()
            .filter(|(index, root)| **root == Some(*index))
            .count()
    }

    /// Number of cubes no interior cube reaches.
    pub fn unreached_count(&self) -> usize {
        self.roots.iter().filter(|root| root.is_none()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pseudo-random number in (−1, 1) from `state`.
    fn next(state: &mut u64) -> f64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (*state >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }

    #[test]
    fn the_planned_reduction_is_the_searched_one_bit_for_bit() {
        // Twelve nodes in three groups of four; nodes 1, 5 and 9 follow
        // others (with weights that do not round evenly), and blocks are
        // added both inside the full pattern and outside it, as contact
        // between bodies adds them. The reduced pattern leaves out one
        // group's coupling, so that some parts fall outside it too.
        let count = 12;
        let groups = [[0usize, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11]];
        let tied = [(1, [0, 2, 3, 4]), (5, [4, 6, 7, 8]), (9, [8, 10, 11, 0])].map(
            |(node, [a, b, c, d])| TiedNode {
                node,
                masters: [a, b, c, d, a, b, c, d],
                weights: [0.3, 0.1, 0.2, 0.15, 0.05, 0.07, 0.08, 0.05],
            },
        );
        let Ok(extension) = Extension::new(count, tied.to_vec()) else {
            panic!("the extension is valid");
        };
        let mut full = BlockMatrix::for_elements(count, &groups);
        let mapped: Vec<Vec<usize>> = extension
            .map_groups(groups[..2].iter().map(|group| &group[..]))
            .collect();
        let pattern = BlockMatrix::for_elements(count, &mapped);
        let mut state = 7;
        for _ in 0..400 {
            let row = (next(&mut state).abs() * count as f64) as usize % count;
            let column = (next(&mut state).abs() * count as f64) as usize % count;
            let block = Matrix3::from_fn(|_, _| next(&mut state) * 1e4);
            full.add(row, column, &block);
        }
        assert!(full.extra_block_count() > 0);
        let reduction = extension.reduction(&full, &pattern);
        assert!(!reduction.outside.is_empty());
        let mut searched = pattern.clone();
        extension.reduce(&full, &mut searched);
        let mut planned = pattern.clone();
        planned.add(3, 7, &Matrix3::identity()); // overwritten
        reduction.reduce(&extension, &full, &mut planned);
        let searched: Vec<_> = searched.blocks().map(|(r, c, b)| (r, c, *b)).collect();
        let planned: Vec<_> = planned.blocks().map(|(r, c, b)| (r, c, *b)).collect();
        assert_eq!(searched.len(), planned.len());
        for ((r, c, a), (s, d, b)) in searched.iter().zip(&planned) {
            assert_eq!((r, c), (s, d));
            for (x, y) in a.iter().zip(b.iter()) {
                assert_eq!(x.to_bits(), y.to_bits());
            }
        }
    }
}
