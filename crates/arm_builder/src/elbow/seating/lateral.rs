//! Joint round 8: the trochlea's lateral flank fitted to the atlas, the
//! notch widened laterally to its measured extent, and cartilage whose
//! thickness varies over the joint.
//!
//! - **Flank.** Past the crest of its lateral ridge the atlas trochlea is
//!   not a solid of revolution: behind, it climbs (to 13 mm radius 11 mm
//!   lateral of the groove); in front and below, it falls into the
//!   capitulotrochlear sulcus (6.2-6.7 mm). The profile's continuation (a
//!   curvature ramp, then straight, joint round 5) was constructed. Here the
//!   atlas surface beyond the crest is fitted as the profile plus a
//!   [`biomech::joint::flank::Flank`] (`tools/research/jr8/`).
//! - **Width.** The MULTIS CT notch reaches 1.03, 1.15 and 1.35 groove
//!   radii lateral of the groove (joint round 7, computed there); the
//!   notch's patch is widened to the mean.
//! - **Layers.** `miyamura2019`'s regional thickness on both sides, with the
//!   MULTIS MRI's combined thickness at the olecranon part of the notch.

use biomech::joint::contact::{Profile, Revolution};
use biomech::joint::flank::Flank;
use biomech_arm::elbow_incongruity::NotchIncongruity;
use biomech_arm::elbow_layers::{DishLayers, FlankDefinition, HumeralLayer, NotchLayers};

use super::*;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LateralSpec {
    /// The notch's lateral extent from the groove, in groove radii of the
    /// notch's bone (MULTIS donors).
    pub(super) notch_lateral_in_r0: Vec<f64>,
    /// Whether the notch is widened to that extent in the built model; when
    /// not, the widened form is kept beside it as a toggle (the owner's
    /// ruling of 2026-11-19).
    pub(super) widen_notch: bool,
    pub(super) notch_source: String,
    pub(super) notch_note: String,
    /// How the measured notch narrows lateral of the groove: at these
    /// positions (in groove radii), each tip's retreat towards the middle,
    /// degrees (MULTIS donors' mean).
    pub(super) outline_x_in_r0: Vec<f64>,
    pub(super) coronoid_retreat_deg: Vec<f64>,
    pub(super) olecranon_retreat_deg: Vec<f64>,
    pub(super) outline_note: String,
    /// The flank is fitted this far beyond the notch's lateral edge.
    pub(super) fit_beyond_mm: f64,
    /// Powers of the flank (from 3) and its Fourier order.
    pub(super) flank_powers: usize,
    pub(super) flank_order: usize,
    /// The sector of angle (degrees from anterior towards proximal) left out
    /// of the flank's fit: the humeral shaft above the fossae.
    pub(super) excluded_sector_deg: [f64; 2],
    /// The atlas surface is sampled this far apart.
    pub(super) sample_mm: f64,
    pub(super) flank_note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LayersSpec {
    pub(super) source: String,
    /// Centres of `miyamura2019`'s anterior, inferior and posterior zones,
    /// in degrees about the axis from anterior towards proximal.
    pub(super) zone_angles_deg: [f64; 3],
    /// The trochlea's zones, and the intermediate region's (the lateral
    /// ridge and the capitulotrochlear groove), mm.
    pub(super) trochlea_mm: [f64; 3],
    pub(super) intermediate_mm: [f64; 3],
    /// The capitellum's zones (medians), mm.
    pub(super) capitellum_mm: [f64; 3],
    /// The dish from its deepest point to its rim, at these fractions.
    pub(super) dish_fractions: Vec<f64>,
    pub(super) dish_mm: Vec<f64>,
    /// The humerus's articular surface from its medial crest to the lateral
    /// edge of the capitellum, measured from the groove, mm; with ten equally
    /// spaced sagittal planes, the trochlea's planes 7-10 and the
    /// intermediate region's 4-6.
    pub(super) lateral_edge_from_groove_mm: f64,
    pub(super) planes: usize,
    pub(super) intermediate_planes: [f64; 2],
    /// The notch: coronoid part (mean, and the peak at its anterolateral
    /// edge), the bare area, mm.
    pub(super) coronoid_mm: f64,
    pub(super) coronoid_peak_mm: f64,
    pub(super) bare_mm: f64,
    /// The combined thickness at the olecranon part (MULTIS MRI), mm.
    pub(super) olecranon_combined_mm: f64,
    pub(super) olecranon_source: String,
    pub(super) note: String,
}

/// What the flank's fit found, for the report.
pub(super) struct FlankFit {
    pub(super) flank: FlankDefinition,
    pub(super) points: usize,
    pub(super) rms: f64,
    /// Root-mean-square of the same points against the profile's
    /// continuation alone.
    pub(super) rms_continuation: f64,
}

/// Points over the mesh's triangles near `axis`, about `spacing` apart.
fn sample(
    mesh: &TriangleMesh,
    near: &dyn Fn(&Vector3<f64>) -> bool,
    spacing: f64,
) -> Vec<Vector3<f64>> {
    let mut out = Vec::new();
    for index in 0..mesh.triangles().len() {
        let [a, b, c] = mesh.triangle(index);
        if !(near(&a) || near(&b) || near(&c)) {
            continue;
        }
        let longest = (b - a).norm().max((c - a).norm()).max((c - b).norm());
        let n = (longest / spacing).ceil().max(1.0) as usize;
        for i in 0..=n {
            for j in 0..=(n - i) {
                let (u, v) = (i as f64 / n as f64, j as f64 / n as f64);
                out.push(a + (b - a) * u + (c - a) * v);
            }
        }
    }
    out
}

/// The trochlea's bone profile with the definition's continuation.
fn bone_profile(humeral: &Humeral, ramp: f64) -> Profile {
    Profile {
        ramp,
        ..humeral.profile.clone()
    }
}

/// Fits the flank beyond the lateral crest out to `end` (a position along
/// the axis) and `fit_beyond` further.
pub(super) fn fit_flank(
    humerus: &TriangleMesh,
    humeral: &Humeral,
    triad: &Triad,
    fit: &Fit,
    spec: &LateralSpec,
    end: f64,
) -> Result<FlankFit, BuildError> {
    let axis = &humeral.axis;
    let profile = bone_profile(humeral, fit.profile_ramp_mm * MM);
    let (_, crest) = profile.range();
    let length = end - crest + spec.fit_beyond_mm * MM;
    let zero = (triad.anterior - axis.direction * triad.anterior.dot(&axis.direction)).normalize();
    let flank_of = |coefficients: Vec<Vec<f64>>| Flank {
        zero_direction: zero,
        start: crest,
        side: 1.0,
        length,
        coefficients,
        mate_turns: None,
    };
    let near = |p: &Vector3<f64>| {
        let (along, radius) = axis.along_and_radius(p);
        along > crest - 2.0 * MM && along < crest + length + 2.0 * MM && radius < 25.0 * MM
    };
    let unit = flank_of(Vec::new());
    let mut points: Vec<(f64, f64, f64)> = sample(humerus, &near, spec.sample_mm * MM)
        .into_iter()
        .filter_map(|p| {
            let (along, radius) = axis.along_and_radius(&p);
            let angle = triad.angle(&p);
            let inside = along > crest
                && along <= crest + length
                && radius < fit.trochlea_within_mm * MM
                && !in_sector(angle, spec.excluded_sector_deg);
            inside.then(|| {
                (
                    along,
                    unit.angle(&axis.direction, &axis.radial(&p)),
                    radius - profile.at(along).0,
                )
            })
        })
        .collect();
    let columns = 2 * spec.flank_order + 1;
    let terms = spec.flank_powers * columns;
    let solve = |points: &[(f64, f64, f64)]| -> Result<Vec<Vec<f64>>, BuildError> {
        let mut a = DMatrix::zeros(points.len(), terms);
        let b = DVector::from_iterator(points.len(), points.iter().map(|p| p.2));
        for (row, (along, theta, _)) in points.iter().enumerate() {
            for j in 0..spec.flank_powers {
                let mut one = vec![vec![0.0; columns]; spec.flank_powers];
                for k in 0..columns {
                    one[j][k] = 1.0;
                    a[(row, j * columns + k)] = flank_of(one.clone()).at(*along, *theta).q;
                    one[j][k] = 0.0;
                }
            }
        }
        let x = a
            .svd(true, true)
            .solve(&b, 1e-14)
            .map_err(|e| BuildError::Atlas(format!("the lateral flank's fit failed: {e}")))?;
        Ok((0..spec.flank_powers)
            .map(|j| (0..columns).map(|k| round(x[j * columns + k])).collect())
            .collect())
    };
    if points.len() < 4 * terms {
        return Err(BuildError::Atlas(format!(
            "only {} atlas surface points lie on the lateral flank",
            points.len()
        )));
    }
    let rms_continuation = rms(&points.iter().map(|p| p.2).collect::<Vec<_>>());
    let mut coefficients = solve(&points)?;
    // Trim stray points (the fit's trim distance), as the profile's fit does.
    for _ in 0..3 {
        let flank = flank_of(coefficients.clone());
        points.retain(|(along, theta, residual)| {
            (residual - flank.at(*along, *theta).q).abs() < fit.trim_mm * MM
        });
        coefficients = solve(&points)?;
    }
    let flank = flank_of(coefficients.clone());
    let errors: Vec<f64> = points
        .iter()
        .map(|(along, theta, residual)| residual - flank.at(*along, *theta).q)
        .collect();
    Ok(FlankFit {
        flank: FlankDefinition {
            zero_direction: list(&zero),
            start: round(crest),
            side: 1.0,
            length: round(length),
            coefficients,
            mate_turns: None,
        },
        points: points.len(),
        rms: rms(&errors),
        rms_continuation,
    })
}

/// The groove of the trochlea's bone (position along the axis and radius).
pub(super) fn groove(humeral: &Humeral) -> (f64, f64) {
    let (first, last) = humeral.profile.range();
    (0..=2000)
        .map(|i| {
            let s = first + (last - first) * i as f64 / 2000.0;
            (s, humeral.profile.at(s).0)
        })
        .fold((0.0, f64::INFINITY), |best, here| {
            if here.1 < best.1 {
                here
            } else {
                best
            }
        })
}

/// The seated ulna's surface points beyond the notch's fitted range that
/// face the flanked trochlea within `reach` (for the articular outline).
pub(super) fn extension_samples(
    ulna: &TriangleMesh,
    notch: &HumeroulnarDefinition,
    from: f64,
    reach: f64,
    facing: f64,
    cartilage: f64,
) -> Vec<Vector3<f64>> {
    let surface = Revolution {
        point: Vector3::from(notch.axis_point),
        axis: Vector3::from(notch.axis).normalize(),
        profile: Profile {
            centre: notch.profile_centre,
            half_width: notch.profile_half_width,
            coefficients: notch.profile_coefficients.clone(),
            ramp: notch.profile_ramp.unwrap_or(0.0),
        },
        flank: notch.flank.as_ref().map(FlankDefinition::flank),
    };
    let normals = ulna.vertex_normals();
    let last = notch.notch_along[1];
    ulna.vertices()
        .iter()
        .zip(&normals)
        .filter(|(p, normal)| {
            let offset = *p - surface.point;
            let along = offset.dot(&surface.axis);
            if !(from < along && along <= last) {
                return false;
            }
            let radial = offset - surface.axis * along;
            let outward = radial.normalize();
            let (on, _, _) = surface.surface_at(along, &outward);
            let space =
                radial.norm() - (on - surface.point - surface.axis * along).norm() + cartilage;
            space < reach && -outward.dot(normal) > facing
        })
        .map(|(p, _)| *p)
        .collect()
}

/// The humeral layer over the trochlea or the capitellum: zones in angle
/// about `axis`, and (for the trochlea) the step from the trochlea's zones
/// to the intermediate region's along it.
fn humeral_layer(
    point: &Vector3<f64>,
    axis: &Vector3<f64>,
    zero: &Vector3<f64>,
    angles_deg: [f64; 3],
    rows: &[(f64, [f64; 3])],
) -> HumeralLayer {
    // Knots: the three zone centres, with the turn closed half-way between
    // the posterior and anterior zones (through the fossae, where nothing
    // bears) at the mean of their values.
    let [anterior, inferior, posterior] = angles_deg;
    let cut = anterior + 0.5 * (posterior + 360.0 - anterior);
    let angles = vec![cut - 360.0, posterior, inferior, anterior, cut]
        .into_iter()
        .map(|a: f64| round(a.to_radians()))
        .collect();
    let mut values = Vec::new();
    for (_, [a, i, p]) in rows {
        let closing = round(0.5 * (a + p) * MM);
        values.extend([
            closing,
            round(p * MM),
            round(i * MM),
            round(a * MM),
            closing,
        ]);
    }
    HumeralLayer {
        point: list(point),
        axis: list(axis),
        zero_direction: list(zero),
        along: rows.iter().map(|(s, _)| round(*s)).collect(),
        angles,
        values,
    }
}

/// The two pairs' layers.
pub(super) fn layers(
    spec: &LayersSpec,
    definition: &ElbowDefinition,
    humeral: &Humeral,
    triad: &Triad,
    incongruity: &NotchIncongruity,
) -> (NotchLayers, DishLayers) {
    let axis = humeral.axis.direction;
    let zero = (triad.anterior - axis * triad.anterior.dot(&axis)).normalize();
    // The trochlea's planes: from the medial crest to the capitellum's
    // lateral edge, ten planes, plane 1 lateral.
    let (groove_s, _) = groove(humeral);
    let (medial, _) = humeral.profile.range();
    let lateral = groove_s + spec.lateral_edge_from_groove_mm * MM;
    let spacing = (lateral - medial) / (spec.planes - 1) as f64;
    let plane = |number: f64| lateral - (number - 1.0) * spacing;
    // Between the trochlea's first plane and the intermediate region's last.
    let boundary = plane(spec.intermediate_planes[1] + 0.5);
    let trochlea = humeral_layer(
        &humeral.axis.point,
        &axis,
        &zero,
        spec.zone_angles_deg,
        &[
            (boundary - 0.5 * spacing, spec.trochlea_mm),
            (boundary + 0.5 * spacing, spec.intermediate_mm),
        ],
    );
    // The notch: the coronoid part rising to its anterolateral peak
    // (bilinear in arc and across, its mean the measured mean), the bare
    // area where Eckstein's casts stand furthest off (the incongruity's
    // depth cap), the olecranon part even.
    let cap = |middle: f64, half: f64, sign: f64| {
        middle + sign * half * (incongruity.depth_gap / incongruity.sector_edge_gap).sqrt()
    };
    let bare = [
        cap(
            incongruity.sector_middles[0],
            incongruity.sector_half_widths[0],
            1.0,
        ),
        cap(
            incongruity.sector_middles[1],
            incongruity.sector_half_widths[1],
            -1.0,
        ),
    ];
    let base = (spec.coronoid_mm - 0.25 * spec.coronoid_peak_mm) / 0.75;
    let posterior_trochlea = spec.trochlea_mm[2];
    let olecranon = spec.olecranon_combined_mm - posterior_trochlea;
    let step = 1.0;
    let arcs = vec![0.0, bare[0] - step, bare[0], bare[1], bare[1] + step, 180.0];
    let across = vec![-1.0, 1.0];
    let ulnar = [
        [base, spec.coronoid_peak_mm],
        [base, base],
        [spec.bare_mm, spec.bare_mm],
        [spec.bare_mm, spec.bare_mm],
        [olecranon, olecranon],
        [olecranon, olecranon],
    ]
    .iter()
    .flatten()
    .map(|t| round(t * MM))
    .collect();
    let notch = NotchLayers {
        coronoid_angle: incongruity.coronoid_angle,
        arcs: arcs.into_iter().map(round).collect(),
        across,
        ulnar,
        humeral: trochlea,
    };
    let radial = &definition.humeroradial;
    let capitellum = humeral_layer(
        &Vector3::from(radial.centre),
        &axis,
        &zero,
        spec.zone_angles_deg,
        &[(0.0, spec.capitellum_mm)],
    );
    let dish = DishLayers {
        fractions: spec.dish_fractions.clone(),
        dish: spec.dish_mm.iter().map(|t| round(t * MM)).collect(),
        humeral: capitellum,
    };
    (notch, dish)
}
