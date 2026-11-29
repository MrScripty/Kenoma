//! A bounding-volume hierarchy over the triangles of a mesh.
//!
//! The triangles are sorted into a binary tree of axis-aligned boxes, built
//! from the top down: the triangles of a node are split into two halves at
//! the median of their centroids along the axis on which the centroids spread
//! furthest (Ericson, *Real-Time Collision Detection*, 2005, chapter 6). A
//! query then skips every box that is further away than the best answer
//! found so far, which turns a search over all triangles into one over a few
//! dozen.
//!
//! The tree keeps its own copy of the triangle corners, so it does not borrow
//! the mesh. Building is deterministic: every tie is broken by triangle index,
//! so the same mesh gives the same tree, and the same answers, on every
//! platform.

use nalgebra::Vector3;

use super::distance::{closest_point_on_triangle, TrianglePoint};
use super::mesh::{Aabb, TriangleMesh};

/// Most triangles a leaf holds.
const LEAF_SIZE: usize = 4;

/// Room for the nodes waiting to be visited during a query. Each split halves
/// the triangle count, so a tree over at most 2³² triangles is at most 32
/// levels deep, and a depth-first walk keeps at most one waiting node per
/// level plus one.
const STACK_DEPTH: usize = 64;

/// Why a hierarchy could not be built.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum BvhError {
    #[error("the mesh has no triangles")]
    EmptyMesh,
    #[error("the mesh has more triangles than a 32-bit index can number")]
    TooManyTriangles,
}

/// A point of the surface, as the answer to a closest-point query.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfacePoint {
    /// Distance from the query point.
    pub distance: f64,
    /// Index of the triangle the point lies on, in the mesh's own numbering.
    pub triangle: usize,
    pub point: Vector3<f64>,
    /// Weights of that triangle's three corners that give `point`.
    pub barycentric: [f64; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Node {
    pub(super) bounds: Aabb,
    /// This node's triangles are `first..first + count` in tree order.
    pub(super) first: u32,
    pub(super) count: u32,
    /// The right child. The left child is the next node. Zero marks a leaf:
    /// node zero is the root, which is nobody's child.
    pub(super) right: u32,
}

impl Node {
    pub(super) fn is_leaf(&self) -> bool {
        self.right == 0
    }

    pub(super) fn range(&self) -> std::ops::Range<usize> {
        self.first as usize..(self.first + self.count) as usize
    }
}

/// A box hierarchy over the triangles of one mesh.
#[derive(Clone, Debug, PartialEq)]
pub struct Bvh {
    pub(super) nodes: Vec<Node>,
    /// Triangle corners in tree order, so the triangles of a node are adjacent.
    pub(super) corners: Vec<[Vector3<f64>; 3]>,
    /// The mesh's index for each triangle in tree order.
    triangle: Vec<u32>,
}

/// A triangle on its way into the tree.
struct Item {
    corners: [Vector3<f64>; 3],
    centroid: Vector3<f64>,
    triangle: u32,
}

impl Bvh {
    pub fn build(mesh: &TriangleMesh) -> Result<Self, BvhError> {
        let count = mesh.triangles().len();
        if count == 0 {
            return Err(BvhError::EmptyMesh);
        }
        if u32::try_from(count).is_err() {
            return Err(BvhError::TooManyTriangles);
        }
        let mut items: Vec<Item> = (0..count)
            .map(|index| {
                let corners = mesh.triangle(index);
                Item {
                    corners,
                    centroid: (corners[0] + corners[1] + corners[2]) / 3.0,
                    triangle: index as u32,
                }
            })
            .collect();
        let mut nodes = Vec::new();
        split(&mut items, 0, &mut nodes);
        Ok(Self {
            nodes,
            corners: items.iter().map(|item| item.corners).collect(),
            triangle: items.iter().map(|item| item.triangle).collect(),
        })
    }

    /// The box around all triangles.
    pub fn bounds(&self) -> Aabb {
        self.nodes[0].bounds
    }

    pub fn triangle_count(&self) -> usize {
        self.corners.len()
    }

    /// The point of the surface closest to `point`.
    ///
    /// Where several triangles are equally close, as they are for a point
    /// nearest to a shared edge or corner, one of them is reported; which one
    /// is fixed for a given mesh but otherwise arbitrary. `point` must be
    /// finite, or the reported distance is not a number.
    pub fn closest_point(&self, point: &Vector3<f64>) -> SurfacePoint {
        self.search(point, f64::INFINITY)
            .unwrap_or_else(|| self.surface_point(0, closest_in_slot(self, 0, point), point))
    }

    /// The point of the surface closest to `point` if its distance is at
    /// most `max_distance`, else `None`. Far from the surface this is much
    /// cheaper than [`Self::closest_point`], because whole branches are ruled
    /// out by their boxes alone.
    pub fn closest_point_within(
        &self,
        point: &Vector3<f64>,
        max_distance: f64,
    ) -> Option<SurfacePoint> {
        if max_distance.is_nan() || max_distance < 0.0 {
            return None;
        }
        self.search(point, squared_with_slack(max_distance))
            .filter(|found| found.distance <= max_distance)
    }

    /// Every triangle with a point no further than `radius` from `point`, as
    /// indices in the mesh's numbering, in increasing order.
    pub fn triangles_within(&self, point: &Vector3<f64>, radius: f64) -> Vec<usize> {
        let mut found = Vec::new();
        if radius.is_nan() || radius < 0.0 {
            return found;
        }
        let limit = squared_with_slack(radius);
        let mut waiting = vec![0_usize];
        while let Some(index) = waiting.pop() {
            let node = &self.nodes[index];
            if node.bounds.squared_distance_to(point) > limit {
                continue;
            }
            if node.is_leaf() {
                for slot in node.range() {
                    let closest = closest_in_slot(self, slot, point);
                    if (closest.point - point).norm() <= radius {
                        found.push(self.triangle[slot] as usize);
                    }
                }
            } else {
                waiting.push(node.right as usize);
                waiting.push(index + 1);
            }
        }
        found.sort_unstable();
        found
    }

    /// Branch-and-bound search for the closest triangle among those within
    /// `limit` (a squared distance) of the point.
    fn search(&self, point: &Vector3<f64>, mut limit: f64) -> Option<SurfacePoint> {
        let mut best: Option<(usize, TrianglePoint)> = None;
        let mut waiting = [(0_u32, 0.0_f64); STACK_DEPTH];
        let mut depth = 0;
        let root = self.nodes[0].bounds.squared_distance_to(point);
        if root <= limit {
            waiting[0] = (0, root);
            depth = 1;
        }
        while depth > 0 {
            depth -= 1;
            let (index, box_distance) = waiting[depth];
            // The limit may have shrunk since this node was set aside.
            if box_distance > limit {
                continue;
            }
            let node = &self.nodes[index as usize];
            if node.is_leaf() {
                for slot in node.range() {
                    let candidate = closest_in_slot(self, slot, point);
                    let distance = (candidate.point - point).norm_squared();
                    if distance < limit || (best.is_none() && distance <= limit) {
                        limit = distance;
                        best = Some((slot, candidate));
                    }
                }
            } else {
                let children = [index + 1, node.right];
                let distances = children
                    .map(|child| self.nodes[child as usize].bounds.squared_distance_to(point));
                // Set the further child aside first, so the nearer one is
                // visited next and can shrink the limit before the other.
                let order = if distances[0] <= distances[1] {
                    [1, 0]
                } else {
                    [0, 1]
                };
                for side in order {
                    if distances[side] <= limit {
                        waiting[depth] = (children[side], distances[side]);
                        depth += 1;
                    }
                }
            }
        }
        best.map(|(slot, found)| self.surface_point(slot, found, point))
    }

    fn surface_point(
        &self,
        slot: usize,
        found: TrianglePoint,
        point: &Vector3<f64>,
    ) -> SurfacePoint {
        SurfacePoint {
            distance: (found.point - point).norm(),
            triangle: self.triangle[slot] as usize,
            point: found.point,
            barycentric: found.barycentric,
        }
    }
}

/// The square of a distance limit, rounded up a little. Searches compare
/// squared distances to skip boxes, while the limit they promise is on the
/// distance itself; without the slack, rounding in the square could exclude
/// a triangle lying exactly at the limit.
fn squared_with_slack(distance: f64) -> f64 {
    distance * distance * (1.0 + 4.0 * f64::EPSILON)
}

fn closest_in_slot(tree: &Bvh, slot: usize, point: &Vector3<f64>) -> TrianglePoint {
    let [a, b, c] = &tree.corners[slot];
    closest_point_on_triangle(point, a, b, c)
}

/// Adds the node for `items` and, below it, the nodes for its halves. `first`
/// is the position of `items` in the whole tree-ordered list.
fn split(items: &mut [Item], first: u32, nodes: &mut Vec<Node>) {
    let index = nodes.len();
    let bounds = items
        .iter()
        .filter_map(|item| Aabb::around(&item.corners))
        .reduce(|a, b| a.union(&b))
        .unwrap_or(Aabb {
            min: Vector3::zeros(),
            max: Vector3::zeros(),
        });
    nodes.push(Node {
        bounds,
        first,
        count: items.len() as u32,
        right: 0,
    });
    if items.len() <= LEAF_SIZE {
        // The order inside a leaf decides which of several equally close
        // triangles a query reports, so fix it.
        items.sort_unstable_by_key(|item| item.triangle);
        return;
    }
    let spread = Aabb::around(items.iter().map(|item| &item.centroid))
        .map_or_else(Vector3::zeros, |centroids| centroids.size());
    let axis = if spread.x >= spread.y && spread.x >= spread.z {
        0
    } else if spread.y >= spread.z {
        1
    } else {
        2
    };
    let middle = items.len() / 2;
    // Ordering by coordinate and then by index leaves no ties, so which
    // triangles land in each half does not depend on how the selection
    // algorithm happens to move equal elements.
    items.select_nth_unstable_by(middle, |a, b| {
        a.centroid[axis]
            .total_cmp(&b.centroid[axis])
            .then(a.triangle.cmp(&b.triangle))
    });
    let (left, right) = items.split_at_mut(middle);
    split(left, first, nodes);
    nodes[index].right = nodes.len() as u32;
    split(right, first + middle as u32, nodes);
}
