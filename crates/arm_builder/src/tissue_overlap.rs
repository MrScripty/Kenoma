//! The muscles' starting shapes made free of overlap, once, before any body
//! of a run is built (issue I46).
//!
//! The atlas draws neighbouring structures overlapping: away from their
//! attachments the nine elbow muscles lay up to 1.23 mm inside the bones and
//! up to 3.58 mm inside each other, as the tissue's contacts measured it on
//! 8 mm cubes. Every run used to begin by pushing them apart over six
//! balances with the fibres held still
//! (`biomech::tissue::coupled::CoupledTissue::settle`), and where that push
//! ended depended on how the search went: two ways of choosing Newton steps
//! settled the bodies up to 35 mm apart, both in balance
//! (`docs/plans/accurate-arm-baseline/reports/p1-solver-performance.md`,
//! section 5). The owner's decision on I46 is to make the shapes free of
//! overlap here, once, so that no run starts with an artificial push apart.
//!
//! How:
//!
//! 1. **Relaxed as solids without fibres.** The nine bodies are built from
//!    the atlas surfaces on [`RELAX_SPACING`] cubes with their ends bound as
//!    the tissue definition binds them, but with no fibre or tendon law:
//!    every cube is the ground substance alone, with the muscle's or the
//!    tendon's shear and bulk moduli (`models/arm/tissue-spec.toml`). The
//!    bones and every two neighbouring bodies are kept apart as in a run,
//!    and the overlap is removed over [`STAGES`] balances, as the runs did,
//!    with the contact pressures updated until no contact point is deeper
//!    than [`RELAX_TOLERANCE`]. What moves the surfaces is the overlap
//!    alone: with no fibres, nothing else loads the bodies. The ground
//!    substance is made stiff for this ([`RELAX_SHEAR_MODULUS`]), so that
//!    slender bodies bound only at their ends do not drift. The surface is
//!    carried by the cubes' trilinear maps, so it moves smoothly, and the
//!    near-incompressible ground substance keeps each body's volume.
//! 2. **The ends keep their places.** A vertex of a muscle's end on bone
//!    lies in a cube whose corners are all bound, so it does not move; it is
//!    put back exactly where it was. An end tied to another muscle moves
//!    with that muscle.
//! 3. **The volume kept.** Each muscle is then given back the volume its
//!    atlas surface encloses, to [`VOLUME_TOLERANCE`], by moving its free
//!    vertices along their normals by one common distance (micrometres).
//!    The line muscles' peak forces come from these volumes
//!    (`biomech_arm::tissue_arm::line_peak_force`), so they do not change.
//!
//! The relaxed shapes are the bodies' reference shapes: a run builds its
//! bodies on them and starts with one balance of its fibres and tendons and
//! nothing to push apart (`biomech_arm::tissue_arm::TissueArm::start`). How
//! far each surface moved, and how deep any point still lies inside a bone
//! or another muscle by an exact measure on the surfaces themselves, are
//! reported (`models/arm/tissue-report.md`). The spacing, the stages and the
//! tolerance are choices of this model.

use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::winding::WindingTree;
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{line_definition, BodySettings, Contact, SolveSettings, TissueArm};
use biomech_arm::tissue_definition::{AttachedTo, TissueDefinition};
use biomech_arm::Arm;
use nalgebra::Vector3;

use crate::BuildError;

/// Edge of the cubes the overlap is relaxed on, in metres: the spacing of
/// the curl and of the measurements (`crates/biomech_arm/tests`). Chosen.
pub const RELAX_SPACING: f64 = 0.008;

/// Balances over which the overlap is removed. Chosen: 9 since round P17
/// (6, as the runs did, until then). With the medial head of triceps at
/// 85 mm, six stages left the long head 2.60 mm inside the lateral head
/// (its contact pressures updated back and forth between 1.1 and 2.9 mm),
/// and the curl began with that overlap; twelve left 0.26 mm, but the
/// curl on those shapes pressed the lateral head 1.1–1.3 mm into the
/// humerus; nine leave 0.17 mm and the curl stays within its 1 mm checks
/// (0.38 mm into bone, 0.39 mm between muscles). Tissue round 22: the
/// first count tried; on the base of that round nine left the long head
/// 2.89 mm inside the lateral head, unchecked, and [`relax`] now refines
/// the stages until the balance ends within [`RELAX_TOLERANCE`] (twelve).
pub const STAGES: usize = 9;

/// The stages of the model before round P17, for the tissue option
/// [`EARLIER_STAGES_OPTION`] (variant `medial-114` rebuilds that model).
pub const EARLIER_STAGES: usize = 6;

/// The tissue option that relaxes over [`EARLIER_STAGES`].
pub const EARLIER_STAGES_OPTION: &str = "relax_6_stages";

/// The contact pressures are updated until no contact point lies deeper
/// than this in a bone or another body, in metres. Chosen: an eighth of the
/// twentieth of a cube the runs allow (0.4 mm on 8 mm cubes), so that a run
/// starts with nothing its contacts would push on.
pub const RELAX_TOLERANCE: f64 = 0.4e-3;

/// Shear modulus of the ground substance of every cube while the overlap is
/// relaxed, in pascals. Chosen: with the muscle's own 5.23 kPa and no
/// fibres, a slender body bound only at its ends has almost no stiffness
/// against swinging about them, and the balance lets the heads of biceps
/// drift 9 to 19 mm (mean) for overlaps of 2 mm; at 0.5 MPa, about a
/// hundred times more and within the 0.21-1.36 MPa that bonaldi2023
/// measured for the matrix of fascia lata, the push stays local. The bulk
/// modulus stays the tissue's (1.0e8 Pa), so the volume is kept. The
/// modulus shapes the relaxation only; the bodies of a run have the
/// tissue's own.
pub const RELAX_SHEAR_MODULUS: f64 = 5.0e5;

/// Most updates of the contact pressures in one balance. Chosen.
const RELAX_UPDATES: usize = 10;

/// Relative error allowed in a muscle's volume at the end.
pub const VOLUME_TOLERANCE: f64 = 1e-10;

/// How far from a surface a point is looked at when the overlap is
/// measured, in metres: deeper than the deepest overlap of these surfaces
/// outside their ends in the atlas (about 7 mm).
const SEARCH: f64 = 0.009;

/// What relaxing did to one muscle's surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Movement {
    /// Vertices moved by more than a micrometre, and the surface area they
    /// stand for (a third of the area of the triangles around each), in
    /// square metres.
    pub moved: usize,
    pub moved_area: f64,
    /// The largest move, in metres, and the vertex it was.
    pub largest: f64,
    pub largest_vertex: usize,
    /// Mean move of the moved vertices, weighted by their areas, in metres.
    pub mean_moved: f64,
    /// Root mean square of the move over the whole surface, by area, in
    /// metres.
    pub rms: f64,
    /// Volume enclosed before and after, in cubic metres.
    pub volume_before: f64,
    pub volume_after: f64,
    /// Largest move of a vertex of the ends before it was put back, in
    /// metres (zero when the cubes hold them still, as they should).
    pub ends_drift: f64,
    /// Deepest free point (vertex or triangle centre not wholly at an end)
    /// inside a bone and inside another muscle, before and after, in metres.
    pub in_bone_before: f64,
    pub in_muscle_before: f64,
    pub in_bone_after: f64,
    pub in_muscle_after: f64,
}

/// The result of [`relax`].
pub struct Separated {
    /// The muscles' surfaces, relaxed.
    pub meshes: Vec<TriangleMesh>,
    pub movements: Vec<Movement>,
    /// The deepest contact point in a bone and in a paired body as the
    /// contacts measured them before relaxing, and after, in metres.
    pub contact_before: (f64, f64),
    pub contact_after: (f64, f64),
    /// The balances the overlap was removed over.
    pub stages: usize,
    /// Each relaxation tried (tissue round 22): its stages and the deepest
    /// contact point in a bone and in a paired body after it, in metres.
    pub attempts: Vec<(usize, (f64, f64))>,
}

/// The signed distance of `point` from one closed surface (negative
/// inside); `None` beyond [`SEARCH`].
fn signed_distance(tree: &WindingTree, mesh: &TriangleMesh, point: &Vector3<f64>) -> Option<f64> {
    if tree.bvh().bounds().squared_distance_to(point) > SEARCH * SEARCH {
        return None;
    }
    let near = tree.bvh().closest_point_within(point, SEARCH)?;
    // Where the nearest point lies inside its triangle, the side of the
    // triangle's plane says whether the point is inside the closed surface;
    // nearest an edge or a corner, the winding number does.
    let [a, b, c] = mesh.triangle(near.triangle);
    let face = (b - a).cross(&(c - a));
    let interior = near.barycentric.iter().all(|&w| w > 1e-9);
    let inside = if interior && near.distance > 1e-12 {
        (near.point - point).dot(&face) > 0.0
    } else {
        tree.inside(point)
    };
    Some(if inside {
        -near.distance
    } else {
        near.distance
    })
}

/// A third of the area of the triangles around each vertex.
fn vertex_areas(mesh: &TriangleMesh) -> Vec<f64> {
    let mut area = vec![0.0; mesh.vertices().len()];
    for (index, corners) in mesh.triangles().iter().enumerate() {
        let [a, b, c] = mesh.triangle(index);
        let share = (b - a).cross(&(c - a)).norm() / 6.0;
        for &corner in corners {
            area[corner as usize] += share;
        }
    }
    area
}

/// The sample points of a surface the tissue's contacts use: its vertices,
/// then its triangles' centres, each with the vertices it stands for.
fn samples(mesh: &TriangleMesh) -> Vec<(Vector3<f64>, Vec<usize>)> {
    let mut list: Vec<(Vector3<f64>, Vec<usize>)> = mesh
        .vertices()
        .iter()
        .enumerate()
        .map(|(index, vertex)| (*vertex, vec![index]))
        .collect();
    for (index, corners) in mesh.triangles().iter().enumerate() {
        let [a, b, c] = mesh.triangle(index);
        list.push((
            (a + b + c) / 3.0,
            corners.iter().map(|&k| k as usize).collect(),
        ));
    }
    list
}

fn tree_of(mesh: &TriangleMesh) -> Result<WindingTree, BuildError> {
    WindingTree::new(mesh).map_err(|error| BuildError::Atlas(format!("a surface: {error}")))
}

/// The deepest free point of each muscle inside a bone and inside another
/// muscle, in metres, by the exact distance to the surfaces themselves.
pub fn deepest(
    meshes: &[TriangleMesh],
    fixed: &[Vec<bool>],
    bones: &[TriangleMesh],
) -> Result<Vec<(f64, f64)>, BuildError> {
    let trees: Vec<WindingTree> = meshes.iter().map(tree_of).collect::<Result<_, _>>()?;
    let bone_trees: Vec<WindingTree> = bones.iter().map(tree_of).collect::<Result<_, _>>()?;
    let one = |a: usize| {
        let (mut in_bone, mut in_muscle) = (0.0_f64, 0.0_f64);
        for (point, owners) in samples(&meshes[a]) {
            if owners.iter().all(|&v| fixed[a][v]) {
                continue;
            }
            for (tree, bone) in bone_trees.iter().zip(bones) {
                if let Some(signed) = signed_distance(tree, bone, &point) {
                    in_bone = in_bone.max(-signed);
                }
            }
            for (b, other) in meshes.iter().enumerate() {
                if b == a {
                    continue;
                }
                if let Some(signed) = signed_distance(&trees[b], other, &point) {
                    in_muscle = in_muscle.max(-signed);
                }
            }
        }
        (in_bone, in_muscle)
    };
    let found: Vec<Option<(f64, f64)>> = std::thread::scope(|scope| {
        let running: Vec<_> = (0..meshes.len())
            .map(|a| {
                let one = &one;
                scope.spawn(move || one(a))
            })
            .collect();
        running
            .into_iter()
            .map(|handle| handle.join().ok())
            .collect()
    });
    found
        .into_iter()
        .collect::<Option<_>>()
        .ok_or_else(|| BuildError::Atlas("measuring an overlap panicked".into()))
}

/// `positions` with the free vertices (not `fixed`) moved along the
/// surface's normals by one common distance, so that the surface encloses
/// `target`.
fn with_volume(
    triangles: &[[u32; 3]],
    mut positions: Vec<Vector3<f64>>,
    fixed: &[bool],
    target: f64,
) -> Result<TriangleMesh, BuildError> {
    let mesh = |positions: Vec<Vector3<f64>>| {
        TriangleMesh::new(positions, triangles.to_vec())
            .map_err(|error| BuildError::Atlas(format!("a relaxed muscle surface: {error}")))
    };
    for _ in 0..50 {
        let moved = mesh(positions.clone())?;
        let error = target - moved.signed_volume();
        if (error / target).abs() < 0.1 * VOLUME_TOLERANCE {
            return Ok(moved);
        }
        let normals = moved.vertex_normals();
        let areas = vertex_areas(&moved);
        let free_area: f64 = (0..positions.len())
            .filter(|&v| !fixed[v])
            .map(|v| areas[v])
            .sum();
        if free_area <= 0.0 {
            return Err(BuildError::Atlas(
                "a muscle has no free surface to keep its volume with".into(),
            ));
        }
        let distance = error / free_area;
        for (v, position) in positions.iter_mut().enumerate() {
            if !fixed[v] {
                *position += normals[v] * distance;
            }
        }
    }
    let moved = mesh(positions)?;
    let error = (target - moved.signed_volume()) / target;
    if error.abs() < VOLUME_TOLERANCE {
        Ok(moved)
    } else {
        Err(BuildError::Atlas(format!(
            "a relaxed muscle's volume could not be given back (relative error {error:e})"
        )))
    }
}

/// Relaxes the overlap of the muscles of `provisional` (the tissue
/// definition on the atlas's surfaces, with any tendon already thinned)
/// with the bones it names as obstacles and with each other, on bodies
/// without fibres; `fixed[m][v]` marks vertex `v` of muscle `m` as part of
/// an end, and `kept[m][v]` a vertex that the volume is not given back
/// over (the ends and a thinned tendon). Each muscle is given back
/// `atlas[m]`'s volume, and what moved is measured from `atlas[m]`. See
/// the module description.
pub fn relax(
    arm: &ArmDefinition,
    provisional: &TissueDefinition,
    fixed: &[Vec<bool>],
    kept: &[Vec<bool>],
    atlas: &[TriangleMesh],
    stages: usize,
    refine: bool,
) -> Result<Separated, BuildError> {
    let fail = |what: &str, error: &dyn std::fmt::Display| {
        BuildError::Spec(format!("relaxing the muscles' overlap: {what}: {error}"))
    };
    let names: Vec<&str> = provisional
        .muscles
        .iter()
        .map(|muscle| muscle.name.as_str())
        .collect();
    let line = line_definition(arm, provisional, &names).map_err(|e| fail("the arm", &e))?;
    let assembled = Arm::assemble_as_drawn(line, Tendon::Rigid).map_err(|e| fail("the arm", &e))?;
    // Without the internal tendons too: they change only which cubes are
    // tendon, and the shapes are made free of overlap on the bodies as the
    // atlas divides them (tissue round 10 kept the shapes of round 9).
    // Without the fascia's membranes (tissue round 18): the relaxation
    // removes the atlas's overlap between the bodies and the bones alone.
    // Lane S1: with one volume law per cube, as the committed shapes were
    // relaxed. The relaxation is a geometric tool (stiffened ground
    // substance pushing the atlas's overlap out), and every body and run
    // starts from its output; relaxing with one law per aggregate (the
    // bodies' law since S1) would rebuild every committed body, a change
    // left to a tissue round (`reports/tissue-s1-stress.md`). Lane F1 pins
    // it to the sampled fills it was run with, for the same reason, whatever
    // the default (`reports/f1-exact-fills.md`). Tissue round T30 pins its
    // bindings the same way: origins through whole cubes and no anchored
    // insertions, as the committed shapes were relaxed, whatever the
    // defaults (`reports/t30-elbow-110-strength.md`).
    let settings = BodySettings {
        fibres: false,
        internal_tendons: false,
        fascia: biomech_arm::tissue_fascia::FasciaParts::default(),
        aggregate_volume: false,
        fill: biomech::tissue::lattice::CubeFill::Sampled,
        bind_reach_origins: biomech_arm::tissue_arm::OriginBinding::WholeCubes,
        anchored_insertions: &[],
        ..BodySettings::with_spacing(RELAX_SPACING)
    };
    let solve = SolveSettings {
        max_contact_updates: RELAX_UPDATES,
        ..SolveSettings::default()
    };
    // The ground substance made stiff enough that the slender bodies hold
    // their shape while the overlap is pushed out (see [`RELAX_SHEAR_MODULUS`]).
    let mut stiff = provisional.clone();
    stiff.constants.muscle_shear_modulus.value = RELAX_SHEAR_MODULUS;
    stiff.constants.tendon_shear_modulus.value = RELAX_SHEAR_MODULUS;
    let skeleton = assembled.model.skeleton();
    let q = assembled.reference_pose();
    // Tissue round 22: the balance must end within its tolerance. Over
    // nine stages it did not: in its last stages the pressure updates
    // drove the long head of triceps deeper into the lateral head (to
    // 2.89 mm) until they stopped as stalled, and the shapes were written
    // unchecked (`reports/tissue-round22.md`). The removal of the overlap
    // is a continuation in the overlap tolerated; where a stage's balance
    // cannot follow it, the stages are made finer ([`refined_stages`]) and
    // the relaxation is begun again from the atlas shapes, until it ends
    // within [`RELAX_TOLERANCE`]; a build that does not get there fails.
    let mut attempts = Vec::new();
    let mut stages = stages;
    let (bodies, in_bone, in_body, contact_after) = loop {
        let mut bodies =
            TissueArm::build(&assembled, &stiff, &[], &Contact::all(), &settings, &solve)
                .map_err(|e| fail("the bodies", &e))?;
        bodies.tissue.augmentation.tolerance = RELAX_TOLERANCE;
        if std::env::var("KENOMA_RELAX_TRACE").is_ok() {
            bodies.tissue.trace = Some(|line| eprintln!("relax: {line}"));
        }
        let resting = vec![settings.resting_activation; bodies.bodies.len()];
        let (in_bone, in_body, load) = bodies
            .settle(skeleton, &q, &resting, stages)
            .map_err(|e| fail("the balance", &e))?;
        let after = (load.deepest_in_obstacle, load.deepest_in_body);
        attempts.push((stages, after));
        let within = after.0.max(after.1) <= RELAX_TOLERANCE;
        if within || !refine {
            break (bodies, in_bone, in_body, after);
        }
        stages = refined_stages(stages);
        if stages > MOST_STAGES {
            return Err(fail(
                "the balance",
                &format!(
                    "no stage count up to {MOST_STAGES} ends within {:.2} mm: {attempts:?}",
                    RELAX_TOLERANCE * 1e3
                ),
            ));
        }
    };

    let built: Vec<TriangleMesh> = provisional
        .muscles
        .iter()
        .map(|muscle| muscle.surface.mesh().map_err(|e| fail(&muscle.name, &e)))
        .collect::<Result<_, _>>()?;
    let bones: Vec<TriangleMesh> = provisional
        .bones
        .iter()
        .map(|bone| bone.surface.mesh().map_err(|e| fail(&bone.name, &e)))
        .collect::<Result<_, _>>()?;
    let mut relaxed = Vec::with_capacity(atlas.len());
    let mut drifts = Vec::with_capacity(atlas.len());
    for (index, old) in built.iter().enumerate() {
        let mut positions = bodies.tissue.surface_positions(index);
        let mut drift = 0.0_f64;
        // An end tied to another muscle moves with that muscle; only ends
        // on bone are put back.
        let muscle = &provisional.muscles[index];
        let tied: Vec<u32> = [&muscle.origin, &muscle.insertion]
            .into_iter()
            .filter(|end| matches!(end.on, AttachedTo::Muscle { .. }))
            .flat_map(|end| end.vertices.iter().copied())
            .collect();
        for (v, position) in positions.iter_mut().enumerate() {
            if fixed[index][v] && !tied.contains(&(v as u32)) {
                drift = drift.max((*position - old.vertices()[v]).norm());
                *position = old.vertices()[v];
            }
        }
        drifts.push(drift);
        relaxed.push(
            TriangleMesh::new(positions, old.triangles().to_vec())
                .map_err(|e| fail(&provisional.muscles[index].name, &e))?,
        );
    }
    let mut meshes = Vec::with_capacity(atlas.len());
    for (index, mesh) in relaxed.iter().enumerate() {
        meshes.push(with_volume(
            mesh.triangles(),
            mesh.vertices().to_vec(),
            &kept[index],
            atlas[index].signed_volume(),
        )?);
    }

    let before = deepest(atlas, fixed, &bones)?;
    let after = deepest(&meshes, fixed, &bones)?;
    let movements = atlas
        .iter()
        .zip(&meshes)
        .enumerate()
        .map(|(m, (old, new))| {
            let areas = vertex_areas(old);
            let total_area: f64 = areas.iter().sum();
            let shifts: Vec<f64> = old
                .vertices()
                .iter()
                .zip(new.vertices())
                .map(|(a, b)| (b - a).norm())
                .collect();
            let moved: Vec<usize> = (0..shifts.len()).filter(|&v| shifts[v] > 1e-6).collect();
            let moved_area: f64 = moved.iter().map(|&v| areas[v]).sum();
            let (largest_vertex, largest) =
                shifts
                    .iter()
                    .copied()
                    .enumerate()
                    .fold(
                        (0, 0.0),
                        |best, (v, s)| if s > best.1 { (v, s) } else { best },
                    );
            Movement {
                moved: moved.len(),
                moved_area,
                largest,
                largest_vertex,
                mean_moved: if moved_area > 0.0 {
                    moved.iter().map(|&v| shifts[v] * areas[v]).sum::<f64>() / moved_area
                } else {
                    0.0
                },
                rms: (shifts
                    .iter()
                    .zip(&areas)
                    .map(|(s, a)| s * s * a)
                    .sum::<f64>()
                    / total_area)
                    .sqrt(),
                volume_before: old.signed_volume(),
                volume_after: new.signed_volume(),
                ends_drift: drifts[m],
                in_bone_before: before[m].0,
                in_muscle_before: before[m].1,
                in_bone_after: after[m].0,
                in_muscle_after: after[m].1,
            }
        })
        .collect();
    Ok(Separated {
        meshes,
        movements,
        contact_before: (in_bone, in_body),
        contact_after,
        stages,
        attempts,
    })
}

/// The next, finer stage count when a relaxation over `stages` balances
/// does not end within [`RELAX_TOLERANCE`]: a third more stages, so that
/// each stage takes three quarters of the step in tolerated overlap
/// (9, 12, 16, 21, 28). Chosen.
pub fn refined_stages(stages: usize) -> usize {
    (stages * 4).div_ceil(3)
}

/// The most stages [`relax`] refines to before it gives up. Chosen.
pub const MOST_STAGES: usize = 28;

/// Gap left between a staged body's surface and the committed bodies'
/// surfaces it is pushed out of ([`push_out`]), in metres. Chosen: a
/// sixtieth of the 3 mm cubes of the thinnest staged body, small beside
/// the 0.17 mm the relaxation leaves between the committed bodies and well
/// inside the 1 mm the curl allows between paired bodies.
pub const STAGED_CLEARANCE: f64 = 0.05e-3;

/// Most rounds of [`push_out`]: each pushes the free vertices that lie
/// inside another surface (or within [`STAGED_CLEARANCE`] of it) out of it
/// and gives the body back its volume. Chosen.
const PUSH_ROUNDS: usize = 30;

/// What [`push_out`] did to a staged body's surface.
#[derive(Clone, Debug)]
pub struct PushedOut {
    pub mesh: TriangleMesh,
    /// Vertices moved by more than a micrometre, the largest move and the
    /// area-weighted mean move of the moved vertices, in metres.
    pub moved: usize,
    pub largest: f64,
    pub mean_moved: f64,
    /// The deepest free point inside another surface before and after, in
    /// metres, and the rounds taken.
    pub before: f64,
    pub after: f64,
    pub rounds: usize,
}

/// The deepest free sample of `mesh` (not wholly of `fixed` vertices)
/// inside any of `others`, in metres (zero when none is inside).
fn deepest_inside(
    mesh: &TriangleMesh,
    fixed: &[bool],
    trees: &[WindingTree],
    others: &[TriangleMesh],
) -> f64 {
    let mut deepest = 0.0_f64;
    for (point, owners) in samples(mesh) {
        if owners.iter().all(|&v| fixed[v]) {
            continue;
        }
        for (tree, other) in trees.iter().zip(others) {
            if let Some(signed) = signed_distance(tree, other, &point) {
                deepest = deepest.max(-signed);
            }
        }
    }
    deepest
}

/// A staged body's surface pushed out of the committed bodies' surfaces
/// `others`, which do not move (tissue round 21; the relaxation of
/// [`relax`] would move them). Each free sample point (a vertex, or a
/// triangle's centre and so its three corners) lying inside another surface
/// or within [`STAGED_CLEARANCE`] of it is moved along the line to the
/// nearest point of that surface until it lies [`STAGED_CLEARANCE`] outside
/// it; the moved vertices are then held and the body is given back its
/// volume over its other free vertices ([`with_volume`]); repeated until
/// nothing is inside, for at most [`PUSH_ROUNDS`] rounds. The vertices of
/// `fixed` (the body's ends) do not move. Where the two surfaces met the
/// staged body takes the committed body's shape, as contact would give it.
pub fn push_out(
    mesh: &TriangleMesh,
    fixed: &[bool],
    others: &[TriangleMesh],
) -> Result<PushedOut, BuildError> {
    let trees: Vec<WindingTree> = others.iter().map(tree_of).collect::<Result<_, _>>()?;
    let target = mesh.signed_volume();
    let triangles = mesh.triangles().to_vec();
    let before = deepest_inside(mesh, fixed, &trees, others);
    let mut held = fixed.to_vec();
    let mut current = mesh.clone();
    let mut rounds = 0;
    for _ in 0..PUSH_ROUNDS {
        let mut shifts: Vec<Option<Vector3<f64>>> = vec![None; held.len()];
        for (point, owners) in samples(&current) {
            if owners.iter().all(|&v| fixed[v]) {
                continue;
            }
            for (tree, other) in trees.iter().zip(others) {
                let Some(signed) = signed_distance(tree, other, &point) else {
                    continue;
                };
                if signed >= STAGED_CLEARANCE {
                    continue;
                }
                let Some(near) = tree.bvh().closest_point_within(&point, SEARCH) else {
                    continue;
                };
                // Inside, toward the nearest point; outside but too near,
                // away from it.
                let away = if signed < 0.0 {
                    near.point - point
                } else {
                    point - near.point
                };
                let Some(direction) = away.try_normalize(1e-15) else {
                    continue;
                };
                let shift = direction * (STAGED_CLEARANCE - signed);
                for &v in &owners {
                    if fixed[v] {
                        continue;
                    }
                    if shifts[v].is_none_or(|s| s.norm() < shift.norm()) {
                        shifts[v] = Some(shift);
                    }
                }
            }
        }
        if shifts.iter().all(Option::is_none) {
            break;
        }
        rounds += 1;
        let mut positions = current.vertices().to_vec();
        for (v, shift) in shifts.iter().enumerate() {
            if let Some(shift) = shift {
                positions[v] += shift;
                held[v] = true;
            }
        }
        current = with_volume(&triangles, positions, &held, target)?;
    }
    let after = deepest_inside(&current, fixed, &trees, others);
    let areas = vertex_areas(mesh);
    let moves: Vec<f64> = mesh
        .vertices()
        .iter()
        .zip(current.vertices())
        .map(|(a, b)| (b - a).norm())
        .collect();
    let moved: Vec<usize> = (0..moves.len()).filter(|&v| moves[v] > 1e-6).collect();
    let moved_area: f64 = moved.iter().map(|&v| areas[v]).sum();
    Ok(PushedOut {
        moved: moved.len(),
        largest: moves.iter().copied().fold(0.0, f64::max),
        mean_moved: if moved_area > 0.0 {
            moved.iter().map(|&v| moves[v] * areas[v]).sum::<f64>() / moved_area
        } else {
            0.0
        },
        before,
        after,
        rounds,
        mesh: current,
    })
}
