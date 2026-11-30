//! The bed a nerve lies in: a distributed grip along the line (nerves
//! round 2, report R23a section 3).
//!
//! A nerve does not slide through frictionless rings. Loose tissue round it
//! (the paraneurium, also called the mesoneurium) and its branches hold it,
//! so that a nerve pulled at one joint slides less the further it is from
//! that joint, and its strain gathers near the joint (`foran2018`,
//! `kleinrensink1995`). R23a models that hold as a **bed shear** acting on
//! every millimetre of nerve:
//!
//! - elastic, with stiffness *f*/δ per unit length, while the nerve has
//!   slipped less than δ against its bed since it last slid;
//! - sliding at the limit *f* (N per metre of nerve) beyond that.
//!
//! The slip is remembered, so the state depends on the path, and a motion is
//! solved in small steps from the reference pose (an elastic-plastic bed,
//! backward Euler with a return to the limit at each step). *f* = 0 is round
//! 1's frictionless line.
//!
//! **Discretisation.** Each line is cut into elements of at most
//! [`MAX_ELEMENT`] between its stations, so that every station is a node.
//! The bed between two stations stretches evenly (the station's arc along
//! the bed is exact; between stations the bed point at a reference arc is
//! placed in proportion). The unknown at each node is the **excursion** ξ:
//! how far the nerve material that lay there in the reference pose now lies
//! beyond that bed point, distal positive (round 1's excursion). An
//! element's material length is its bed length plus the difference of its
//! nodes' excursions; its strain from slack follows, and its tension from
//! R18a's law. Each node balances the tensions either side against the bed's
//! shear over the length of nerve it carries.
//!
//! **Branches.** The lines form trees: the radial nerve's division is one
//! node shared by the trunk's end and both branches' starts, where the
//! trunk's pull balances the branches'. A passenger branch (the anterior
//! interosseous nerve) starts at a node whose excursion is its parent's at
//! the fork: it slides with the median nerve and does not hold it back, so
//! it is solved after its parent.
//!
//! **The solve.** Newton's method on the node excursions; the tangent
//! matrix is tree-shaped, so it is eliminated from the leaves inwards without
//! fill (Thomas's algorithm on a tree), in time proportional to the nodes.
//!
//! **The bed's ground** (nerves round 3). The shear acts on the nerve's slip
//! against its bed's ground. By default the ground is the bed point itself,
//! carried by the bone stations either side; where the tissue round the nerve
//! moves along the line against those stations, [`Layout::solve`] takes that
//! motion as a **ground offset** per node (how far, along the bed, the tissue
//! that lay at the node in the reference pose has moved beyond the bed
//! point), and the shear acts on the excursion less the offset. The nerve's
//! length is still set by its bed's stations: the ground only changes what
//! the bed drags the nerve by. One-way: the tissue is not pushed back.
//!
//! **Waviness** (neurovascular round 4, staged, judged; off unless asked
//! for). A nerve shorter than its course is not straight: it lies in gentle
//! curves that straighten before it stretches (`patel1998`: tortuous in
//! extension; `novak2012`: a slack region above the epicondyle taken up in
//! flexion). [`Layout::slacken`] lengthens the slack length of the
//! material between two reference arcs by a share of its course: it carries
//! no tension until that share is taken up. No source sizes it per
//! millimetre (R42a 6.1 item 2), so nothing in the atlas's lines uses it;
//! a printed sensitivity does.
//!
//! **Opened beds and cut ends** (nerves round 3). A specimen dissected along
//! a stretch of nerve has no bed there: [`Layout::open`] takes the grip off
//! the nerve between two reference arcs. A specimen's nerve cut where the
//! specimen was cut starts free ([`Start::Free`]): no tie holds it, so its
//! tension is nil at its end.

use super::NerveLaw;

/// The longest element, metres (R23a's 1-D model uses 1 mm).
pub const MAX_ELEMENT: f64 = 1e-3;

/// Stiffness of a slack element in the solve, Pa per unit strain: keeps the
/// tangent regular when a stretch of nerve is slack and its bed slides. It is
/// under 1e-4 of the toe's tangent at the in situ strain (R23a's `TINY`),
/// and the reported stress of a slack element is zero, as the law has it.
const SLACK_STIFFNESS: f64 = 1e3;

/// Newton's convergence: the largest change of a node's excursion, metres.
const TOLERANCE: f64 = 1e-12;
const MAX_ITERATIONS: usize = 100;
/// The largest Newton step, metres: steps beyond it are scaled down, so that
/// an iterate cannot leap across the slack and linear parts of the law.
const MAX_NEWTON_STEP: f64 = 5e-3;

/// The bed's grip: the limit of its shear per unit length of nerve, and the
/// slip at which that limit is reached.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bed {
    /// The limit *f* of the bed's shear, N per metre of nerve.
    pub resistance: f64,
    /// The slip δ against the bed at which the shear reaches the limit, m.
    pub slip_to_limit: f64,
}

impl Bed {
    /// Round 1's frictionless rings.
    pub const FRICTIONLESS: Self = Self {
        resistance: 0.0,
        slip_to_limit: 1.0,
    };

    /// A bed with limit `resistance` (N/m, not negative) reached at
    /// `slip_to_limit` (m, positive).
    pub fn new(resistance: f64, slip_to_limit: f64) -> Result<Self, String> {
        if !(resistance >= 0.0 && resistance.is_finite()) {
            return Err(format!(
                "the bed's resistance must be finite and not negative, not {resistance}"
            ));
        }
        if !(slip_to_limit > 0.0 && slip_to_limit.is_finite()) {
            return Err(format!(
                "the bed's slip to its limit must be positive, not {slip_to_limit}"
            ));
        }
        Ok(Self {
            resistance,
            slip_to_limit,
        })
    }

    /// The shear per unit length (N/m) and its tangent (N/m per m) for a
    /// slip `slip` beyond the remembered plastic slip.
    fn shear(&self, slip: f64) -> (f64, f64) {
        if self.resistance <= 0.0 {
            return (0.0, 0.0);
        }
        let stiffness = self.resistance / self.slip_to_limit;
        let trial = stiffness * slip;
        if trial.abs() <= self.resistance {
            (trial, stiffness)
        } else {
            (self.resistance.copysign(trial), 0.0)
        }
    }
}

/// One node of a line's bed in a pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedPoint {
    /// Arc along the line's bed in the reference pose, metres.
    pub reference_arc: f64,
    /// Arc of the same bed point now, metres.
    pub arc: f64,
    /// The nerve's excursion there, metres, distal positive.
    pub excursion: f64,
}

impl BedPoint {
    /// Where the nerve material that lay at this bed point in the reference
    /// pose lies now, as an arc along the bed.
    fn material(&self) -> f64 {
        self.arc + self.excursion
    }
}

/// The two neighbouring points of a profile either side of `reference_arc`
/// and the fraction of the way between them; none outside the profile.
fn bracket(profile: &[BedPoint], reference_arc: f64) -> Option<(BedPoint, BedPoint, f64)> {
    let (first, last) = (profile.first()?, profile.last()?);
    let tolerance = 1e-12;
    if reference_arc < first.reference_arc - tolerance
        || reference_arc > last.reference_arc + tolerance
    {
        return None;
    }
    if profile.len() < 2 {
        return Some((*first, *first, 0.0));
    }
    let i = profile
        .partition_point(|p| p.reference_arc <= reference_arc)
        .clamp(1, profile.len() - 1);
    let (a, b) = (profile[i - 1], profile[i]);
    let span = b.reference_arc - a.reference_arc;
    let t = if span > 0.0 {
        (reference_arc - a.reference_arc) / span
    } else {
        0.0
    };
    Some((a, b, t))
}

/// The excursion (m) at reference arc `reference_arc` along a profile,
/// interpolated between its nodes; none outside it.
pub fn excursion_at(profile: &[BedPoint], reference_arc: f64) -> Option<f64> {
    let (a, b, t) = bracket(profile, reference_arc)?;
    Some(a.excursion + t * (b.excursion - a.excursion))
}

/// The strain from slack of the nerve material that lay between reference
/// arcs `from` and `to` in the reference pose, given the line's in situ
/// stretch (1 + the in situ strain).
pub fn strain_between(profile: &[BedPoint], from: f64, to: f64, in_situ: f64) -> Option<f64> {
    let at = |s: f64| -> Option<f64> {
        let (a, b, t) = bracket(profile, s)?;
        Some(a.material() + t * (b.material() - a.material()))
    };
    let length = to - from;
    if length.abs() <= 0.0 {
        return None;
    }
    Some(in_situ * (at(to)? - at(from)?) / length - 1.0)
}

// ------------------------------------------------------------------ the layout

/// How a node is held.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    /// Free: its excursion is solved for.
    Free,
    /// Tied to its bed point: no excursion.
    Tie,
    /// Follows the excursion of another node, solved before it (a
    /// passenger's start).
    Follows(usize),
}

#[derive(Clone, Debug)]
struct Element {
    /// Proximal and distal node.
    from: usize,
    to: usize,
    /// Reference length, metres.
    length: f64,
    /// The nerve's cross-section here, m².
    area: f64,
    /// Its slack length over the slack length the in situ strain gives: one
    /// for a straight nerve, more where it is wavy ([`Layout::slacken`]).
    slack: f64,
    chain: usize,
    span: usize,
}

/// One line's nodes and elements.
#[derive(Clone, Debug)]
struct Chain {
    /// Global node indices, proximal to distal.
    nodes: Vec<usize>,
    /// For each station, its position in `nodes`.
    stations: Vec<usize>,
    /// Elements per span between stations, and the first element's index.
    spans: Vec<(usize, usize)>,
    /// Station arcs in the reference pose, metres.
    reference_arcs: Vec<f64>,
    /// Whether the bed grips this line (it has a cross-section).
    gripped: bool,
    phase: usize,
}

/// The order in which a phase's free nodes are eliminated (leaves first),
/// each with the neighbour it is eliminated into and the element joining
/// them.
#[derive(Clone, Debug, Default)]
struct Phase {
    order: Vec<usize>,
    parent: Vec<Option<(usize, usize)>>,
}

/// How a line's start is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// Tied to its bed (a spinal root).
    Tie,
    /// At station `station` of an earlier chain, following its excursion
    /// without holding it back.
    Follows { chain: usize, station: usize },
    /// At the last node of an earlier chain, sharing it (a division).
    Shares { chain: usize },
    /// Free: the nerve ends here untied, as where a specimen was cut.
    Free,
}

/// Where a node lies on the lines: its chain, the span between stations and
/// the fraction of the way along that span.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodePlace {
    pub chain: usize,
    pub span: usize,
    pub fraction: f64,
}

/// The nodes and elements of every line, and their elimination order.
#[derive(Clone, Debug, Default)]
pub struct Layout {
    hold: Vec<Hold>,
    /// Length of nerve each node carries (half of each element at it), m.
    width: Vec<f64>,
    /// The share (0 to 1) of the length each node carries that the bed
    /// grips: 1 along a gripped line, 0 along a line the bed does not grip
    /// and where the bed is opened ([`Layout::open`]).
    grip: Vec<f64>,
    elements: Vec<Element>,
    chains: Vec<Chain>,
    phases: Vec<Phase>,
}

/// The remembered state of the nerve in its bed: every node's excursion and
/// its plastic slip (the slip at which its bed shear is zero).
#[derive(Clone, Debug, PartialEq)]
pub struct Memory {
    excursion: Vec<f64>,
    slip: Vec<f64>,
}

impl Layout {
    /// Adds a line with station arcs `reference_arcs` (metres, from its
    /// start, increasing) in the reference pose. `area` (m²) is its
    /// cross-section, or none (then the bed does not grip it and the area
    /// only scales its stiffness); `tied_end` says whether its end is tied
    /// (otherwise a later line must share it). Returns the chain's index.
    pub fn add_chain(
        &mut self,
        reference_arcs: &[f64],
        area: Option<f64>,
        start: Start,
        tied_end: bool,
    ) -> Result<usize, String> {
        if reference_arcs.len() < 2 {
            return Err("a line needs at least two stations".into());
        }
        let (first, phase) = match start {
            Start::Tie => (self.node(Hold::Tie, area.is_some()), 0),
            Start::Free => (self.node(Hold::Free, area.is_some()), 0),
            Start::Follows { chain, station } => {
                let parent = self.chains.get(chain).ok_or("no such parent chain")?;
                let k = *parent
                    .stations
                    .get(station)
                    .ok_or("no such parent station")?;
                let node = *parent.nodes.get(k).ok_or("no such parent node")?;
                let phase = parent.phase + 1;
                (self.node(Hold::Follows(node), area.is_some()), phase)
            }
            Start::Shares { chain } => {
                let parent = self.chains.get(chain).ok_or("no such trunk chain")?;
                let node = *parent.nodes.last().ok_or("the trunk has no nodes")?;
                if self.hold.get(node) != Some(&Hold::Free) {
                    return Err("a division must share a trunk's free end".into());
                }
                (node, parent.phase)
            }
        };
        let index = self.chains.len();
        let mut nodes = vec![first];
        let mut stations = vec![0];
        let mut spans = Vec::with_capacity(reference_arcs.len() - 1);
        let area_value = area.unwrap_or(1e-6);
        let last_span = reference_arcs.len() - 2;
        for (k, pair) in reference_arcs.windows(2).enumerate() {
            let length = pair[1] - pair[0];
            if length.is_nan() || length <= 1e-6 {
                return Err(format!(
                    "the span after station {k} is {length} m long; stations must lie apart"
                ));
            }
            let count = (length / MAX_ELEMENT).ceil().max(1.0) as usize;
            let element_length = length / count as f64;
            spans.push((self.elements.len(), count));
            for j in 0..count {
                let from = *nodes.last().ok_or("no nodes")?;
                let end = k == last_span && j + 1 == count;
                let hold = if end && tied_end {
                    Hold::Tie
                } else {
                    Hold::Free
                };
                let to = self.node(hold, area.is_some());
                nodes.push(to);
                self.elements.push(Element {
                    from,
                    to,
                    length: element_length,
                    area: area_value,
                    slack: 1.0,
                    chain: index,
                    span: k,
                });
                for n in [from, to] {
                    if let Some(w) = self.width.get_mut(n) {
                        *w += 0.5 * element_length;
                    }
                }
            }
            stations.push(nodes.len() - 1);
        }
        self.chains.push(Chain {
            nodes,
            stations,
            spans,
            reference_arcs: reference_arcs.to_vec(),
            gripped: area.is_some(),
            phase,
        });
        Ok(index)
    }

    fn node(&mut self, hold: Hold, gripped: bool) -> usize {
        self.hold.push(hold);
        self.width.push(0.0);
        self.grip.push(if gripped { 1.0 } else { 0.0 });
        self.hold.len() - 1
    }

    /// The number of nodes.
    pub fn nodes(&self) -> usize {
        self.hold.len()
    }

    /// Where each node lies: on the first chain that holds it (a division's
    /// node on its trunk).
    pub fn places(&self) -> Vec<Option<NodePlace>> {
        let mut places = vec![None; self.hold.len()];
        for (index, chain) in self.chains.iter().enumerate() {
            for (span, &(_, count)) in chain.spans.iter().enumerate() {
                let first = chain.stations[span];
                for j in 0..=count {
                    let node = chain.nodes[first + j];
                    if places[node].is_none() {
                        places[node] = Some(NodePlace {
                            chain: index,
                            span,
                            fraction: j as f64 / count as f64,
                        });
                    }
                }
            }
        }
        places
    }

    /// Whether node `node` is solved for and gripped by the bed (a node the
    /// bed's ground can act on).
    pub fn grips(&self, node: usize) -> bool {
        self.hold.get(node) == Some(&Hold::Free) && self.grip.get(node).is_some_and(|&g| g > 0.0)
    }

    /// Takes the bed's grip off chain `chain` between reference arcs `from`
    /// and `to` (metres from its start): a stretch of nerve dissected out of
    /// its bed. Each node loses the share of the length it carries (half of
    /// each element at it) that lies between the two.
    pub fn open(&mut self, chain: usize, from: f64, to: f64) -> Result<(), String> {
        let c = self.chains.get(chain).ok_or("no such chain")?;
        if !(from.is_finite() && to.is_finite() && from < to) {
            return Err(format!("an opened stretch runs from {from} to {to} m"));
        }
        let mut lost = Vec::new();
        for (k, &(first, count)) in c.spans.iter().enumerate() {
            let (r0, r1) = (c.reference_arcs[k], c.reference_arcs[k + 1]);
            let h = (r1 - r0) / count as f64;
            for j in 0..count {
                let (a, b) = (r0 + j as f64 * h, r0 + (j + 1) as f64 * h);
                let element = &self.elements[first + j];
                // Each half element belongs to the node at its end.
                for (node, low, high) in [
                    (element.from, a, 0.5 * (a + b)),
                    (element.to, 0.5 * (a + b), b),
                ] {
                    let overlap = (high.min(to) - low.max(from)).max(0.0);
                    if overlap > 0.0 {
                        lost.push((node, overlap));
                    }
                }
            }
        }
        for (node, overlap) in lost {
            let width = self.width[node];
            if width > 0.0 {
                self.grip[node] = (self.grip[node] - overlap / width).max(0.0);
            }
        }
        Ok(())
    }

    /// Waviness (staged, the module description): the material of chain
    /// `chain` between reference arcs `from` and `to` (metres from its start)
    /// has a slack length longer by `extra` of its course (0.05: five per
    /// cent), so that it carries no tension until that is taken up. Each
    /// element takes the share of `extra` of its length that lies between
    /// the two.
    pub fn slacken(&mut self, chain: usize, from: f64, to: f64, extra: f64) -> Result<(), String> {
        let c = self.chains.get(chain).ok_or("no such chain")?;
        if !(from.is_finite() && to.is_finite() && from < to) {
            return Err(format!("a wavy stretch runs from {from} to {to} m"));
        }
        if !(extra.is_finite() && extra >= 0.0) {
            return Err(format!(
                "a waviness of {extra} is not a share of the course"
            ));
        }
        let mut grown = Vec::new();
        for (k, &(first, count)) in c.spans.iter().enumerate() {
            let (r0, r1) = (c.reference_arcs[k], c.reference_arcs[k + 1]);
            let h = (r1 - r0) / count as f64;
            for j in 0..count {
                let (a, b) = (r0 + j as f64 * h, r0 + (j + 1) as f64 * h);
                let overlap = (b.min(to) - a.max(from)).max(0.0);
                if overlap > 0.0 {
                    grown.push((first + j, extra * overlap / h));
                }
            }
        }
        for (e, share) in grown {
            self.elements[e].slack *= 1.0 + share;
        }
        Ok(())
    }

    /// The mean slack factor ([`Layout::slacken`]) of chain `chain`'s
    /// material between reference arcs `from` and `to`, weighted by length:
    /// one where it is straight.
    pub fn slack_between(&self, chain: usize, from: f64, to: f64) -> Option<f64> {
        let c = self.chains.get(chain)?;
        let (mut sum, mut length) = (0.0, 0.0);
        for (k, &(first, count)) in c.spans.iter().enumerate() {
            let (r0, r1) = (c.reference_arcs[k], c.reference_arcs[k + 1]);
            let h = (r1 - r0) / count as f64;
            for j in 0..count {
                let (a, b) = (r0 + j as f64 * h, r0 + (j + 1) as f64 * h);
                let overlap = (b.min(to) - a.max(from)).max(0.0);
                sum += overlap * self.elements[first + j].slack;
                length += overlap;
            }
        }
        (length > 0.0).then_some(sum / length)
    }

    /// Fixes the elimination order once every chain is added.
    pub fn finish(&mut self) -> Result<(), String> {
        let phases = self
            .chains
            .iter()
            .map(|c| c.phase)
            .max()
            .map_or(0, |p| p + 1);
        let n = self.hold.len();
        // Neighbours of each free node within its phase.
        let mut neighbours: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
        for (e, element) in self.elements.iter().enumerate() {
            if self.hold[element.from] == Hold::Free && self.hold[element.to] == Hold::Free {
                neighbours[element.from].push((element.to, e));
                neighbours[element.to].push((element.from, e));
            }
        }
        let mut node_phase = vec![usize::MAX; n];
        for chain in &self.chains {
            for &node in &chain.nodes {
                if node_phase[node] == usize::MAX {
                    node_phase[node] = chain.phase;
                }
            }
        }
        self.phases = Vec::with_capacity(phases);
        let mut seen = vec![false; n];
        for p in 0..phases {
            let mut phase = Phase {
                order: Vec::new(),
                parent: vec![None; n],
            };
            for start in 0..n {
                if seen[start] || self.hold[start] != Hold::Free || node_phase[start] != p {
                    continue;
                }
                // Breadth first from `start`: parents before children.
                let mut queue = std::collections::VecDeque::from([start]);
                seen[start] = true;
                let mut component = Vec::new();
                while let Some(i) = queue.pop_front() {
                    component.push(i);
                    for &(j, e) in &neighbours[i] {
                        if seen[j] {
                            if phase.parent[i].map(|(q, _)| q) != Some(j) {
                                return Err("the nerve lines do not form trees".into());
                            }
                            continue;
                        }
                        seen[j] = true;
                        phase.parent[j] = Some((i, e));
                        queue.push_back(j);
                    }
                }
                // Leaves first.
                phase.order.extend(component.into_iter().rev());
            }
            self.phases.push(phase);
        }
        Ok(())
    }

    /// The memory of a nerve at rest in the reference pose.
    pub fn at_rest(&self) -> Memory {
        Memory {
            excursion: vec![0.0; self.hold.len()],
            slip: vec![0.0; self.hold.len()],
        }
    }

    /// The bed length of each element when the chains' stations lie at
    /// `arcs` (one vector per chain, metres).
    fn bed_lengths(&self, arcs: &[Vec<f64>]) -> Result<Vec<f64>, String> {
        self.elements
            .iter()
            .map(|e| {
                let chain = &self.chains[e.chain];
                let a = arcs.get(e.chain).ok_or("too few chains' arcs")?;
                let (_, count) = chain.spans[e.span];
                let span = a.get(e.span + 1).ok_or("too few station arcs")? - a[e.span];
                Ok(span / count as f64)
            })
            .collect()
    }

    /// Solves the nerve's balance in its bed with its stations at `arcs`
    /// (one vector per chain), starting from and updating `memory`; `law`
    /// gives each element's tension.
    /// `ground`, where given, is each node's ground offset (metres along
    /// the bed, distal positive; see the module's "The bed's ground"); none
    /// is the bone-carried bed.
    pub fn solve(
        &self,
        law: &NerveLaw,
        bed: &Bed,
        arcs: &[Vec<f64>],
        ground: Option<&[f64]>,
        memory: &mut Memory,
    ) -> Result<(), String> {
        if let Some(g) = ground {
            if g.len() != self.hold.len() {
                return Err(format!(
                    "{} ground offsets for {} nodes",
                    g.len(),
                    self.hold.len()
                ));
            }
        }
        let offset = |i: usize| ground.map_or(0.0, |g| g[i]);
        let beds = self.bed_lengths(arcs)?;
        let in_situ = 1.0 + law.in_situ_strain;
        let n = self.hold.len();
        let m = self.elements.len();
        let (mut tension, mut stiffness) = (vec![0.0; m], vec![0.0; m]);
        let (mut residual, mut diagonal, mut step) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        let grip = |i: usize| -> Bed {
            if self.grip[i] > 0.0 {
                *bed
            } else {
                Bed::FRICTIONLESS
            }
        };
        for (p, phase) in self.phases.iter().enumerate() {
            // Held nodes first: a follower takes its leader's excursion,
            // solved in an earlier phase.
            for (i, hold) in self.hold.iter().enumerate() {
                match hold {
                    Hold::Tie => memory.excursion[i] = 0.0,
                    Hold::Follows(j) => memory.excursion[i] = memory.excursion[*j],
                    Hold::Free => {}
                }
            }
            let elements: Vec<usize> = (0..m)
                .filter(|&e| self.chains[self.elements[e].chain].phase == p)
                .collect();
            let mut converged = phase.order.is_empty();
            for _ in 0..MAX_ITERATIONS {
                if converged {
                    break;
                }
                for &e in &elements {
                    let el = &self.elements[e];
                    let length = beds[e] + memory.excursion[el.to] - memory.excursion[el.from];
                    let slack = el.length * el.slack;
                    let strain = in_situ * length / slack - 1.0;
                    let (s, ds) = solve_stress(law, strain);
                    tension[e] = el.area * s;
                    stiffness[e] = el.area * ds * in_situ / slack;
                }
                for &i in &phase.order {
                    residual[i] = 0.0;
                    diagonal[i] = 0.0;
                }
                for &e in &elements {
                    let el = &self.elements[e];
                    if self.hold[el.from] == Hold::Free {
                        residual[el.from] += tension[e];
                        diagonal[el.from] += stiffness[e];
                    }
                    if self.hold[el.to] == Hold::Free {
                        residual[el.to] -= tension[e];
                        diagonal[el.to] += stiffness[e];
                    }
                }
                for &i in &phase.order {
                    let slip = memory.excursion[i] - offset(i) - memory.slip[i];
                    let (g, tangent) = grip(i).shear(slip);
                    let gripped = self.width[i] * self.grip[i];
                    residual[i] -= gripped * g;
                    diagonal[i] += gripped * tangent;
                }
                // Eliminate leaves first, then substitute back from the roots.
                for &i in &phase.order {
                    if let Some((parent, e)) = phase.parent[i] {
                        let c = stiffness[e];
                        let d = diagonal[i];
                        diagonal[parent] -= c * c / d;
                        residual[parent] += c * residual[i] / d;
                    }
                }
                let mut largest: f64 = 0.0;
                for &i in phase.order.iter().rev() {
                    let coupled =
                        phase.parent[i].map_or(0.0, |(parent, e)| stiffness[e] * step[parent]);
                    step[i] = (residual[i] + coupled) / diagonal[i];
                    largest = largest.max(step[i].abs());
                }
                if !largest.is_finite() {
                    return Err("the bed's balance diverged".into());
                }
                let scale = if largest > MAX_NEWTON_STEP {
                    MAX_NEWTON_STEP / largest
                } else {
                    1.0
                };
                for &i in &phase.order {
                    memory.excursion[i] += scale * step[i];
                }
                converged = largest < TOLERANCE;
            }
            if !converged {
                return Err(format!(
                    "the bed's balance did not converge in {MAX_ITERATIONS} iterations"
                ));
            }
        }
        // Remember where each node's bed slid to.
        for i in 0..n {
            let b = grip(i);
            if b.resistance > 0.0 {
                let k = b.resistance / b.slip_to_limit;
                let against = memory.excursion[i] - offset(i);
                let slip = against - memory.slip[i];
                if (k * slip).abs() > b.resistance {
                    memory.slip[i] = against - b.resistance.copysign(slip) / k;
                }
            }
        }
        Ok(())
    }

    /// Chain `chain`'s profile with its stations at `arcs`.
    pub fn profile(&self, chain: usize, arcs: &[f64], memory: &Memory) -> Vec<BedPoint> {
        let c = &self.chains[chain];
        let mut points = Vec::with_capacity(c.nodes.len());
        for (k, &(_, count)) in c.spans.iter().enumerate() {
            let (r0, r1) = (c.reference_arcs[k], c.reference_arcs[k + 1]);
            let (a0, a1) = (arcs[k], arcs[k + 1]);
            let first = c.stations[k];
            let skip = usize::from(k > 0);
            for j in skip..=count {
                let t = j as f64 / count as f64;
                points.push(BedPoint {
                    reference_arc: r0 + t * (r1 - r0),
                    arc: a0 + t * (a1 - a0),
                    excursion: memory.excursion[c.nodes[first + j]],
                });
            }
        }
        points
    }

    /// The excursion at each of chain `chain`'s stations.
    pub fn station_excursions(&self, chain: usize, memory: &Memory) -> Vec<f64> {
        let c = &self.chains[chain];
        c.stations
            .iter()
            .map(|&k| memory.excursion[c.nodes[k]])
            .collect()
    }

    /// Each element's strain from slack and tension (N, zero when slack:
    /// the law's own), span by span, for chain `chain` with its stations at
    /// `arcs`.
    pub fn elements(
        &self,
        law: &NerveLaw,
        chain: usize,
        arcs: &[f64],
        memory: &Memory,
    ) -> Vec<Vec<(f64, f64)>> {
        let c = &self.chains[chain];
        let in_situ = 1.0 + law.in_situ_strain;
        c.spans
            .iter()
            .enumerate()
            .map(|(k, &(first, count))| {
                let bed = (arcs[k + 1] - arcs[k]) / count as f64;
                (first..first + count)
                    .map(|e| {
                        let el = &self.elements[e];
                        let length = bed + memory.excursion[el.to] - memory.excursion[el.from];
                        let strain = in_situ * length / (el.length * el.slack) - 1.0;
                        (strain, el.area * law.stress(strain))
                    })
                    .collect()
            })
            .collect()
    }

    /// Whether the bed grips chain `chain` (it has a cross-section).
    pub fn gripped(&self, chain: usize) -> bool {
        self.chains[chain].gripped
    }
}

/// The law's stress and tangent for the solve: a slack element keeps a
/// slight stiffness ([`SLACK_STIFFNESS`]).
fn solve_stress(law: &NerveLaw, strain: f64) -> (f64, f64) {
    if strain <= 0.0 {
        return (SLACK_STIFFNESS * strain, SLACK_STIFFNESS);
    }
    let tangent = if strain <= law.toe_end_strain {
        law.toe_scale * law.toe_rate * (law.toe_rate * strain).exp()
    } else {
        law.linear_modulus
    };
    (law.stress(strain), tangent)
}

// ------------------------------------------------------------------ one line in one dimension

/// One nerve line in one dimension, tied at both ends, its bed given by
/// its stations' arcs: R23a's model (`tools/research/r23a/nerve_bed.py`)
/// on the solver the arm's lines use, so that its results can be
/// reproduced.
#[derive(Clone, Debug)]
pub struct BedLine {
    layout: Layout,
    memory: Memory,
    law: NerveLaw,
    bed: Bed,
    arcs: Vec<f64>,
}

impl BedLine {
    /// A line of cross-section `area` (m²) through stations at
    /// `reference_arcs` (m), at rest in the reference pose.
    pub fn new(law: NerveLaw, area: f64, bed: Bed, reference_arcs: &[f64]) -> Result<Self, String> {
        let mut layout = Layout::default();
        layout.add_chain(reference_arcs, Some(area), Start::Tie, true)?;
        layout.finish()?;
        let memory = layout.at_rest();
        Ok(Self {
            layout,
            memory,
            law,
            bed,
            arcs: reference_arcs.to_vec(),
        })
    }

    /// Moves the stations to `arcs` in `steps` equal steps from where they
    /// are.
    pub fn move_to(&mut self, arcs: &[f64], steps: usize) -> Result<(), String> {
        if arcs.len() != self.arcs.len() {
            return Err("one arc per station".into());
        }
        let from = self.arcs.clone();
        let steps = steps.max(1);
        for s in 1..=steps {
            let t = s as f64 / steps as f64;
            let at: Vec<f64> = from
                .iter()
                .zip(arcs)
                .map(|(a, b)| a + t * (b - a))
                .collect();
            self.layout
                .solve(&self.law, &self.bed, &[at], None, &mut self.memory)?;
        }
        self.arcs = arcs.to_vec();
        Ok(())
    }

    /// The line's nodes now.
    pub fn profile(&self) -> Vec<BedPoint> {
        self.layout.profile(0, &self.arcs, &self.memory)
    }

    /// The excursion (m) at reference arc `reference_arc`.
    pub fn excursion_at(&self, reference_arc: f64) -> Option<f64> {
        excursion_at(&self.profile(), reference_arc)
    }

    /// The strain from slack of the material between two reference arcs.
    pub fn strain_between(&self, from: f64, to: f64) -> Option<f64> {
        strain_between(&self.profile(), from, to, 1.0 + self.law.in_situ_strain)
    }

    /// The largest tension along the line, N.
    pub fn largest_tension(&self) -> f64 {
        self.layout
            .elements(&self.law, 0, &self.arcs, &self.memory)
            .iter()
            .flatten()
            .fold(0.0, |a: f64, &(_, t)| a.max(t))
    }

    /// The tension (N) in the element at reference arc `reference_arc`.
    pub fn tension_at(&self, reference_arc: f64) -> Option<f64> {
        let chain = &self.layout.chains[0];
        let k = chain
            .reference_arcs
            .windows(2)
            .position(|w| reference_arc >= w[0] && reference_arc <= w[1])?;
        let (_, count) = chain.spans[k];
        let (r0, r1) = (chain.reference_arcs[k], chain.reference_arcs[k + 1]);
        let j = (((reference_arc - r0) / (r1 - r0)) * count as f64).floor() as usize;
        let elements = self.layout.elements(&self.law, 0, &self.arcs, &self.memory);
        elements.get(k)?.get(j.min(count - 1)).map(|&(_, t)| t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nerves::LawFile;

    fn law() -> Result<NerveLaw, String> {
        NerveLaw::new(&LawFile {
            in_situ_strain: 0.08,
            toe_end_strain: 0.18,
            linear_modulus_pa: 15e6,
            in_situ_point: [0.11, 0.05e6],
            failure: [0.35, 4e6],
        })
        .map_err(|e| e.to_string())
    }

    #[test]
    fn a_frictionless_line_stretches_evenly() -> Result<(), String> {
        // f = 0: the tension is the same all along, so every stretch of the
        // line strains alike and the excursion grows linearly from the root.
        let arcs = [0.0, 0.3, 0.35, 0.6];
        let mut line = BedLine::new(law()?, 8.3e-6, Bed::FRICTIONLESS, &arcs)?;
        line.move_to(&[0.0, 0.3, 0.36, 0.61], 10)?;
        let stretch = 0.61 / 0.6;
        // Where each bed point lies now: the middle span lengthens from 50
        // to 60 mm, the spans either side keep their length.
        let bed = |s: f64| {
            if s <= 0.3 {
                s
            } else if s <= 0.35 {
                0.3 + (s - 0.3) * 1.2
            } else {
                s + 0.01
            }
        };
        for s in [0.1, 0.3, 0.32, 0.45, 0.6] {
            let expected = stretch * s - bed(s);
            let got = line.excursion_at(s).ok_or("outside")?;
            assert!(
                (got - expected).abs() < 1e-9,
                "{s}: {got} against {expected}"
            );
        }
        let whole = line.strain_between(0.0, 0.6).ok_or("outside")?;
        let part = line.strain_between(0.0, 0.1).ok_or("outside")?;
        assert!((whole - part).abs() < 1e-9);
        assert!((whole - (1.08 * stretch - 1.0)).abs() < 1e-9);
        Ok(())
    }

    #[test]
    fn a_gripping_bed_holds_the_strain_near_where_the_bed_lengthens() -> Result<(), String> {
        // With a bed, the span that lengthens strains more than the rest,
        // and the excursion falls away from it.
        let arcs = [0.0, 0.3, 0.35, 0.6];
        let to = [0.0, 0.3, 0.36, 0.61];
        let mut held = BedLine::new(law()?, 8.3e-6, Bed::new(18.7, 0.005)?, &arcs)?;
        held.move_to(&to, 40)?;
        let mut free = BedLine::new(law()?, 8.3e-6, Bed::FRICTIONLESS, &arcs)?;
        free.move_to(&to, 40)?;
        let span = |l: &BedLine| l.strain_between(0.3, 0.35).ok_or("outside");
        let far = |l: &BedLine| l.strain_between(0.0, 0.1).ok_or("outside");
        assert!(span(&held)? > span(&free)?);
        assert!(far(&held)? < far(&free)?);
        let near = held.excursion_at(0.29).ok_or("outside")?.abs();
        let away = held.excursion_at(0.1).ok_or("outside")?.abs();
        assert!(near > away, "{near} {away}");
        Ok(())
    }

    /// Each element's strain and tension, span by span.
    type Spans = Vec<Vec<(f64, f64)>>;

    /// One tied line of R23a's form in its own layout, with the bed opened
    /// between `open` (reference arcs, m) where given, moved from `arcs` to
    /// `to` in 40 steps; its tensions span by span.
    fn opened_line(
        bed: Bed,
        open: Option<(f64, f64)>,
        arcs: &[f64],
        to: &[f64],
    ) -> Result<(Layout, Memory, Spans), String> {
        let law = law()?;
        let mut layout = Layout::default();
        layout.add_chain(arcs, Some(8.3e-6), Start::Tie, true)?;
        layout.finish()?;
        if let Some((from, until)) = open {
            layout.open(0, from, until)?;
        }
        let mut memory = layout.at_rest();
        for s in 1..=40 {
            let t = f64::from(s) / 40.0;
            let at: Vec<f64> = arcs.iter().zip(to).map(|(a, b)| a + t * (b - a)).collect();
            layout.solve(&law, &bed, &[at], None, &mut memory)?;
        }
        let elements = layout.elements(&law, 0, to, &memory);
        Ok((layout, memory, elements))
    }

    #[test]
    fn an_opened_bed_does_not_hold_the_nerve() -> Result<(), String> {
        // Nerves round 3 (a specimen dissected along a stretch of nerve):
        // with the whole bed opened the line is frictionless, and where only
        // a stretch is opened the tension is the same all along that stretch
        // (no bed shear there) while the gripped rest still holds.
        let arcs = [0.0, 0.3, 0.35, 0.6];
        let to = [0.0, 0.3, 0.37, 0.62];
        let held = Bed::new(18.7, 0.005)?;
        let (_, all_open, _) = opened_line(held, Some((0.0, 0.6)), &arcs, &to)?;
        let (_, free, _) = opened_line(Bed::FRICTIONLESS, None, &arcs, &to)?;
        for (a, b) in all_open.excursion.iter().zip(&free.excursion) {
            assert!((a - b).abs() < 1e-12, "{a} {b}");
        }
        let (layout, _, spans) = opened_line(held, Some((0.2, 0.45)), &arcs, &to)?;
        let tensions: Vec<f64> = spans.iter().flatten().map(|&(_, t)| t).collect();
        // Elements wholly inside 0.2-0.45 m (1 mm each from the start, the
        // middle span's 50 elements of 1 mm, then 1 mm).
        let inside: Vec<f64> = tensions[201..299].to_vec();
        let (low, high) = inside
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), &t| (a.min(t), b.max(t)));
        assert!(high - low < 1e-9 * high.max(1.0), "{low} {high}");
        // Outside it the bed still changes the tension along the nerve.
        let outside = &tensions[..150];
        let spread = outside.iter().fold(0.0, |a: f64, &t| a.max(t))
            - outside.iter().fold(f64::MAX, |a: f64, &t| a.min(t));
        assert!(spread > 1e-4, "{spread}");
        // The nodes inside carry no grip; those at the opening's edges half.
        assert!(!layout.grips(250));
        assert!(layout.grips(100));
        Ok(())
    }

    #[test]
    fn a_free_end_carries_no_tension() -> Result<(), String> {
        // A nerve cut where a specimen was cut starts free: after the cut it
        // retracts against its bed, its tension rising from nil at the cut
        // end by at most the bed's limit per metre; with no bed it goes
        // slack all along.
        let law = law()?;
        let arcs = [0.0, 0.3, 0.6];
        for bed in [Bed::new(18.7, 0.005)?, Bed::FRICTIONLESS] {
            let mut layout = Layout::default();
            layout.add_chain(&arcs, Some(5.9e-6), Start::Free, true)?;
            layout.finish()?;
            let mut memory = layout.at_rest();
            layout.solve(&law, &bed, &[arcs.to_vec()], None, &mut memory)?;
            let spans = layout.elements(&law, 0, &arcs, &memory);
            let tensions: Vec<f64> = spans.iter().flatten().map(|&(_, t)| t).collect();
            let first = tensions.first().copied().ok_or("no elements")?;
            // The first element is 1 mm long: at most f × 1 mm.
            assert!(first <= bed.resistance * 1e-3 + 1e-9, "{first}");
            for (k, &t) in tensions.iter().enumerate() {
                assert!(
                    t <= bed.resistance * (k as f64 + 1.0) * 1e-3 + 1e-9,
                    "{k}: {t}"
                );
            }
            if bed.resistance == 0.0 {
                assert!(tensions.iter().all(|&t| t < 1e-9));
            } else {
                // Far from the cut the bed still holds the in situ tension.
                let in_situ = 5.9e-6 * law.stress(0.08);
                let far = tensions.last().copied().ok_or("no elements")?;
                assert!((far - in_situ).abs() < 1e-6, "{far} {in_situ}");
            }
        }
        Ok(())
    }

    /// Staged waviness: a wavy stretch in a frictionless line is slack
    /// until the line's stretch takes up its extra length.
    #[test]
    fn a_wavy_stretch_carries_nothing_until_it_straightens() -> Result<(), String> {
        let law = law()?;
        let arcs = [0.0, 0.1, 0.2];
        let mut layout = Layout::default();
        layout.add_chain(&arcs, Some(5.9e-6), Start::Tie, true)?;
        layout.finish()?;
        layout.slacken(0, 0.1, 0.2, 0.2)?;
        let slack = layout.slack_between(0, 0.1, 0.2).ok_or("no slack")?;
        assert!((slack - 1.2).abs() < 1e-12, "{slack}");
        assert_eq!(layout.slack_between(0, 0.0, 0.1), Some(1.0));
        let tension = |stretch: f64| -> Result<f64, String> {
            let mut memory = layout.at_rest();
            let moved = [0.0, 0.1, 0.1 + 0.1 * (1.0 + stretch)];
            layout.solve(
                &law,
                &Bed::FRICTIONLESS,
                &[moved.to_vec()],
                None,
                &mut memory,
            )?;
            let spans = layout.elements(&law, 0, &moved, &memory);
            Ok(spans.iter().flatten().fold(0.0, |a: f64, &(_, t)| a.max(t)))
        };
        // at rest the straight half is held at the in situ strain and the
        // wavy half is slack, so the balance lets the straight half go
        let at_rest = tension(0.0)?;
        assert!(at_rest < 1e-3 * 5.9e-6 * law.stress(0.08), "{at_rest}");
        // the wavy half's course stretched by more than its waviness less
        // the in situ strain the straight half gives up: taut again
        assert!(tension(0.3)? > 0.0);
        Ok(())
    }

    #[test]
    fn the_bed_remembers_its_slip() -> Result<(), String> {
        // Out and back: a sliding bed does not return the nerve to where it
        // started, a frictionless one does.
        let arcs = [0.0, 0.3, 0.35, 0.6];
        let out = [0.0, 0.3, 0.37, 0.62];
        let mut held = BedLine::new(law()?, 8.3e-6, Bed::new(18.7, 0.005)?, &arcs)?;
        held.move_to(&out, 40)?;
        held.move_to(&arcs, 40)?;
        let mut free = BedLine::new(law()?, 8.3e-6, Bed::FRICTIONLESS, &arcs)?;
        free.move_to(&out, 40)?;
        free.move_to(&arcs, 40)?;
        let left = |l: &BedLine| -> Result<f64, String> {
            Ok(l.excursion_at(0.25).ok_or("outside")?.abs())
        };
        assert!(left(&free)? < 1e-9);
        assert!(left(&held)? > 1e-5, "{}", left(&held)?);
        Ok(())
    }
}
