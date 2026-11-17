//! Surface geometry: triangle meshes, and the queries that turn an anatomical
//! surface into a simulation body or a collision field.
//!
//! Lengths are in whatever unit the mesh uses; nothing here assumes metres.
//! Triangles are oriented: seen from the side their normal points to, the
//! corners run counter-clockwise. A closed mesh whose normals all point out of
//! the body is called *outward-oriented*, and that is what the signed volume,
//! the winding number and the signed distance expect.
//!
//! Atlas meshes are rarely perfect. They repeat vertices along seams, have
//! holes, and contain triangles of no area. The queries are chosen to keep
//! working on such input: distances come from exact closest points on the
//! triangles, and inside/outside comes from the generalized winding number,
//! which changes smoothly near a hole instead of failing.
//!
//! - [`mesh`]: the mesh itself, its bulk measures and its connectivity.
//! - [`obj`]: reading and writing Wavefront OBJ text.
//! - [`distance`]: closest points on segments and triangles.
//! - [`bvh`]: a box hierarchy for closest-point and within-radius queries.
//! - [`winding`]: the generalized winding number, exact and accelerated.
//! - [`sdf`]: a signed distance sampled on a regular grid.
//! - [`section`]: where a plane cuts a closed surface, and the area of the cut.
//! - [`remesh`]: a surface rebuilt with triangles of nearly one edge length.

pub mod bvh;
pub mod distance;
pub mod mesh;
pub mod obj;
pub mod remesh;
pub mod sdf;
pub mod section;
pub mod winding;
