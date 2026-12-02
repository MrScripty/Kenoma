//! The skin and the subcutaneous fat round the elbow's bodies (soft-tissue
//! round ST3; R25a section 3.5 and 3.7, R39a), and the elbow's fat pads
//! (round ST2; [`crate::tissue_fat_pads`]), as layer bodies
//! ([`biomech::tissue::layer`]). Each part is a staged toggle
//! ([`SoftParts`], `BodySettings::soft`), off by default: with every part
//! off nothing here runs.
//!
//! # The skin sleeve ([`SoftParts::skin`])
//!
//! One layer body from [`SKIN_FROM`] of the humerus's length (the fascia
//! sleeve's top) over the elbow to [`SKIN_TO`] of the ulna's length below
//! it, built as rings square to the humerus's axis above the elbow's centre
//! and to the ulna's below, one per cube edge, each of [`RING_NODES`] nodes:
//!
//! - **Inner face** (the deep fascia's outer surface): each ring is the
//!   convex hull, in its plane, of the vertices of the bodies and of the
//!   humerus, ulna and radius within half a cube edge of it, cut by rays at
//!   equal angles from anterior toward lateral (as the fascia sleeve,
//!   [`crate::tissue_fascia`]; the hull stands in for the fascia).
//! - **Outer face**: each inner node moved out, square to its ring, by the
//!   fat's measured thickness there: the volume's rule (`neumann2018`,
//!   MULTIS men 18–35 y with BMI 18.5–25, by side and level, interpolated as
//!   `crates/arm_volume` does) away from the elbow, and within
//!   [`ELBOW_REACH`] of the epicondylar level R25b's nine-donor profile
//!   (M1, CT, sexes weighted equally) scaled by the model's upper-arm mean
//!   ([`ELBOW_LEVELS`], [`ELBOW_SITES`]). The fat thus thins to 0.17 mm
//!   over the olecranon. The profile is the geometry, so T-F2 is a build
//!   identity, not a check (R39a 2.1).
//! - **Fat**: one wedge through its thickness between the faces
//!   ([`biomech::tissue::prism`]), neo-Hookean, μ [`FAT_SHEAR_MODULUS`]
//!   (6.33 kPa, fitted on all 95 MULTIS indentation subjects, the sexes
//!   weighted equally; R25b showed one wedge suffices when the inner face
//!   slides), bulk 500 μ.
//! - **Skin**: the tension-field membrane of [`biomech::tissue::skin`] on
//!   the outer face, R39a's constants, its thickness the volume's rule
//!   (MULTIS men by side and level), its fibres 39.4° from the segment's
//!   axis ([`FIBRE_ANGLE`]), built stretched 1.05 along them and 1.08
//!   across ([`biomech::tissue::skin::SKIN_PRESTRETCH`]), except over the
//!   olecranon ([`olecranon_patch`]), built unstretched so that it is
//!   stress-free at the atlas pose, the arm straight: the rule R39a fixed
//!   before any run, so that T-S11 is never a calibration.
//! - **Interfaces**: an inner node within half a cube edge of a body slides
//!   on it by S T1 (R14i's loose tissue, k_t 2 × 10⁶ Pa/m, τ 300 Pa; the
//!   prior, not yet fitted to `choi2023`, whose slide needs the whole
//!   curl); every inner node is kept out of the bones by the bodies'
//!   frictionless contact, which is the subcutaneous olecranon bursa where
//!   the sleeve lies on the olecranon (R25a 3.8: S T0, no measured
//!   friction); the inner nodes over the epicondyles within
//!   [`BOUND_REACH`] of the humerus are bound to it, and the front of the
//!   ring at the epicondylar level is bonded to the body under it (the
//!   cubital crease; R25a 3.5, judged); the top ring is bound to the
//!   humerus and the bottom ring to the ulna (the skin goes on beyond the
//!   modelled region; judged).

use std::f64::consts::PI;

use biomech::geometry::bvh::Bvh;
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{CoupledError, CoupledTissue, LayerGuard};
use biomech::tissue::interface::{InterfaceLaw, Tangential};
use biomech::tissue::layer::LayerPart;
use biomech::tissue::membrane_body;
use biomech::tissue::prism::{PrismLayer, FAT_BULK_RATIO};
use biomech::tissue::skin::{SkinSheet, SkinTriangle, ARM_SKIN, SKIN_PRESTRETCH};
use nalgebra::Vector3;

use crate::tissue_definition::TissueBoneDefinition;
use crate::tissue_fascia::{bone, hull, principal, ray_exit, Carrier};
use crate::Arm;

/// Which soft-tissue parts are built (all off: staged).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoftParts {
    /// The skin and subcutaneous fat round the elbow (ST3).
    pub skin: bool,
    /// The elbow's three fat pads and the cubital fossa's fat (ST2).
    pub pads: bool,
    /// The pads' shear modulus as a percentage of
    /// [`crate::tissue_fat_pads::PAD_SHEAR_MODULUS`] (100; R39a's
    /// sensitivity cases 50 and 200): `pads:50` in [`Self::parse`].
    pub pad_percent: u32,
    /// How the superficial fat is held on the deep fat at the membranous
    /// layer (soft-tissue round ST8; [`MembranousPairing`]).
    pub membranous: MembranousPairing,
}

/// How the sleeve's membranous layer pairs the superficial fat's nodes with
/// the deep fat's surface (soft-tissue round ST8): `membranous:held`,
/// `membranous:searched`, `membranous:folds` or `membranous:unguarded` in
/// [`SoftParts::parse`]; and round ST9's `membranous:settled` and its
/// sensitivities `membranous:settled-held` and `membranous:settled-guarded`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MembranousPairing {
    /// ST4's: each point held against the plane through its closest point,
    /// renewed at the start of every solve, and let go beyond half a cube
    /// edge; one way only.
    Held,
    /// ST7's fix (`reports/soft-tissue-st7.md` section 2): the closest point
    /// searched in every evaluation of the energy, never let go, and the
    /// deep fat kept from passing up through the superficial fat by a
    /// frictionless guard beyond [`MEMBRANOUS_GUARD`]. With `folds`, also
    /// the tied normal's stiffness at the faceted surface's folds
    /// (`SharedInterface::folds`, opt-in). Without `guard` the deep fat is
    /// not guarded (a sensitivity, `membranous:unguarded`).
    Searched { folds: bool, guard: bool },
    /// Soft-tissue round ST9 (`membranous:settled` and its sensitivities):
    /// the two sides bonded node to node through the arm's first balance,
    /// which only removes the build's overlaps (of the sleeve and the bodies
    /// with the bones, up to 5 mm: a construction, not a motion), and the
    /// slide paired where that balance left them ([`release_membranous`]):
    /// the layer slides from the settled arm, as if the sleeve had been
    /// built on it. The tie holds the deep fat's nodes on the superficial
    /// fat's faces: the contact rule that the stiffer side, here the one the
    /// skin carries, is the master. A node tied on the other side's faces
    /// cannot pass through them; the faces between the tied nodes are chords
    /// of the master's faces and pass its nodes only where the master is
    /// concave, by no more than the master's node stands out of its
    /// neighbours (the faceting's own error). With `searched` the closest
    /// point is searched in the energy with the folds' stiffness
    /// (`membranous:settled`), else held on planes renewed at the start of
    /// every solve (`membranous:settled-held`, a sensitivity); with `guard`
    /// the superficial fat's nodes are also kept out of the deep fat's faces
    /// beyond [`MEMBRANOUS_GUARD`] (`membranous:settled-guarded`, a
    /// sensitivity). A guard asks the two faceted faces to agree beyond the
    /// faceting's error, which on the arm's 8 mm faces they cannot without
    /// bending (ST9).
    Settled { searched: bool, guard: bool },
}

impl Default for SoftParts {
    fn default() -> Self {
        DEFAULT_SOFT
    }
}

impl SoftParts {
    pub fn any(&self) -> bool {
        self.skin || self.pads
    }

    /// The parts named in `text`, separated by commas or `+`: `skin`,
    /// `pads` (or `pads:P`, the pads' modulus at P %), `all` or `none`, and
    /// how the membranous layer is paired (`membranous:held`,
    /// `membranous:searched`, `membranous:folds`; [`MembranousPairing`]).
    /// `None` for an unknown name.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = Self::default();
        for name in text
            .split([',', '+'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            match name {
                "skin" => parts.skin = true,
                "pads" => parts.pads = true,
                "all" => {
                    parts.skin = true;
                    parts.pads = true;
                }
                "none" => parts = Self::default(),
                "membranous:held" => parts.membranous = MembranousPairing::Held,
                "membranous:searched" => {
                    parts.membranous = MembranousPairing::Searched {
                        folds: false,
                        guard: true,
                    }
                }
                "membranous:folds" => {
                    parts.membranous = MembranousPairing::Searched {
                        folds: true,
                        guard: true,
                    }
                }
                "membranous:unguarded" => {
                    parts.membranous = MembranousPairing::Searched {
                        folds: true,
                        guard: false,
                    }
                }
                "membranous:settled-held" => {
                    parts.membranous = MembranousPairing::Settled {
                        searched: false,
                        guard: false,
                    }
                }
                "membranous:settled" => {
                    parts.membranous = MembranousPairing::Settled {
                        searched: true,
                        guard: false,
                    }
                }
                "membranous:settled-guarded" => {
                    parts.membranous = MembranousPairing::Settled {
                        searched: true,
                        guard: true,
                    }
                }
                other => {
                    let percent = other.strip_prefix("pads:")?.parse().ok()?;
                    parts.pads = true;
                    parts.pad_percent = percent;
                }
            }
        }
        Some(parts)
    }
}

/// Staged: none is on by default until its checks pass.
pub const DEFAULT_SOFT: SoftParts = SoftParts {
    skin: false,
    pads: false,
    pad_percent: 100,
    membranous: MembranousPairing::Held,
};

/// How far the deep fat's nodes may pass up through the superficial fat
/// before the membranous layer's guard pushes them back, metres (soft-tissue
/// round ST7's `LAYER_GUARD`, judged: half the 0.1 mm a crossing may reach,
/// above the faceted faces' own sag as they slide). Read with
/// [`MembranousPairing::Searched`].
pub const MEMBRANOUS_GUARD: f64 = 50e-6;

/// Nodes round each ring of the skin sleeve.
pub const RING_NODES: usize = 32;
/// Where the skin sleeve starts, as a fraction of the length from the
/// humerus's joint centre to the elbow's (the fascia sleeve's top).
pub const SKIN_FROM: f64 = crate::tissue_fascia::ARM_FROM;
/// Where it ends below the elbow, as a fraction of the ulna's length
/// (judged: past the cubital fossa and the lateral elbow's skin).
pub const SKIN_TO: f64 = 0.30;
/// Distance from a bone within which an inner node over an epicondyle is
/// bound to it, metres (as the fascia's, [`crate::tissue_fascia::BOUND_REACH`]).
pub const BOUND_REACH: f64 = 0.003;
/// The skin's fibres' angle to the segment's axis: 39.4° (derived): the
/// mean, sexes weighted equally, of the studies at the model's reference
/// posture, `lakhani2021` (12 men, 69.7°) and `elouneg2025` (7 men 35.6°,
/// 23 women 21.7°; men pooled 57.1°) (the lead's decision on R39a;
/// `tools/research/st3/st3_checks.py` A). `kirby2022`, `khatyr2004` and
/// `gahagnon2012` are checks at their own posture. The sense of the turn
/// about the outward normal is not measured (judged: from distal toward
/// lateral on the front of the arm).
pub const FIBRE_ANGLE: f64 = 39.4 * PI / 180.0;
/// The fat's shear modulus, pascals: [`biomech::tissue::prism::ARM_FAT_SHEAR_MODULUS`]
/// (6.33 kPa, all 95 MULTIS indentation subjects, sexes weighted equally;
/// derived, arm-specific).
pub const FAT_SHEAR_MODULUS: f64 = biomech::tissue::prism::ARM_FAT_SHEAR_MODULUS;
/// R14i's loose tissue on the fat's inner face (S T1): `k_t` (Pa/m) and
/// `τ` (Pa), derived priors (R25a 3.1, soft-tissue round ST1).
pub const FAT_ON_FASCIA: Tangential = Tangential::Saturating {
    stiffness: 2.0e6,
    limit: 300.0,
};
/// The superficial fat's share of the subcutaneous fat: 0.5 (derived,
/// R48b): where the MULTIS cines of 95 subjects show one membranous line
/// at the four central arm sites, it lies at 0.49 of the fat, the sexes
/// weighted equally (men 0.44, women 0.53; visual readers, kappa 0.80).
/// Sensitivity range 0.3–0.7; 0.13 (`yamada2024`, R47a 2.2) holds only at
/// a superficial vein (judged). R48b reads the posterior forearm as mostly
/// one layer (judged); the sleeve reaches only the forearm's top 0.30,
/// near the elbow, where R48a saw the line, so it keeps two layers there
/// (judged). Soft-tissue round ST4.
pub const SUPERFICIAL_SHARE: f64 = 0.5;
/// The membranous layer (the superficial fascia between the superficial
/// and the deep fat): S T1, R14i's loose tissue (the prior, not yet fitted
/// to `choi2023`; R47a 2.4). Checked by T-F7 (`yamada2024`).
pub const MEMBRANOUS_LAYER: Tangential = FAT_ON_FASCIA;
/// The deep fat on the deep fascia: bonded (judged, R47a 2.4: the deep
/// fat's bottom moved 0.1–0.3 of the skin's slide in `yamada2024`; the
/// slip is at the membranous layer). S T1 is the bracket.
pub const DEEP_FAT_ON_FASCIA: InterfaceLaw = InterfaceLaw::Bonded;
/// Within this distance of the epicondylar level the fat follows R25b's
/// elbow profile instead of the MULTIS interpolation, metres; it blends
/// into the latter over the outer [`ELBOW_BLEND`].
pub const ELBOW_REACH: f64 = 0.039;
pub const ELBOW_BLEND: f64 = 0.009;
/// R25b M1's lateral-free mean fat at each level (mm from the epicondylar
/// level, negative distal) over each donor's CT upper-arm mean, the sexes
/// weighted equally (4 F, 5 M; `tools/research/st3/elbow_profile.py`).
pub const ELBOW_LEVELS: [(f64, f64); 27] = [
    (-39.0, 0.3505),
    (-36.0, 0.3569),
    (-33.0, 0.3522),
    (-30.0, 0.3665),
    (-27.0, 0.3610),
    (-24.0, 0.3559),
    (-21.0, 0.3429),
    (-18.0, 0.3303),
    (-15.0, 0.3059),
    (-12.0, 0.2885),
    (-9.0, 0.3095),
    (-6.0, 0.2942),
    (-3.0, 0.3215),
    (0.0, 0.3884),
    (3.0, 0.4355),
    (6.0, 0.4863),
    (9.0, 0.5586),
    (12.0, 0.6327),
    (15.0, 0.6581),
    (18.0, 0.7093),
    (21.0, 0.7032),
    (24.0, 0.6923),
    (27.0, 0.6990),
    (30.0, 0.7159),
    (33.0, 0.7221),
    (36.0, 0.7120),
    (39.0, 0.7166),
];
/// R25b M1's sites over each donor's CT upper-arm mean (sexes weighted
/// equally): angle from anterior toward lateral (degrees), its angular
/// half-window, its levels (mm), and the ratio. The olecranon is within 15°
/// of posterior at −24..0 mm; the medial epicondyle within 10° of its tip
/// at −3..+3 mm; the cubital fossa within 15° of anterior at −15..0 mm. The
/// lateral epicondyle could not be measured (sensor incisions); the medial
/// ratio stands for it (judged).
pub const ELBOW_SITES: [(f64, f64, (f64, f64), f64); 4] = [
    (180.0, 15.0, (-24.0, 0.0), 0.0317),
    (270.0, 10.0, (-3.0, 3.0), 0.4781),
    (90.0, 10.0, (-3.0, 3.0), 0.4781),
    (0.0, 15.0, (-15.0, 0.0), 0.4226),
];

/// The MULTIS table the volume's fat and skin layers follow
/// (`models/arm/volume/volume-rules.toml`, `[[layer]]`).
const TABLE: &str =
    include_str!("../../../reference/measurements/g_multi_arm_fat_thickness_open_data_r9b.csv");
/// Where MULTIS measured, as a share of each segment (the volume's `[levels]`).
const PLACES: [[f64; 3]; 2] = [[0.27, 0.57, 0.84], [0.14, 0.55, 0.94]];
const SIDES: [&str; 4] = ["anterior", "lateral", "posterior", "medial"];
const LEVELS: [&str; 3] = ["proximal", "central", "distal"];
const SEGMENTS: [&str; 2] = ["upper arm", "forearm"];

/// A layer's thickness by side and level (mm), as `crates/arm_volume`'s
/// `LayerThickness`.
#[derive(Clone, Debug, PartialEq)]
pub struct Thickness {
    /// `[segment][level][side]` in mm.
    pub values: [[[f64; 4]; 3]; 2],
}

/// The comma-separated fields of `line`, quotes honoured.
fn fields(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut field)),
            _ => field.push(c),
        }
    }
    out.push(field);
    out
}

impl Thickness {
    /// The table's rows of `quantity` for the group `"{segment}, {side},
    /// {level} level; {group}"`.
    pub fn from_table(quantity: &str, group: &str) -> Option<Self> {
        let rows: Vec<Vec<String>> = TABLE.lines().skip(1).map(fields).collect();
        let mut values = [[[0.0; 4]; 3]; 2];
        for (s, segment) in SEGMENTS.iter().enumerate() {
            for (l, level) in LEVELS.iter().enumerate() {
                for (d, side) in SIDES.iter().enumerate() {
                    let name = format!("{segment}, {side}, {level} level; {group}");
                    let row = rows.iter().find(|r| {
                        r.first().map(String::as_str) == Some(quantity) && r.get(1) == Some(&name)
                    })?;
                    values[s][l][d] = row.get(2)?.parse().ok()?;
                }
            }
        }
        Some(Self { values })
    }

    /// The thickness (mm) at `angle` (degrees from anterior toward
    /// lateral) and `level` (share of the upper arm below 1, one plus the
    /// share of the forearm above).
    pub fn at(&self, angle: f64, level: f64) -> f64 {
        let (segment, along) = if level < 1.0 {
            (0, level)
        } else {
            (1, level - 1.0)
        };
        let places = PLACES[segment];
        let side = |values: &[f64; 4]| {
            let a = angle.rem_euclid(360.0) / 90.0;
            let lower = (a.floor() as usize) % 4;
            let upper = (lower + 1) % 4;
            let t = a - a.floor();
            values[lower] * (1.0 - t) + values[upper] * t
        };
        let at: Vec<f64> = self.values[segment].iter().map(side).collect();
        if along <= places[0] {
            return at[0];
        }
        if along >= places[2] {
            return at[2];
        }
        let (i, j) = if along <= places[1] { (0, 1) } else { (1, 2) };
        let t = (along - places[i]) / (places[j] - places[i]);
        at[i] * (1.0 - t) + at[j] * t
    }

    /// The mean of the upper arm's twelve sites (mm).
    pub fn upper_arm_mean(&self) -> f64 {
        self.values[0].iter().flatten().sum::<f64>() / 12.0
    }
}

/// The volume's fat rule (MULTIS men 18–35 y, BMI 18.5–25).
pub fn fat_rule() -> Option<Thickness> {
    Thickness::from_table(
        "subcutaneous fat thickness (uncompressed ultrasound, fat layer only)",
        "MULTIS in vivo men aged 18-35 with BMI 18.5-25",
    )
}

/// The volume's skin rule (MULTIS men).
pub fn skin_rule() -> Option<Thickness> {
    Thickness::from_table(
        "skin thickness (ultrasound, epidermis + dermis)",
        "MULTIS in vivo men",
    )
}

/// The fat's thickness (mm) at `angle` (degrees from anterior toward
/// lateral) and `millimetres` from the epicondylar level (negative distal)
/// by R25b's elbow profile, scaled by `upper_arm_mean` (mm).
pub fn elbow_fat(angle: f64, millimetres: f64, upper_arm_mean: f64) -> f64 {
    let z = millimetres.clamp(-39.0, 39.0);
    let k = ELBOW_LEVELS
        .windows(2)
        .position(|w| z <= w[1].0)
        .unwrap_or(ELBOW_LEVELS.len() - 2);
    let (a, b) = (ELBOW_LEVELS[k], ELBOW_LEVELS[k + 1]);
    let base = a.1 + (b.1 - a.1) * (z - a.0) / (b.0 - a.0);
    let mut ratio = base;
    for &(centre, half, (low, high), site) in &ELBOW_SITES {
        let off = ((angle - centre + 180.0).rem_euclid(360.0) - 180.0).abs();
        // Full weight within the site's window, fading over as much again.
        let across = (1.0 - (off - half).max(0.0) / half).clamp(0.0, 1.0);
        let fade = 6.0;
        let along = if z < low {
            (1.0 - (low - z) / fade).clamp(0.0, 1.0)
        } else if z > high {
            (1.0 - (z - high) / fade).clamp(0.0, 1.0)
        } else {
            1.0
        };
        ratio += (site - base) * across * along;
    }
    ratio.max(0.0) * upper_arm_mean
}

/// The skin sleeve as built.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SleeveFacts {
    /// The layer body's index among the tissue's bodies.
    pub body: usize,
    /// Rings, and nodes per ring (inner nodes first, ring by ring; then the
    /// outer nodes in the same order).
    pub rings: usize,
    pub ring_nodes: usize,
    /// The ring mesh's triangles, outward, by ring-node index `v` (soft-tissue
    /// round ST8, for monitors of the membranous layer). The layer body's
    /// nodes are four copies of the ring nodes, `count` = rings × ring
    /// nodes each: the inner face `v`, the deep fat's top `count + v`, the
    /// superficial fat's bottom `2 count + v` and the outer face `3 count +
    /// v`.
    pub faces: Vec<[usize; 3]>,
    /// Each ring's level: the segment (0 upper arm, 1 forearm) and the
    /// distance from the elbow's centre along its axis (metres, negative
    /// above the elbow).
    pub levels: Vec<(usize, f64)>,
    /// Each node's angle round its ring, degrees from anterior toward
    /// lateral.
    pub angles: Vec<f64>,
    pub skin_triangles: usize,
    pub skin_area: f64,
    pub wedges: usize,
    pub fat_volume: f64,
    /// Superficial-fat nodes paired with the deep fat at the membranous
    /// layer.
    pub membranous: usize,
    /// The membranous layer's slide still to be paired after the first
    /// balance (`membranous:settled`, soft-tissue round ST9;
    /// [`release_membranous`]); `None` once paired, or for the other
    /// pairings.
    pub release: Option<MembranousSlide>,
    /// Inner nodes held to each body by [`DEEP_FAT_ON_FASCIA`] (index,
    /// count), bonded to it at the crease, bound to bone, and kept out of
    /// the bones.
    pub sliding: Vec<(usize, usize)>,
    pub crease: Vec<(usize, usize)>,
    pub bound: usize,
    pub touching: usize,
    /// Skin triangles built unstretched over the olecranon.
    pub olecranon_triangles: usize,
    /// Thinnest and thickest fat built, mm.
    pub fat_range: (f64, f64),
    /// Wedges left out because the rings turned them inside out as built.
    pub dropped_wedges: usize,
    /// The humerus's joint centre, the elbow's centre, and the unit axes of
    /// the upper arm and the forearm, in the atlas pose (world frame).
    pub shoulder: Vector3<f64>,
    pub elbow: Vector3<f64>,
    pub arm_axis: Vector3<f64>,
    pub forearm_axis: Vector3<f64>,
}

/// Whether a skin triangle at `angle` (degrees) and `millimetres` from the
/// elbow's centre (negative above) lies on the olecranon's patch: within
/// 45° of posterior, from 15 mm above the elbow's centre to 25 mm below
/// (judged: the olecranon's skin, which folds in extension), fixed before
/// any run (R39a 1.5).
pub fn olecranon_patch(angle: f64, millimetres: f64) -> bool {
    let off = (angle.rem_euclid(360.0) - 180.0).abs();
    off <= 45.0 && (-15.0..=25.0).contains(&millimetres)
}

/// The directions a ring square to `axis` measures its angles from:
/// anterior `u` and `v = axis × u` (lateral on the right arm). Anterior is
/// the biceps's offset from the shoulder (`front`) taken square to the
/// humerus (`arm_axis`), then square to the ring's own axis (soft-tissue
/// round ST9). Taken square to each ring's axis from the offset itself,
/// which lies mostly along the humerus, the forearm's rings (13° off the
/// humerus) started 125° round from the upper arm's, and the band joining
/// them at the elbow was twisted through it: 24 of its triangles inside
/// out and 64 of its wedges left out, and every angle below the elbow
/// (the fat's side, the olecranon's patch) read 125° off.
fn ring_frame(
    arm_axis: &Vector3<f64>,
    front: &Vector3<f64>,
    axis: &Vector3<f64>,
) -> (Vector3<f64>, Vector3<f64>) {
    let square = |d: &Vector3<f64>, a: &Vector3<f64>| d - a * a.dot(d);
    let anterior = square(front, arm_axis)
        .try_normalize(1e-12)
        .unwrap_or_else(Vector3::x);
    let u = square(&anterior, axis)
        .try_normalize(1e-12)
        .unwrap_or(anterior);
    (u, axis.cross(&u))
}

/// Builds the skin sleeve into `tissue` round `carriers` (the bodies in the
/// atlas pose, as built), on cubes of edge `spacing`. `None` when a bone or
/// the MULTIS rows are missing.
pub(crate) fn add_skin(
    tissue: &mut CoupledTissue,
    arm: &Arm,
    bones: &[TissueBoneDefinition],
    carriers: &[Carrier<'_>],
    spacing: f64,
    pairing: MembranousPairing,
) -> Result<Option<SleeveFacts>, CoupledError> {
    let (Some(humerus), Some(ulna), Some(radius)) = (
        bone(arm, bones, "humerus"),
        bone(arm, bones, "ulna"),
        bone(arm, bones, "radius"),
    ) else {
        return Ok(None);
    };
    let (Some(fat), Some(skin)) = (fat_rule(), skin_rule()) else {
        return Ok(None);
    };
    let shoulder = humerus.origin;
    let elbow = ulna.origin;
    let arm_axis = (elbow - shoulder).normalize();
    let arm_length = (elbow - shoulder).norm();
    let (mut forearm_axis, _) = principal(ulna.mesh.vertices());
    if forearm_axis.dot(&arm_axis) < 0.0 {
        forearm_axis = -forearm_axis;
    }
    let ulna_length = ulna
        .mesh
        .vertices()
        .iter()
        .map(|p| (p - elbow).dot(&forearm_axis))
        .fold(0.0_f64, f64::max);
    let centroid =
        |points: &[Vector3<f64>]| points.iter().sum::<Vector3<f64>>() / points.len().max(1) as f64;
    let biceps = carriers
        .iter()
        .find(|c| c.name == "biceps_long")
        .map(|c| centroid(c.mesh.vertices()));
    let front = biceps.map_or(Vector3::x(), |b| b - shoulder);
    let half = 0.5 * spacing;
    let mut vertices: Vec<Vector3<f64>> = carriers
        .iter()
        .flat_map(|c| c.mesh.vertices().iter().copied())
        .collect();
    for b in [&humerus, &ulna, &radius] {
        vertices.extend(b.mesh.vertices().iter().copied());
    }
    // Levels: above the elbow along the humerus, below along the ulna.
    let above = ((1.0 - SKIN_FROM) * arm_length / spacing).round().max(1.0) as usize;
    let below = (SKIN_TO * ulna_length / spacing).round().max(1.0) as usize;
    let mut levels: Vec<(usize, f64)> = (0..=above)
        .map(|i| {
            (
                0,
                -arm_length * (1.0 - SKIN_FROM) * (1.0 - i as f64 / above as f64),
            )
        })
        .collect();
    levels.extend((1..=below).map(|i| (1, ulna_length * SKIN_TO * i as f64 / below as f64)));
    let n = RING_NODES;
    let mut inner: Vec<Vector3<f64>> = Vec::new();
    let mut outer: Vec<Vector3<f64>> = Vec::new();
    let mut kept_levels = Vec::new();
    let mut angles = Vec::new();
    let mut ring_axes = Vec::new();
    let mut skin_thickness = Vec::new();
    let mut fat_range = (f64::INFINITY, 0.0_f64);
    let upper_mean = fat.upper_arm_mean();
    for &(segment, distance) in &levels {
        // The ring at the elbow's centre lies square to the bisector of the
        // two segments' axes (ST9, judged), so that the rings either side of
        // it close toward the flexion side by half the elbow's angle each:
        // square to the humerus, the first forearm ring came within 1.5 mm
        // of it in front.
        let axis = if segment == 1 {
            forearm_axis
        } else if distance.abs() < 1e-9 {
            (arm_axis + forearm_axis).normalize()
        } else {
            arm_axis
        };
        let origin = elbow + axis * distance;
        let (u, v) = ring_frame(&arm_axis, &front, &axis);
        let mut slab: Vec<(f64, f64)> = vertices
            .iter()
            .filter(|p| (*p - origin).dot(&axis).abs() <= half)
            .map(|p| ((p - origin).dot(&u), (p - origin).dot(&v)))
            .collect();
        if slab.len() < 3 {
            continue;
        }
        let polygon = hull(&mut slab);
        if polygon.len() < 3 {
            continue;
        }
        let m = polygon.len() as f64;
        let centre = polygon
            .iter()
            .fold((0.0, 0.0), |c, p| (c.0 + p.0 / m, c.1 + p.1 / m));
        let mut ring = Vec::with_capacity(n);
        for k in 0..n {
            let angle = 2.0 * PI * k as f64 / n as f64;
            let Some((x, y)) = ray_exit(&polygon, centre, angle) else {
                break;
            };
            ring.push(origin + u * x + v * y);
        }
        if ring.len() != n {
            continue;
        }
        // The level as MULTIS reads it, and the distance from the
        // epicondylar level (the elbow's centre), mm.
        let share = if segment == 0 {
            1.0 + distance / arm_length
        } else {
            1.0 + distance / ulna_length
        };
        let millimetres = -distance * 1e3;
        for k in 0..n {
            let angle_deg = 360.0 * k as f64 / n as f64;
            let before = ring[(k + n - 1) % n];
            let after = ring[(k + 1) % n];
            let mut normal = (after - before).cross(&axis);
            if normal.dot(&(ring[k] - origin - u * centre.0 - v * centre.1)) < 0.0 {
                normal = -normal;
            }
            let normal = normal.try_normalize(1e-12).unwrap_or(u);
            let multis = fat.at(angle_deg, share);
            let profile = elbow_fat(angle_deg, millimetres, upper_mean);
            let blend = ((millimetres.abs() - (ELBOW_REACH - ELBOW_BLEND) * 1e3)
                / (ELBOW_BLEND * 1e3))
                .clamp(0.0, 1.0);
            let thickness_mm = (profile * (1.0 - blend) + multis * blend).max(0.15);
            fat_range = (fat_range.0.min(thickness_mm), fat_range.1.max(thickness_mm));
            inner.push(ring[k]);
            outer.push(ring[k] + normal * thickness_mm * 1e-3);
            angles.push(angle_deg);
            skin_thickness.push(skin.at(angle_deg, share) * 1e-3);
        }
        kept_levels.push((segment, distance));
        ring_axes.push(axis);
    }
    let rings = kept_levels.len();
    if rings < 2 {
        return Ok(None);
    }
    let count = inner.len();
    // The membranous layer (the superficial fascia, R47a 2.4): its deep
    // side tops the deep fat, its superficial side bottoms the superficial
    // fat; the two sides are separate nodes, held by S T1.
    let membranous: Vec<Vector3<f64>> = inner
        .iter()
        .zip(&outer)
        .map(|(i, o)| i + (o - i) * (1.0 - SUPERFICIAL_SHARE))
        .collect();
    let mut nodes = inner.clone();
    nodes.extend(membranous.iter().copied());
    nodes.extend(membranous.iter().copied());
    nodes.extend(outer.iter().copied());
    // Triangles of the ring mesh (by ring-node index), outward.
    let mut triangles: Vec<([usize; 3], usize)> = Vec::new();
    for r in 0..rings - 1 {
        for k in 0..n {
            let a = r * n + k;
            let b = r * n + (k + 1) % n;
            let c = (r + 1) * n + (k + 1) % n;
            let d = (r + 1) * n + k;
            triangles.push(([a, b, c], r));
            triangles.push(([a, c, d], r));
        }
    }
    let range = |from: usize| -> Vec<usize> { (from * count..(from + 1) * count).collect() };
    let (inner_index, deep_top, superficial_bottom, outer_index) =
        (range(0), range(1), range(2), range(3));
    let flat: Vec<[usize; 3]> = triangles.iter().map(|(t, _)| *t).collect();
    // A wedge the hull's rays turn inside out as built (where the rings of
    // the upper arm and of the forearm meet at the elbow, or where the fat
    // is a fraction of a millimetre over bone) is left out and counted.
    let mut dropped_wedges = 0;
    let mut layer =
        |from: &[usize], to: &[usize], from_x: &[Vector3<f64>], to_x: &[Vector3<f64>]| {
            let (wedges, _) =
                biomech::tissue::prism::layer_between(&flat, from, to, from_x, to_x, 1, 4 * count);
            let before = wedges.len();
            let wedges: Vec<[usize; 6]> = wedges
                .into_iter()
                .filter(|w| biomech::tissue::prism::Wedge::new(&w.map(|n| nodes[n])).is_ok())
                .collect();
            dropped_wedges += before - wedges.len();
            PrismLayer::new(
                &nodes,
                wedges,
                FAT_SHEAR_MODULUS,
                FAT_SHEAR_MODULUS * FAT_BULK_RATIO,
            )
            .map_err(
                |(index, biomech::tissue::prism::PrismError::Degenerate(det))| {
                    CoupledError::from(biomech::tissue::solid::SolidError::Deformation {
                        element: index,
                        source: biomech::tissue::material::MaterialError::Inverted(det),
                    })
                },
            )
        };
    let deep_layer = layer(&inner_index, &deep_top, &inner, &membranous)?;
    let superficial_layer = layer(&superficial_bottom, &outer_index, &membranous, &outer)?;
    let mut olecranon_triangles = 0;
    let skin_triangles: Vec<SkinTriangle> = triangles
        .iter()
        .filter_map(|(t, r)| {
            let corners = t.map(|v| outer[v]);
            let centre_angle = {
                let (s, c) = t.iter().fold((0.0, 0.0), |(s, c), &v| {
                    let a = angles[v].to_radians();
                    (s + a.sin(), c + a.cos())
                });
                s.atan2(c).to_degrees().rem_euclid(360.0)
            };
            let level = 0.5 * (kept_levels[*r].1 + kept_levels[r + 1].1);
            let millimetres = level * 1e3;
            let axis = ring_axes[*r];
            let normal = (corners[1] - corners[0])
                .cross(&(corners[2] - corners[0]))
                .try_normalize(1e-18)?;
            // The axis turned by the fibre angle about the outward normal.
            let fibre = axis * FIBRE_ANGLE.cos() + normal.cross(&axis) * FIBRE_ANGLE.sin();
            let prestretch = if olecranon_patch(centre_angle, millimetres) {
                olecranon_triangles += 1;
                (1.0, 1.0)
            } else {
                SKIN_PRESTRETCH
            };
            let thickness = t.iter().map(|&v| skin_thickness[v]).sum::<f64>() / 3.0;
            SkinTriangle::new(
                corners,
                t.map(|v| v + 3 * count),
                &fibre,
                prestretch,
                thickness,
            )
        })
        .collect();
    let skin_sheet = SkinSheet {
        law: ARM_SKIN,
        triangles: skin_triangles,
    };
    // Attachments: the end rings to bone (every face's nodes), the
    // epicondyles' inner nodes to the humerus.
    let mut attachments = Vec::new();
    let mut bound = vec![false; 4 * count];
    let mut bind = |node: usize, b: &crate::tissue_fascia::Bone, list: &mut Vec<Attachment>| {
        if !bound[node] {
            bound[node] = true;
            list.push(Attachment {
                node,
                link: b.link,
                location: nodes[node] - b.origin,
            });
        }
    };
    for k in 0..n {
        for face in 0..4 {
            bind(face * count + k, &humerus, &mut attachments);
            bind(face * count + (rings - 1) * n + k, &ulna, &mut attachments);
        }
    }
    for (r, &(_, distance)) in kept_levels.iter().enumerate() {
        if distance.abs() > 0.010 {
            continue;
        }
        for k in 0..n {
            let node = r * n + k;
            let side = angles[node];
            let medial_or_lateral = (side - 90.0).abs() <= 30.0 || (side - 270.0).abs() <= 30.0;
            if medial_or_lateral
                && humerus
                    .bvh
                    .closest_point_within(&nodes[node], BOUND_REACH)
                    .is_some()
            {
                bind(node, &humerus, &mut attachments);
            }
        }
    }
    let bound_count = attachments.len();
    // Areas each inner node stands for.
    let areas = membrane_body::node_areas(&inner, &flat);
    let body = membrane_body::body(nodes.clone(), attachments)?;
    let touching: Vec<(usize, f64)> = (0..count)
        .filter(|&v| !bound[v])
        .map(|v| (v, areas[v]))
        .collect();
    let wedges = deep_layer.wedges.len() + superficial_layer.wedges.len();
    let fat_volume = deep_layer.volume() + superficial_layer.volume();
    let parts = vec![
        LayerPart::Prisms(deep_layer),
        LayerPart::Prisms(superficial_layer),
        LayerPart::Skin(skin_sheet.clone()),
    ];
    let index = tissue.add_layer_body(body, parts, 0, &touching)?;
    // The superficial fat on the deep at the membranous layer, S T1 (the
    // slip yamada2024 measured inside the fat; R47a 2.2). The deep side's
    // triangles turn outward, toward the superficial side.
    let membranous_areas = membrane_body::node_areas(&membranous, &flat);
    let upper: Vec<(usize, f64)> = superficial_bottom
        .iter()
        .enumerate()
        .filter(|&(v, &node)| !bound[node] && v < count)
        .map(|(v, &node)| (node, membranous_areas[v]))
        .collect();
    let lower: Vec<[usize; 3]> = flat.iter().map(|t| t.map(|v| deep_top[v])).collect();
    let deep_nodes: Vec<(usize, f64)> = deep_top
        .iter()
        .enumerate()
        .filter(|&(v, &node)| !bound[node] && v < count)
        .map(|(v, &node)| (node, membranous_areas[v]))
        .collect();
    // The superficial fat's bottom turned toward the deep fat.
    let turned: Vec<[usize; 3]> = flat
        .iter()
        .map(|t| [t[0], t[2], t[1]].map(|v| superficial_bottom[v]))
        .collect();
    let mut release = None;
    let membranous_paired = match pairing {
        MembranousPairing::Held => tissue.add_layer_slide(
            index,
            &upper,
            &lower,
            InterfaceLaw::Sliding(MEMBRANOUS_LAYER),
            half,
        )?,
        MembranousPairing::Searched { folds, guard } => {
            MembranousSlide {
                // ST8: the superficial fat's nodes tied on the deep fat's top,
                // the deep fat's nodes guarded against the superficial fat's
                // bottom.
                tied: upper,
                onto: lower,
                guarded: deep_nodes,
                against: turned,
                searched: true,
                folds,
                guard,
                reach: half,
            }
            .add(tissue, index)?
            .0
        }
        MembranousPairing::Settled { searched, guard } => {
            let slide = MembranousSlide {
                tied: deep_nodes,
                onto: turned,
                guarded: upper,
                against: lower,
                searched,
                folds: searched,
                guard,
                reach: half,
            };
            // Bonded node to node through the first balance
            // ([`release_membranous`] pairs the slide after it).
            let paired = tissue.add_layer_slide(
                index,
                &slide.tied,
                &slide.onto,
                InterfaceLaw::Bonded,
                half,
            )?;
            release = Some(slide);
            paired
        }
    };
    // Each free inner node held to the body it lies on: the deep fat bonded
    // to the deep fascia (R47a 2.4; ST3 slid it by S T1).
    let bvhs: Vec<(usize, Bvh)> = carriers
        .iter()
        .filter_map(|c| Bvh::build(&c.mesh).ok().map(|bvh| (c.index, bvh)))
        .collect();
    let crease_ring = kept_levels
        .iter()
        .enumerate()
        .min_by(|a, b| a.1 .1.abs().total_cmp(&b.1 .1.abs()))
        .map(|(r, _)| r);
    let mut on: Vec<Option<(usize, bool)>> = vec![None; count];
    for v in 0..count {
        if bound[v] {
            continue;
        }
        let mut best: Option<(f64, usize)> = None;
        for (body, bvh) in &bvhs {
            if let Some(found) = bvh.closest_point_within(&inner[v], half) {
                if best.is_none_or(|(d, _)| found.distance < d) {
                    best = Some((found.distance, *body));
                }
            }
        }
        let crease = crease_ring == Some(v / n) && {
            let side = angles[v];
            side <= 60.0 || side >= 300.0
        };
        on[v] = best.map(|(_, body)| (body, crease));
    }
    let mut carriers_on: Vec<usize> = on.iter().flatten().map(|(b, _)| *b).collect();
    carriers_on.sort_unstable();
    carriers_on.dedup();
    let mut sliding = Vec::new();
    let mut crease = Vec::new();
    for carrier in carriers_on {
        for bonded in [false, true] {
            let list: Vec<(usize, f64)> = on
                .iter()
                .enumerate()
                .filter(|(_, o)| **o == Some((carrier, bonded)))
                .map(|(v, _)| (v, areas[v]))
                .collect();
            if list.is_empty() {
                continue;
            }
            let law = if bonded {
                InterfaceLaw::Bonded
            } else {
                DEEP_FAT_ON_FASCIA
            };
            let paired = tissue.add_slide(index, carrier, &list, law, half)?;
            if bonded {
                crease.push((carrier, paired));
            } else {
                sliding.push((carrier, paired));
            }
        }
    }
    Ok(Some(SleeveFacts {
        body: index,
        rings,
        ring_nodes: n,
        faces: flat,
        levels: kept_levels,
        angles,
        skin_triangles: skin_sheet.triangles.len(),
        skin_area: skin_sheet.area(),
        wedges,
        fat_volume,
        membranous: membranous_paired,
        release,
        sliding,
        crease,
        bound: bound_count,
        touching: touching.len(),
        olecranon_triangles,
        fat_range,
        dropped_wedges,
        shoulder,
        elbow,
        arm_axis,
        forearm_axis,
    }))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// ST9: the forearm's rings measure their angles from the same anterior
    /// as the upper arm's, turned only by the elbow's 13°; the biceps's
    /// offset lies mostly along the humerus, and taken square to the
    /// forearm's axis directly it pointed 125° round (the twisted band).
    #[test]
    fn the_forearms_rings_start_from_the_upper_arms_anterior() {
        let arm_axis = Vector3::new(0.0, -1.0, 0.0);
        let tilt = 13.0_f64.to_radians();
        // Flexed toward the front (+x), and a little valgus (+z).
        let forearm_axis = Vector3::new(tilt.sin(), -tilt.cos(), 0.05).normalize();
        // The biceps's centroid: 150 mm down the humerus, 25 mm in front.
        let front = Vector3::new(0.025, -0.150, 0.0);
        let (u_arm, v_arm) = ring_frame(&arm_axis, &front, &arm_axis);
        let (u_forearm, v_forearm) = ring_frame(&arm_axis, &front, &forearm_axis);
        let between =
            |a: &Vector3<f64>, b: &Vector3<f64>| a.dot(b).clamp(-1.0, 1.0).acos().to_degrees();
        let axes = between(&arm_axis, &forearm_axis);
        assert!(
            between(&u_arm, &u_forearm) <= axes + 1e-9,
            "{}",
            between(&u_arm, &u_forearm)
        );
        assert!(
            between(&v_arm, &v_forearm) <= axes + 1e-9,
            "{}",
            between(&v_arm, &v_forearm)
        );
        assert!(u_forearm.dot(&forearm_axis).abs() < 1e-12);
        assert!((u_arm - Vector3::x()).norm() < 1e-12);
        // The construction before ST9: the offset square to the forearm's
        // axis alone, far round.
        let old = (front - forearm_axis * forearm_axis.dot(&front)).normalize();
        assert!(between(&u_arm, &old) > 60.0, "{}", between(&u_arm, &old));
    }

    #[test]
    fn the_rules_read_the_volumes_table() {
        let fat = fat_rule().unwrap();
        // R25a 2.1: the young lean men's upper-arm and forearm means.
        assert!(
            (fat.upper_arm_mean() - 5.46).abs() < 0.01,
            "{}",
            fat.upper_arm_mean()
        );
        let forearm: f64 = fat.values[1].iter().flatten().sum::<f64>() / 12.0;
        assert!((forearm - 2.59).abs() < 0.01, "{forearm}");
        let skin = skin_rule().unwrap();
        assert!(
            (skin.upper_arm_mean() - 1.41).abs() < 0.01,
            "{}",
            skin.upper_arm_mean()
        );
    }

    #[test]
    fn the_elbow_profile_thins_over_the_olecranon_and_not_the_epicondyle() {
        let mean = 5.46;
        let olecranon = elbow_fat(180.0, -12.0, mean);
        let medial = elbow_fat(270.0, 0.0, mean);
        let fossa = elbow_fat(0.0, -6.0, mean);
        // R25b M1, scaled: 0.0317, 0.478 and 0.423 of the upper-arm mean.
        assert!((olecranon - 0.0317 * mean).abs() < 1e-9, "{olecranon}");
        assert!((medial - 0.4781 * mean).abs() < 1e-9, "{medial}");
        assert!((fossa - 0.4226 * mean).abs() < 1e-9, "{fossa}");
        // Between the sites, the level's mean.
        let between = elbow_fat(225.0, 30.0, mean);
        assert!((between - 0.7159 * mean).abs() < 1e-9, "{between}");
    }

    #[test]
    fn the_olecranon_patch_is_behind_the_elbow() {
        assert!(olecranon_patch(180.0, 0.0));
        assert!(olecranon_patch(200.0, 20.0));
        assert!(!olecranon_patch(0.0, 0.0));
        assert!(!olecranon_patch(180.0, 40.0));
    }
}

/// The sleeve's membranous slide (soft-tissue rounds ST8 and ST9;
/// [`MembranousPairing`]): the layer body's nodes `tied` (each with its
/// area) held on its triangles `onto` by S T1, searched in the energy
/// (`searched`, with the folds' stiffness if `folds`) or on held planes
/// renewed at the start of every solve within `reach`; and, searched with
/// `guard`, its nodes `guarded` kept out of its triangles `against` beyond
/// [`MEMBRANOUS_GUARD`]. Node numbers are the layer body's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MembranousSlide {
    pub tied: Vec<(usize, f64)>,
    pub onto: Vec<[usize; 3]>,
    pub guarded: Vec<(usize, f64)>,
    pub against: Vec<[usize; 3]>,
    pub searched: bool,
    pub folds: bool,
    pub guard: bool,
    pub reach: f64,
}

impl MembranousSlide {
    /// Adds the slide to layer body `body` of `tissue`, paired in the
    /// present shape; how many nodes were paired each way.
    fn add(&self, tissue: &mut CoupledTissue, body: usize) -> Result<(usize, usize), CoupledError> {
        if !self.searched {
            let paired = tissue.add_layer_slide(
                body,
                &self.tied,
                &self.onto,
                InterfaceLaw::Sliding(MEMBRANOUS_LAYER),
                self.reach,
            )?;
            return Ok((paired, 0));
        }
        tissue.add_searched_layer_slide(
            body,
            &self.tied,
            &self.onto,
            InterfaceLaw::Sliding(MEMBRANOUS_LAYER),
            self.folds,
            self.guard.then_some(LayerGuard {
                lower: &self.guarded,
                upper: &self.against,
                depth: MEMBRANOUS_GUARD,
            }),
        )
    }
}

/// Soft-tissue round ST9 (`membranous:settled`): replaces the sleeve's
/// membranous bond of the first balance by its slide and guard
/// ([`MembranousSlide`]), paired where the balance left the layers, so that
/// the layer slides from the settled arm. Does nothing for another pairing
/// or once done; returns how many nodes were paired each way.
pub fn release_membranous(
    tissue: &mut CoupledTissue,
    facts: &mut SleeveFacts,
) -> Result<Option<(usize, usize)>, CoupledError> {
    let Some(slide) = facts.release.take() else {
        return Ok(None);
    };
    tissue.remove_layer_slides(facts.body)?;
    slide.add(tissue, facts.body).map(Some)
}

/// What the soft-tissue parts built.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoftFacts {
    pub skin: Option<SleeveFacts>,
    pub pads: Vec<crate::tissue_fat_pads::PadFacts>,
}

/// Builds the parts `parts` names into `tissue`, whose bodies are `infos`
/// (in the atlas pose, as built), on cubes of edge `spacing`.
pub(crate) fn add_soft(
    tissue: &mut CoupledTissue,
    arm: &Arm,
    bones: &[TissueBoneDefinition],
    infos: &[crate::tissue_arm::BodyInfo],
    parts: SoftParts,
    spacing: f64,
) -> Result<SoftFacts, CoupledError> {
    let carriers = infos
        .iter()
        .enumerate()
        .filter_map(|(index, info)| {
            biomech::geometry::mesh::TriangleMesh::new(
                tissue.surface_positions(index),
                info.triangles.clone(),
            )
            .ok()
            .map(|mesh| Carrier {
                index,
                name: info.name.as_str(),
                mesh,
            })
        })
        .collect::<Vec<_>>();
    let mut facts = SoftFacts::default();
    if parts.skin {
        facts.skin = add_skin(tissue, arm, bones, &carriers, spacing, parts.membranous)?;
    }
    if parts.pads {
        // The fossa fat is the volume's label, which lies inside the deep
        // fascia's envelope (ST4): no roof from the sleeve is needed.
        facts.pads = crate::tissue_fat_pads::add_pads(
            tissue,
            arm,
            bones,
            &carriers,
            spacing,
            f64::from(parts.pad_percent) / 100.0,
        )?;
    }
    Ok(facts)
}
