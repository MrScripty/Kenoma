//! Tissue round 23: the atlas's muscle surfaces remeshed before the bodies
//! are built from them.
//!
//! The atlas draws its muscles with triangles made for the eye: on the
//! elbow's bodies one edge in ten is longer than 10–21 mm and the longest
//! run to 33–105 mm (measured on `tissue.json` before this round). Contact
//! is tested at the corners and centres of the triangles, and the drawn
//! surface between them is carried by the cubes its corners lie in, so over
//! a triangle longer than the 8 mm cubes the two parted: the long head of
//! triceps went 2.89 mm into the lateral head where the relaxation's
//! contacts saw little, and brachialis read 1.14 mm into pronator teres as
//! built against 0.31 mm by the contacts (tissue round 22, sections 1.1 and
//! 1.3). This step resamples each surface with even triangles
//! ([`biomech::geometry::remesh`], the method of the book's chapter "Even
//! triangles") before its ends are found, so that every rule of the builder
//! after it (the attachments, the footprints, the sizes, the thinned
//! tendons, the relaxation) reads the remeshed surface.
//!
//! # The rule
//!
//! - **The target edge is at most half the body's lattice spacing**: 4 mm
//!   for the elbow bodies on the curl's 8 mm cubes ([`BODY_CUBE_EDGE`]),
//!   1.5 mm for a staged forearm body on its own 3 mm cubes
//!   (`tissue_forearm`). A triangle then spans at most two cubes along any
//!   edge, so the drawn triangle and the material its corners' cubes carry
//!   stay together to second order in the edge; and a round neighbour of
//!   radius `R` sinks between two tested corners `L` apart by about
//!   `L² / 8R` unseen, 0.15 mm at 4 mm for the narrowest belly the chapter
//!   measured (R 13.6 mm), under the relaxation's tolerance of 0.40 mm.
//! - **Finer where the shape asks for it.** Flat triangles of edge `L`
//!   cannot follow a part narrower than about two of them (a tendon, a thin
//!   head): it is flattened, and the surface encloses less. Each surface is
//!   therefore remeshed at the first of [`EDGE_STEPS`] times the largest
//!   edge (4, 3, 2.5 and 2 mm for the elbow bodies) that keeps its shape
//!   within [`SHAPE_TOLERANCE`]: no more than [`AREA_SHARE`] of either
//!   surface's area (each way, the other's closest point to its triangles'
//!   centres) more than [`SHAPE_DISTANCE`] from the other, and the volume
//!   changed by no more than [`VOLUME_CHANGE`]. Measured on this round's
//!   atlas surfaces (report, section 2): at 4 mm pronator teres had 8.8 % of
//!   its atlas area more than 1 mm from the remeshed surface and lost 9.1 %
//!   of its volume, ECRL 8.2 % of its volume; at 2.5 mm 3.9 % and 3.5 %.
//!   The thresholds are judged: 1 mm is an eighth of the elbow bodies'
//!   cubes, and a surface that keeps 95 % of its area within it and its
//!   volume within 5 % has lost only parts narrower than its triangles.
//!   A surface that meets none fails the build.
//! - **Five iterations** ([`ITERATIONS`]): the chapter's worked example,
//!   after which ten changed the long head of biceps by 4 % more triangles.
//! - **The contact patches' outlines are kept.** Each elbow body's contact
//!   with each bone, as the attachment rule reads it on the atlas surface
//!   (its vertices within the contact reach, 2 mm), is a feature region: its
//!   boundary stays the atlas's polyline, only with more corners, and its
//!   inside is rebuilt on the atlas surface. Without them the remeshing
//!   flattened the tendons' ends where they lie on bone and the attachments
//!   found afterwards shrank (the long head of triceps's bound insertion
//!   from 140 to 33 mm², biceps's from 1.4 to 0.5 cm²; this round's first
//!   build). The attachments are then found on the remeshed surface by the
//!   builder's own rules. A staged forearm body is remeshed after it is
//!   cut, with its caps' edges kept as feature loops. The tips (a vertex whose triangles' angles add to under 300°)
//!   stay where they are, as the remesher keeps them. Every vertex ends on
//!   the atlas surface (each iteration projects it back).
//! - **The volume is given back** in the elbow bodies: the builder's size
//!   step scales each across its own axis to the volume its atlas surface
//!   enclosed, times its measured size factor where it has one
//!   ([`super::size`]), so every body keeps the volume it had.

use biomech::geometry::bvh::Bvh;
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::remesh::{self, Options};
use nalgebra::Vector3;

use crate::BuildError;

/// The lattice spacing of the default curl's elbow bodies, in metres
/// (`BodySettings::with_spacing(0.008)` in the curl).
pub const BODY_CUBE_EDGE: f64 = 0.008;

/// The target edges tried, as shares of the largest (half the cube edge),
/// coarsest first.
pub const EDGE_STEPS: [f64; 4] = [1.0, 0.75, 0.625, 0.5];

/// Iterations of the remesher.
pub const ITERATIONS: usize = 5;

/// The shape tolerance: at most this share of either surface's area more
/// than [`SHAPE_DISTANCE`] from the other.
pub const AREA_SHARE: f64 = 0.05;

/// The distance of [`AREA_SHARE`], in metres.
pub const SHAPE_DISTANCE: f64 = 1.0e-3;

/// The largest change of the enclosed volume, as a share.
pub const VOLUME_CHANGE: f64 = 0.05;

/// The tolerance in words, for the report.
pub const SHAPE_TOLERANCE: &str = "no more than 5 % of either surface's area more than 1 mm from \
     the other, and the volume within 5 %";

/// The largest target edge for bodies on cubes of `cube_edge` metres: half
/// of it.
pub fn largest_edge(cube_edge: f64) -> f64 {
    0.5 * cube_edge
}

/// One way of the comparison of two surfaces.
#[derive(Clone, Copy, Debug, Default)]
pub struct Departure {
    /// Share of the surface's area more than [`SHAPE_DISTANCE`] from the
    /// other surface.
    pub area_beyond: f64,
    /// The area-weighted median and 99th percentile distance, and the
    /// greatest, in metres, with where the greatest is.
    pub median: f64,
    pub p99: f64,
    pub greatest: f64,
    pub greatest_at: Vector3<f64>,
}

/// How far `from`'s triangles (their centres, weighted by their area) lie
/// from the surface `to`.
fn departure(from: &TriangleMesh, to: &TriangleMesh) -> Result<Departure, BuildError> {
    let tree = Bvh::build(to).map_err(|error| BuildError::Atlas(error.to_string()))?;
    let mut found: Vec<(f64, f64, Vector3<f64>)> = (0..from.triangles().len())
        .map(|t| {
            let [p, q, r] = from.triangle(t);
            let centre = (p + q + r) / 3.0;
            let area = 0.5 * (q - p).cross(&(r - p)).norm();
            (tree.closest_point(&centre).distance, area, centre)
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: f64 = found.iter().map(|f| f.1).sum();
    let at = |share: f64| {
        let mut sum = 0.0;
        for &(distance, area, _) in &found {
            sum += area;
            if sum >= share * total {
                return distance;
            }
        }
        found.last().map_or(0.0, |f| f.0)
    };
    let beyond: f64 = found
        .iter()
        .filter(|f| f.0 > SHAPE_DISTANCE)
        .map(|f| f.1)
        .sum();
    let (greatest, _, greatest_at) = found.last().copied().unwrap_or_default();
    Ok(Departure {
        area_beyond: beyond / total.max(f64::MIN_POSITIVE),
        median: at(0.5),
        p99: at(0.99),
        greatest,
        greatest_at,
    })
}

/// A surface remeshed, and what that did.
pub struct Remeshed {
    pub mesh: TriangleMesh,
    /// Each triangle's region (0 none, `k + 1` region `k` of those given).
    pub regions: Vec<u8>,
    /// The target edge used, in metres, and those tried before it that did
    /// not keep the shape (edge, worse share of area beyond, volume change).
    pub target_edge: f64,
    pub refused: Vec<(f64, f64, f64)>,
    pub triangles_before: usize,
    pub triangles_after: usize,
    /// Median and longest edge, in metres.
    pub edges_before: (f64, f64),
    pub edges_after: (f64, f64),
    /// Share of triangles whose smallest angle is under 20°.
    pub thin_before: f64,
    pub thin_after: f64,
    /// The remeshed surface from the atlas's, and the atlas's from it.
    pub from_atlas: Departure,
    pub to_atlas: Departure,
    /// Volumes enclosed, in cubic metres.
    pub volume_before: f64,
    pub volume_after: f64,
}

fn thin_share(mesh: &TriangleMesh) -> f64 {
    let angles = remesh::smallest_angles(mesh);
    angles.iter().filter(|&&a| a < 20.0).count() as f64 / angles.len().max(1) as f64
}

fn edges(mesh: &TriangleMesh) -> (f64, f64) {
    let lengths = remesh::edge_lengths(mesh);
    (
        remesh::percentile(&lengths, 0.5),
        lengths.last().copied().unwrap_or(0.0),
    )
}

/// `mesh` (the muscle `name`'s closed atlas surface, in metres) remeshed by
/// the rule of the module for bodies on cubes of `cube_edge` metres; the
/// boundaries of `regions` (sets of its vertices, such as a cut's flat
/// cap), when given, kept as feature loops.
pub fn remeshed(
    mesh: &TriangleMesh,
    name: &str,
    cube_edge: f64,
    regions: &[Vec<u32>],
) -> Result<Remeshed, BuildError> {
    let fail = |what: String| BuildError::Atlas(format!("remeshing `{name}`: {what}"));
    let volume_before = mesh.signed_volume();
    let mut refused = Vec::new();
    for step in EDGE_STEPS {
        let target_edge = step * largest_edge(cube_edge);
        let options = Options {
            target_edge,
            keep_regions: !regions.is_empty(),
        };
        let surfaces =
            remesh::remesh(mesh, regions, options, ITERATIONS).map_err(|e| fail(e.to_string()))?;
        let (after, after_regions) = surfaces
            .into_iter()
            .last()
            .ok_or_else(|| fail("no surface".into()))?;
        let from_atlas = departure(&after, mesh)?;
        let to_atlas = departure(mesh, &after)?;
        let volume_after = after.signed_volume();
        let change = volume_after / volume_before - 1.0;
        let worst = from_atlas.area_beyond.max(to_atlas.area_beyond);
        if worst > AREA_SHARE || change.abs() > VOLUME_CHANGE {
            refused.push((target_edge, worst, change));
            continue;
        }
        return Ok(Remeshed {
            target_edge,
            refused,
            triangles_before: mesh.triangles().len(),
            triangles_after: after.triangles().len(),
            edges_before: edges(mesh),
            edges_after: edges(&after),
            thin_before: thin_share(mesh),
            thin_after: thin_share(&after),
            from_atlas,
            to_atlas,
            volume_before,
            volume_after,
            mesh: after,
            regions: after_regions,
        });
    }
    Err(fail(format!(
        "no target edge keeps the shape ({SHAPE_TOLERANCE}); tried (edge mm, area beyond, \
         volume change): {}",
        refused
            .iter()
            .map(|(edge, area, change)| format!(
                "({:.2}, {:.1} %, {:+.1} %)",
                edge * 1e3,
                area * 100.0,
                change * 100.0
            ))
            .collect::<Vec<_>>()
            .join(", ")
    )))
}

impl Remeshed {
    /// One row of the report's table.
    pub fn row(&self, name: &str) -> String {
        format!(
            "| {name} | {:.2}{} | {} → {} | {:.1}, {:.1} → {:.1}, {:.1} | {:.0} → {:.0} % | \
             {:.2}, {:.2}; {:.1} % | {:.2}, {:.2}; {:.1} %; greatest {:.2} at ({:.1}, {:.1}, \
             {:.1}) | {:.2} → {:.2} ({:+.1} %) |",
            self.target_edge * 1e3,
            if self.refused.is_empty() {
                String::new()
            } else {
                format!(
                    " (refused: {})",
                    self.refused
                        .iter()
                        .map(|(edge, area, change)| format!(
                            "{:.2} mm, {:.1} %, {:+.1} %",
                            edge * 1e3,
                            area * 100.0,
                            change * 100.0
                        ))
                        .collect::<Vec<_>>()
                        .join("; ")
                )
            },
            self.triangles_before,
            self.triangles_after,
            self.edges_before.0 * 1e3,
            self.edges_before.1 * 1e3,
            self.edges_after.0 * 1e3,
            self.edges_after.1 * 1e3,
            self.thin_before * 100.0,
            self.thin_after * 100.0,
            self.from_atlas.median * 1e3,
            self.from_atlas.p99 * 1e3,
            self.from_atlas.area_beyond * 100.0,
            self.to_atlas.median * 1e3,
            self.to_atlas.p99 * 1e3,
            self.to_atlas.area_beyond * 100.0,
            self.to_atlas.greatest * 1e3,
            self.to_atlas.greatest_at.x * 1e3,
            self.to_atlas.greatest_at.y * 1e3,
            self.to_atlas.greatest_at.z * 1e3,
            self.volume_before * 1e6,
            self.volume_after * 1e6,
            (self.volume_after / self.volume_before - 1.0) * 100.0
        )
    }

    /// The report table's header.
    pub const HEADER: &'static str = "| muscle | target edge, mm (coarser ones refused: edge, \
         area beyond 1 mm, volume change) | triangles | edge median, longest (mm) | triangles \
         with an angle under 20° | remeshed from the atlas: median, 99th percentile (mm); area \
         beyond 1 mm | the atlas from the remeshed: the same; greatest (mm), where | volume \
         (cm³) |\n|---|---|---|---|---|---|---|---|";
}
