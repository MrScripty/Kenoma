//! The skin sleeve's membranous layer read against the surfaces it slides
//! on (soft-tissue rounds ST8 and ST9), shared by the sleeve's measurements
//! (`tissue_soft.rs`) and the staged curl (`tissue_lift.rs`).

use std::error::Error;
use std::time::Instant;

use biomech_arm::tissue_soft::SleeveFacts;
use nalgebra::Vector3;

/// The layers' crossing a reading may show before it is a fault, metres
/// (soft-tissue round ST7's `LAYERS_CROSSED`, judged: a tenth of a
/// millimetre).
pub const LAYERS_CROSSED: f64 = 0.1e-3;

/// The membranous layer's state ([`membranous_health`]), metres.
#[derive(Clone, Copy, Debug, Default)]
pub struct Membranous {
    /// The tie's held planes' drift from the true closest point, and the
    /// points it left unpaired.
    pub drift: f64,
    pub unpaired: usize,
    /// How deep the superficial fat's bottom nodes lie under the deep fat's
    /// top (`one`) and the deep fat's top nodes over the superficial fat's
    /// bottom (`other`): the crossing each way, zero where none.
    pub one: f64,
    pub other: f64,
    /// The same beyond each node's own faceting (soft-tissue round ST9): the
    /// crossing less how far the node stands out of its neighbours on its
    /// own face in the crossing's direction ([`faceting`]), the most a face
    /// whose nodes lie on the other one can pass it by.
    pub one_beyond: f64,
    pub other_beyond: f64,
    /// The largest slip across the layer.
    pub slip: f64,
}

/// How far each node of the ring mesh `faces` on the nodes `offset + v`
/// of `x` stands out of the mean of its neighbours along its normal,
/// outward positive (convex), metres: a faceted face whose nodes lie on
/// another face passes that face's node by up to this (ST9).
pub fn faceting(x: &[Vector3<f64>], offset: usize, faces: &[[usize; 3]], count: usize) -> Vec<f64> {
    let mut normals = vec![Vector3::zeros(); count];
    let mut neighbours = vec![Vec::new(); count];
    for t in faces {
        let [a, b, c] = t.map(|v| x[offset + v]);
        let n = (b - a).cross(&(c - a));
        for (i, &v) in t.iter().enumerate() {
            normals[v] += n;
            for &u in t.iter().skip(i + 1).chain(t.iter().take(i)) {
                if !neighbours[v].contains(&u) {
                    neighbours[v].push(u);
                }
            }
        }
    }
    (0..count)
        .map(|v| {
            let around = &neighbours[v];
            let Some(normal) = normals[v].try_normalize(1e-18) else {
                return 0.0;
            };
            if around.is_empty() {
                return 0.0;
            }
            let mean =
                around.iter().map(|&u| x[offset + u]).sum::<Vector3<f64>>() / around.len() as f64;
            (x[offset + v] - mean).dot(&normal)
        })
        .collect()
}

/// The sleeve's membranous layer against the surfaces it slides on in the
/// present shape (soft-tissue round ST8; ST7's fault 1 was the held planes'
/// drift under slide): the tie as the solver holds it (its held planes'
/// drift from the true closest point, the points left unpaired), the
/// superficial fat's bottom against the deep fat's top and the deep fat's
/// top against the superficial fat's bottom (monitors, never in the energy,
/// both ways whichever side is tied: ST9), raw and beyond each node's own
/// faceting, and the largest slip across the layer.
pub fn membranous_health(
    tissue: &biomech::tissue::coupled::CoupledTissue,
    facts: &SleeveFacts,
) -> Result<Membranous, Box<dyn Error>> {
    use biomech::tissue::contact::ContactPoint;
    use biomech::tissue::interface::{
        InterfaceLaw, InterfacePatch, InterfaceSettings, SharedInterface,
    };
    use biomech::tissue::mesh_contact::SamplePoint;
    let forward = tissue
        .slide_health()?
        .into_iter()
        .find(|(membrane, onto, _)| *membrane == facts.body && *onto == facts.body)
        .map(|(_, _, health)| health)
        .ok_or("no membranous layer in the sleeve")?;
    // The first of the sleeve's slides on itself is the membranous layer's
    // tie (a searched pairing's guard comes after it).
    let slip = tissue
        .slide_tractions()?
        .into_iter()
        .find(|(membrane, onto, _)| *membrane == facts.body && *onto == facts.body)
        .map_or(0.0, |(_, _, tractions)| {
            tractions
                .into_iter()
                .map(|t| t.slip.norm())
                .fold(0.0, f64::max)
        });
    let (x, offset) = tissue
        .group_positions(facts.body)
        .ok_or("no group for the sleeve")?;
    let count = facts.rings * facts.ring_nodes;
    let node = |v: usize| ContactPoint {
        nodes: [offset + v; 8],
        weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        area: 0.0,
    };
    // Each face's nodes against the other face, read the same way whatever
    // the pairing (ST9: either side may be the tied one): the superficial
    // fat's bottom (face 2) against the deep fat's top (face 1, outward),
    // and the deep fat's top against the superficial fat's bottom turned
    // toward it. Below the face is through it. A node's own allowance is
    // how far it stands out of its neighbours toward the other face:
    // concave for the superficial fat's bottom, convex for the deep fat's
    // top.
    let through = |nodes_face: usize, patch_face: usize, turned: bool| {
        let samples: Vec<SamplePoint> = (0..count)
            .map(|v| SamplePoint {
                nodes: vec![(offset + nodes_face * count + v, 1.0)],
                area: 1.0,
            })
            .collect();
        let patch = InterfacePatch {
            vertices: (0..4 * count).map(node).collect(),
            triangles: facts
                .faces
                .iter()
                .map(|t| {
                    let t = if turned { [t[0], t[2], t[1]] } else { *t };
                    t.map(|v| u32::try_from(patch_face * count + v).unwrap_or(u32::MAX))
                })
                .collect(),
            closed: false,
        };
        let mut monitor = SharedInterface::pair(
            &samples,
            patch,
            x,
            InterfaceSettings {
                law: InterfaceLaw::Touching,
                stiffness: 1.0,
                reach: f64::INFINITY,
            },
        )?;
        for point in &mut monitor.points {
            point.rest_gap = 0.0;
        }
        let own = faceting(x, offset + nodes_face * count, &facts.faces, count);
        let sign = if turned { 1.0 } else { -1.0 };
        let (mut raw, mut beyond) = (0.0_f64, 0.0_f64);
        for (traction, point) in monitor.tractions(x)?.iter().zip(&monitor.points) {
            let crossing = (-traction.gap).max(0.0);
            let v = point.nodes[0].0 - offset - nodes_face * count;
            let allowance = (sign * own[v]).max(0.0);
            raw = raw.max(crossing);
            beyond = beyond.max(crossing - allowance);
        }
        Ok::<(f64, f64), Box<dyn Error>>((raw, beyond))
    };
    let (one, one_beyond) = through(2, 1, false)?;
    let (other, other_beyond) = through(1, 2, true)?;
    Ok(Membranous {
        drift: forward.drift,
        unpaired: forward.unpaired,
        one,
        other,
        one_beyond,
        other_beyond,
        slip,
    })
}

/// [`membranous_health`] as one line of a measurement.
pub fn membranous_line(
    tissue: &biomech::tissue::coupled::CoupledTissue,
    facts: &SleeveFacts,
) -> String {
    let started = Instant::now();
    match membranous_health(tissue, facts) {
        Ok(h) => format!(
            "membranous layer: largest slip {:.2} mm; held planes' drift {:.3} mm, {} unpaired; \
             crossed {:.3} mm (superficial through deep) and {:.3} mm (deep through superficial); beyond each \
             node's own faceting {:.3} and {:.3} mm{} (read in {:.1} s)",
            h.slip * 1e3,
            h.drift * 1e3,
            h.unpaired,
            h.one * 1e3,
            h.other * 1e3,
            h.one_beyond.max(0.0) * 1e3,
            h.other_beyond.max(0.0) * 1e3,
            if h.one.max(h.other) > LAYERS_CROSSED || h.unpaired > 0 {
                " — FAULT"
            } else {
                ""
            },
            started.elapsed().as_secs_f64()
        ),
        Err(error) => format!("membranous layer: not read ({error})"),
    }
}
