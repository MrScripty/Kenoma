//! What each stretch of each nerve is embedded in, and so what carries its
//! bed's ground (nerves round 4).
//!
//! Round 3 bound every node the bed grips to any body surface within the
//! nerve's radius plus [`super::TISSUE_REACH`]. Nodes bound only to the short
//! head of biceps then took ground offsets of −61 to +31 mm, because that
//! belly slides 3–6 cm up the humerus as it shortens. But the median nerve
//! slides independently of the biceps beside it (`buenogracia2022`,
//! abstract): a muscle belly a nerve lies beside is not its bed. So the
//! ground is now the tissue the nerve is anatomically **embedded in**, by
//! the table [`EMBEDDING`], one row per stretch of a line between two of its
//! stations, each with its anatomical statement and source:
//!
//! - [`Ground::Muscle`]: the nerve runs **through or within** a muscle the
//!   tissue model has a body for (the median nerve between the heads of
//!   pronator teres, which unite round it). Its nodes are bound to the
//!   surface points of those bodies only, by round 3's reach rule
//!   ([`super::TissueBinding`]);
//! - [`Ground::Fascia`]: the nerve lies in a fascial structure the model
//!   builds as a membrane (`crate::tissue_fascia`): the medial and lateral
//!   intermuscular septa with the neurovascular bundle along them, the
//!   brachial sleeve, the bicipital aponeurosis, the forearm's fascia;
//! - [`Ground::Stations`]: no structure the nerve lies in is in the model
//!   (the plexus, the axilla, a muscle that is not a body, an interval
//!   between two bellies), or the nerve lies on bone, so the bed is carried
//!   by the bones' stations, as in rounds 1 and 2.
//!
//! **The spiral groove (neurovascular round 3, R31a section 1).** Round 4
//! gave the radial nerve's groove stretch the triceps heads, reading Gray's
//! "in a groove … between the medial and lateral heads" as "within". By the
//! table's own rule that is *between* bellies, and the nerve's deep side is
//! bone: it lies on the humerus's periosteum in all 27 specimens of
//! `carlan2007` (abstract; 18 embalmed, 9 fresh-frozen), on periosteum in
//! 56 % and on medial-head fibres beside their origin in 44 % of 18
//! fresh-frozen specimens (`qawasmi2023rn`, abstract), and Gray puts the
//! groove between the heads' **bony origins** (p. 444) and "between the
//! Triceps and the humerus" (p. 943). The lateral head covers the nerve and
//! is joined to it only by loose tissue and, in 15 of 20 arms, a band at its
//! humeral attachment (`jenkins2021`, abstract). So the stretch is grounded
//! on the bones' stations. The lateral head's drag of round 4 (up to
//! +9.2 mm distally on the recorded curl, against the nerve's own proximal
//! slide there) is kept as a printed sensitivity
//! ([`super::TissueBinding::with_ground`]).
//!
//! **What carries a fascial ground** ([`Ground::carrier`]). The membranes'
//! nodes are not in a recording (`crate::tissue_recording` stores the
//! bodies' surfaces only), so their motion cannot be read. In the model's
//! construction (`crate::tissue_fascia`) each septum is bound to the
//! humerus along its bony edge (the supracondylar ridge), and the sleeve's
//! nodes are bound to the humerus at its top ring and over the epicondyles
//! and slide on the bodies **without friction**, so the bodies do not drag
//! the fascia along the arm. A fascial ground is therefore taken as the
//! bones' (**derived** from the model's construction, not measured): the
//! same bone-carried bed as [`Ground::Stations`], with the reason recorded.
//! The bicipital aponeurosis and the forearm's fascia are not built by
//! default (`crate::tissue_fascia::DEFAULT_PARTS`), so they fall back to the
//! stations in any case. A recording of the membranes' nodes would replace
//! this.
//!
//! Anatomy is from Gray's twentieth edition (`gray1918`, public domain, the
//! Internet Archive's text of its scan): the neurology pp. 934–944, the
//! brachial fascia and septa p. 442, pronator teres p. 446, the brachial
//! artery's relations p. 589. "Through or within" is read strictly: a nerve
//! that lies *on*, *beneath* or *between* bellies (the ulnar nerve across
//! the medial head of triceps, the superficial radial nerve beneath
//! brachioradialis, the musculocutaneous nerve between biceps and
//! brachialis) is not given the muscle as its ground (**judgement**, the
//! rule the lead set from `buenogracia2022`).

use super::NerveError;

/// A fascial structure a nerve lies in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fascia {
    /// The medial intermuscular septum itself, which the ulnar nerve
    /// pierces and lies behind (`crate::tissue_fascia`, `FasciaParts::septa`).
    MedialSeptum,
    /// The neurovascular sheath along the front of the medial septum, in
    /// the anterior compartment, which the median nerve shares with the
    /// brachial artery: held to the septum, not in it (`won2011`; R31a
    /// section 3). Carried as the septum is.
    MedialSheath,
    /// The lateral intermuscular septum where the radial nerve pierces it,
    /// and below it the interval between brachialis and brachioradialis,
    /// both attached to the septum (`FasciaParts::septa`; R31a section 3).
    LateralSeptum,
    /// The bicipital aponeurosis (lacertus fibrosus; `FasciaParts::lacertus`,
    /// off by default).
    Lacertus,
}

impl Fascia {
    pub fn name(self) -> &'static str {
        match self {
            Self::MedialSeptum => "medial intermuscular septum",
            Self::MedialSheath => "neurovascular sheath along the medial intermuscular septum",
            Self::LateralSeptum => {
                "lateral intermuscular septum at the piercing, then the brachialis–brachioradialis \
                 interval"
            }
            Self::Lacertus => "bicipital aponeurosis",
        }
    }
}

/// What a stretch of nerve is embedded in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// No structure the nerve lies in is in the model: the bones' stations.
    Stations,
    /// A fascial structure the model builds as a membrane.
    Fascia(Fascia),
    /// Within the muscle bodies named (tissue definition names).
    Muscle(&'static [&'static str]),
}

/// What moves a node's ground in the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carrier {
    /// The bone-carried bed between the stations (rounds 1 and 2).
    Bones,
    /// The surface points of the named bodies within reach of the node.
    Bodies(&'static [&'static str]),
}

impl Ground {
    /// What carries this ground in the model (see the module's "What
    /// carries a fascial ground").
    pub fn carrier(self) -> Carrier {
        match self {
            Self::Muscle(bodies) => Carrier::Bodies(bodies),
            Self::Stations | Self::Fascia(_) => Carrier::Bones,
        }
    }

    /// A short label, for reports.
    pub fn label(self) -> String {
        match self {
            Self::Stations => "stations (bones)".into(),
            Self::Fascia(f) => format!("{} (bones)", f.name()),
            Self::Muscle(bodies) => format!("within {}", bodies.join(" + ")),
        }
    }
}

/// One stretch of a line, from one station to another, and what it is
/// embedded in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Embedding {
    pub line: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub ground: Ground,
    /// The anatomical statement, as the source has it.
    pub anatomy: &'static str,
    /// Registry ids (`reference/sources/*.toml`), with pages.
    pub source: &'static str,
}

const NO_PLEXUS: &str = "the tissue model has no bodies or fascia round the plexus and the \
                         axilla (the brachial sleeve starts at 0.30 of the arm's length)";

/// The stretches of every line of the atlas nerves, in order along each.
pub const EMBEDDING: &[Embedding] = &[
    // The median nerve.
    Embedding {
        line: "median",
        from: "C7 root, leaving its foramen",
        to: "medial bicipital groove, with the brachial artery",
        ground: Ground::Stations,
        anatomy: "from the lateral and medial cords, its roots embracing the axillary artery; \
                  NO_PLEXUS",
        source: "gray1918 p. 938",
    },
    Embedding {
        line: "median",
        from: "medial bicipital groove, with the brachial artery",
        to: "medial to biceps, above the elbow",
        ground: Ground::Fascia(Fascia::MedialSheath),
        anatomy: "with the brachial artery down the arm, lateral and then medial to it, in the \
                  medial bicipital neurovascular sheath along the front of the medial septum \
                  (held to the septum, not in it); the artery lies on the medial head of \
                  triceps, the coracobrachialis insertion and brachialis (which the medial \
                  septum separates from triceps), overlapped by coracobrachialis and biceps and \
                  covered by the deep fascia; the nerve slides independently of biceps",
        source: "gray1918 pp. 442, 589, 938; won2011; buenogracia2022",
    },
    Embedding {
        line: "median",
        from: "medial to biceps, above the elbow",
        to: "between the heads of pronator teres",
        ground: Ground::Fascia(Fascia::Lacertus),
        anatomy: "at the bend of the elbow behind the lacertus fibrosus, separated from the \
                  joint by brachialis",
        source: "gray1918 p. 938",
    },
    Embedding {
        line: "median",
        from: "between the heads of pronator teres",
        to: "arch of flexor digitorum superficialis",
        ground: Ground::Muscle(&["pronator_teres"]),
        anatomy: "enters the forearm between the humeral and ulnar heads of pronator teres, \
                  separated from the ulnar artery by the ulnar head (between the heads in 72 of \
                  100 limbs, through the ulnar head in 11); the model's `pronator_teres` is the \
                  humeral head only, superficial to the nerve, so the bound nodes grip its roof \
                  and the ulnar head, the nerve's deep wall, is not a body",
        source: "gray1918 pp. 446, 938; caetano2017pt; sharma2022pt",
    },
    Embedding {
        line: "median",
        from: "arch of flexor digitorum superficialis",
        to: "end in the index finger",
        ground: Ground::Stations,
        anatomy: "beneath flexor digitorum superficialis on flexor digitorum profundus, then \
                  behind the transverse carpal ligament into the palm; neither muscle is a body \
                  of the tissue model",
        source: "gray1918 p. 938",
    },
    // Its anterior interosseous branch (not gripped: no cross-section).
    Embedding {
        line: "anterior_interosseous",
        from: "anterior interosseous origin",
        to: "on the interosseous membrane",
        ground: Ground::Stations,
        anatomy: "along the front of the interosseous membrane between flexor pollicis longus \
                  and flexor digitorum profundus, neither a body of the tissue model",
        source: "gray1918 p. 938",
    },
    // The ulnar nerve.
    Embedding {
        line: "ulnar",
        from: "C8 root, leaving its foramen",
        to: "medial to the brachial artery, upper arm",
        ground: Ground::Stations,
        anatomy: "from the medial cord, medial to the axillary artery; NO_PLEXUS",
        source: "gray1918 pp. 939-940",
    },
    Embedding {
        line: "ulnar",
        from: "medial to the brachial artery, upper arm",
        to: "arcade of Struthers",
        ground: Ground::Fascia(Fascia::MedialSeptum),
        anatomy: "medial to the brachial artery as far as the middle of the arm, where it \
                  pierces the medial intermuscular septum (in its middle third)",
        source: "gray1918 pp. 442, 940; won2011",
    },
    Embedding {
        line: "ulnar",
        from: "arcade of Struthers",
        to: "cubital tunnel (Osborne's band)",
        ground: Ground::Fascia(Fascia::MedialSeptum),
        anatomy: "behind the septum, obliquely across the medial head of triceps (on it, not \
                  within it) under the arcade of Struthers, to the groove between the medial \
                  epicondyle and the olecranon",
        source: "gray1918 p. 941; ferremartinez2023; patra2026",
    },
    Embedding {
        line: "ulnar",
        from: "cubital tunnel (Osborne's band)",
        to: "between the heads of flexor carpi ulnaris",
        ground: Ground::Stations,
        anatomy: "rests on the back of the medial epicondyle and enters the forearm between the \
                  two heads of flexor carpi ulnaris, which is not a body of the tissue model",
        source: "gray1918 p. 941",
    },
    Embedding {
        line: "ulnar",
        from: "between the heads of flexor carpi ulnaris",
        to: "end in the little finger",
        ground: Ground::Stations,
        anatomy: "on flexor digitorum profundus, covered by flexor carpi ulnaris, then Guyon's \
                  canal; no bodies of the tissue model",
        source: "gray1918 p. 941",
    },
    // The radial nerve and its branches.
    Embedding {
        line: "radial",
        from: "C7 root, leaving its foramen",
        to: "spiral groove",
        ground: Ground::Stations,
        anatomy: "the posterior cord's continuation, behind the axillary and upper brachial \
                  arteries, in front of the tendons of latissimus dorsi and teres major; \
                  NO_PLEXUS",
        source: "gray1918 p. 943",
    },
    Embedding {
        line: "radial",
        from: "spiral groove",
        to: "through the lateral septum",
        ground: Ground::Stations,
        anatomy: "winds round the humerus in a groove between the medial and lateral heads of \
                  triceps, between the heads' bony origins and between triceps and the humerus: \
                  on the periosteum (27 of 27; 56 %, or on medial-head fibres beside their \
                  origin, 44 %), covered by the lateral head (between, not within); only its \
                  posterior antebrachial cutaneous branch perforates the lateral head, at its \
                  humeral attachment",
        source: "gray1918 pp. 444, 943-944; carlan2007; qawasmi2023rn; jenkins2021",
    },
    Embedding {
        line: "radial",
        from: "through the lateral septum",
        to: "division",
        ground: Ground::Fascia(Fascia::LateralSeptum),
        anatomy: "pierces the lateral intermuscular septum through a defect of about 1 cm, \
                  wedged there with little mobility, and below it passes in the interval between \
                  brachialis and brachioradialis (both attached to the septum in front; between \
                  them, not within either) to the front of the lateral epicondyle",
        source: "gray1918 pp. 442, 943; tubbs2009; pirri2026",
    },
    Embedding {
        line: "posterior_interosseous",
        from: "division",
        to: "arcade of Frohse",
        ground: Ground::Stations,
        anatomy: "the deep branch in front of the lateral epicondyle, between brachialis and \
                  brachioradialis, to the supinator; no fascia of the model there",
        source: "gray1918 pp. 943-944",
    },
    Embedding {
        line: "posterior_interosseous",
        from: "arcade of Frohse",
        to: "supinator exit",
        ground: Ground::Stations,
        anatomy: "round the lateral side of the radius between the two planes of fibres of \
                  supinator, which is not a body of the tissue model",
        source: "gray1918 p. 944",
    },
    Embedding {
        line: "superficial_radial",
        from: "division",
        to: "emergence between brachioradialis and ECRL",
        ground: Ground::Stations,
        anatomy: "concealed beneath brachioradialis, then behind it (beneath the muscle, not \
                  within it)",
        source: "gray1918 p. 944",
    },
    Embedding {
        line: "superficial_radial",
        from: "emergence between brachioradialis and ECRL",
        to: "division into terminal branches",
        ground: Ground::Stations,
        anatomy: "beneath the tendon of brachioradialis, piercing the deep fascia about 7 cm \
                  above the wrist; the model's forearm fascia is off by default and ends at \
                  0.55 of the ulna",
        source: "gray1918 p. 944",
    },
    // The musculocutaneous nerve.
    Embedding {
        line: "musculocutaneous",
        from: "C6 root, leaving its foramen",
        to: "entry into coracobrachialis",
        ground: Ground::Stations,
        anatomy: "from the lateral cord, opposite the lower border of pectoralis minor; \
                  NO_PLEXUS",
        source: "gray1918 p. 935",
    },
    Embedding {
        line: "musculocutaneous",
        from: "entry into coracobrachialis",
        to: "lateral antebrachial cutaneous exit",
        ground: Ground::Stations,
        anatomy: "pierces coracobrachialis (not a body of the tissue model), passes obliquely \
                  between biceps and brachialis (between them, not within either) and pierces \
                  the deep fascia above the elbow lateral to the biceps tendon",
        source: "gray1918 p. 935",
    },
    // The axillary nerve (not gripped: no cross-section).
    Embedding {
        line: "axillary",
        from: "C5 root, leaving its foramen",
        to: "deltoid (anterior branch)",
        ground: Ground::Stations,
        anatomy: "from the posterior cord, through the quadrilateral space (bounded medially by \
                  the long head of triceps, not within it) and round the surgical neck beneath \
                  deltoid, which is not a body of the tissue model; NO_PLEXUS",
        source: "gray1918 pp. 934, 445",
    },
];

/// Expands the `NO_PLEXUS` mark in a row's anatomy.
pub fn anatomy(row: &Embedding) -> String {
    row.anatomy.replace("NO_PLEXUS", NO_PLEXUS)
}

/// The ground of each span of `line`, whose stations are `stations` in
/// order (span `k` from station `k` to `k + 1`). A line cut ahead of a
/// row's first station (`super::NerveFile::cut_at`) starts in that row. A
/// span no row covers is an error.
pub fn grounds_of(line: &str, stations: &[&str]) -> Result<Vec<(Ground, usize)>, NerveError> {
    let problem = |p: String| NerveError::Definition {
        line: line.into(),
        problem: p,
    };
    let spans = stations.len().saturating_sub(1);
    let mut grounds: Vec<Option<(Ground, usize)>> = vec![None; spans];
    for (index, row) in EMBEDDING.iter().enumerate() {
        if row.line != line {
            continue;
        }
        let Some(to) = stations.iter().position(|s| *s == row.to) else {
            continue;
        };
        let from = stations.iter().position(|s| *s == row.from).unwrap_or(0);
        if from >= to {
            return Err(problem(format!(
                "the embedding's stretch `{}` → `{}` runs backwards",
                row.from, row.to
            )));
        }
        for g in &mut grounds[from..to] {
            if g.is_some() {
                return Err(problem(format!(
                    "the embedding's stretches overlap at `{}`",
                    row.from
                )));
            }
            *g = Some((row.ground, index));
        }
    }
    grounds
        .into_iter()
        .enumerate()
        .map(|(k, g)| {
            g.ok_or_else(|| {
                problem(format!(
                    "no embedding covers `{}` → `{}`",
                    stations[k],
                    stations[k + 1]
                ))
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nerves::NerveFile;

    #[test]
    fn the_embedding_covers_every_atlas_line_once_in_order() -> Result<(), NerveError> {
        let file = NerveFile::atlas()?;
        for line in &file.lines {
            let names: Vec<&str> = line.stations.iter().map(|s| s.name.as_str()).collect();
            let rows: Vec<&Embedding> = EMBEDDING.iter().filter(|r| r.line == line.name).collect();
            // Each row starts where the last ended, from the first station
            // to the last.
            assert_eq!(rows.first().map(|r| r.from), names.first().copied());
            assert_eq!(rows.last().map(|r| r.to), names.last().copied());
            for pair in rows.windows(2) {
                assert_eq!(pair[0].to, pair[1].from, "{}", line.name);
            }
            let grounds = grounds_of(&line.name, &names)?;
            assert_eq!(grounds.len(), names.len() - 1);
        }
        // No row names a line the atlas does not have.
        for row in EMBEDDING {
            assert!(
                file.lines.iter().any(|l| l.name == row.line),
                "{}",
                row.line
            );
        }
        Ok(())
    }

    #[test]
    fn a_cut_line_starts_in_the_row_it_was_cut_in() -> Result<(), NerveError> {
        let file = NerveFile::atlas()?.cut_at("ulnar", "medial cord")?;
        let line = file
            .lines
            .iter()
            .find(|l| l.name == "ulnar")
            .ok_or_else(|| NerveError::Definition {
                line: "ulnar".into(),
                problem: "no such line".into(),
            })?;
        let names: Vec<&str> = line.stations.iter().map(|s| s.name.as_str()).collect();
        let grounds = grounds_of("ulnar", &names)?;
        assert_eq!(grounds[0].0, Ground::Stations);
        assert_eq!(grounds[1].0, Ground::Fascia(Fascia::MedialSeptum));
        Ok(())
    }

    #[test]
    fn a_gap_or_an_overlap_is_refused() {
        assert!(grounds_of("median", &["C7 root, leaving its foramen", "nowhere"]).is_err());
        assert!(grounds_of("no such line", &["a", "b"]).is_err());
    }

    #[test]
    fn only_a_muscle_ground_is_carried_by_bodies() {
        for row in EMBEDDING {
            match (row.ground, row.ground.carrier()) {
                (Ground::Muscle(a), Carrier::Bodies(b)) => assert_eq!(a, b),
                (Ground::Muscle(_), _) | (_, Carrier::Bodies(_)) => panic!("{row:?}"),
                _ => {}
            }
        }
    }

    #[test]
    fn every_muscle_ground_is_a_body_of_the_tissue_model() -> Result<(), Box<dyn std::error::Error>>
    {
        let tissue = crate::tissue_definition::TissueDefinition::atlas()?;
        for row in EMBEDDING {
            if let Ground::Muscle(bodies) = row.ground {
                for body in bodies {
                    assert!(tissue.muscle(body).is_some(), "{} names `{body}`", row.line);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn every_source_is_registered() {
        let registry = [
            include_str!("../../../../reference/sources/muscle-anatomy.toml"),
            include_str!("../../../../reference/sources/nerves.toml"),
            include_str!("../../../../reference/sources/arm-connective-tissue.toml"),
            include_str!("../../../../reference/sources/bone-tissue.toml"),
            include_str!("../../../../reference/sources/arm-muscle-geometry.toml"),
            include_str!("../../../../reference/sources/r31a.toml"),
        ]
        .concat();
        for row in EMBEDDING {
            assert!(!row.source.is_empty(), "{row:?}");
            for part in row.source.split(';') {
                let id = part.split_whitespace().next().unwrap_or_default();
                assert!(
                    registry.contains(&format!("[{id}]")),
                    "`{id}` is not registered"
                );
            }
            assert!(!anatomy(row).contains("NO_PLEXUS"));
        }
    }
}
