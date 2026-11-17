//! A nested-dissection order of elimination for the direct solver, made
//! from where the nodes are (round P3,
//! `docs/plans/accurate-arm-baseline/reports/p1-solver-performance.md`,
//! section P3).
//!
//! `faer` offers three orders for its sparse Cholesky factorisation: its
//! approximate minimum degree (the default, used unless asked otherwise),
//! no reordering, and an order given by the caller. It has no nested
//! dissection of its own. Nested dissection (George 1973,
//! `george1973-nested-dissection`) splits the nodes into two halves and the
//! few nodes that join them, the separator; orders each half the same way,
//! recursively; and puts each separator after the halves it separates. On a
//! three-dimensional lattice of `n` unknowns it needs `O(n²)` operations
//! and `O(n^{4/3})` storage (`lipton1979-nested-dissection`, as quoted in
//! round R12c), the least any order can.
//!
//! The halves here are found geometrically: the nodes are split at the
//! median of the axis along which they spread furthest (recursive
//! coordinate bisection), and the separator is the nodes of the first half
//! that share a block of the matrix with the second. The tissue's matrix
//! couples nodes of one brick and nodes in contact, all near each other, so
//! a plane cuts few couplings.

use nalgebra::Vector3;

/// Parts with no more nodes than this are not split further; their nodes
/// keep the order they have.
const LEAF_NODES: usize = 16;

/// The nodes `0..positions.len()` in a nested-dissection order of
/// elimination, for a matrix whose off-diagonal blocks join the node pairs
/// in `neighbours` (each node's list of the other nodes it shares a block
/// with). Nodes with no position (`None`) are left out of the order.
pub fn nested_dissection(
    positions: &[Option<Vector3<f64>>],
    neighbours: &[Vec<usize>],
) -> Vec<usize> {
    let part: Vec<usize> = (0..positions.len())
        .filter(|&node| positions[node].is_some())
        .collect();
    let mut order = Vec::with_capacity(part.len());
    // Which part each node is in at the present level of the recursion:
    // `side[node]` is 1 for the second half while a part is being split.
    let mut side = vec![0_u8; positions.len()];
    dissect(part, positions, neighbours, &mut side, &mut order);
    order
}

fn dissect(
    mut part: Vec<usize>,
    positions: &[Option<Vector3<f64>>],
    neighbours: &[Vec<usize>],
    side: &mut [u8],
    order: &mut Vec<usize>,
) {
    if part.len() <= LEAF_NODES {
        order.extend(part);
        return;
    }
    let at = |node: usize| positions[node].unwrap_or_default();
    // The axis along which the part spreads furthest.
    let mut low = Vector3::repeat(f64::INFINITY);
    let mut high = Vector3::repeat(f64::NEG_INFINITY);
    for &node in &part {
        low = low.inf(&at(node));
        high = high.sup(&at(node));
    }
    let axis = (high - low).imax();
    // Split at the median, ties broken by node number so that the order is
    // the same on every run.
    part.sort_by(|&a, &b| at(a)[axis].total_cmp(&at(b)[axis]).then(a.cmp(&b)));
    let second = part.split_off(part.len() / 2);
    for &node in &second {
        side[node] = 1;
    }
    let (separator, first): (Vec<usize>, Vec<usize>) = part
        .into_iter()
        .partition(|&node| neighbours[node].iter().any(|&other| side[other] == 1));
    for &node in &second {
        side[node] = 0;
    }
    dissect(first, positions, neighbours, side, order);
    dissect(second, positions, neighbours, side, order);
    order.extend(separator);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_node_with_a_position_is_ordered_once_and_a_separator_comes_last() {
        // An 8 × 8 × 8 lattice of nodes, each joined to the nodes of the
        // bricks around it, and one node without a position. The order holds
        // every other node once, and the first split's separator, the plane
        // of nodes next to the median along the first axis, comes last.
        let n = 8;
        let index = |i: usize, j: usize, k: usize| i + n * (j + n * k);
        let mut positions = vec![None; n * n * n + 1];
        let mut neighbours = vec![Vec::new(); n * n * n + 1];
        for k in 0..n {
            for j in 0..n {
                for i in 0..n {
                    positions[index(i, j, k)] = Some(Vector3::new(i as f64, j as f64, k as f64));
                    for (a, b, c) in itertools_cube() {
                        let (p, q, r) = (i as i64 + a, j as i64 + b, k as i64 + c);
                        let inside = |v: i64| (0..n as i64).contains(&v);
                        if (a, b, c) != (0, 0, 0) && inside(p) && inside(q) && inside(r) {
                            neighbours[index(i, j, k)]
                                .push(index(p as usize, q as usize, r as usize));
                        }
                    }
                }
            }
        }
        let order = nested_dissection(&positions, &neighbours);
        assert_eq!(order.len(), n * n * n);
        let mut seen = vec![false; n * n * n + 1];
        for &node in &order {
            assert!(!seen[node]);
            seen[node] = true;
        }
        assert!(!seen[n * n * n]);
        // The last 64 nodes are one plane of the lattice.
        let last: Vec<usize> = order[order.len() - n * n..].to_vec();
        let plane = |node: usize| positions[node].map(|p| p.x);
        assert!(last.iter().all(|&node| plane(node) == plane(last[0])));
    }

    fn itertools_cube() -> impl Iterator<Item = (i64, i64, i64)> {
        (-1..=1).flat_map(|a| (-1..=1).flat_map(move |b| (-1..=1).map(move |c| (a, b, c))))
    }
}
