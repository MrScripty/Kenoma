//! Meshes of the plane elements: regular grids of squares or triangles, and
//! squares of several sizes refined locally with their hanging nodes tied.

use std::collections::{BTreeMap, HashMap};

use super::{Kind, PlaneError};

/// A node in the middle of a large square's edge, where smaller squares meet
/// it, made to follow that edge: its displacement is the average of the
/// displacements at the edge's two ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tie {
    pub node: usize,
    pub between: [usize; 2],
}

/// Nodes, cells and ties.
#[derive(Clone, Debug)]
pub struct Mesh {
    kind: Kind,
    nodes: Vec<[f64; 2]>,
    cells: Vec<Vec<usize>>,
    ties: Vec<Tie>,
    /// Side of each cell's square (for a triangle, of the square it was cut
    /// from), in metres.
    sizes: Vec<f64>,
}

impl Mesh {
    /// A rectangle with its lower left corner at `origin` and sides `size`,
    /// cut into `divisions` equal squares (for a triangular kind, each square
    /// cut into two triangles along the diagonal that rises to the right),
    /// keeping only the squares whose centre `keep` accepts. Nodes are
    /// numbered along x first by column, so that neighbours have close
    /// numbers.
    pub fn rectangle(
        kind: Kind,
        origin: [f64; 2],
        size: [f64; 2],
        [nx, ny]: [usize; 2],
        keep: impl Fn([f64; 2]) -> bool,
    ) -> Result<Self, PlaneError> {
        if nx == 0 || ny == 0 {
            return Err(PlaneError::Divisions(nx, ny));
        }
        let layout = kind.layout();
        let order = if matches!(
            layout,
            super::shape::Layout::Quad9 | super::shape::Layout::Tri6
        ) {
            2
        } else {
            1
        };
        let (hx, hy) = (size[0] / nx as f64, size[1] / ny as f64);
        let rows = order * ny + 1;
        let grid = |i: usize, j: usize| i * rows + j;
        let mut cells = Vec::new();
        let mut sizes = Vec::new();
        for i in 0..nx {
            for j in 0..ny {
                let centre = [
                    origin[0] + (i as f64 + 0.5) * hx,
                    origin[1] + (j as f64 + 0.5) * hy,
                ];
                if !keep(centre) {
                    continue;
                }
                let (a, b) = (order * i, order * j);
                let corner = |di: usize, dj: usize| grid(a + order * di, b + order * dj);
                let mid = |di: usize, dj: usize| grid(a + di, b + dj);
                match layout {
                    super::shape::Layout::Quad4 => {
                        cells.push(vec![corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)]);
                        sizes.push(hx.max(hy));
                    }
                    super::shape::Layout::Quad9 => {
                        cells.push(vec![
                            corner(0, 0),
                            corner(1, 0),
                            corner(1, 1),
                            corner(0, 1),
                            mid(1, 0),
                            mid(2, 1),
                            mid(1, 2),
                            mid(0, 1),
                            mid(1, 1),
                        ]);
                        sizes.push(hx.max(hy));
                    }
                    super::shape::Layout::Tri3 => {
                        cells.push(vec![corner(0, 0), corner(1, 0), corner(1, 1)]);
                        cells.push(vec![corner(0, 0), corner(1, 1), corner(0, 1)]);
                        sizes.extend([hx.max(hy); 2]);
                    }
                    super::shape::Layout::Tri6 => {
                        cells.push(vec![
                            corner(0, 0),
                            corner(1, 0),
                            corner(1, 1),
                            mid(1, 0),
                            mid(2, 1),
                            mid(1, 1),
                        ]);
                        cells.push(vec![
                            corner(0, 0),
                            corner(1, 1),
                            corner(0, 1),
                            mid(1, 1),
                            mid(1, 2),
                            mid(0, 1),
                        ]);
                        sizes.extend([hx.max(hy); 2]);
                    }
                }
            }
        }
        if cells.is_empty() {
            return Err(PlaneError::Empty);
        }
        let (step_x, step_y) = (hx / order as f64, hy / order as f64);
        let position = |index: usize| {
            let (i, j) = (index / rows, index % rows);
            [origin[0] + i as f64 * step_x, origin[1] + j as f64 * step_y]
        };
        Ok(Self::renumbered(kind, cells, sizes, position, Vec::new()))
    }

    /// A rectangle cut into `base` equal squares, those whose centre `keep`
    /// accepts kept, and each kept square divided into four, and those into
    /// four again, as many times as `level` asks at the square's centre (at
    /// most `max_level` times). Squares are then divided further until no
    /// square has a neighbour across an edge more than one level coarser
    /// (2:1 balance), so that each edge of a large square meets at most two
    /// smaller ones, and the node in the middle of such an edge is tied to
    /// its two ends.
    ///
    /// Only four-node squares can be refined this way.
    pub fn quadtree(
        kind: Kind,
        origin: [f64; 2],
        size: [f64; 2],
        [nx, ny]: [usize; 2],
        max_level: u32,
        keep: impl Fn([f64; 2]) -> bool,
        level: impl Fn([f64; 2]) -> u32,
    ) -> Result<Self, PlaneError> {
        if !matches!(kind, Kind::Q4 | Kind::Q4Mean) {
            return Err(PlaneError::NotRefinable { kind });
        }
        if nx == 0 || ny == 0 {
            return Err(PlaneError::Divisions(nx, ny));
        }
        let max_level = max_level.min(6);
        // Integer coordinates on the finest grid: a base square is `unit`
        // steps on a side.
        let unit = 1_i64 << max_level;
        let (step_x, step_y) = (
            size[0] / (nx as f64 * unit as f64),
            size[1] / (ny as f64 * unit as f64),
        );
        let place =
            |[i, j]: [i64; 2]| [origin[0] + i as f64 * step_x, origin[1] + j as f64 * step_y];
        // The centre of a square `h` finest steps on a side with its lower
        // left corner at `c`.
        let centre_of = |c: [i64; 2], h: i64| {
            [
                origin[0] + (c[0] as f64 + 0.5 * h as f64) * step_x,
                origin[1] + (c[1] as f64 + 0.5 * h as f64) * step_y,
            ]
        };
        // A leaf square: its lower left corner on the finest grid and its level.
        let mut leaves: Vec<([i64; 2], u32)> = Vec::new();
        for i in 0..nx as i64 {
            for j in 0..ny as i64 {
                let corner = [i * unit, j * unit];
                if keep(centre_of(corner, unit)) {
                    leaves.push((corner, 0));
                }
            }
        }
        if leaves.is_empty() {
            return Err(PlaneError::Empty);
        }
        let side = |level: u32| unit >> level;
        let split = |([i, j], l): ([i64; 2], u32)| {
            let h = side(l + 1);
            [[i, j], [i + h, j], [i, j + h], [i + h, j + h]].map(|c| (c, l + 1))
        };
        // Refine where asked.
        loop {
            let mut changed = false;
            let mut next = Vec::with_capacity(leaves.len());
            for leaf in leaves {
                let (c, l) = leaf;
                if l < max_level && level(centre_of(c, side(l))) > l {
                    next.extend(split(leaf));
                    changed = true;
                } else {
                    next.push(leaf);
                }
            }
            leaves = next;
            if !changed {
                break;
            }
        }
        // Balance: a leaf whose neighbour across an edge is two or more
        // levels finer is divided, until none is.
        loop {
            let mut owner: HashMap<[i64; 2], usize> = HashMap::new();
            for (index, &(c, l)) in leaves.iter().enumerate() {
                let h = side(l);
                for di in 0..h {
                    for dj in 0..h {
                        owner.insert([c[0] + di, c[1] + dj], index);
                    }
                }
            }
            let mut divide = vec![false; leaves.len()];
            for &(c, l) in &leaves {
                let h = side(l);
                // The finest squares just outside each edge.
                let mut outside = Vec::with_capacity(4 * h as usize);
                for d in 0..h {
                    outside.push([c[0] - 1, c[1] + d]);
                    outside.push([c[0] + h, c[1] + d]);
                    outside.push([c[0] + d, c[1] - 1]);
                    outside.push([c[0] + d, c[1] + h]);
                }
                for unit_square in outside {
                    if let Some(&other) = owner.get(&unit_square) {
                        if let Some(&(_, lo)) = leaves.get(other) {
                            if lo + 1 < l {
                                divide[other] = true;
                            }
                        }
                    }
                }
            }
            if !divide.iter().any(|&d| d) {
                break;
            }
            leaves = leaves
                .into_iter()
                .zip(divide)
                .flat_map(
                    |(leaf, d)| {
                        if d {
                            split(leaf).to_vec()
                        } else {
                            vec![leaf]
                        }
                    },
                )
                .collect();
        }
        // Nodes at the corners; ties where a corner lies in the middle of
        // another leaf's edge.
        let mut index_of: BTreeMap<[i64; 2], usize> = BTreeMap::new();
        for &(c, l) in &leaves {
            let h = side(l);
            for corner in [c, [c[0] + h, c[1]], [c[0] + h, c[1] + h], [c[0], c[1] + h]] {
                index_of.insert(corner, 0);
            }
        }
        // Number by x, then y.
        for (n, slot) in index_of.values_mut().enumerate() {
            *slot = n;
        }
        let nodes: Vec<[f64; 2]> = index_of.keys().map(|&g| place(g)).collect();
        let mut cells = Vec::with_capacity(leaves.len());
        let mut sizes = Vec::with_capacity(leaves.len());
        let mut ties: BTreeMap<usize, [usize; 2]> = BTreeMap::new();
        let find = |g: [i64; 2]| index_of.get(&g).copied();
        for &(c, l) in &leaves {
            let h = side(l);
            let corners = [c, [c[0] + h, c[1]], [c[0] + h, c[1] + h], [c[0], c[1] + h]];
            let ids: Vec<usize> = corners.iter().filter_map(|&g| find(g)).collect();
            for e in 0..4 {
                let (a, b) = (corners[e], corners[(e + 1) % 4]);
                if h % 2 != 0 {
                    continue;
                }
                let middle = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
                if let (Some(m), Some(ia), Some(ib)) = (find(middle), find(a), find(b)) {
                    ties.insert(m, [ia, ib]);
                }
            }
            cells.push(ids);
            sizes.push(h as f64 * step_x.max(step_y));
        }
        let ties = ties
            .into_iter()
            .map(|(node, between)| Tie { node, between })
            .collect();
        Ok(Self {
            kind,
            nodes,
            cells,
            ties,
            sizes,
        })
    }

    /// Keeps only the grid nodes the cells use, numbered in grid order.
    fn renumbered(
        kind: Kind,
        cells: Vec<Vec<usize>>,
        sizes: Vec<f64>,
        position: impl Fn(usize) -> [f64; 2],
        ties: Vec<Tie>,
    ) -> Self {
        let mut used: Vec<usize> = cells.iter().flatten().copied().collect();
        used.sort_unstable();
        used.dedup();
        let new_index: HashMap<usize, usize> = used
            .iter()
            .enumerate()
            .map(|(new, &old)| (old, new))
            .collect();
        let nodes = used.iter().map(|&old| position(old)).collect();
        let cells = cells
            .into_iter()
            .map(|cell| {
                cell.into_iter()
                    .filter_map(|n| new_index.get(&n).copied())
                    .collect()
            })
            .collect();
        Self {
            kind,
            nodes,
            cells,
            ties,
            sizes,
        }
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    pub fn nodes(&self) -> &[[f64; 2]] {
        &self.nodes
    }

    pub fn cells(&self) -> &[Vec<usize>] {
        &self.cells
    }

    pub fn ties(&self) -> &[Tie] {
        &self.ties
    }

    /// Side of each cell's square, in metres.
    pub fn sizes(&self) -> &[f64] {
        &self.sizes
    }

    /// Nodes within `tolerance` of the line `x = at`.
    pub fn nodes_at_x(&self, at: f64, tolerance: f64) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&n| {
                self.nodes
                    .get(n)
                    .is_some_and(|p| (p[0] - at).abs() <= tolerance)
            })
            .collect()
    }

    /// The node nearest `point`.
    pub fn nearest(&self, point: [f64; 2]) -> Option<usize> {
        let distance = |p: &[f64; 2]| (p[0] - point[0]).hypot(p[1] - point[1]);
        (0..self.nodes.len()).min_by(|&a, &b| {
            let (da, db) = (
                self.nodes.get(a).map_or(f64::INFINITY, distance),
                self.nodes.get(b).map_or(f64::INFINITY, distance),
            );
            da.total_cmp(&db)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grid_has_the_nodes_and_cells_it_should() -> Result<(), PlaneError> {
        let all = |_: [f64; 2]| true;
        for (kind, nodes, cells) in [
            (Kind::Q4, 4 * 3, 6),
            (Kind::Q9, 7 * 5, 6),
            (Kind::T3, 4 * 3, 12),
            (Kind::T6, 7 * 5, 12),
        ] {
            let mesh = Mesh::rectangle(kind, [0.0, 0.0], [3.0, 2.0], [3, 2], all)?;
            assert_eq!(
                (mesh.nodes().len(), mesh.cells().len()),
                (nodes, cells),
                "{kind:?}"
            );
            assert!(mesh.ties().is_empty());
        }
        Ok(())
    }

    #[test]
    fn a_refined_corner_ties_its_hanging_nodes_and_keeps_two_to_one() -> Result<(), PlaneError> {
        // Two by one squares; refine the left one twice. The right one must
        // be divided once for balance, and the edges between levels carry ties.
        let mesh = Mesh::quadtree(
            Kind::Q4Mean,
            [0.0, 0.0],
            [2.0, 1.0],
            [2, 1],
            2,
            |_| true,
            |c| if c[0] < 1.0 { 2 } else { 0 },
        )?;
        assert_eq!(mesh.cells().len(), 16 + 4);
        // The shared edge x = 1 has 5 nodes on the fine side; the middle
        // ones at y = 0.25 and 0.75 hang on the coarser side's edges.
        assert_eq!(mesh.ties().len(), 2);
        for tie in mesh.ties() {
            let p = mesh.nodes()[tie.node];
            let [a, b] = tie.between.map(|n| mesh.nodes()[n]);
            assert!((p[0] - 1.0).abs() < 1e-12);
            assert!((p[1] - 0.5 * (a[1] + b[1])).abs() < 1e-12 && (a[0] - 1.0).abs() < 1e-12);
        }
        Ok(())
    }
}
