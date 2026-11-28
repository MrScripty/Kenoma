//! Strain in a section from the load on it, and how far a segment's bending
//! and twist move a point beyond it.
//!
//! Euler–Bernoulli beam theory: a section stays plane, so the strain along
//! the shaft varies linearly across it, `ε(y) = ε₀ + g · y`, with `y` the
//! position in the section from its centre. The axial force `N` sets
//! `ε₀ = N / (E A_c)`; the bending moment sets the gradient through the
//! section's second moments `S`, `E S g = axis × M`. Where a segment has
//! several bones side by side they share one curvature (one `g`), so each
//! carries moment in proportion to its stiffness, each about its own centre
//! (R18f section 4.3). They share a torque by their torsion constants, or,
//! when they are joined as a frame, as the frame shares it
//! ([`joined_station_strain`]). Torsion `T` twists the section at `T / (G J)` per
//! metre and shears the wall: Bredt's `τ = T / (2 A_m t)` for the thin tube,
//! or `T r / J` for the polar moment. A shear force `V` adds a shear strain
//! of at most `2 V / (G A_c)` for a thin tube.
//!
//! The *curvature vector* `κ = g × axis` is the rotation per metre of one
//! section relative to the next. Over a length `ds` it turns everything
//! beyond by `κ ds`; together with the twist `T / (G J) ds` about the axis,
//! the stretch `ε₀ ds` along it and the shear deflection, these move a point
//! `P` beyond the segment by
//!
//! ```text
//! δP = ∫ [(κ + φ' axis) × (P − c(s)) + ε₀ axis + γ̄] ds,
//! ```
//!
//! with `c(s)` the section's centre: the small-rotation moment-area method,
//! R18f section 4.3, in three dimensions. That is the error budget of
//! treating the bone as rigid.

use nalgebra::{Matrix2, Vector2, Vector3};

use super::material::CorticalBone;
use super::section::{SegmentGeometry, Station, Torsion};
use super::BoneError;

/// Shear coefficient of a thin-walled tube: the share of its area that
/// carries shear force as if uniformly (Timoshenko; 0.5 for a thin circular
/// tube).
pub const TUBE_SHEAR_COEFFICIENT: f64 = 0.5;

/// What a beam computation assumes about the bone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamSettings {
    pub material: CorticalBone,
    pub torsion: Torsion,
}

/// The force and moment the proximal part of a segment exerts on the part
/// beyond a cut, in the segment's frame; the moment is about the station's
/// reference point ([`reference_point`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SectionLoad {
    pub force: Vector3<f64>,
    pub moment: Vector3<f64>,
}

/// The extreme strains in one bone's section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MemberStrain {
    /// Largest strain along the shaft (tension positive); zero or less when
    /// the whole section is compressed.
    pub tension: f64,
    /// Smallest strain along the shaft (compression negative).
    pub compression: f64,
    /// Largest engineering shear strain, from torsion and shear force.
    pub shear: f64,
    /// Largest principal strain where the axial strain is extreme, from the
    /// axial and the largest shear strain, without Poisson's contraction:
    /// `|ε|/2 + √((ε/2)² + (γ/2)²)`.
    pub principal: f64,
    /// Where on the outline the axial strain is largest in size, relative to
    /// the section's centre, in `(e1, e2)`.
    pub at: Vector2<f64>,
}

impl MemberStrain {
    /// The axial strain of larger size, with its sign.
    pub fn extreme(&self) -> f64 {
        if self.tension.abs() >= self.compression.abs() {
            self.tension
        } else {
            self.compression
        }
    }
}

/// The strain at one station and how the segment deforms there.
#[derive(Clone, Debug, PartialEq)]
pub struct StationStrain {
    /// Uniform axial strain, `N / (E A_c)`.
    pub axial: f64,
    /// Internal axial force (tension positive), N; torque about the axis,
    /// N·m; bending moment in the section plane, N·m.
    pub axial_force: f64,
    pub torque: f64,
    pub bending: Vector3<f64>,
    /// Each member's strains; `None` where the plane misses the bone.
    pub members: Vec<Option<MemberStrain>>,
    /// Bending curvature vector, rad/m.
    pub curvature: Vector3<f64>,
    /// Twist per metre about the axis, rad/m.
    pub twist_rate: f64,
    /// Mean shear deflection per metre, a direction in the section plane.
    pub shear_rate: Vector3<f64>,
}

/// The cortex-area-weighted centre of a station's sections: the point about
/// which axial forces shared in proportion to area make no moment.
pub fn reference_point(station: &Station) -> Option<Vector3<f64>> {
    let (mut area, mut moment) = (0.0, Vector3::zeros());
    for section in station.sections.iter().flatten() {
        area += section.cortical_area;
        moment += section.centre * section.cortical_area;
    }
    (area > 0.0).then(|| moment / area)
}

/// The strains at `station` of `geometry` under `load`.
pub fn station_strain(
    geometry: &SegmentGeometry,
    station: &Station,
    load: &SectionLoad,
    settings: &BeamSettings,
) -> Result<StationStrain, BoneError> {
    strain_with(geometry, station, load, None, settings)
}

/// [`station_strain`] for a segment whose bones are joined as a frame
/// (`super::frame`, bone round 4): the torque about the axis is not shared
/// by the bones' torsion constants. Instead each member carries its own
/// load from the frame, `own[member]` (as a [`SectionLoad`]: what the
/// proximal part of that bone exerts on the part beyond the cut, the moment
/// about the member's own section centre): its torsion, and the bending,
/// axial and shear forces with which the pivots and ties make the two bones
/// share the torque. Those are added to the member's share of the rest of
/// `load`, its bending, axial and shear force, shared as in
/// [`station_strain`]. The segment's own fields (curvature, axial strain,
/// shear and twist rates) are [`station_strain`]'s: the frame's loads add
/// up to the torque alone, so they change no shared bending. `own` has one
/// entry per section of the station; a member with no entry carries no
/// torque.
pub fn joined_station_strain(
    geometry: &SegmentGeometry,
    station: &Station,
    load: &SectionLoad,
    own: &[Option<SectionLoad>],
    settings: &BeamSettings,
) -> Result<StationStrain, BoneError> {
    if own.len() != station.sections.len() {
        return Err(BoneError::WrongLength {
            expected: station.sections.len(),
            found: own.len(),
        });
    }
    strain_with(geometry, station, load, Some(own), settings)
}

fn strain_with(
    geometry: &SegmentGeometry,
    station: &Station,
    load: &SectionLoad,
    own: Option<&[Option<SectionLoad>]>,
    settings: &BeamSettings,
) -> Result<StationStrain, BoneError> {
    let (e, g) = (settings.material.longitudinal, settings.material.shear);
    let axis = geometry.axis;
    let sections: Vec<_> = station.sections.iter().flatten().collect();
    let area: f64 = sections.iter().map(|s| s.cortical_area).sum();
    let stiffness: Matrix2<f64> = sections.iter().map(|s| s.moment()).sum();
    let torsion: f64 = sections
        .iter()
        .map(|s| s.torsion_constant(settings.torsion))
        .sum();
    if !(area > 0.0 && torsion > 0.0) {
        return Err(BoneError::Singular);
    }
    let inverse = stiffness.try_inverse().ok_or(BoneError::Singular)?;
    // Internal resultants on the face whose outward normal is +axis.
    let moment = -load.moment;
    let axial_force = -load.force.dot(&axis);
    let torque = moment.dot(&axis);
    let bending = moment - axis * torque;
    let shear_force = load.force - axis * load.force.dot(&axis);
    let m = axis.cross(&bending);
    let gradient = inverse * Vector2::new(m.dot(&geometry.e1), m.dot(&geometry.e2)) / e;
    let gradient_3d = geometry.e1 * gradient.x + geometry.e2 * gradient.y;
    let axial = axial_force / (e * area);
    let members = station
        .sections
        .iter()
        .enumerate()
        .map(|(index, section)| {
            let Some(s) = section.as_ref() else {
                return Ok(None);
            };
            // The member's own axial strain, strain gradient, torque and
            // shear force: the shared ones, and with a frame the torque
            // replaced by the member's own load.
            let (member_axial, member_gradient, twist, shear_size) = match own {
                None => (
                    axial,
                    gradient,
                    torque * (s.torsion_constant(settings.torsion) / torsion),
                    shear_force.norm() * s.cortical_area / area,
                ),
                Some(own) => {
                    let extra = own[index].unwrap_or(SectionLoad {
                        force: Vector3::zeros(),
                        moment: Vector3::zeros(),
                    });
                    let own_moment = -extra.moment;
                    let twist = own_moment.dot(&axis);
                    let m = axis.cross(&(own_moment - axis * twist));
                    let own_inverse = s.moment().try_inverse().ok_or(BoneError::Singular)?;
                    let own_gradient =
                        own_inverse * Vector2::new(m.dot(&geometry.e1), m.dot(&geometry.e2)) / e;
                    (
                        axial - extra.force.dot(&axis) / (e * s.cortical_area),
                        gradient + own_gradient,
                        twist,
                        (shear_force * (s.cortical_area / area) + extra.force
                            - axis * extra.force.dot(&axis))
                        .norm(),
                    )
                }
            };
            let torsion_shear = match settings.torsion {
                Torsion::Bredt => twist / (2.0 * s.mid_wall_area() * s.thickness) / g,
                Torsion::Polar => twist * s.reach() / (g * s.moment().trace()),
            };
            let shear = torsion_shear.abs() + 2.0 * shear_size / (g * s.cortical_area);
            let (mut tension, mut compression) = (f64::NEG_INFINITY, f64::INFINITY);
            let mut at = Vector2::zeros();
            let mut largest = -1.0;
            for point in &s.outline {
                let strain = member_axial + member_gradient.dot(point);
                tension = tension.max(strain);
                compression = compression.min(strain);
                if strain.abs() > largest {
                    largest = strain.abs();
                    at = *point;
                }
            }
            let principal = |strain: f64| {
                0.5 * strain.abs() + (0.25 * strain * strain + 0.25 * shear * shear).sqrt()
            };
            Ok(Some(MemberStrain {
                tension,
                compression,
                shear,
                principal: principal(tension).max(principal(compression)),
                at,
            }))
        })
        .collect::<Result<Vec<_>, BoneError>>()?;
    Ok(StationStrain {
        axial,
        axial_force,
        torque,
        bending,
        members,
        curvature: gradient_3d.cross(&axis),
        twist_rate: torque / (g * torsion),
        shear_rate: -shear_force / (TUBE_SHEAR_COEFFICIENT * g * area),
    })
}

/// How far a segment's deformation moves a point beyond it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deflection {
    /// Small rotation of the distal end relative to the proximal end, as a
    /// rotation vector (rad): bending and twist together.
    pub rotation: Vector3<f64>,
    /// The part of `rotation` about the axis: the twist, rad.
    pub twist: f64,
    /// Displacement of the point, m.
    pub displacement: Vector3<f64>,
}

/// Integrates the stations' deformation by the trapezoid rule over the
/// stations' span, for the point `target` (segment frame) beyond them.
pub fn deflection(
    geometry: &SegmentGeometry,
    strains: &[StationStrain],
    target: &Vector3<f64>,
) -> Result<Deflection, BoneError> {
    deflection_with_twist(geometry, strains, target, None)
}

/// [`deflection`], with the twist about the axis taken from `twist` (the
/// rotation at each station, rad, from the segment's proximal end) where
/// it is given, in place of each station's `T / (G Σ J)`: for a segment
/// whose bones are joined as a frame (`super::frame`, bone round 3). The
/// rate at each station is the central difference of `twist` (one-sided at
/// the ends), so that with the trapezoid weights the twist integrates to
/// `twist[last] − twist[0]` exactly.
pub fn deflection_with_twist(
    geometry: &SegmentGeometry,
    strains: &[StationStrain],
    target: &Vector3<f64>,
    twist: Option<&[f64]>,
) -> Result<Deflection, BoneError> {
    if strains.len() != geometry.stations.len() {
        return Err(BoneError::WrongLength {
            expected: geometry.stations.len(),
            found: strains.len(),
        });
    }
    if let Some(twist) = twist {
        if twist.len() != strains.len() {
            return Err(BoneError::WrongLength {
                expected: strains.len(),
                found: twist.len(),
            });
        }
    }
    let mut rotation = Vector3::zeros();
    let mut displacement = Vector3::zeros();
    let count = strains.len();
    for (index, (station, strain)) in geometry.stations.iter().zip(strains).enumerate() {
        let before = if index > 0 {
            geometry.stations[index - 1].position
        } else {
            station.position
        };
        let after = if index + 1 < count {
            geometry.stations[index + 1].position
        } else {
            station.position
        };
        let weight = 0.5 * (after - before);
        let centre = reference_point(station).ok_or(BoneError::Singular)?;
        let twist_rate = match twist {
            None => strain.twist_rate,
            Some(twist) => {
                let (low, high) = (index.saturating_sub(1), (index + 1).min(count - 1));
                let span = after - before;
                if span > 0.0 {
                    (twist[high] - twist[low]) / span
                } else {
                    0.0
                }
            }
        };
        let turn = strain.curvature + geometry.axis * twist_rate;
        rotation += turn * weight;
        displacement +=
            (turn.cross(&(target - centre)) + geometry.axis * strain.axial + strain.shear_rate)
                * weight;
    }
    Ok(Deflection {
        rotation,
        twist: rotation.dot(&geometry.axis),
        displacement,
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::section::{Member, Wall};
    use super::*;
    use crate::geometry::mesh::TriangleMesh;

    /// A closed round cylinder of radius `r` along z from 0 to `length`,
    /// its axis at (`x`, 0), 720 sides.
    pub(in crate::bone) fn cylinder(
        r: f64,
        length: f64,
        x: f64,
    ) -> Result<TriangleMesh, BoneError> {
        let mut vertices = vec![Vector3::new(x, 0.0, 0.0), Vector3::new(x, 0.0, length)];
        let sides = 720_u32;
        for k in 0..sides {
            let angle = std::f64::consts::TAU * f64::from(k) / f64::from(sides);
            let (s, c) = angle.sin_cos();
            vertices.push(Vector3::new(x + r * c, r * s, 0.0));
            vertices.push(Vector3::new(x + r * c, r * s, length));
        }
        let mut triangles = Vec::new();
        for k in 0..sides {
            let (b0, t0) = (2 + 2 * k, 3 + 2 * k);
            let (b1, t1) = (2 + 2 * ((k + 1) % sides), 3 + 2 * ((k + 1) % sides));
            triangles.extend([[0, b1, b0], [1, t0, t1], [b0, b1, t1], [b0, t1, t0]]);
        }
        TriangleMesh::new(vertices, triangles).map_err(|_| BoneError::OpenSurface)
    }

    fn tube(r: f64, length: f64, wall: f64) -> Result<SegmentGeometry, BoneError> {
        let mesh = cylinder(r, length, 0.0)?;
        let wall = Wall::uniform(wall, wall);
        // Stations from 0 to 100 %, so the integral covers the whole tube.
        let fractions: Vec<f64> = (0..=200)
            .map(|k| f64::from(k) / 200.0 * 0.999_999 + 5e-7)
            .collect();
        SegmentGeometry::new(&[Member { mesh, wall }], &Vector3::z(), &fractions)
    }

    fn settings(torsion: Torsion) -> BeamSettings {
        BeamSettings {
            material: CorticalBone::central(),
            torsion,
        }
    }

    /// Section loads of a cantilever clamped at z = 0 with a force `force`
    /// at the tip (0, 0, length) and a torque `torque` about the axis there.
    fn cantilever(
        geometry: &SegmentGeometry,
        force: &Vector3<f64>,
        torque: f64,
        settings: &BeamSettings,
    ) -> Result<Vec<StationStrain>, BoneError> {
        let tip = Vector3::new(0.0, 0.0, geometry.length);
        geometry
            .stations
            .iter()
            .map(|station| {
                let c = reference_point(station).ok_or(BoneError::Singular)?;
                let load = SectionLoad {
                    force: -force,
                    moment: -((tip - c).cross(force) + Vector3::z() * torque),
                };
                station_strain(geometry, station, &load, settings)
            })
            .collect()
    }

    #[test]
    fn a_cantilever_tube_bends_as_the_textbook_says() -> Result<(), BoneError> {
        // Tip deflection P L³ / (3 E I), tip rotation P L² / (2 E I), root
        // strain P L r / (E I), compression on the side the tip is pushed to.
        let (r, length, t) = (0.01, 0.3, 0.003);
        let geometry = tube(r, length, t)?;
        let settings = settings(Torsion::Polar);
        let p = 20.0;
        let force = Vector3::new(p, 0.0, 0.0);
        let strains = cantilever(&geometry, &force, 0.0, &settings)?;
        let pi = std::f64::consts::PI;
        let inner = r - t;
        let i = pi / 4.0 * (r.powi(4) - inner.powi(4));
        let ei = settings.material.longitudinal * i;
        let tip = Vector3::new(0.0, 0.0, length);
        let bent = deflection(&geometry, &strains, &tip)?;
        // Shear deflection P L / (k G A) is added; check bending alone too.
        let area = pi * (r * r - inner * inner);
        let shear = p * length / (TUBE_SHEAR_COEFFICIENT * settings.material.shear * area);
        let expected = p * length.powi(3) / (3.0 * ei) + shear;
        assert!(
            (bent.displacement.x / expected - 1.0).abs() < 2e-3,
            "{} against {}",
            bent.displacement.x,
            expected
        );
        assert!(bent.displacement.y.abs() < 1e-9 * expected);
        assert!((bent.rotation.y / (p * length * length / (2.0 * ei)) - 1.0).abs() < 2e-3);
        let root = strains[0].members[0].ok_or(BoneError::Singular)?;
        let root_strain = p * (length - geometry.stations[0].position) * r / ei;
        assert!((root.compression / -root_strain - 1.0).abs() < 2e-3);
        assert!((root.tension / root_strain - 1.0).abs() < 2e-3);
        // The compressed side faces +x, where the tip is pushed: with a
        // little axial compression added to break the tie, the largest
        // strain in size is there.
        let pushed = cantilever(&geometry, &Vector3::new(p, 0.0, -1.0), 0.0, &settings)?;
        let root = pushed[0].members[0].ok_or(BoneError::Singular)?;
        assert!(root.at.x > 0.9 * r && root.extreme() < 0.0);
        Ok(())
    }

    #[test]
    fn a_tube_in_torsion_twists_as_the_textbook_says() -> Result<(), BoneError> {
        // Twist T L / (G J); polar shear strain T r / (G J); Bredt's
        // thin-tube shear strain T / (2 A_m t G).
        let (r, length, t) = (0.01, 0.3, 0.002);
        let geometry = tube(r, length, t)?;
        let torque = 5.0;
        let pi = std::f64::consts::PI;
        let inner = r - t;
        let j = pi / 2.0 * (r.powi(4) - inner.powi(4));
        for torsion in [Torsion::Polar, Torsion::Bredt] {
            let settings = settings(torsion);
            let g = settings.material.shear;
            let strains = cantilever(&geometry, &Vector3::zeros(), torque, &settings)?;
            let tip = Vector3::new(0.0, 0.0, length);
            let twisted = deflection(&geometry, &strains, &tip)?;
            let middle = strains[100].members[0].ok_or(BoneError::Singular)?;
            let (twist, shear) = match torsion {
                Torsion::Polar => (torque * length / (g * j), torque * r / (g * j)),
                Torsion::Bredt => {
                    let rm = r - 0.5 * t;
                    let bredt = 2.0 * pi * rm.powi(3) * t;
                    (
                        torque * length / (g * bredt),
                        torque / (2.0 * pi * rm * rm * t * g),
                    )
                }
            };
            assert!((twisted.twist / twist - 1.0).abs() < 2e-3, "{torsion:?}");
            assert!((middle.shear / shear - 1.0).abs() < 2e-3, "{torsion:?}");
            // No bending, no axial strain.
            assert!(middle.tension.abs() < 1e-12 && middle.compression.abs() < 1e-12);
            assert!(twisted.displacement.norm() < 1e-12);
        }
        Ok(())
    }

    #[test]
    fn a_given_twist_field_replaces_the_tubes_twist() -> Result<(), BoneError> {
        // A uniform tube under an end torque: the twist field T s / (G J)
        // at the stations, given in place of the stations' rates, turns the
        // tip by the field's last value less its first, and moves a point
        // off the axis as the tubes' own twist does.
        let (r, length, t) = (0.01, 0.3, 0.002);
        let geometry = tube(r, length, t)?;
        let settings = settings(Torsion::Polar);
        let strains = cantilever(&geometry, &Vector3::zeros(), 5.0, &settings)?;
        let rate = strains[100].twist_rate;
        let field: Vec<f64> = geometry
            .stations
            .iter()
            .map(|s| rate * s.position)
            .collect();
        let point = Vector3::new(0.05, 0.0, length);
        let own = deflection(&geometry, &strains, &point)?;
        let given = deflection_with_twist(&geometry, &strains, &point, Some(&field))?;
        let span = field[field.len() - 1] - field[0];
        assert!((given.twist - span).abs() < 1e-12 * span.abs());
        assert!((given.twist / own.twist - 1.0).abs() < 1e-9);
        assert!((given.displacement - own.displacement).norm() < 1e-9 * own.displacement.norm());
        // Twice the field, twice the twist.
        let doubled: Vec<f64> = field.iter().map(|f| 2.0 * f).collect();
        let twice = deflection_with_twist(&geometry, &strains, &point, Some(&doubled))?;
        assert!((twice.twist / given.twist - 2.0).abs() < 1e-12);
        Ok(())
    }

    #[test]
    fn an_axial_pull_stretches_evenly() -> Result<(), BoneError> {
        let (r, length, t) = (0.01, 0.3, 0.003);
        let geometry = tube(r, length, t)?;
        let settings = settings(Torsion::Polar);
        let force = Vector3::new(0.0, 0.0, 1000.0);
        let strains = cantilever(&geometry, &force, 0.0, &settings)?;
        let pi = std::f64::consts::PI;
        let area = pi * (r * r - (r - t) * (r - t));
        let strain = 1000.0 / (settings.material.longitudinal * area);
        let middle = strains[100].members[0].ok_or(BoneError::Singular)?;
        assert!((middle.tension / strain - 1.0).abs() < 1e-3);
        assert!((middle.compression / strain - 1.0).abs() < 1e-3);
        let stretched = deflection(&geometry, &strains, &Vector3::new(0.0, 0.0, length))?;
        assert!((stretched.displacement.z / (strain * length) - 1.0).abs() < 2e-3);
        Ok(())
    }
}
