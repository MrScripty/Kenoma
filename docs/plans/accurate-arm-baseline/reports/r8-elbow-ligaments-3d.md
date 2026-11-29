# R8: the elbow's ligaments, capsule and cartilage as deformable solids

Collected on 2026-11-14 by a delegated literature task, ahead of issue I39, which replaces the line-bundle ligaments of `crates/biomech/src/joint/ligament.rs` with anatomically shaped deformable bodies. The report extends R3 (`r3-joint-ligament-cartilage.md` and its staging files in `reference/_staging/joints/`) and does not repeat it. Where R3 already holds a value that a builder needs, the value is named here with its source id and is not copied into the new tables.

**How to read the labels.** Every number was read in this session, in the source named. Each source's read depth is in the registry (`reference/sources/elbow-ligaments-3d.toml`, plus the entries it cites in `joints.toml`, `real-joints.toml`, `elbow-attachments.toml` and `muscle-anatomy.toml`):

- `full`: the body text and tables were read.
- `abstract`: only the indexed abstract was read.
- `registry`: only the bibliographic record was read.
- `not read`: a lead that was located but could not be read.

In the tables, `secondary` marks a number read in one paper that attributes it to another. A number from an abstract is a lead, not a measured input (`reference/sources/README.md`). This report's own reasoning is marked **(inference)**. Choices a builder would have to make that no source supports are marked **(constructed)**. No code, chapter, plan or issue file was changed. No figure was digitised.

**Second pass (same day).** The repository owner supplied the full texts of nine papers that the first pass could read only as abstracts or not at all: `hoshika2019`, `ciccotti2014`, `erickson2019`, `fukai2022`, `noriego2023`, `pan2019` (read in Chinese), `kork2024`, `wang2023capsule` and `martin1958`. All nine are now `full` in the registry, their table rows are upgraded or added, and the statements below that they change are revised. Where a full text changed a number or a conclusion, the text says so.

| Table | Rows | Contents |
|---|---|---|
| `reference/measurements/i_elbow_ligament_geometry.csv` | 222 | Footprints, length, width and thickness along each structure, fibre direction, layering, behaviour with flexion and forearm rotation. Covers the medial complex, capsule, lateral complex, annular and quadrate ligaments, and the proximal interosseous membrane. The `side` column groups the rows. |
| `reference/measurements/i_elbow_ligament_material.csv` | 82 | Ligament and capsule material: elbow tissue and whole-bundle tests, knee MCL, shoulder and hip analogues, constitutive fits, viscoelasticity, in situ strain. |
| `reference/measurements/i_elbow_cartilage.csv` | 37 | Cartilage thickness (elbow) and material (analogues). |
| `reference/measurements/i_elbow_fe_ligament_models.csv` | 104 | What published finite-element elbow models used for ligaments, capsule, cartilage, mesh, contact and validation. |
| `reference/measurements/i_elbow_ligament_validation.csv` | 118 | Laxity, stiffness, ligament strain, contact area and pressure, and in vivo joint opening, each with structure state, angle and load. |

All five tables use the R7 columns (`quantity, value_printed, unit_printed, spread_printed, si_value, si_spread, si_unit, n, population, method, locator, source_id, read_depth, notes`). Some add a `structure` column (and `side`, `flexion_deg`); the FE table adds `model`, and the validation table adds `target, structure_state, load`.

## Summary and recommendation per structure

Confidence is in the numbers a builder would use, not in the anatomy described in words.

| Structure | How to build it | Key numbers (source) | Confidence |
|---|---|---|---|
| **MCL anterior bundle (AB)** | Fibre-reinforced solid. It is bonded to bone over two footprints, a humeral disc and a tapering ulnar strip. Its deep face is tied to the capsule. Its superficial face slides under the flexor–pronator tendons. The fibre field twists so that recruitment follows from where each fibre arises relative to the flexion axis, with no imposed slack arcs. | Origin 25–35 mm², centre about 8.5 mm distal and 7.8 mm anterior of the epicondyle apex (camp2018, ikezu2020; R3 frangiamore2018). Ulnar strip from 3–4 mm below the articular margin, about 30 mm long (camp2018, farrow2011, munshi2004), 33–36 mm measured from the joint line (erickson2019); only its proximal third carries valgus load (erickson2019). Length 21.8 ± 3.3 mm at 90° (ikezu2020). Width 3.9 / 4.8 / 6.5 mm proximal / middle / distal (ikezu2020). Thickness 2.5 mm (1.9–3.5) (husarik2010 abstract; ikezu2020; potau2026) | **High** for footprints and length (three or more full-text studies). **Moderate** for thickness, which clusters by method. |
| **MCL posterior bundle (PB)** | Thin fan. Either a separate solid or a fibre-reinforced thickening of the posteromedial capsule; in half of elbows it cannot be separated from the capsule. | Footprints: humeral 19–26 mm², ulnar 11–18 mm² on the medial olecranon margin. Length 13–16 mm. Width 4.4 → 6.9 mm. Thickness 1.0–1.5 mm (ikezu2020, camp2018, gray1918) | **Moderate**. The ulnar footprint is placed from a description in words; no coordinates exist. |
| **Transverse ligament** | Thin band, olecranon to coronoid, fused into the distal half of the AB. | Thickness 1.3 mm (potau2026). Cutting it leaves joint stiffness unchanged (solitro2021) | **Low**, but it matters little mechanically. |
| **RCL** | The thickened anterosuperior fan of one lateral capsulo-ligamentous sheet. No bony insertion: it fans into the annular ligament. | Origin 44.3 mm², centre 6.6 mm anterior, 5.6 mm distal and 1.6 mm deep to the lateral epicondyle (bernholt2020). Length 16.9 mm, width 5.8 mm (kim2002). Thickness about 2 mm (1.9–2.5) (husarik2010 abstract; potau2026) | **Moderate** (one 3-D digitiser study, n = 10, plus one large dissection series). |
| **LUCL** | The thickened posterior edge of the same sheet, running to the supinator tubercle. Optional or thin: it is complete in only about 20–100 % of elbows, depending on the series. | Origin 16.6–26.0 mm², 9.8–10.7 mm distal to the epicondyle. Insertion 13.6–22.9 mm² at the supinator tubercle, 24.4 mm below the radiocapitellar line (bernholt2020; camp2019 abstract); 14.8 ± 7.2 mm wide there (noriego2023). Width 3.3 mm at its midpoint (kim2002). Thickness 1.26 ± 0.36 mm by calliper (noriego2023, n = 54), 1.2–2.3 mm in vivo, up to 3 mm excised (stewart2009, husarik2010, potau2026). Length 44.1 / 48.5 / 46.8 mm at 0 / 90 / 130° (noriego2023) | **Moderate** for the footprints and thickness; **low** for length, where the two sources differ by 30 % and neither defines its end points. |
| **Lateral capsulo-aponeurotic membrane** | One sheet that carries RCL, LUCL and capsule together, bonded to the annular ring, its outer face continuous with the supinator and extensor aponeuroses. Capsule and supinator aponeurosis merge only proximal to the radial head. | 4.8 ± 1.2 mm thick by micro-CT, against 1.3 mm in front of it and 2.5 mm behind it (fukai2022). Humeral attachment 9.1 ± 1.1 mm wide below the EDC/EDM origin, 2.8–3.7 mm elsewhere (fukai2022) | **Moderate** (one full text, n = 20, embalmed, elderly; corroborated by nimura2024 and noriego2023's plastinated sections, 3.05 mm for the whole layer at the epicondyle). |
| **Annular ligament** | Ring of about 279° on the radial head, in three strata: capsule inside, annular band, lateral-ligament fibres outside. Attached to the anterior notch margin and, posteriorly, to a ridge 2–3 mm behind the notch. Its inner face slides on the radial head. Its lower part posteriorly is the capsule's "deep band", attached lower on the floor of the bicipital fossa; its lowest edge is a thin, loosely attached layer on the neck. | Notch arc 81.3 ± 11.0° (traverso2026), so the ring covers about 279° (our arithmetic). Height 9.5 ± 1.4 mm (barnes2018, abstract). Thickness 2.1 mm by calliper, 1.0 mm by MRI (potau2026; husarik2010). Ulnar attachment centred 17.3 mm above the supinator tubercle (bernholt2020). Strata, posterior ridge and lower edge in words (martin1958, n = 30) | **Moderate** for arc and thickness; **low** for the funnel shape (described in words, no dimensions). |
| **Quadrate ligament** | Thin quadrilateral sheet below the ring, from the distal margin of the radial notch to the medial radial neck. **Optional**: one full text finds no ligament there. | 11 × 8 × 1 mm; taut at 95° supination and 30° pronation (tubbs2006, now full; spinner1970, now full). Martin 1958 (n = 30) found only a thin fibrous layer, "scarcely" a ligament | **Low to moderate** (two full texts measure it, n = 60 and 50; a third, n = 30, finds none). |
| **Anterior capsule** | Continuous thin sheet, not discrete bands, between the humeral line of Kamineni 2015 / Gray and the coronoid line. Zero-load shape near 70–80° flexion **(inference)**. | Humeral synovial line: kamineni2015 (R3). Ulnar line 6 mm below the coronoid tip, 6–12 mm deep (shimura2016 abstract; nimura2024); on the sublime tubercle 6.2–7.3 mm wide, reaching the cartilage edge (hoshika2019). Thickness 1.3 ± 0.4 mm over the humeroradial joint (fukai2022). Capsule least tense at 70–80° (odriscoll1990, gallay1993 abstracts) | **Moderate** for the lines; **low to moderate** for thickness (one region, embalmed). |
| **Posterior capsule** | Continuous sheet around the olecranon fossa to the olecranon. | Olecranon footprint 1.5 ± 0.3 cm², about 22 × 7 mm, starting 4 mm from the tip (barco2017; wegmann2022; yamamoto2026). Thickness 2.5 ± 0.9 mm under the anconeus, i.e. posterolaterally (fukai2022); about 2 mm by ultrasound (hogan1994 abstract) | **Moderate** for the ulnar end (three full texts); **low** for the humeral line (words only) and for the thickness over the olecranon fossa (not measured). |
| **Proximal interosseous membrane** | Keep the atlas sheet (BodyParts3D 4.0 FJ1476) and thicken a dorsal oblique accessory cord. The palmar oblique cord is optional. | DOAC at 61–64 % of bone length from distal, 9 mm wide, 2.9–4.7 mm thick (carrillo2020; mcginley2004 abstract). Oblique cord in about half of forearms (tubbs2007, R3) | **Moderate**. |
| **Ligament material** | Uncoupled, nearly incompressible, transversely isotropic Weiss–Maker law. Knee shape constants; fibre magnitude calibrated to elbow whole-bundle stiffness. Optional quasi-linear viscoelasticity. | C1 1.44 MPa, C4 48, λ* 1.062, K = 100 C1 (knee MCL; ellis2006 quoting Gardiner & Weiss). C5 chosen so that C5 × A_mesh / L ≈ 72 N/mm for the AB, i.e. C5 ≈ 1,500 N ÷ A_mesh **(constructed)** | **Low**. The only elbow tissue test (smith2019) is abstract-level. The law is borrowed from the knee. |
| **Capsule material** | Isotropic, nearly incompressible hyperelastic sheet. | C1 ≈ 0.3 MPa, C2 ≈ 8, or E 2–5 MPa (glenohumeral capsule: voycheck2010 abstract, moore2010 full). The only FE elbow capsule uses neo-Hookean C10 1.44 MPa, the same value as its ligaments and an assumption, not a fit (wang2023capsule) | **Very low**: no elbow data exist. Cutting the capsule with ligaments intact does not change laxity (nielsen1999, abstract). |
| **Cartilage** | Variable-thickness solid layer bonded to bone, at least 3 elements through its thickness, frictionless contact. Nearly incompressible neo-Hookean solid at its short-time modulus. | Thickness: Miyamura regional values (miyamura2019, now with appendices; miyake2026). E ≈ 10 MPa, ν ≈ 0.49, sensitivity 5–40 MPa (knee and hip analogues; elbow FE practice) | **High** for thickness (elbow, laser-validated to 0.02 mm). **Low** for material (no elbow constants). |

**In one line:** the shape of every elbow ligament except the annular ligament's funnel and the ulnar ends of the posterior bundle and transverse ligament can now be built from measured numbers; the funnel is described in words (martin1958) but not dimensioned. The ligaments' stiffness cannot. It has to be calibrated to whole-bundle and whole-joint measurements, using a knee-derived constitutive form, and the capsule's stiffness has to be declared as an assumption.

The finite-element literature gives no model to copy (section 4). Most elbow FE models read build their ligaments as CAD solids "from the literature", with an isotropic linear-elastic law of 50–366 MPa. One Tianjin group (pan2019, wang2023capsule) uses an isotropic hyperelastic law with a shear modulus of 2.88 MPa and no fibre direction; one preprint (kork2024) segments two ligament masks from MRI but keeps a linear law. None was validated beyond a trend, a qualitative comparison or an uncited "experimental" row (xu2022).

## 1. Geometry

### 1.1 Medial collateral ligament complex

R3 holds the Camp 2018 footprints and lengths (`reference/_staging/joints/ligaments.csv`). The new full-text data come from Ikezu 2020 (n = 44, embalmed, 82 y), Potau 2026 (n = 6, fresh-frozen, 86 y), Farrow 2011, Acosta 2019, Barco 2017, Gong 2025 and Solitro 2021, and from the re-read Gray 1918 and Nimura 2024.

**Anterior bundle.**

- **Origin.** On the anteroinferior surface of the medial epicondyle, never on the condyle; only the medial 20 % of the epicondyle is free of it (odriscoll1992, abstract).
  - Area 24.8 ± 8.5 mm² (ikezu2020), against 32.3 (camp2018), 45.5 (dugas2007, abstract) and 17.0 mm² (frangiamore2018, secondary).
  - The spread reflects how much blended tissue is outlined.
- **Ulnar insertion.**
  - Begins 3–4 mm distal to the articular margin (munshi2004, abstract). Its ventral edge lies 13.7 ± 2.5 mm from the coronoid tip (rausch2019, abstract, n = 86).
  - A bony ridge runs 24.5 mm distally from the sublime tubercle. The soft-tissue footprint is 29.2 mm long and the whole ligament 53.9 mm (farrow2011, abstract).
  - Footprint area is 79.9 (ikezu2020, separable part), 127.8 (dugas2007), 187.6 (camp2018) or 216.9 mm² (Dutton via ikezu2020), depending on whether the distal taper is counted.
  - Measured from the ulnohumeral joint line, the footprint is 33.4 ± 3.4 and 36.1 ± 2.0 mm long in two groups of male arms (erickson2019, full, n = 15). Releasing its distal third, then its middle third, changed gapping under 5 N·m at no angle from 30 to 120° (9 arms); releasing the proximal third as well opened the joint at 30–90°. With the proximal third released first, 3 of 6 ligaments avulsed (erickson2019). The distal strip can therefore be a thin, lightly loaded attachment **(inference)**.
- **Width along the bundle.** 3.9 ± 0.7 / 4.8 ± 0.9 / 6.5 ± 1.2 mm proximal / middle / distal (ikezu2020, Table 3). Dugas gives 6.8 / 6.8 / 9.2 and Otoshi 8.3 / – / 11.7 mm (both secondary via ikezu2020). Every source agrees that the bundle widens toward the ulna.
- **Thickness.** This was the main gap in R3. The values cluster by method:

  | Thickness (mm) | Method, population | Source |
  |---|---|---|
  | 1.30 ± 0.26 | ultrasound, superficial layer only, 30°, 13 young adults | gong2025 (full) |
  | 1.9 ± 0.4 | calliper, mid-substance, embalmed, n = 44 | ikezu2020 (full) |
  | 2.5 median (90th percentile 3.5) | 1.5 T MRI, 60 volunteers aged 22–51 | husarik2010 (abstract) |
  | 3.3 ± 0.7 | calliper on excised ligament, fresh-frozen, n = 6 | potau2026 (full) |
  | 4.82 ± 1.32 / 6.15 ± 1.57 | ultrasound at the midportion, nondominant / dominant elbow, 368 professional pitchers | ciccotti2014 (full) |
  | 4.1–6.3 | stress ultrasound, other pitcher series | nazarian2003, atanda2016 (abstracts) |

  **Use 2.5 mm at mid-substance, range 1.9–3.5.** The pitcher values include hypertrophy (1.3 mm between the two arms of the same men). gong2025 says these series also measure down to the cortex; Ciccotti's methods say only "at its midportion", so that explanation is gong2025's, not confirmed.
- **Cross-section check.** Width 5–7 mm × 2.5 mm gives 12–18 mm² (our arithmetic). That is well below the 39.1 ± 11.2 mm² that R3 took from beason2025. Treat 39 mm² as an upper bound until Beason's ultrasound formula is checked (section 8).
- **Fibre direction and recruitment.**
  - Anterior band about 10° and posterior band about 24° in lateral view (yoshida2017, abstract; its reference axes were not read).
  - No fibre is isometric; the smallest length change is 2.8 ± 1.2 mm (armstrong2004, abstract).
  - In vivo CT (miyake2012, abstract): fibres arising on the flexion axis are isometric; those arising proximal to it are taut only in extension, those distal to it only in flexion. Medial origins map to the posterior part of the tubercle and lateral origins to the anterior part.
  - The posterior band's strain rises linearly with flexion while the anterior band's barely changes (jackson2016, abstract).
  - Anterior and posterior band lengths cross at 60–75° (matsuura2021, abstract).
  - **For a solid (inference):** give the fibre field this twist and let the atlas bones' flexion axis decide which fibres are taut. The present per-band slack arcs (`elbow-spec.toml`, taken from Terzini's model targets) then become a check, not an input.
- **Layering.**
  - The AB cannot be separated from the flexor–pronator common tendon in 47 % of elbows (ikezu2020).
  - The PT–FDS and FDS–FCU septa, the medial brachialis tendon and the deep FDS and FCU aponeuroses form one tendinous complex over the capsule, and the AB is its grossly separable part (nimura2024; hoshika2019, both full). The complex's ulnar attachment is 26.4 ± 1.3 mm long along its anterior border (hoshika2019, n = 17).
  - Proximal to the joint line the capsule is separated from the complex by a synovial reflection; distal to it the two merge and insert together on the sublime tubercle through fibrocartilage (hoshika2019, histology).
  - The FCU covers the ligament, alone at 120° (davidson1995, abstract).
  - **For a solid (inference):** tie the AB to the capsule on its deep face distal to the joint line only, and let it slide under the flexor–pronator muscles on its superficial face. The measured dimensions describe only the separable part.
- **Mass.** 0.47–0.69 g excised (potau2026). It is a check on mesh volume once a density is sourced.

**Posterior bundle.**

- **Ulnar insertion.** In words only: triangular, from the lower back part of the medial epicondyle to the medial margin of the olecranon (gray1918), forming the floor of the cubital tunnel (acosta2019). No coordinates were found.
- **Footprints.** Humeral 18.7 ± 3.5 and ulnar 10.8 ± 2.3 mm² (ikezu2020), against 25.9 and 15.8 mm² (camp2018).
- **Dimensions.** Length 12.6 ± 2.2 mm at 90° (ikezu2020); 15.0–16.4 mm over 0–90° (camp2018). Width 4.4 / 4.7 / 6.9 mm, a fan. Thickness 1.0 ± 0.3 mm (ikezu2020); MRI median 1.0 mm (husarik2010); 2.1 mm (potau2026).
- **Separability.** A separate bundle in only 50 % of elbows; in 27 % it cannot be told from the capsule (ikezu2020).
- **Behaviour.** Near-isometric up to 90° and tight beyond (R3). Under 3 N·m varus at 30° it carries the largest strain while the AB is slack (babasiz2026, abstract).

**Transverse ligament.**

- Bridges olecranon and coronoid and receives a few fibres from the epicondyle (gray1918, acosta2019).
- Always continuous with the AB, entering its distal half in 73 % of elbows (kimata2019, abstract). Thickness 1.3 ± 0.4 mm (potau2026).
- Cutting it leaves joint stiffness at 90° unchanged at 1.52 ± 0.51 N·m/° and widens the neutral zone by 0.38–0.77° (solitro2021).

### 1.2 Lateral complex, annular and quadrate ligaments

- **The lateral side is one structure, not three cords.**
  - Fukai 2022 and Nimura 2024 (both full) describe the "lateral collateral ligament" as a capsulo-aponeurotic membrane: capsule fused with the supinator aponeurosis proximal to the radial head, 4.8 ± 1.2 mm thick, against 1.3 ± 0.4 mm for the capsule in front of it and 2.5 ± 0.9 mm behind it under the anconeus (micro-CT, 1 × 1 cm regions, n = 20). Distal to the radial head supinator muscle separates the two layers. In this description the LUCL is the membrane's posterior edge, where the deep aponeuroses of EDC/EDM and ECU join it by dense tissue; the ECRB aponeurosis is only loosely attached (fukai2022).
  - The membrane attaches through fibrocartilage on the epicondyle, widest (9.1 ± 1.1 mm) below the EDC/EDM origin and 2.8–3.7 mm elsewhere; on the ulna it attaches widely on the lateral coronoid and at the posteroproximal and posterodistal radial notch (fukai2022).
  - Imatani 1999, Seki 2002 and Barnes 2018 (abstracts) describe a layered Y-shaped complex. Martin 1958 (full) describes three strata over the radial head (see the annular ligament below).
  - kim2002 (full, 71 embalmed elbows) found a complete LUCL reaching the supinator crest in only 20 %: 66 % end on the annular ligament and 14 % have none.
  - bernholt2020, potau2026, noriego2023 (54 of 54 analysed) and camp2019 (abstract) found a LUCL in every specimen. In noriego2023's plastinated sections it can be told from the annular ligament only distal to the middle of the radial head, and at the epicondyle it forms one 3.05 ± 1.10 mm layer with the RCL and the extensor tendon. The difference between series is probably definition and sample **(inference)**.
  - **Build one lateral sheet bonded to the annular ring, with a thickened RCL fan and a thinner LUCL strip.**
- **RCL.**
  - Footprint and centre (bernholt2020, Table 3, n = 10 male, 3-D digitiser): as in the summary table, plus 12.7 mm proximal to the radiocapitellar line.
  - Shape: narrowest at its origin, fanning onto the annular ligament (kim2002), and covering the lateral 25 % of the radial head (wegmann2015, abstract).
  - Behaviour with flexion is disputed: isometric (morrey1985, moritomo2007, abstracts); +8 % from 0° to 90° (kim2002, measured to the annular ligament); taut in extension (potau2026). Treat it as near-isometric and let the bone geometry decide.
- **LUCL.**
  - Origin 16.6 mm² at 7.1 mm anterior and 9.8 mm distal to the epicondyle (bernholt2020), or 26.0 mm² at 10.7 mm distal (camp2019, abstract).
  - Ulnar footprint 13.6 mm², centred 2.4 mm proximal and 1.4 mm anterior to the supinator tubercle; the tubercle itself lies 26.8 mm below the radiocapitellar line (bernholt2020).
  - Length 63.5 ± 8.5 mm (kim2002), or 44.10 ± 7.20 / 48.50 ± 6.82 / 46.76 ± 6.46 mm at 0 / 90 / 130° (noriego2023, full, n = 54, calliper). Neither paper defines its end points beyond origin and insertion, so the 30 % difference is unexplained; R8's first pass put it down to different end points, which the full text does not confirm.
  - Width at the ulnar insertion 14.77 ± 7.15 mm, against kim2002's 3.3 mm at the midpoint: the strip fans onto the crest **(inference)**. Thickness 1.26 ± 0.36 mm by calliper, 1.82 ± 0.75 mm at the insertion in plastinated sections, 1.3 mm by ultrasound and 2.21 mm by MRI (noriego2023); 3.0 ± 0.3 mm excised (potau2026).
  - Inserts on the supinator crest deep to the supinator, separately from the annular ligament in 36.4 %, fused with it in 40 % and joined to it by membrane in 23.6 % (noriego2023).
  - Slack in extension, tight in flexion (most sources). Longest at 90°: 9 % shorter at 0° and 3.6 % shorter at 130° (noriego2023; our arithmetic); under manual varus its tension is greatest at 90°, and it tightens with supination (noriego2023). Proximal-fibre strain starts near 32° and peaks at 50–60° (takigawa2005, abstract).
- **Annular ligament.**
  - Arc and height as in the summary. The inner central surface is fibrocartilage with no synovium (tenhave2025), so it can be a sliding contact on the radial head.
  - Superior and inferior oblique bands are 3.6–3.9 mm wide (barnes2018, abstract). Barnes places the inferior band on the anterior proximal ulna, where bozkurt2005 (abstract, R3) put it on the supinator crest.
  - Under 1–3 kg of traction at 90° it lifts 0.1–1.4 mm off the radial head, most in supination (mingo2025, full, n = 25). This is a compliance check for the ring.
  - **Structure (martin1958, full, 30 dissections, 40 dried ulnae).** Three strata. Inside is the joint capsule, continuous with the elbow capsule. In the middle is the annular band, broader and stronger behind than in front: anteriorly a single band on the anterior notch margin; posteriorly, in many specimens, on a rough ridge 2–3 mm behind the notch, single in half the specimens and split into 2–4 slips in the rest, with a posterior attachment up to 2.5 cm long in some. Outside, the lateral ligament fans over the band.
  - **The funnel shape is described but not measured.** Martin's account of the lower part: posteriorly the capsule forms a separate "deep band" that attaches lower, on the floor of the bicipital fossa, and makes up most of the part that grips the neck; anteriorly the band follows the anterior notch margin, which slopes downward and backward. The lowest edge is a thin layer over the synovial reflection, easily detached from the neck and twisted by rotation; no fibres encircle the neck. No dimensions are given. The radial head escapes beneath the distal margin in 11 of 12 simulated Monteggia injuries (tada2026), which is indirect evidence that the distal margin matters.
  - Taut and slack with rotation (martin1958): neither part is tense in mid-pronation; the posterior part (especially the deep band) tightens in pronation and the anterior part in supination. Martin attributes this to the radial head being 1–1.5 mm longer anteroposteriorly than transversely.
- **Quadrate ligament.** Two full texts agree on placement: from the lateral ulna just below the radial notch to the medial radial neck just below the articular margin, in line with the bicipital tuberosity.
  - Spinner: the anterior border is denser, taut in supination; the posterior border taut in pronation.
  - Tubbs: uniform thickness. Cutting it adds 12° of supination and 6° of pronation.
  - Hayami 2017 (full): it restrains posterior displacement of the radial head.
  - **Contradiction.** Martin 1958 (full, n = 30) found no structure that warrants the name, only a thin fibrous layer over the synovial recess. The same taut-in-supination / taut-in-pronation pattern that Spinner gives for the quadrate's borders, Martin gives for the annular ligament's anterior and posterior parts. Treat the quadrate sheet as optional and thin **(inference)**.
- **Accessory ligaments.** barnes2018 (abstract) describes an accessory lateral collateral ligament without frequency or dimensions. Martin 1958 describes two accessory parts of the outer stratum:
  - posterior: fibres of the lateral ligament crossing the annular band to a tubercle on or just in front of the supinator crest about 1 cm below the radial notch, "in most instances"; this is the LUCL of later authors (noriego2023 cites Martin's name for it, the posterior accessory annular ligament);
  - anterior: a flat band about 3 mm wide from the coronoid, 2–3 mm in front of the annular band, into the band's lower part, present "in nearly every specimen".
  - Treat both as thickenings of the lateral sheet, not as their own solids **(inference)**.

### 1.3 Capsule

- **Anterior.**
  - Humeral line: the inner synovial double arch over the coronoid and radial fossae (kamineni2015, R3) is the only measured line. Gray adds the outer fibrous attachment in words.
  - Ulnar line: about 6 mm below the coronoid tip, 6.1 mm deep medially and 11.9 mm laterally (shimura2016, abstract, the primary source of R3's secondary nimura2024 numbers).
  - On the sublime tubercle, under the flexor complex, it attaches 6.4 ± 0.5 mm wide at the complex's anterior border, 6.2 ± 0.4 mm at its posterior border and 7.3 ± 0.6 mm at the tubercle's tip, and reaches the cartilage edge (bare strip about 0–1 mm) (hoshika2019, full, n = 17; the abstract's single "7 mm" is the maximum).
  - Thickness 1.3 ± 0.4 mm over the capitellum and trochlea, in front of the lateral membrane (fukai2022, full).
  - Fibres run in three sets: superficial oblique, middle vertical, deep transverse (gray1918).
  - It is the region of the joint richest in elastic fibre (luhmann2022, abstract).
- **Posterior.**
  - Humeral line, in words: behind the capitellum, close to the medial trochlear margin, along the margins of the olecranon fossa and onto the back of the lateral epicondyle (gray1918, barco2017).
  - Olecranon footprint: three full texts agree (barco2017, wegmann2022, yamamoto2026).
  - At 90° in vivo the capsule lies 8.9–9.6 mm from the deepest point of the fossa, with the fat pad between (yamamoto2026).
  - Thickness: 2.5 ± 0.9 mm under the anconeus, behind the lateral membrane (fukai2022, full). The capsule over the olecranon fossa itself was not measured in any full text read; ultrasound gives about 2 mm (hogan1994, abstract).
- **Lateral.** Part of the capsulo-aponeurotic membrane (section 1.2). Its humeral attachment is 2.8–9.1 mm wide (fukai2022).
- **Whole capsule.** Capacity 23 ± 4 ml in cadavers (odriscoll1990) and 14 ± 2 ml in living normal elbows (gallay1993), both abstracts. The capsule is least tense at 70–80° and ruptures at 80 ± 42 mm Hg.
- **Builder's note (inference).** A continuous sheet is preferable to bands: in the shoulder, discrete bands mispredicted capsule strain by 17 % (moore2010, full). The sheet's zero-load shape should be near 75° of flexion, so that its anterior part tightens toward extension and its posterior part toward full flexion.

### 1.4 Proximal interosseous membrane

- **Parts** (nakamura1999, abstract): a tendinous central band complex; thin membranous parts proximal and distal to it; one dorsal oblique accessory cord (DOAC) from the proximal quarter of the ulna to the middle of the radius; and a palmar oblique cord that is separate from the membrane.
- **DOAC.** Dimensions as in the summary. Present in 4 of 5 (carrillo2020), 17 of 20 (skahen1997, R3) and 10 of 11 forearms (rein2020, abstract).
- **Membranous proximal part.** Thin, and wavy in pronation (nakamura2000, abstract).
- **Function.** The proximal half of the membrane, with the oblique cord, prevents anterior radial head dislocation (hayami2017, spinner1970).
- The atlas sheet FJ1476 is in the repository's release 4.0 set (`models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ1476.obj`).

## 2. Ligament and capsule material

- **Elbow tissue (one study).** Smith 2019 (`smith2019`, abstract, n = 34; the donors, 67 ± 17 y and 16 M / 18 F, are given only by huang2023 Table 1, not by the abstract) tested longitudinal sections of the UCL bundles:
  - anterior bundle: toe modulus median 2.73 MPa, linear modulus median 13.77 MPa (IQR 4.8–40.7);
  - posterior bundle: 0.65 and 1.96 MPa;
  - means ± SD (huang2023, full, Table 1): anterior 3.6 ± 3.0 and 23.2 ± 23.2 MPa; stress relaxation 34.5 ± 8.7 %.
  - Failure stress and strain were not read.
- **Elbow whole-bundle data.**
  - Anterior bundle failure in distraction at 90°: 595 ± 202 N (jordan2022, abstract), against Regan's 260.9 N (R3, secondary).
  - About 150 N at 2 % elongation at 60° (jordan2019, abstract). The same study found bands slack by 1.9–2.4 mm at the ends of the arc.
  - Fibre stretch under fatigue: 1.066 → 1.076 (jordan2022).
- **The elbow numbers disagree by a factor of eight once expressed per unit area.** Over 39.1 mm² (our arithmetic):

  | Starting value | Effective modulus |
  |---|---|
  | Jordan 2019, 150 N at 2 % | about 190 MPa |
  | Regan's printed "1528 N", read as force per unit strain | 39 MPa |
  | The 72.3 N/mm spring of miguel2017 × 21.8 mm | 40 MPa |
  | Smith 2019 tissue tests | 14–23 MPa |

  The spring matches Regan's figure, which supports R3's suspicion that "1528 N" is force per unit strain, k·L **(inference)**. Against the 12–18 mm² cross-section of section 1.1, the same 1,500 N per unit strain becomes 85–125 MPa (our arithmetic). Most of the spread is therefore cross-section, not tissue.
- **Knee MCL analogue.**
  - Along the fibres: strength 38.6 MPa, ultimate strain 17.1 %, modulus 332 MPa. Across them: 1.7 MPa, 11.7 %, 11.0 MPa (quapp1998, abstract).
  - Weiss–Maker coefficients, population average: C1 1.44 MPa, C3 0.57 MPa, C4 48.0, C5 467.1 MPa, λ* 1.062 (Gardiner and Weiss 2003, read secondary in ellis2006). A neo-Hookean matrix with C1 = 1.44 MPa gives a small-strain modulus of 6 C1 ≈ 8.6 MPa, close to the measured transverse 11.0 MPa (our arithmetic).
  - Viscoelasticity: relaxation to 60–80 % after 1,000 s in tension, transverse and shear (bonifasilista2005, abstract); one hyper-viscoelastic fit with Prony terms (untaroiu2005); shear modulus up to 1.72 MPa (weiss2002, abstract).
- **In situ strain.**
  - None has been measured at the elbow.
  - Knee MCL at full extension: 1.5–5.8 %, largest posteriorly near the femur (Gardiner 2001, read via dhaher2010). Mean 2.7 % at 0° and 1.1 % at 30° (lujan2007, full).
  - Elbow bands are partly slack at the ends of the arc (jordan2019, abstract). The elbow pre-strain is therefore band- and angle-dependent and partly negative.
- **Failure.**
  - Elbow anterior bundle: strain 8.7 % at maximum moment (paletta2006 via looney2026, already in `elbow-spec.toml`) and 11.96 % at failure (andrews2001, abstract).
  - Knee tissue: about 17 %.
  - Onset of damage at about 5 % (rat MCL, via lujan2007).
  - No failure strain was found for the posterior bundle (issue I18) or for any lateral ligament.
- **Capsule.**
  - No elbow tensile data exist.
  - **The only FE elbow capsule (wang2023capsule, now full) does not change this.** It gives the healthy capsule and every ligament the same isotropic neo-Hookean law, C10 1.44 MPa, and a contracted capsule 1.66 MPa (Table 2). No fibre term and no bulk modulus are printed. The values are cited jointly to a shoulder FE model, Quapp and Weiss's knee MCL and a rabbit capsule study, not fitted to elbow tissue. 1.44 MPa is numerically the knee-MCL matrix coefficient C1 below (our observation). Its small-strain shear modulus, 2.88 MPa (our arithmetic), is exactly the ligament shear modulus of the same group's pan2019. As an isotropic sheet it corresponds to E ≈ 8.6 MPa if incompressible (our arithmetic), two to four times the glenohumeral moduli. It is an assumption, usable at most as an upper bound in a sensitivity test **(inference)**.
  - Glenohumeral capsule: E 2.05–4.92 MPa by region (moore2010, full); C1 0.23–0.49 MPa and C2 7.2–8.2 in a two-parameter fit (voycheck2010, abstract).
  - Hip capsular ligaments: 76–286 MPa (hewitt2001, abstract). These are dense bands and a poor match for the thin elbow capsule **(inference)**.
  - A solid fibre-reinforced hip capsule model exists (elkins2011), but its constants are not printed.
- **Shear-wave elastography is not a modulus.** In vivo readings of 35–43 kPa (yoshikawa2022) are three orders of magnitude below mechanical stiffness and uncorrelated with it (reynolds2024, abstract).

## 3. Cartilage

- **Thickness.**
  - Miyamura 2019's appendices are now read (`miyamura2019`, upgraded notes). They hold medians, IQRs and ranges by region and zone, and a laser-scan error of 0.024 ± 0.017 mm. There are no per-point tables; per-point values appear only as colour maps.
  - Radial head side, the proximal radio-ulnar joint: median 1.06 mm proximally, tapering to 0.28 mm distally. The radial notch thickens anteroproximally to 2.49 mm (R3).
  - miyake2026 (full, n = 7): MRI agrees with laser to about one voxel, medians 1.03–1.25 mm per bone. That makes MRI a validated route to subject-specific layers.
  - Living young adults probably carry 0.2–0.3 mm more than the elderly embalmed specimens (springer1998 against graichen2000, R3) **(inference)**.
- **Material (no elbow constants).**
  - The Western Ontario models use neo-Hookean K 0.31 MPa and G 0.37 MPa. These follow from E 0.8 MPa and ν 0.07, which szmit2020 attributes to Schenck 1994. They are therefore an equilibrium (drained) response, not an error as R3 suggested. They are much softer than the response at contact speed.
  - Analogues:
    - equilibrium aggregate modulus: knee condyle 0.38–0.78 MPa (salinas2023), tibia 0.48–1.58 MPa (keenan2009), shoulder 0.12–0.18 MPa (huang2005, R3);
    - short-time modulus: 4.4–27 MPa at 20 ms (shepherd1997, abstract), or 6–11.8 MPa (Shepherd and Seedhom 1999 via peters2018);
    - a calibrated hip model: neo-Hookean G 13.6 MPa (harris2012).
  - **Do not use** the E = 1000 MPa, ν = 0.07 printed by strafun2018 and xu2022.
- **How FE elbow models treat it** (from `i_elbow_fe_ligament_models.csv`): three approaches.
  1. Uniform 0.85–2 mm, linear elastic, E 5–50 MPa (kork2024 5 MPa with ν 0.49; pan2019 20 MPa with ν 0.4), or the suspect 1000 MPa. wang2023capsule uses neo-Hookean C10 1.79 MPa, about E 10.7 MPa at small strain if incompressible (our arithmetic), on a cartilage of unstated thickness. kork2024 takes the cartilage as the whole gap between the bones.
  2. Thickness segmented from a second CT of the disarticulated joint, with a hexahedral mesh of 0.45 mm edges and neo-Hookean material (willing2013 lineage; full method in szmit2020).
  3. An elastic foundation (Rahman, R3; the present Kenoma contact).

  Willing's sensitivity results (R3, secondary) show that the thickness distribution and the incompressibility assumption change contact area by up to 30 %, more than the choice of law does.

## 4. Finite-element elbow models

| Model (id) | Read | Ligaments | Geometry built from | Ligament law | Cartilage | Validation |
|---|---|---|---|---|---|---|
| Strafun 2018 (`strafun2018`) | full | MCL, LCL as solids; about 135k C3D8 elements | 5 CT elbows; ligaments placed "according to the literature", thickness not stated | linear elastic, E 366 MPa, ν 0.499 | uniform 1 mm, E 1000 MPa (suspect) | none |
| Xu 2022 (`xu2022`) | full | MCL, LCL, annular as tetrahedra (1 mm, convergence 0.5–2 mm), ends sharing nodes with bone | MRI surfaces registered to CT, then CAD | 366 MPa / 0.499 | uniform 1 mm, 1000 MPa | olecranon contact area within 3 % of an uncited "experimental" row |
| Naghdbishi 2025 (`naghdbishi2025`) | full | MCL anterior and posterior, LUCL, annular | SolidWorks from landmarks | 100 MPa, annular 250 MPa, ν 0.4 | uniform 0.85 mm, neo-Hookean G 0.37 / K 0.31 MPa | none |
| Tan 2015 (`tan2015`) | full | annular ligament only, as a 1.5 mm shell with two arms, bonded | Boolean shell around the CT radial head | 50 MPa, ν 0.3 | none | none |
| Pan 2019 (`pan2019`) | full (Chinese) | MCL anterior, posterior and third bundle as 8-node hexahedra, only 205 elements for all three; 24,958 elements in all | one 43-year-old man, CT at 90°; ligaments and cartilage built in Hypermesh "according to anatomy", thickness not stated | hyperelastic, LS-DYNA material 7 (Blatz–Ko, **inference** from the number), shear modulus 2.88 MPa; isotropic | E 20 MPa, ν 0.4 | Takatori 2002 set-up, 98–490 N in extension: radial-head peak stress agrees in trend only (graph) |
| Wang 2023, MBE (`wang2023capsule`) | full | MCL three bundles, LUCL, capsule in anterior and posterior parts (the only FE elbow capsule found), Hill muscles; all 8-node hexahedra, 27,648 elements in all | one 43-year-old man, CT; soft tissue built in Hypermesh "as directed by an orthopaedic surgeon", thickness not stated | neo-Hookean C10 1.44 MPa for capsule and every ligament (2.88 MPa shear, our arithmetic); contracted capsule 1.66 MPa | neo-Hookean C10 1.79 MPa | 98–490 N radiohumeral stress against Takatori 2002, details deferred to the closed `wang2021` |
| Wang 2021, Wang 2023 MBEC (`wang2021`, `wang2023`) | abstract | MCL bundles, LUCL; capsule injuries in `wang2023` | "according to anatomy" | not in the abstracts; probably as above (same group, **inference**) | – | "validated against experimental data"; details closed |
| Kork 2024 preprint (`kork2024`) | full | anterior MCL and LCL as two masks **segmented from 1.5 T MRI**; 66,672 tetrahedra in all; attachment nodes fixed in space | one 28-year-old man; CT resampled to 2.5 mm voxels; MRI resolution and ligament thickness not reported | linear elastic: anterior MCL 118, posterior MCL 97, RCL 54 MPa (yield 21 / 19 / 16 MPa); ν not printed | the gap between the bones, E 5 MPa, ν 0.49 | qualitative only: displacement pattern and fracture sites against the authors' cadaver tests (`alkork2025`) |
| Willing 2013, Langohr 2015, Szmit 2020 thesis (`willing2013`, `langohr2015`, `szmit2020`) | abstract; thesis full | no ligaments | cartilage segmented from CT | – | neo-Hookean, real thickness | casting: −4.9 % compression, +9.6 % area; contact area within 10 % |
| Kim & Miller 2016, Renani 2017, Kahmann 2023, Merz 1997 | abstract | none, or not stated | – | – | – | Fuji film or Tekscan contact (R3 and `i_elbow_ligament_validation.csv`) |
| Kamei 2021, Šafran 2025, Miguel-Andres 2017 (contrast) | full | truss or spring ligaments (72.3 N/mm for the AB) | – | toe region, then linear | – | – |

What they have in common:

- **No elbow FE model was found that gives a ligament a measured thickness, uses a fibre-reinforced ligament law, or applies a pre-strain.** Strafun's and Xu's "20 N at the ligament base" is an applied force, not a pre-strain. The first pass also said that none segments a ligament from images or uses a hyperelastic law; the full texts correct both:
  - kork2024 segments the anterior MCL and the LCL from MRI, but on a 2.5 mm voxel grid, with a linear law and with the attachment nodes fixed in space rather than to the bones.
  - pan2019 and wang2023capsule use isotropic hyperelastic laws (Blatz–Ko and neo-Hookean) whose small-strain shear modulus is the same 2.88 MPa, numerically twice the knee-MCL matrix coefficient C1 of Gardiner and Weiss (our arithmetic). Without a fibre term the law does not stiffen along the fibres: its small-strain E, about 8.6 MPa if incompressible (our arithmetic), lies below the measured linear-region tissue modulus (14–23 MPa) and far below the effective bundle moduli (39–190 MPa) of section 2 **(inference)**.
  - pan2019 drives flexion kinematically with no external load. Its bundle stresses (anterior bundle up to 11 MPa at 135°) measure only how far the constructed attachments are pulled apart.
- Their moduli are literature carry-overs, paired with arbitrary CAD or voxel cross-sections, so the bundle stiffness they imply is unknown. The ligament stresses they report should not be used as targets. kork2024's printed displacements (up to 0.1 m under an imposed 0.01 m) and wang2023capsule's printed moments (0.524 N·m for 10 N at 81.5 mm, where 0.815 N·m follows) do not survive a units check (our arithmetic).
- ν = 0.499 on linear tetrahedra invites volumetric locking **(inference)**.
- Solid-ligament models use friction μ = 0.1, or do not state it (pan2019, wang2023capsule, kork2024). Cartilage contact models are frictionless. Measured friction is 0.001–0.006 (R3).
- No open elbow FE model file (FEBio, ArtiSynth, SimTK) was found. The Exeter record of an MRI-based elbow model is Charnley, Akrami, Javadi et al. 2018, a conference paper (https://ore.exeter.ac.uk/repository/handle/10871/37005). It covers one 21-year-old male, with cartilage layers and the medial and radial collateral ligaments. Only its metadata was seen; no model file was found.
- Z-Anatomy (opened 2026-11-14; see the R3 table) has elbow ligament and capsule meshes. They are low-poly hand-modelled sheets 0.5 mm thick, with no bands, no lateral ulnar collateral ligament and no cartilage. They are not a geometric reference.
- The registry's `zhang2022` and `yang2024` are not FE elbow models (a tendon-allograft study and a distal-humerus CT study). PMC11827382 is a porcine knee study.

## 5. Validation targets for solid ligaments

Ranked by how directly each target tests a solid ligament and capsule. All are in `i_elbow_ligament_validation.csv`.

| # | Target | Values | Source (read) |
|---|---|---|---|
| 1 | Valgus torque and stiffness at 90°, intact and after distal release of the anterior band | at 5° valgus: torque 6.23 ± 1.30 and 7.11 ± 3.15 N·m intact, 1.90 and 3.31 N·m released; stiffness 2.29 / 2.16 → 0.91 / 1.24 N·m/° | `roth2021` (full, Table 1) |
| 2 | Anterior bundle strain at 5 N·m valgus, 90° | 6.4–8.1 %; intact stiffness 1.60–1.64 N·m/° | `huffman2023` (full; already in `j_real_elbow.csv`) |
| 3 | Medial opening stiffness and neutral zone with the AB and transverse ligament cut, 90° | 1.52 ± 0.51 → 1.26 ± 0.32 N·m/°; neutral zone up to 3.69 ± 1.65° | `solitro2021` (full) |
| 4 | Posterolateral rotation after cutting LUCL + RCL, gravity varus | +6.36° (95 % CI 5.72–7.01) external rotation over 40–60° in supination, peak 6.74 ± 1.20° at 45°; −0.26° in pronation | `bauer2026` (full) |
| 5 | Graded lateral release: radiocapitellar gap | after cutting 1/3, 2/3 and all of the LCL–capsule complex: +1 / +2 / +4 mm at 30°, 0 / +1 / +2 mm at 90° (rounded; humeral osteotomy) | `kwak2021` (full) |
| 6 | Valgus laxity against flexion, 2 N·m | 4.76 / 3.70 / 2.52 / 1.17° at 30 / 60 / 90 / 120° | `liu2022mcl` (full; **already used to calibrate**, issue I17) |
| 7 | In vivo medial opening, healthy men | 1.3 ± 0.8 mm at 90° and 0.8 ± 0.6 mm at 30°, under 2.5 kgf at the wrist; about 3.0 → 4.2 mm from 0 to 100 N at 30°; 0.78 ± 0.65 mm (non-throwing arm) and 1.24 ± 1.04 mm (throwing arm) under 150 N in a Telos device at 30°, n = 368 professional pitchers, lever arm not printed | `michinobu2024`, `vantrigt2024`, `ciccotti2014` (full). In vivo openings include muscle tone, so they are lower bounds for a passive model. |
| 8 | Contact patches | radiocapitellar 39–60 mm², mean 0.35–1.05 MPa, peak 0.55–2.47 MPa (muscle-loaded); ulnohumeral 68 mm², peak about 1.6 MPa at 5° valgus | `jo2021`, `roth2021` (full); `kimmiller2016` (abstract, R3) |
| 9 | Radiocapitellar share of a 100 N axial load | 38–75 %, peak at 30°, higher in pronation | `asik2022` (full; annular ligament and capsule cut) |
| 10 | Failure scale | dislocation at 600 ± 85 N in hyperextension, 1942 ± 610 N axially | `alkork2025` (full) |

Qualitative (full text):

- Releasing the distal and middle thirds of the AB's ulnar footprint leaves gapping under 5 N·m unchanged at 30–120°; releasing the proximal third as well opens the joint at 30–90° but not at 120° (erickson2019, 9 arms; values only in a figure). A solid AB whose distal strip carries much load fails this check.

Qualitative (abstracts):

- Anterior and posterior band lengths cross at 60–75° (matsuura2021).
- The AB is not isometric, ΔL 2.8 mm (armstrong2004).
- LUCL strain peaks at 50–60° (takigawa2005).
- Cutting the capsule with the ligaments intact does not change laxity (nielsen1999).

**Issue I17 stays open.** No second full-text valgus-laxity-against-flexion table was found. Callaway, Floris, Safran, Søjbjerg and Morrey are closed, and the open repair papers (Otto 2023, Urch 2019) show native laxity only in figures. The best independent data are targets 1–3, at 90° only.

## 6. Recommendation: how to build each structure on the atlas bones

This section is a recommendation. The choices without a source are marked.

1. **Footprints first.** Place each footprint as a patch on the atlas bone surface, centred at its published offset from atlas landmarks and of the published area. The table in section 1 and R3's landmark list in `reference/_staging/joints/attachments.md` give the offsets.
   - Scale offsets by the atlas transepicondylar width against 66.8 mm (R3) only if the atlas differs much from that **(chosen)**.
   - Bond the solid to bone over the footprint only, as the R7 muscle bodies are bonded.
2. **Body.** Sweep a cross-section from origin to insertion along a path that follows the bone and cartilage surface, offset outward by the cartilage and capsule beneath it.
   - Use the measured width profile and thickness (section 1).
   - Check the resulting cross-section against 12–39 mm² for the AB and the mesh volume against Potau's excised masses.
3. **Fibre field.** Use one fibre family along streamlines from origin to insertion. For the AB, twist the field so that anterolateral origin points run to the anterior part of the tubercle and posteromedial origin points to its posterior part (miyake2012, abstract). Recruitment then emerges from the bone geometry.
   - Check the emerging recruitment against the reported behaviour: AB anterior fibres in extension and posterior fibres in flexion, crossing at 60–75°; PB taut beyond 90°; LUCL tightening toward 50–60° and longest near 90° (noriego2023: 9 % shorter at 0°, 3.6 % shorter at 130°); annular ligament (and quadrate, if built) anterior part taut in supination and posterior part in pronation (martin1958; spinner1970).
   - Load the AB's ulnar strip mainly through its proximal third (erickson2019).
4. **Lateral side.** Build one sheet, containing capsule, RCL fan and LUCL strip, bonded around the annular ring.
   - Model the ring as a solid of about 279° with its inner face in frictionless contact with the radial head cartilage. Make it broader posteriorly, attached anteriorly on the notch margin and posteriorly on a strip 2–3 mm behind the notch (martin1958).
   - Close its lower edge as Martin describes: posteriorly a capsular "deep band" running down to the floor of the bicipital fossa, anteriorly following the sloping notch margin, and a thin membrane tied loosely to the neck. The dimensions of this funnel are **constructed** (words only, martin1958).
   - Fuse the lateral sheet with the supinator aponeurosis only proximal to the radial head; distal to it supinator muscle lies between them (fukai2022).
   - The quadrate sheet beneath the ring is optional and thin: two series measure it, one finds none (section 1.2).
5. **Capsule.** Build a continuous sheet between the measured lines.
   - Thickness 1.3 mm anteriorly, 2.5 mm posterolaterally, 4.8 mm laterally (in the lateral sheet) (fukai2022, 1 × 1 cm regions over the humeroradial joint); about 2 mm over the olecranon fossa (hogan1994, abstract).
   - Medial ulnar attachment 6–7 mm wide on the sublime tubercle, reaching the cartilage edge (hoshika2019).
   - Zero-load shape near 75° flexion **(inference)**.
   - Glenohumeral-analogue material **(analogue)**. wang2023capsule's C10 1.44 MPa is an assumption carried over from the knee MCL and may serve only as the stiff end of a sensitivity test.
   - Tie the AB and PB to its medial part, distal to the joint line only (hoshika2019).
6. **Material.**
   - Weiss–Maker transversely isotropic hyperelastic law with knee shape constants (C1 1.44 MPa, C4 48, λ* 1.062, K = 100 C1).
   - **Calibrate C3 and C5 per structure to the whole-bundle stiffness**, not to a tissue modulus, because the cross-section is uncertain by a factor of two to three: C5 × A_mesh / L ≈ 72 N/mm for the AB, 52 N/mm for the PB, 15.5–46.5 N/mm for the RCL, 57 N/mm for the LUCL and 28.5 N/mm for the annular ligament. These are the spring values of the existing model and of miguel2017 and terzini2017, which descend from Regan 1991.
   - The posterior bundle's tissue may be 4–7 times softer than the anterior bundle's (smith2019, abstract).
   - Validate the calibration against targets 1–3 above.
7. **Reference state.** Mesh each structure in the atlas pose.
   - Set a per-band reference stretch so that the AB's anterior fibres carry the knee-like 1.5–5.8 % in extension **(analogue)**, and the PB and posterior AB fibres are slack in extension **(constructed from jordan2019's 1.9–2.4 mm of slack, abstract)**.
   - Report the result against Rahman's 80 %-of-maximum-length rule (R3) as a sensitivity.
8. **Cartilage.** Build a variable-thickness solid layer from the Miyamura regional medians, optionally +0.2 mm for a young adult **(constructed)**.
   - Use at least 3 elements through the thickness.
   - Nearly incompressible neo-Hookean, E ≈ 10 MPa, ν ≈ 0.49, with a 5–40 MPa sensitivity.
   - Frictionless contact.
   - This replaces the present elastic foundation (E 0.7 MPa from rahman2018mcl), which is an equilibrium-like value. Compare the contact patches with target 8.
9. **Elements.** Use mixed (u-p) or hybrid elements, or the uncoupled form with a bulk penalty, for every nearly incompressible solid **(inference from the locking risk)**.
10. **Interosseous membrane.** Use atlas sheet FJ1476 with a thickened DOAC strip, and give it the same fibre law at a lower calibrated stiffness, since no target constrains it at the elbow **(constructed)**.

### What is measured and what is constructed

- **Measured, elbow, full text:**
  - AB, PB and TL footprints, lengths, widths and thicknesses;
  - RCL and LUCL humeral footprints and the LUCL ulnar footprint;
  - annular arc and thickness, and its compliance under traction;
  - quadrate dimensions and taut positions (its existence disputed by martin1958);
  - posterior capsule olecranon footprint, the anterior capsule synovial line and its medial attachment on the sublime tubercle;
  - capsule and lateral-membrane thickness over the humeroradial joint (fukai2022) and the lateral humeral attachment widths;
  - LUCL length at three angles, insertion width and thickness (noriego2023);
  - the annular ligament's strata and attachments, in words (martin1958);
  - DOAC position and dimensions;
  - cartilage thickness by region;
  - the validation targets of section 5 (all at 90° except Bauer, Kwak and Liu).
- **Measured, elbow, abstract only (leads):**
  - MRI thicknesses (husarik2010);
  - annular height (barnes2018);
  - UCL tissue moduli (smith2019) and bundle loads (jordan2019, jordan2022);
  - capsule capacity and least-tension angle;
  - all in vivo fibre-recruitment patterns (miyake2012, matsuura2021, takigawa2005).
- **Analogue (another joint):**
  - the constitutive form and its shape constants, transverse properties and viscoelasticity (knee MCL);
  - in situ strain (knee MCL);
  - capsule material (shoulder);
  - cartilage material (knee, hip, shoulder).
- **Constructed (no source):**
  - the dimensions of the annular ligament's distal narrowing (its form is described in words by martin1958);
  - PB and TL ulnar coordinates, placed from words to match measured lengths;
  - the per-band reference stretch at the elbow;
  - the capsule's zero-load shape and thickness away from the humeroradial region (including over the olecranon fossa);
  - the stiffness of the RCL, LUCL, annular ligament and capsule as tissue;
  - the cartilage age offset;
  - the IOM stiffness near the elbow.

## 7. Gaps, and what would close them

1. **Regan 1991 and Smith 2019 full texts** (library). They hold per-ligament stiffness, dimensions and taut arcs, and UCL failure stress and strain.
2. **Any tissue test of the LUCL, RCL, annular ligament or elbow capsule.** The lead is Castile 2022 (`castile2022`, abstract), from the Smith lab, which tested "capsules" under the UCL protocol.
3. **Elbow in situ strain or zero-load lengths.** None exists; Rahman 2016 (abstract, R3) estimated them for two specimens.
4. **The posterior bundle's failure strain** (issue I18). Not found.
5. **Coordinates of the PB ulnar footprint and the TL olecranon end.** They exist only in figures (Camp 2018), in a scan (Fuss 1991) and in the closed Frangiamore 2018 full text.
6. **Dimensions of the annular ligament's funnel.** Martin 1958, now read, describes the lower part in words (posterior capsular deep band, sloping anterior notch margin, thin loose attachment to the neck) and gives the accessory ligaments' frequency only as "most" and "nearly every" specimen. No diameter or height of the distal opening was found. A segmentation of high-resolution MRI or micro-CT of a stained specimen would close it.
7. **Positions of Reichel 2013's three anterior and three posterior capsular bands** (closed), and the outer fibrous anterior capsule line in millimetres.
8. **Capsule mechanics.** The pressure–volume curves of O'Driscoll 1990 and Gallay 1993 (closed) are the only quantitative handle. The FE capsule of wang2023capsule, now read, holds no elbow data: its C10 1.44 MPa is a knee-MCL carry-over. The group's other capsule paper (`wang2023`, Med Biol Eng Comput, closed) probably uses the same value **(inference)**.
9. **Elbow cartilage biphasic constants.** Schenck 1994 is closed; its E 0.8 MPa, ν 0.07 is known only second-hand (szmit2020).
10. **An independent valgus-laxity-against-flexion data set** (issue I17): Callaway 1997, Floris 1998 and Safran 2005 full texts.
11. **Library requests that would add FE inputs:** matsuura2021 (band lengths and tensions every 15°, written as FE input), kahmann2023, renani2017 and kimmiller2016 (contact validation tables), ferreira2017.
12. **Blocked by browser checks or HTTP 403, though open access:** Husarik 2010 and Stewart 2009 (the MRI and ultrasound thicknesses of the lateral ligaments). None was worked around. A person with a browser could read them. The other seven entries of this item (Hoshika 2019, Ciccotti 2014, Erickson 2019, Fukai 2022, Noriego 2023, Pan 2019, Kork 2024), with Wang 2023 (MBE) and Martin 1958, were read in full from copies the repository owner supplied.

## 8. Corrections and cautions for earlier records

- **Naghdbishi / Western Ontario cartilage constants** (R3 `models.csv`). R3 called K 0.31 / G 0.37 MPa "physically odd". They follow from E 0.8 MPa and ν 0.07 (szmit2020, full), so they are an equilibrium fit, not an error.
- **Regan's "1528 N"** (R3). The units are probably N per unit strain: the 72.3 N/mm spring of miguel2017 × 21.8 mm = 1,576 N (our arithmetic).
- **beason2025's 39.1 mm² cross-section** (R3) is two to three times width × thickness from three other studies. Check its formula before using it to turn stiffness into modulus.
- **Values not to use:**
  - cartilage E 1000 MPa in strafun2018 and xu2022;
  - AB thickness 0.6 mm in smith2025 (probably centimetres);
  - the Otoshi row in ikezu2020's review table (probably transposed);
  - joint openings in tribst2012 (printed in centimetres);
  - Quapp's transverse ultimate strain as 1.7 % in peters2018 (the abstract says 11.7 %);
  - Salinas 2023's relaxation moduli, which exceed its instantaneous moduli.
- **`elbow-spec.toml`.** The slack arcs of the AB bands (0–50°, 85–140°) are Terzini's model targets, not measurements (as the spec already says). A solid AB should produce its recruitment from fibre placement instead.
- **Quadrate ligament.** martin1958 (n = 30) found no ligament worth the name below the annular ligament; spinner1970 (n = 50) and tubbs2006 (n = 60) describe and measure one. The earlier records that treat it as a definite structure should note the disagreement.
- **Abstract-versus-text differences found in the second pass:**
  - hoshika2019: 17 elbows were dissected and measured, not the abstract's 10; the abstract's "7 mm" is the maximum of three widths (6.2–7.3 mm).
  - noriego2023: the LUCL was found in 54 of 54 analysable specimens (one of 55 excluded), and "maximum flexion" is 130°.
  - ciccotti2014: the stressed-gap difference is P < .003 in the Results, P < .02 in the abstract; the claim (from gong2025) that this series measured thickness to the cortex is not in its methods.
  - erickson2019: Table 2's footnote (3 proximal-first arms without complete rupture) disagrees with the text (only 1 completed the protocol).
  - LUCL length: the first pass attributed kim2002's 63.5 mm against noriego2023's 48.5 mm to different end points; neither full text defines its end points.
  - FE models: the first pass's "no model segments a ligament from images or uses a hyperelastic law" was wrong for kork2024 (MRI masks) and pan2019 / wang2023capsule (hyperelastic, isotropic).
- **Values not to use from the second pass:** pan2019's peak strains (axis of order 10⁻⁶); kork2024's nodal displacements (up to 0.1 m under 0.01 m imposed); wang2023capsule's printed traction moments (not F × 81.5 mm).
- **kim2002** is a scanned PDF without a text layer. Pages 56–59 were read from page images, so it is recorded as `full` with that caveat.
- **Registry updates made by this task:**
  - `tubbs2006` (abstract → full) and `spinner1970` (not read → full), with new notes and URLs;
  - notes added to `bernholt2020` (ligament values), `miyamura2019` (appendices), `gray1918` (pp. 321–322), `nimura2024` and `yamamoto2026`;
  - second pass: `hoshika2019`, `ciccotti2014`, `erickson2019`, `fukai2022`, `noriego2023`, `pan2019`, `kork2024`, `wang2023capsule` (abstract → full) and `martin1958` (not read → full), from owner-supplied copies, with new notes, licences as printed and DOI or PMC URLs. `kork2024`'s DOI now names the Preprints.org version that was read.

## Sources

- **New sources:** 139 in `reference/sources/elbow-ligaments-3d.toml`.
  - After the second pass: 58 read in full, 75 abstract only, 2 registry only, 4 not read (counted from the registry).
  - Ten sources found by more than one sub-task were merged into one entry each.
- **Re-read:** two registered sources were read deeper (`tubbs2006`, `spinner1970`). Already-registered sources were re-read or reused at their existing depth: `camp2018`, `nimura2024`, `yamamoto2026`, `gray1918`, `bernholt2020`, `carrillo2020`, `tenhave2025`, `miyamura2019`, `roth2021`, `huffman2023`, `xu2022`, `naghdbishi2025`, `dehaan2011`, `jackson2016` and others.
- **Licences** are recorded per source. Several full texts are CC BY-NC-ND (e.g. `miyamura2019`, `bernholt2020`, `miyake2026`, `michinobu2024`, `erickson2019`, `fukai2022`, `noriego2023`); only the numbers printed in their text (and, for `fukai2022`, the mean ± SD labels printed on two figures) were taken. No model file was downloaded or used. The owner-supplied PDFs were read in place and are not in the repository.
- **Rows by read depth across the five tables (563 rows):** 402 full, 113 abstract, 48 secondary.
