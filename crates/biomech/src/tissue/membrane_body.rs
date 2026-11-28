//! Membranes carried on nodes of their own, sliding on or bonded to the
//! bodies they lie on (tissue round 18).
//!
//! The deep fascia, the intermuscular septa and the bicipital aponeurosis
//! are sheets under a millimetre thick (R14g, section 1). Until this round
//! the only membranes were sheets embedded in one body's cubes
//! ([`super::embedded_sheet`]): a sheet embedded that way moves with the
//! body, so it is bonded to it, and it cannot pass from one body to the
//! next. Here a membrane is a body of its own:
//!
//! - **Its nodes are its own unknowns.** A [`TissueBody`] whose solid has
//!   nodes and no bricks ([`body`]), added to the group of the bodies it
//!   lies on ([`super::coupled::CoupledTissue::add_membrane`]). Some of its
//!   nodes may be bound to bones (its [`Attachment`]s), as the fascia is
//!   fixed at the epicondyles and along the septa's ridges.
//! - **Its energy** is the incompressible sheet of
//!   [`super::embedded_sheet`] (neo-Hookean matrix and tension-only fibre
//!   families, R14g section 3.1 without the toe), each triangle's corner a
//!   node with weight one ([`free_sheet`]). A triangle may be built
//!   stretched along one direction in its plane ([`FreeTriangle::prestretch`]):
//!   its reference shape is then the built one shortened by `1/λ₀` along
//!   that direction, which carries a resting tension, as the deep fascia
//!   holds the compartment's resting pressure (R14g 2.4, R14g2 2.2–2.3).
//! - **Its coupling** to each body it lies on is a permanent interface of
//!   round P10 ([`super::interface::SharedInterface`]): each membrane node
//!   against the body's closed surface, held against the plane through its
//!   closest point and paired again at the start of each solve. With
//!   [`InterfaceLaw::Sliding`] and [`super::interface::Tangential::Free`]
//!   the membrane cannot leave the body's surface but slides on it without
//!   friction (R13c section 7: muscles slide on the deep face of the
//!   fascia); with [`InterfaceLaw::Bonded`] the node is held to the
//!   material place it lay over (the lacertus's origin on the biceps
//!   tendon). A node is paired with the body it was placed on, so its rest
//!   gap is about zero: P10's failure on the atlas came from rest gaps
//!   between two closed surfaces, which a membrane laid on a surface does
//!   not have (P10, section 5).
//!
//! A membrane node that lies on no body (a span bridging two bellies) is
//! held by the sheet alone. Without tension a straight span has no
//! stiffness across itself, so such spans need a resting tension
//! (prestretch) to be determinate.

use nalgebra::Vector3;

use super::attached::Attachment;
use super::coupled::TissueBody;
use super::embedded_sheet::{EmbeddedSheet, EmbeddedSheetLaw, Family, SheetTriangle};
use super::interface::SharedInterface;
use super::solid::{Solid, SolidError};

/// One triangle of a membrane on nodes of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeTriangle {
    /// The membrane's nodes at its corners, by the right-hand rule outward.
    pub nodes: [usize; 3],
    /// The direction the families' angles are measured from (projected onto
    /// the triangle's plane).
    pub fibre: Vector3<f64>,
    /// The fibre families: angle to `fibre` and share of the fibre modulus.
    pub families: [Family; 2],
    /// A direction in the triangle's plane (projected onto it) and the
    /// stretch `λ₀ ≥ 1` the triangle is built with along it: its reference
    /// shape is the built shape shortened by `1/λ₀` along that direction
    /// about its centre. `None` builds it unstretched.
    pub prestretch: Option<(Vector3<f64>, f64)>,
}

/// The sheet of `triangles` on a membrane whose nodes are built at
/// `built`, with law `law` ([`super::embedded_sheet`]): each corner is a
/// node of the membrane with weight one. Degenerate triangles, and
/// triangles whose fibre direction is square to their plane, are left out;
/// the second number returned counts them.
pub fn free_sheet(
    built: &[Vector3<f64>],
    triangles: &[FreeTriangle],
    law: EmbeddedSheetLaw,
) -> (EmbeddedSheet, usize) {
    let mut kept = Vec::with_capacity(triangles.len());
    let mut dropped = 0;
    for triangle in triangles {
        match free_triangle(built, triangle) {
            Some(made) => kept.push(made),
            None => dropped += 1,
        }
    }
    (
        EmbeddedSheet {
            law,
            triangles: kept,
        },
        dropped,
    )
}

/// One triangle of [`free_sheet`]; `None` when it is degenerate, names a
/// node that is not there, or its fibre is square to its plane.
pub fn free_triangle(built: &[Vector3<f64>], triangle: &FreeTriangle) -> Option<SheetTriangle> {
    let corners = [
        *built.get(triangle.nodes[0])?,
        *built.get(triangle.nodes[1])?,
        *built.get(triangle.nodes[2])?,
    ];
    let reference = match triangle.prestretch {
        Some((direction, stretch)) if stretch.is_finite() && stretch > 0.0 => {
            let normal = (corners[1] - corners[0])
                .cross(&(corners[2] - corners[0]))
                .try_normalize(1e-30)?;
            let along = (direction - normal * normal.dot(&direction)).try_normalize(1e-12)?;
            let centre = (corners[0] + corners[1] + corners[2]) / 3.0;
            corners.map(|corner| {
                let offset = corner - centre;
                let part = along.dot(&offset);
                centre + offset - along * (part * (1.0 - 1.0 / stretch))
            })
        }
        _ => corners,
    };
    let nodes = triangle.nodes.map(|node| [node; 8]);
    let mut weights = [[0.0; 8]; 3];
    for corner in &mut weights {
        corner[0] = 1.0;
    }
    SheetTriangle::new(
        reference,
        nodes,
        weights,
        &triangle.fibre,
        triangle.families,
    )
}

/// Each node's share of the membrane's reference area: a third of the area
/// of each triangle it is a corner of, in square metres.
pub fn node_areas(built: &[Vector3<f64>], triangles: &[[usize; 3]]) -> Vec<f64> {
    let mut areas = vec![0.0; built.len()];
    for corners in triangles {
        let [Some(a), Some(b), Some(c)] = corners.map(|node| built.get(node)) else {
            continue;
        };
        let area = 0.5 * (b - a).cross(&(c - a)).norm();
        for &node in corners {
            areas[node] += area / 3.0;
        }
    }
    areas
}

/// A membrane as a body: `start` nodes and no bricks, bound by
/// `attachments`. It has no surface of its own; it takes part in contact
/// only through its interfaces ([`super::coupled::CoupledTissue::add_slide`]).
pub fn body(
    start: Vec<Vector3<f64>>,
    attachments: Vec<Attachment>,
) -> Result<TissueBody, SolidError> {
    let solid = Solid::new(start.clone(), Vec::new(), Vec::new())?;
    Ok(TissueBody {
        solid,
        attachments,
        touch: None,
        start,
    })
}

/// The interface of one membrane with one body it lies on
/// ([`super::coupled::CoupledTissue::add_slide`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Slide {
    /// The membrane, by its index among the bodies.
    pub membrane: usize,
    /// The body it lies on.
    pub onto: usize,
    /// The interface, numbered for the group that holds both.
    pub interface: SharedInterface,
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::tissue::embedded_sheet::ALONG;
    use crate::tissue::solid::Curvature;
    use crate::tissue::system::EnergyTerm;

    fn law() -> EmbeddedSheetLaw {
        EmbeddedSheetLaw {
            thickness: 6e-4,
            matrix_c1: 3e5,
            fibre_modulus: 8e7,
        }
    }

    /// A square of side 10 mm in the x–y plane, as two triangles.
    fn square() -> (Vec<Vector3<f64>>, Vec<[usize; 3]>) {
        let side = 0.01;
        (
            vec![
                Vector3::new(0.0, 0.0, 0.0),
                Vector3::new(side, 0.0, 0.0),
                Vector3::new(side, side, 0.0),
                Vector3::new(0.0, side, 0.0),
            ],
            vec![[0, 1, 2], [0, 2, 3]],
        )
    }

    fn triangles(
        corners: &[[usize; 3]],
        prestretch: Option<(Vector3<f64>, f64)>,
    ) -> Vec<FreeTriangle> {
        corners
            .iter()
            .map(|&nodes| FreeTriangle {
                nodes,
                fibre: Vector3::x(),
                families: ALONG,
                prestretch,
            })
            .collect()
    }

    #[test]
    fn an_unstretched_membrane_stores_nothing_as_built() {
        let (built, corners) = square();
        let (sheet, dropped) = free_sheet(&built, &triangles(&corners, None), law());
        assert_eq!(dropped, 0);
        assert!((sheet.area() - 1e-4).abs() < 1e-12);
        let mut gradient = vec![Vector3::zeros(); 4];
        let energy = sheet
            .term(0)
            .accumulate(&built, &mut gradient, None, Curvature::Exact)
            .unwrap_or_else(|_| unreachable!());
        assert!(energy.abs() < 1e-15);
        assert!(gradient.iter().all(|g| g.norm() < 1e-12));
        let areas = node_areas(&built, &corners);
        assert!((areas.iter().sum::<f64>() - 1e-4).abs() < 1e-15);
    }

    #[test]
    fn a_prestretch_along_the_fibres_pulls_the_edges_with_the_laws_tension() {
        // Built stretched by λ₀ = 1.01 along x, the fibres along x: the
        // force on the edge x = side, per unit length of it, is the
        // tension of a sheet stretched 1 % along x and held at its width
        // (λ₂ = 1): by the law, T₁ = ∂W/∂λ₁ with W = t₀ [C₁ (λ₁² + 1 +
        // λ₁⁻² − 3) + ½ E_f (λ₁ − 1)²] per unit reference area, carried to
        // the built edge (whose length is the reference one).
        let (built, corners) = square();
        let stretch: f64 = 1.01;
        let (sheet, _) = free_sheet(
            &built,
            &triangles(&corners, Some((Vector3::x(), stretch))),
            law(),
        );
        let mut gradient = vec![Vector3::zeros(); 4];
        sheet
            .term(0)
            .accumulate(&built, &mut gradient, None, Curvature::Exact)
            .unwrap_or_else(|_| unreachable!());
        let pull = -(gradient[1].x + gradient[2].x);
        let law = law();
        let tension = law.thickness
            * (law.matrix_c1 * (2.0 * stretch - 2.0 / stretch.powi(3))
                + law.fibre_modulus * (stretch - 1.0));
        // The reference square is 0.01 / 1.01 long and 0.01 wide: the
        // energy is per reference area, so the edge force is T₁ times the
        // reference width.
        let expected = -tension * 0.01;
        assert!(
            (pull / expected - 1.0).abs() < 1e-9,
            "{pull} against {expected}"
        );
        // The net force on the sheet is zero.
        let net: Vector3<f64> = gradient.iter().sum();
        assert!(net.norm() < 1e-12);
    }

    #[test]
    fn a_membrane_body_has_its_nodes_and_no_bricks() {
        let (built, _) = square();
        let made = body(built.clone(), Vec::new()).unwrap_or_else(|_| unreachable!());
        assert_eq!(made.solid.node_count(), 4);
        assert!(made.solid.elements().is_empty());
        assert!(made.touch.is_none());
        assert_eq!(made.start, built);
    }
}
