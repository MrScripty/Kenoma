# R14l: elbow ligaments and capsule, the open issues (I4, I17, I18, I19)

Collected on 2026-11-17 by one delegated literature task (research round R14, base commit 5f0b1479). It extends R3 (`r3-joint-ligament-cartilage.md`), R8 (`r8-elbow-ligaments-3d.md`) and the ligament rounds in `models/arm/ligament-solid-report.md` and `ligament-spec.toml`, and does not repeat them. A value those already hold is cited by registry id and not copied again. No code, spec, register, book, plan, issue, ledger or registry file was changed. No cargo was run.

**How to read the labels** (as in R10a):

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the indexed abstract was read. Its numbers are leads, not model inputs.
- `snippet`: only a search engine's summary of a page was seen, because the host refused this machine. Not a source until a person reads it.
- "As quoted": read in one paper and attributed by it to another.
- "Computed here": this report's arithmetic.
- **Derived**: a value no source gives, obtained from sourced values plus a stated model assumption. It is a candidate model input and must be labelled so.
- **(judgement)**: a reading of the evidence that no single source states.

## Corrections (reproducibility check, 2026-11-17)

A rerun of this report's "computed here" arithmetic (`reports/reproducibility-r13-r14.md`) gives the values below. The text that follows is kept as written; read these values in place of the printed ones.

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| LUCL length at 130° relative to 90° | −3.6 % | −3.5 % (46.8/48.5) | `tools/research/r14/r14l_arithmetic.py` |
| derived medial stiffness at 90° (r = 40–50 mm rule) | 17–39 N/mm | 14–39 N/mm | `tools/research/r14/r14l_arithmetic.py` |
| I19 target total | 6.4–12.2° | 6.4–12.1° (4.76 + 7.37) | `tools/research/r14/r14l_arithmetic.py` |
| missing secant stiffness | 0.087 N·m/° | 0.086 N·m/° (rounding) | `tools/research/r14/r14l_arithmetic.py` |

## Summary

1. **The lateral ligaments' stiffness has no primary measurement anywhere that can be read.** All lateral ligament stiffness values in use (radial collateral 15.5 or 46.5 N/mm, lateral ulnar collateral 57.0, annular 28.5 N/mm) come from two models, `miguel2017` and `terzini2017`, which both trace them to Regan 1991. Regan's abstract names no lateral value. No tensile test of a native lateral ulnar collateral, radial collateral or annular ligament was found in any open text. No failure strain was found for any of them. The two "native LUCL" studies found are not usable: one used embalmed arms twisted to about 245° (`wimoonchart2026`); the other reports a bone or gauge strain of about 0.04 % (`ott2023`).
2. **The model's lateral looseness (14.3° varus at 30° under 2 N·m, against 0.8–1.6° added varus measured) is probably not a lateral ligament problem** **(judgement)**. Sectioning studies put most of the varus restraint in the joint surfaces, not the ligaments: 55 % in extension and 75 % at 90°, against 14 % and 9 % for the radial collateral (`morrey1983`, abstract). Either the radial collateral or the lateral ulnar collateral alone keeps the elbow stable when the annular ligament is intact (`dunning2001`, abstract). Releasing the front half of the common extensor origin doubles the radiocapitellar gap under load (3.11 → 6.39 mm; `arrigoni2021b`, full). The model lacks that origin, and its forearm pivots about the radial head in varus. Stiffening the lateral ligaments would calibrate the wrong structure.
3. **I18, the posterior bundle of the medial ligament.** Its measured length depends on where it is measured, from 12.6 to 24.2 mm (five studies). It lengthens by about 9 mm between 60° and 120° of flexion (`morrey1985`, abstract) but not between 0° and 90° (`camp2018`, full). Its failure load is 158.9 ± 40.1 N against 260.9 N for the anterior bundle (Regan, as quoted). No failure strain was ever measured. **Derived:** if both models' spring constants come from Regan's structural tests, the posterior bundle fails at about 1.08 times the anterior bundle's strain, i.e. 9–13 %. The model's 9.0–10.1 % beyond 137° then sits at the edge, not clearly past failure. The bony flexion stop lies at 158–161° in a skeletonised specimen (`willing2014`, full, n = 1), beyond the living range of 144–150°. A bony stop therefore cannot fix I18 inside that range. A fan whose fibres near the flexion axis tighten at about 80–90° and whose posterior fibres tighten only near the end of flexion is the anatomical fix. Its zero-load lengths are derived, not measured.
4. **I19, the capsule.** The only elbow capsule tensile values located are a lead: Stanescu's 2004 UBC thesis, E 17.7 MPa and 5.8 N/mm pooled across three regions, with no regional difference. It is snippet-level only, because the host refused this machine. That is six times the glenohumeral 2.97 MPa the model uses. Nielsen 1999, now read in full, cut the capsule under only 0.75 N·m. **Derived:** to bring the model's 25.8° of valgus with the anterior bundle cut back to the published 6.4–12.2°, the medial secondary restraints (posterior bundle, capsule, transverse ligament) must add 2–8 N/mm of effective medial tension stiffness at 30°. At 90° they must add 17–39 N/mm, to meet `solitro2021` and `roth2021` (0.91–1.26 N·m/° after anterior bundle loss, both full).
5. **I4.** Regan 1991 could not be read lawfully: it is closed, and Unpaywall and the registry found no open copy. Four open texts that would help, the Fuss 1991 scan, the Stanescu thesis, a Pitt UCL thesis and a CORE copy, refused this host. They are in "Access needed".

## 1. Lateral collateral complex

### 1.1 Parameters per structure

Values already in R8 or `ligament-spec.toml` are cited, not repeated. New this round: `kim2002` lengths turned into strain (computed here), `wang2020` (abstract), `mbaka2006` (full, qualitative), `nielsen1999` (full), and the composite judgements.

| Quantity | Radial collateral (RCL) | Lateral ulnar collateral (LUCL) | Annular | Accessory bands |
|---|---|---|---|---|
| Humeral footprint | 44.3 mm² (CI 34.1–54.4); centre 6.6 mm anterior, 5.6 mm distal, 1.6 mm deep of the lateral epicondyle (`bernholt2020`, full, n = 10 M) | 16.6 mm² at 9.8 mm distal (`bernholt2020`) or 26.0 mm² at 10.7 mm (`camp2019`, abstract) | – (ulnar ends: anterior notch margin and a ridge 2–3 mm behind the notch; `martin1958`, full) | Anterior: a flat band about 3 mm wide from the coronoid, 2–3 mm in front of the annular band, "nearly every specimen" (`martin1958`) |
| Distal attachment | none on bone; blends into the annular ligament (`kim2002`, full) over the lateral 25 % of the head (`wegmann2015`, abstract) | 13.6 mm², 24.4 mm below the radiocapitellar line, on the supinator crest (`bernholt2020`); 14.8 ± 7.2 mm wide (`noriego2023`, full) | notch arc 81.3 ± 11.0°, so the ring covers about 279° (`traverso2026`, full) | Posterior accessory band = the LUCL of later authors (`martin1958`; `noriego2023`) |
| Length | 16.9 ± 2.9 mm at 90°; epicondyle to annular 15.6 / 16.8 / 16.3 mm at 0 / 90 / 135° (`kim2002`, n = 71 embalmed) | 44.1 / 48.5 / 46.8 mm at 0 / 90 / 130° (`noriego2023`, n = 54); 63.5 ± 8.5 mm (`kim2002`); the 30 % gap is unexplained (R8) | height 9.5 ± 1.4 mm (`barnes2018`, abstract) | not measured |
| Width | 5.8 ± 1.3 mm mid (`kim2002`) | 3.3 ± 1.2 mm mid (`kim2002`) | – | 3 mm (`martin1958`) |
| Thickness | excised 2.5 ± 0.8 mm (`potau2026`); in situ 1.2 mm **derived** (× 0.49, `ligament-spec.toml`); MRI 1.9 mm (`husarik2010`, abstract) | 1.26 ± 0.36 mm by calliper in situ (`noriego2023`) | excised 2.1 mm; in situ 1.0 mm derived; MRI 1.0 mm (abstract) | – |
| Cross-section | 7.0–11.0 mm² (5.8 × 1.2–1.9; computed here) | 4.2 mm² mid (3.3 × 1.26; computed here) | about 9.5 mm² across the band (9.5 × 1.0; computed here) | – |
| Structural stiffness | **none measured.** 15.5 N/mm (`miguel2017`) or 2 × 23.25 N/mm (`terzini2017`), both attributed to Regan 1991 | **none measured.** 57.0 N/mm (`miguel2017`, `terzini2017`) | **none measured.** 28.5 N/mm (same two models) | none |
| Failure load / strain | Regan 1991 (closed); none else | none | none | none |
| Strain over flexion | +7.7 % from 0° to 90°, then −3.0 % to 135°, measured to the annular ligament (computed here from `kim2002`); "isometric" (`morrey1985`, `moritomo2007`, abstracts); "taut through most of the arc" (`regan1991`, abstract) | slack in extension; strain starts about 32° and peaks at 50–60° (`takigawa2005`, abstract); longest at 90°: −9.1 % at 0° and −3.6 % at 130° relative to 90° (computed here from `noriego2023`) | – | – |
| Strain over forearm rotation | tauter in pronation, by palpation in 8 embalmed arms (`mbaka2006`, full; qualitative, weak) | length "almost static" from pronation to supination, with or without axial load, in vivo CT of 6 people (`wang2020`, abstract); little effect (`takigawa2005`, abstract); against that, under manual varus it tightens with supination (`noriego2023`, full) | posterior part, especially the deep band, tight in pronation, anterior part tight in supination; neither tense in mid-pronation (`martin1958`, full) | – |
| Compliance check | – | – | lifts 0.1–1.4 mm off the head under 1–3 kg traction at 90°, most in supination (`mingo2025`, full) | – |

**Composite recommendations (judgement).**

- **RCL stiffness.** No source supports one value over the other within 15.5–46.5 N/mm. Keep the bodies' 46.5 N/mm for now, as `ligament-spec.toml` argues: it keeps the radial collateral within 1.2× of its neighbour's fibre factor. Do not tune it further until the articular varus constraint (section 1.2) is right. A tissue-strip value would not help. For the anterior bundle, a strip modulus times cross-section over length gives about 5.7 N/mm (13.77 MPa × 9.1 mm² / 21.8 mm, computed here), twelve times below the structural 72.3 N/mm. Tissue strips and whole ligaments differ by an order of magnitude at the elbow.
- **LUCL.** 57.0 N/mm, as used. Regan's abstract calls the anterior medial bundle "the strongest and stiffest" of the collateral ligaments, so any lateral value below 72.3 N/mm is consistent with it. That is the only constraint the abstract gives.
- **Failure strain of every lateral structure: unknown.** Report lateral strains against the anterior bundle's 8.7 % only as a reference, never as a pass/fail limit, as `real_elbow.rs` already does.
- **Forearm rotation.** The two LUCL findings conflict: "static" (`wang2020`, abstract, in vivo, in extension under axial load) against "tighter in supination under varus" (`noriego2023`, full, cadaver, flexed). They can both hold if rotation changes the LUCL's tension through radial head position only under varus **(judgement)**. Treat neither as an input. Report the model's LUCL and annular strain at full pronation and supination as an output to compare with them.

### 1.2 Why the model is too lax in varus: what the sectioning studies say

| Finding | Source (read) | Bearing on the model |
|---|---|---|
| Varus restraint, extension: articulation 55 %, anterior capsule 32 %, RCL 14 %; at 90°: articulation 75 %, capsule 13 %, RCL 9 % (n = 4, displacement-controlled) | `morrey1983` (abstract) | The joint surfaces carry most of the varus moment. In varus they need a medial fulcrum: the trochlea and coronoid bearing on the medial side, the lateral side opening |
| RCL alone, or LUCL alone, with the annular ligament intact: no change in rotation or maximum varus–valgus laxity; only cutting the whole LCL changes it (n = 12) | `dunning2001` (abstract) | A model in which either lateral band carries a large share of the varus load fails this test |
| Joint puncture alone: 1° laxity; posterolateral capsule division: no further laxity; LCL cut: 11.8° varus, 20.6° external rotation at 110°; radial head back 5.7 / 8.1 mm (n = 10) | `olsen1996` (abstract) | Cut-state targets that do have an equilibrium |
| Anterior band of the LCL complex cut: 5.9° varus at 10°, 8.5° external rotation at 40°; posterior band as well: dislocation (n = 5) | `seki2002` (abstract) | Graded cut targets |
| Anterior half of the common extensor origin released: radiocapitellar distance under 0.5 kg 3.11 ± 0.45 → 6.39 ± 1.67 mm; then RCL released: 7.00 mm (IQR 5.25–7.65) (n = 9, 76.7 y) | `arrigoni2021b` (full) | The extensor aponeurosis is a lateral restraint at least as large as the RCL. The model has none (R10a, section 4) |
| Capsule cut with ligaments intact: no change in varus, valgus, rotation or pivot shift, at 0.75 N·m (n = 7 M, 69 y, 58–85) | `nielsen1999` (now full) | The test load is a third of the model's 2 N·m (see 3.3) |

**Diagnosis (judgement).** The model's forearm turns into varus about a fulcrum at the radial head, with the radiocapitellar gap closing (`ligament-solid-report.md`). In the cadaver the gap opens (`arrigoni2021b`), and 55–75 % of the varus resistance is articular (`morrey1983`). That points to the ulnohumeral surfaces not bearing as a medial fulcrum: the seating question of I16, not lateral ligament stiffness. Recommended order:

1. Seat the joint (I16).
2. Re-run the varus tests with the lateral bodies unchanged.
3. Only then compare against `wilps2025` and `arrigoni2021b`, and only after adding the extensor origin aponeurosis. Both cadaver series kept it, so a model without it is not comparable to them.

### 1.3 Validation tests for the lateral side

| # | Test | Target | Source |
|---|---|---|---|
| L1 | RCL alone cut; LUCL alone cut; annular intact | no significant change in varus–valgus or rotation laxity | `dunning2001` (abstract): pass/fail on "no change" |
| L2 | Whole LCL cut, forced varus and forced external rotation through flexion | finite equilibrium, peak 11.8° varus and 20.6° external rotation at 110°; radial head posterior 5.7 / 8.1 mm at 80–100° | `olsen1996` (abstract; leads) |
| L3 | Anterior band of the LCL cut | +5.9° varus at 10°, +8.5° external rotation at 40°; with the posterior band also cut, dislocation | `seki2002` (abstract) |
| L4 | Graded LCL–capsule release, gravity varus | +1 / +2 / +4 mm at 30°, 0 / +1 / +2 mm at 90° | `kwak2021` (full; already in R8) |
| L5 | Posterolateral rotation after LUCL + RCL cut | +6.36° (5.72–7.01) | `bauer2026` (full; already in R8) |
| L6 | Strain pattern, unloaded flexion | RCL within about 8 % over 0–135°; LUCL longest near 90°, slack in extension, onset near 32° | `kim2002`, `noriego2023` (full); `takigawa2005` (abstract) |
| L7 | LUCL length, full pronation against full supination, extension, with 0 and an axial load | change within measurement error | `wang2020` (abstract; lead) |
| L8 | Annular lift-off under 1–3 kg at 90° | 0.1–1.4 mm, most in supination | `mingo2025` (full) |
| L9 | Common extensor origin released (once modelled) | radiocapitellar gap roughly doubles under 0.5 kg at 60° | `arrigoni2021b` (full) |

## 2. I18: the posterior bundle of the medial ligament

### 2.1 What is measured

| Quantity | Value | Source (read) |
|---|---|---|
| Shape | triangular: apex on the lower back of the medial epicondyle, base along the medial margin of the olecranon (`gray1918`, full); floor of the cubital tunnel (`acosta2019`, full); a fan-shaped thickening of the capsule, separable in only 50 % of elbows (`ikezu2020`, full) | |
| Width | 4.4 ± 1.0 / 4.7 ± 1.4 / 6.9 ± 1.8 mm proximal / middle / distal (`ikezu2020`); 8.8 mm (Regan, as quoted by `ikezu2020`); 5.3 ± 1.1 mm (Morrey & An 1985, as quoted); mean 7.4 mm from `camp2018`'s 116.6 mm² surface over its 15.7 mm mean length (computed here) | |
| Thickness | 1.0 ± 0.3 mm in situ (`ikezu2020`); 2.1 ± 0.5 mm excised (`potau2026`) | |
| Footprints | humeral 18.7 ± 3.5, ulnar 10.8 ± 2.3 mm² (`ikezu2020`); 25.9 ± 10.0 and 15.8 ± 6.0 mm² (`camp2018`) | |
| Length (end points differ) | 12.6 ± 2.2 mm at 90° (`ikezu2020`); 16.4 / 15.5 / 15.0 / 16.0 mm at 0 / 30 / 60 / 90° (`camp2018`, full); 16.51 ± 1.52 (Regan, as quoted); 23.2 ± 3.7 (Beckett 2000, as quoted); 24.2 ± 4.3 mm (Morrey & An 1985, as quoted) | |
| Length change | about +9 mm from 60° to 120° (`morrey1985`, abstract); no significant change from 0° to 90° (`camp2018`, P = .606) | |
| Recruitment | taut only when flexed (`regan1991`, abstract); taut in maximal flexion, and the ligaments check flexion well before the bones lock (`fuss1991`, abstract); model targets active from 80° (front band) and 100° (back band) (`terzini2017`, full, values traced to Regan) | |
| Role | secondary valgus restraint at 30° only (`callaway1997`, abstract); cutting the posterior band of the anterior bundle and the posterior bundle gives 7.2° internal-rotation laxity at 130°, no valgus laxity (`floris1998`, abstract); restrains posteromedial instability with the coronoid (`panero2019`, full, n = 2, loads not measured: qualitative) | |
| Tissue | toe modulus 0.65 MPa, linear 1.96 MPa, against 2.73 and 13.77 MPa for the anterior bundle (`smith2019`, abstract); disorganised collagen (same) | |
| Failure | 158.9 ± 40.1 N (Regan, as quoted by `vantrigt2021`); no failure strain anywhere | |

### 2.2 Derived values

**Posterior bundle failure strain (derived).** The models' spring constants are read as Regan's force per unit strain divided by Regan's length. For the anterior bundle the registry already shows that 1528 N / 21.1 mm = 72.4 N/mm. That assumption is checked for the anterior bundle and assumed for the posterior one. Then:

- linear-region strain at failure, anterior bundle: 260.9 N / 1528 N = 0.171;
- posterior bundle: 158.9 N / (52.2 N/mm × 16.51 mm = 862 N) = 0.184;
- ratio 1.08 (computed here).

Applied to the anterior bundle's measured failure strains (8.7 % at maximum moment, `paletta2006` as quoted in `looney2026`; 11.96 % at failure, `andrews2001`, abstract), this gives a **posterior bundle failure strain of about 9.4 % (range 9–13 %)**. It must be recorded as derived. It fails if the 52.2 N/mm did not come from Regan. Two cautions:

- The failure strains above are relative to the length at the start of each test, not to a zero-load length. The model's strain is relative to a constructed zero-load length, so I18's 9.0–10.1 % is compared like with like only if the two coincide.
- Smith 2019's tissue moduli imply the posterior bundle's tissue is seven times softer than the anterior bundle's. A softer tissue with a smaller failure load is consistent with a similar or larger failure strain, not a smaller one **(judgement)**.

**A bony end stop does not help below 155°.** In one fresh-frozen arm (75 y, male), bone impingement limited flexion at 158 ± 1° intact and 160 ± 1° after capsulectomy, where the coronoid met its fossa. It limited extension at 0 ± 1°, where the olecranon met its fossa, and at −8 ± 1° after capsulectomy, with the joint subluxing. The CT model predicted 0–161° (`willing2014`, full, n = 1, CC BY-NC-ND 3.0, numbers only). Living passive flexion is 143.5–150.0° (`h_joint_range_of_motion.csv`). Inside the range where I18 fails (137–145°), the bones are not yet in contact. The restraint there is the posterior bundle itself, as Fuss says, together with the posterior capsule and, in a living arm, soft tissue between forearm and arm **(judgement)**.

### 2.3 Recommendation for the posterior bundle (constructed from the sources above)

1. **Build it as a fan of 4–5 sub-bands.** Apex on the line model's posterior bundle origin (humeral footprint 18.7–25.9 mm²). Base spread along the medial olecranon margin over 7–9 mm (6.9 mm distal width, `ikezu2020`; 8.8 mm, Regan as quoted; 7.4 mm computed from `camp2018`). Use the in situ 1.0 mm thickness. The sub-band count is a choice: no source counts the posterior bundle's bundles (`fuss1991` counts three for the anterior bundle).
2. **Recruit by geometry, then check against data.** A fibre's length change grows with the distance of its origin from the flexion axis. This is the cam effect of `morrey1985`, observed in the anterior bundle in vivo (`miyake2012`, abstract). Set each sub-band's zero-load length to its chord at an angle θᵢ, from 80° for the sub-band nearest the axis to 120° for the farthest (from `terzini2017`'s 80/100° extended; constructed).
3. **Acceptance, all three:**
   - (a) unloaded strain of every sub-band below 0 up to 60° (`camp2018`: no change to 90°; `regan1991`);
   - (b) at 90°, with the anterior bundle cut, valgus stiffness 0.9–1.3 N·m/° (section 3.4);
   - (c) at 145°, under 2 N·m either way, every sub-band below the derived 9.4 % (the ignored test, with the derived limit labelled derived).
   If (b) and (c) cannot both hold on the atlas bones, report it. That would mean the posterior bundle must wrap the trochlea and slacken against the capsule rather than run as straight chords. `acosta2019` describes the medial ligament as relaxing and bulging in flexion.
4. **Tie it to the capsule** over its deep face, as `ligament-spec.toml` already does (`ikezu2020`: inseparable in 27 %).

## 3. I19: the capsule

### 3.1 Parameters

| Quantity | Value | Source (read) |
|---|---|---|
| Thickness | anterior 1.3 ± 0.4 mm; posterolateral under the anconeus 2.5 ± 0.9 mm; lateral capsulo-aponeurotic membrane 4.8 ± 1.2 mm (n = 20 embalmed, 54–99 y, micro-CT) | `fukai2022` (full; R8) |
| | posterior about 2 mm by ultrasound | `hogan1994` (abstract) |
| Fibre directions | anterior: superficial oblique, middle vertical (proximo-distal), deep transverse sets | `gray1918` (full) |
| | three anterior and three posterior bands | `reichel2013` (abstract) |
| | "transverse and obliquely directed bands" in the anterior capsule, taut in extension | King 1993, as quoted in `nielsen1999` (full) |
| | richest region in elastic fibre | `luhmann2022` (abstract) |
| Tensile modulus, elbow | **lead:** 17.7 MPa pooled over three regions, structural stiffness 5.8 N/mm, no regional difference | `stanescu2004` (snippet only) |
| Tensile modulus, analogue | glenohumeral 2.05–4.92 MPa by region, mean 2.97 (the model's value) | `moore2010` (full; R8) |
| | glenohumeral C1 0.23–0.49 MPa | `voycheck2010` (abstract) |
| Zero-load shape | least tense, largest volume, at 70–80°; capacity 23 ± 4 ml (cadaver), 14 ± 2 ml (living) | `odriscoll1990`, `gallay1993` (abstracts; R8) |
| Share of restraint | valgus at 0°: MCL, anterior capsule and articulation about equal; at 90° the capsule's share passes to the MCL (55 %). Varus: capsule 32 % (0°), 13 % (90°). Distraction: capsule 85 % (0°), 8 % (90°) (n = 4, displacement-controlled) | `morrey1983` (abstract) |
| Cut with ligaments intact | no change, at 0.75 N·m in valgus, varus, internal and external rotation and pivot shift; 3 of 7 cut posterior first; fresh-frozen, right-sided, male, 69 y (58–85) | `nielsen1999` (full, new) |
| Posterolateral capsule | division after puncture: no further laxity | `olsen1996` (abstract) |
| | posterior capsule (Osborne–Cotterill) release alone: 0.30–4.29 mm posterior drawer at 50 N | `edwards2018` (full; R8 round 3) |
| Extension limit | capsulectomy (skin, muscles and capsule removed) moved extension from 0° to −8°, with subluxation; flexion 158 → 160° | `willing2014` (full, n = 1) |
| Hyperextension failure | dislocation at 600 ± 85 N | `alkork2025` (full; R8) |

### 3.2 Composite for the model

- **Thickness:** keep 1.3 mm anterior and 2.5 mm posterior (as built).
- **Fibre directions:** anterior three sets (oblique, proximo-distal, transverse), not the present two (meridional and circumferential). Moving to three is a small change and matches the only description read in full (`gray1918`). Posterior: no source gives directions; keep two.
- **Modulus:** 2.97 MPa (shoulder analogue) as the default, with 17.7 MPa (Stanescu lead) as the sensitivity's stiff end. Replace the default only once the thesis is read. A 17.7 MPa fabric would still pass Nielsen 1999 if it stays slack in mid-range. What it changes is the cut-ligament states and the ends of the range.
- **Zero-load:** keep the "just taut at the ends of the arc" construction (`ligament-spec.toml`). It is the only construction consistent with both Morrey & An's large capsular shares in extension and Nielsen's null result.

### 3.3 Morrey & An against Nielsen: not a contradiction (judgement)

Morrey & An imposed displacements and measured forces. Any taut structure then takes a share in proportion to its stiffness, so a capsule taut in extension shows a large share there. Nielsen applied 0.75 N·m and measured angles. If the collateral ligaments alone hold that moment within the capsule's slack, cutting the capsule changes nothing. The two agree if the capsule is slack in mid-range and engages only at the ends of the arc or at large openings. The model's capsule is built that way and meets Nielsen (≤ 0.09° change). Two consequences:

1. Nielsen should also be run in the model at 0.75 N·m, its own load. At 2 N·m a pass is a stronger claim than the paper makes.
2. A displacement-controlled share test in extension and at 90° (Morrey & An) is the test that constrains the capsule's stiffness. Nielsen cannot.

### 3.4 What I19 needs: derived secondary restraint stiffness

The model opens 25.8° under 2 N·m at 30° with the anterior bundle cut. Published gains over intact at 30° are 1.6° (`callaway1997`, 2 N·m), 5.7° (`floris1998`, 0.75 N·m) and 7.37° (Ahmad 2004, as quoted in `labott2018`). Added to `liu2022mcl`'s intact 4.76°, they give a target total of 6.4–12.2° (computed here).

- Required secant stiffness: 2 / 12.2 to 2 / 6.4 = 0.16–0.31 N·m/°. The model gives 2 / 25.8 = 0.078 N·m/°. The missing part is 0.087–0.235 N·m/° = 5.0–13.5 N·m/rad (computed here).
- The joint pivots at the radiocapitellar contact when the anterior bundle is gone (`morrey1991`, abstract: the radial head is the secondary valgus restraint). Medial tension structures then act at a lever r of about 40–50 mm from it (**assumption**: half the transepicondylar 66.8 mm plus the capitellum's lateral offset).
- **Derived:** effective medial tension stiffness to add = K / r² = **2–8 N/mm at 30°**.

At 90°, after anterior bundle loss, the full-text targets are 0.91 ± 0.34 and 1.24 ± 0.65 N·m/° (`roth2021`, distal release) and 1.26 ± 0.32 N·m/° (`solitro2021`, anterior bundle and transverse ligament cut, capsule and LCL kept). The bodies give 0.30 and 0.17 N·m/°. The missing part is 0.6–1.1 N·m/° = 35–62 N·m/rad. **Derived:** **17–39 N/mm** at r = 40–50 mm.

The 90° value is the order of the posterior bundle's 52.2 N/mm, which Regan has taut in flexion. The 30° value is the order of Stanescu's 5.8 N/mm capsule strip. That suggests a reading, not a source: the posterior bundle fan (section 2.3, with its front sub-band taut from about 80°) closes most of the 90° gap, and a medial capsule of the stiffness in the Stanescu lead closes the 30° gap **(judgement)**.

The whole-MCL-cut state must have an equilibrium. In 12 osteoligamentous preparations the whole MCL cut gave at most 20.2° valgus and 21.0° internal rotation at 60–70°. Stability did not depend on the collateral ligament below 20° or above 120° of flexion (`sojbjerg1987`, abstract). In extension and deep flexion the articulation and capsule alone hold the joint. A model with no equilibrium there lacks them.

**A check on the test, not the tissue (judgement).** Cutting the anterior bundle couples valgus with internal rotation: 18.5° internal-rotation laxity (`floris1998`). If the model's laxity test leaves internal rotation free while the cadaver rigs restrained or measured it differently, part of the 25.8° may be coupled rotation. Print the coupled internal rotation beside the valgus angle before tuning any tissue.

### 3.5 Validation tests for the capsule and secondary restraints

| # | Test | Target | Source |
|---|---|---|---|
| C1 | Capsule cut, ligaments intact, **0.75 N·m**, varus / valgus / internal / external rotation / pivot shift | no change | `nielsen1999` (full) |
| C2 | Displacement-controlled share, 0° and 90°: valgus, varus, distraction, sequential removal | the shares in 3.1 | `morrey1983` (abstract; lead, n = 4) |
| C3 | AB cut at 30 / 60 / 90 / 120°, 2 N·m | +1.6 / +2.8 / +3.2 / +3.0° (Callaway); 7.37° at 30° (Ahmad); 6.3° at 50° (Safran) | `labott2018` (as quoted), `callaway1997` (abstract) |
| C4 | AB lost at 90° | 0.91–1.26 N·m/° | `roth2021`, `solitro2021` (full) |
| C5 | Whole MCL cut | finite; ≤ about 20° valgus at 60–70°; stable below 20° and above 120° | `sojbjerg1987` (abstract) |
| C6 | Posterior band of AB + PB cut | internal-rotation laxity 7.2° at 130°, no valgus change | `floris1998` (abstract) |
| C7 | Posterior capsule release alone, 50 N posterior drawer | +0.30–4.29 mm | `edwards2018` (full) |
| C8 | Range of motion with bones alone | flexion stop 158–161°, extension 0°; with capsule removed −8° | `willing2014` (full, n = 1) |

## 4. I4: Regan 1991 and the other primary stiffness sources

- **Regan 1991** (`regan1991`). Its abstract was re-read today. Two experiments: taut and slack arcs, then bone–ligament–bone structural properties. The anterior medial collateral ligament and the RCL are taut through most of the arc; the posterior medial collateral ligament only when flexed; the anterior bundle is the strongest and stiffest, at 260 N. The registry notes no open copy (Unpaywall, 2026-11-15). No lawful full text was found today. What is known second-hand stays as R3 and the registry record it: 260.9 ± 71.3 N and 158.9 ± 40.1 N, "1528 N", 8 specimens (6 F, 2 M), 100 % per second, PB 16.51 ± 1.52 × 8.8 mm. **Which lateral ligaments Regan tested is not known from what was read.** The models' lateral values may therefore not come from Regan at all, though both models cite it.
- **Fuss 1991** (`fuss1991`): free in PMC as page images. Europe PMC's PDF render refused this host (HTTP 403); not worked around. It holds the anterior bundle's three functional bundles and their taut angles, and the posterior bundle's tension in flexion.
- **Smith 2019** (`smith2019`, closed): posterior bundle failure stress and strain, the only possible source for I18's missing value.
- **Castile 2022** (`castile2022`, closed): the same laboratory's capsule tests; which joints is not in the abstract.
- **Matsuura 2021** (`matsuura2021`, closed): anterior bundle band lengths every 15° with tensions, written as FE input.
- **Stanescu 2004 thesis** (open at UBC, refused this host): the only elbow capsule tensile test located.
- **Jordan, Pitt thesis** ("Valgus fatigue and damage accretion of the anterior bundle of the UCL: a finite element evaluation", d-scholarship.pitt.edu/40311; open, refused this host): probably the full methods behind `jordan2019` and `jordan2022` (the band slack of 1.9–2.4 mm) **(judgement)**.

## 5. I17, in passing

The only further intact laxity found is Callaway's: a mean 3.6° between neutral and 2 N·m valgus over its angles, 28 elbows (`callaway1997`, abstract). It is a lead, not an independent check. The model's mean over 30–120° on the foundation is 3.1° (computed here from `ligament-solid-report.md`: 5.86, 4.01, 1.95, 0.61°), within the spread a 28-elbow mean would have. I17 stays open until Callaway, Floris or Safran is read in full.

## 6. Proposed measurement rows

Columns as R7 (`structure` first). For `reference/measurements/i_elbow_ligament_validation.csv` or a new `i_multi_elbow_ligaments_capsule_r14l.csv`:

```csv
structure,quantity,value_printed,unit_printed,spread_printed,si_value,si_spread,si_unit,n,population,method,locator,source_id,read_depth,notes
capsule (anterior and posterior),laxity change after total capsule transection with collaterals intact,no change,qualitative,,,,,7,"7 fresh-frozen right elbows, male, 69 y (58-85)","3D kinematic apparatus (strain gauges, potentiometers); 0.75 N m valgus in flexion, varus in extension, internal and external rotation, pivot shift; anterior then posterior capsule cut (3 of 7 reversed)",Results; Figs 2-4,nielsen1999,full,load 0.75 N m only
whole joint (bones),flexion limit by bone impingement,158,deg,SD 1,2.758,0.017,rad,1,"1 fresh-frozen left arm, male, 75 y","intact, biceps 20 N brachialis 20 N triceps 40 N, horizontal, optical tracking",Table I,willing2014,full,coronoid in coronoid fossa; CT model 161 deg
whole joint (bones),extension limit by bone impingement,0,deg,SD 1,0,0.017,rad,1,as above,as above,Table I,willing2014,full,olecranon in olecranon fossa
whole joint after capsulectomy,extension limit,-8,deg,SD 1,-0.140,0.017,rad,1,as above,"skin, muscle bodies and capsule removed",Table I,willing2014,full,subluxation began near 0 deg; physiologic limit 0 deg
whole joint after capsulectomy,flexion limit,160,deg,SD 1,2.793,0.017,rad,1,as above,as above,Table I,willing2014,full,physiologic limit 159 deg
LUCL,length change pronation to supination with elbow extended,almost static,qualitative,,,,,6,"6 healthy volunteers (2 M, 4 F), 44.6 y","CT in pronation and supination, with and without axial load; 3D reconstruction",Abstract,wang2020,abstract,lead
MCL anterior bundle (medial and middle parts),length change pronation to supination without load,-0.46; -0.43,mm,,-0.00046; -0.00043,,m,6,as above,as above,Abstract,wang2020,abstract,lead; with load -0.62 and -0.44 mm
RCL,tautness with forearm rotation,more taut in pronation,qualitative,,,,,8,"8 formalin-embalmed male arms, Nigeria",palpation under varus and valgus at 45-120 deg and extension,Results,mbaka2006,full,qualitative and embalmed: weak
elbow capsule,tensile modulus (pooled over 3 regions),17.7,MPa,,1.77e7,,Pa,,non-pathological elbow capsules (donors not seen),uniaxial tensile test (details not seen),Abstract (search-engine summary),stanescu2004,snippet,UNVERIFIED lead; also structural stiffness 5.8 N/mm; no regional difference
RCL,length change 0 to 90 deg (epicondyle to annular ligament),7.7,%,,0.077,,1,71,"71 formalin-perfused elbows, 42 Japanese cadavers, 55-94 y",calliper,p.58,kim2002,full,computed here from 15.6 and 16.8 mm; -3.0 % from 90 to 135 deg
MCL posterior bundle,failure strain,9.4,%,range 9-13,0.094,,1,,,derived: Regan structural ratio (158.9/862 against 260.9/1528 = 1.08) times AB failure strain 8.7-12 %,section 2.2,derived:r14l,derived,assumes miguel2017's 52.2 N/mm = Regan's PB force per unit strain / 16.51 mm
medial secondary restraints (PB + capsule + TL),effective tension stiffness needed with AB cut at 30 deg,2-8,N/mm,,2000-8000,,N/m,,,derived from 6.4-12.2 deg target at 2 N m and lever 40-50 mm,section 3.4,derived:r14l,derived,
medial secondary restraints (PB + capsule + TL),effective tension stiffness needed with AB lost at 90 deg,17-39,N/mm,,17000-39000,,N/m,,,derived from roth2021 and solitro2021 against the bodies and lever 40-50 mm,section 3.4,derived:r14l,derived,
```

## 7. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| Secondary restraints: why cutting a ligament does not free a joint | Parallel tension-only springs with slack; rotational stiffness k r² about a moving fulcrum; why the restraint hierarchy changes with angle | the ligament as a tension-only spring; joint statics of the real elbow |
| Load control and displacement control | The same structure can carry a third of the load in one test and none in another; reading Morrey & An against Nielsen | statics; ligament slack arcs |
| A fan, not a band | A fibre's length change is bounded by its origin's distance from the axis (the cam effect); recruitment emerges from footprints | flexion axis; ligament bodies chapter |
| What the elbow does not tell us | Where measurement stops (lateral stiffness, failure strains, capsule modulus) and how a derived value is labelled | sources and read depth |

## 8. Proposed labs

| Lab | What the reader does | What it shows | Compute (WASM) |
|---|---|---|---|
| Fan recruitment | Moves a posterior bundle's apex relative to a 2-D hinge axis and sets 3–6 fibre zero-load angles; watches per-fibre strain against flexion | Fibres near the axis stay near-isometric; the end-range strain is set by the farthest fibre; one band cannot be both taut at 90° and safe at 145° unless it lies near the axis | 6 fibres × 150 angles, closed form; microseconds |
| Sectioning bench | Toggles the AB, PB, capsule and radial head in a planar valgus model with a fulcrum; switches between load and displacement control | Reproduces the "capsule matters / does not matter" disagreement; shows the k r² estimate of section 3.4 | 1-DOF nonlinear root find per point; trivial |
| Varus fulcrum | Moves the varus pivot from the medial trochlea to the radial head | Why the model's lateral side is too lax although its ligaments are as stiff as the sources allow | planar, trivial |

## 9. Proposed Lean statements

What can honestly be proved:

1. **Cutting never stiffens.** For a finite set of tension-only springs, f_i(x) = k_i · max(0, g_i(x) − s_i) with k_i ≥ 0, the restoring force at any displacement is monotone non-decreasing in the set of springs present. Under load control with monotone total stiffness, removing a spring cannot reduce the equilibrium displacement.
2. **A slack spring is invisible under load control.** If spring j is slack at the equilibrium of the full set under load F, the same displacement is an equilibrium without j. That is Nielsen's result in abstract form.
3. **The cam bound.** A fibre from a point at distance d from a fixed rotation axis to a fixed point has |L(θ₁) − L(θ₂)| ≤ 2 d sin(|θ₁ − θ₂| / 2) ≤ d |θ₁ − θ₂| (triangle inequality on the chord).
4. **The rotational-stiffness identity.** A linear spring k at perpendicular lever r about a pivot gives small-angle rotational stiffness k r², and stiffnesses in parallel add.

What must be tested instead: the shares of restraint, the cut-state laxities, the fan's emergent recruitment on the atlas bones, and every derived value in section 6. These depend on geometry and on unmeasured tissue properties.

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `nielsen1999` (existing; upgrade) | Nielsen KK, Olsen BS. No stabilizing effect of the elbow joint capsule. A kinematic study. Acta Orthop Scand 1999;70(1):6-8. | 10.3109/17453679909000947; https://actaorthop.org/actao/article/download/20357/24188/68297 | © Scandinavian University Press 1999, all rights reserved (free on the journal site) | full (abstract → full) |
| `willing2014` | Willing RT, Nishiwaki M, Johnson JA, King GJW, Athwal GS. Evaluation of a computational model to predict elbow range of motion. Comput Aided Surg 2014;19(4-6):57-63. | 10.3109/10929088.2014.886083; PMC4269151 | CC BY-NC-ND 3.0 | full |
| `mbaka2006` | Mbaka GO, Ejiwunmi AB, Chukwuma VU, Odusote OO. Stress and strain at the lateral collateral ligament complex of the elbow joint. Nigerian Journal of Medical Rehabilitation 2006;11(2):77-80. | https://njmr.mrtb.gov.ng/index.php/njmr/article/view/21 | not stated | full |
| `wang2020` | Wang Y, Sun Y, Chen J, Kholinne E, Jeon IH, Tan J. In vivo changes in length of elbow collateral ligaments during pronation and supination on an outstretched arm. Surg Radiol Anat 2020;42. | 10.1007/s00276-020-02451-5 (PMID 32170363) | closed | abstract |
| `beuerlein2004` | Beuerlein MJ, Reid JT, Schemitsch EH, McKee MD. Effect of distal humeral varus deformity on strain in the lateral ulnar collateral ligament and ulnohumeral joint stability. J Bone Joint Surg Am 2004;86(10) (pages not read). | 10.2106/00004623-200410000-00015 | closed | abstract (LUCL strain rises with varus deformity, 1.2 N·m supination; no values) |
| `stanescu2004` | Stanescu V. Immunohistochemistry and biomechanical properties of the non-pathological elbow joint capsule. MSc thesis, University of British Columbia, 2004. | https://open.library.ubc.ca/collections/831/items/1.0091654 | open repository (terms not seen) | snippet (host refused; values unverified) |
| `ott2023` | Ott N, Harland A, Lanzerath F, Leschinger T, Hackl M, Wegmann K, Müller LP. Locking suture repair versus ligament augmentation: a biomechanical study regarding the treatment of acute lateral collateral ligament injuries of the elbow. Arch Orthop Trauma Surg 2023;143(2):857-863. | 10.1007/s00402-022-04337-0; PMC9925465 | CC BY 4.0 | full (9 fresh-frozen, 73 y; native −416 µm/m at 90° under 3 N·m: a bone or gauge strain, not a ligament strain; not usable) |
| `wimoonchart2026` | Wimoonchart A, Tawonsawatruk T, Panaksri A, Tanadchangsaeng N. Effects of biomechanical testing using a synthetic ligament fabricated from polyhydroxyalkanoate biopolyesters for LUCL reconstruction in cadaver. Polymers 2026;18(4):514. | 10.3390/polym18040514; PMC12944058 | CC BY 4.0 | full (embalmed; native peak torque 30.1 ± 9.4 N·m at about 245° external rotation; not physiological, not usable) |
| `panero2019` (existing) | Panero E, et al. Biomechanical role and motion contribution of ligaments and bony constraints in the elbow stability: a preliminary study. Bioengineering 2019;6(3):68. | 10.3390/bioengineering6030068 | CC BY 4.0 | full (n = 2, manual loads; qualitative) |
| `jordan`(year not seen) | Jordan D. Valgus fatigue and damage accretion of the anterior bundle of the ulnar collateral ligament: a finite element evaluation. Thesis, University of Pittsburgh. | https://d-scholarship.pitt.edu/40311/ | open repository (terms not seen) | not read (HTTP 403) |
| Re-read, existing | `regan1991`, `morrey1983`, `morrey1985`, `olsen1996`, `seki2002`, `dunning2001`, `morrey1991`, `callaway1997`, `floris1998`, `fuss1991` | registry | as registry | abstract |
| Cited, existing | `bernholt2020`, `kim2002`, `noriego2023`, `martin1958`, `fukai2022`, `ikezu2020`, `camp2018`, `potau2026`, `arrigoni2021b`, `kwak2021`, `edwards2018`, `roth2021`, `solitro2021`, `mingo2025`, `wilps2025`, `gray1918`, `acosta2019`, `labott2018`, `vantrigt2021`, `miguel2017`, `terzini2017`, `moore2010`, `smith2019`, `castile2022`, `sojbjerg1987`, `takigawa2005`, `wegmann2015`, `husarik2010`, `odriscoll1990`, `gallay1993`, `reichel2013`, `hogan1994`, `alkork2025` | registry | as registry | as registry |

Scratch: the open PDFs and XML read were kept in the session scratchpad only, not in the repository. Only numbers were taken from the CC BY-NC-ND and all-rights-reserved texts.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Regan WD et al. 1991, Clin Orthop 271:170-179 | 10.1097/00003086-199110000-00023 | Per-ligament stiffness, failure, dimensions and taut arcs; which lateral ligaments were tested; the unit of "1528 N" | a library (closed; no open copy) |
| Stanescu V 2004, UBC thesis | https://open.library.ubc.ca/collections/831/items/1.0091654 | The only elbow capsule tensile modulus and stiffness, with regions, donors and method | the owner, in a browser (open; bot check) |
| Fuss FK 1991, J Anat 175:203-212 | PMC1224480 | Posterior bundle and anterior bundle fibre taut angles | the owner, in a browser (free scanned pages) |
| Smith MV et al. 2019, Am J Sports Med 47:151 | 10.1177/0363546518812416 | Posterior bundle failure stress and strain (I18) | a library |
| Castile RM et al. 2022, J Orthop Res 40:1844 | 10.1002/jor.25200 | Capsule tissue tests from the same laboratory; which joints | a library, or the Lake laboratory (Washington University) |
| Matsuura et al. 2021 | registry `matsuura2021` | Band lengths and tensions every 15° | a library |
| Jordan D, Pitt thesis | https://d-scholarship.pitt.edu/40311/ | Band slack, in situ loads, the FE set-up behind `jordan2019` and `jordan2022` | the owner, in a browser (open) |
| Morrey & An 1983 and 1985; Callaway 1997; Floris 1998; Olsen 1996; Seki 2002; Dunning 2001; Søjbjerg 1987 | registry | Full tables for the sectioning and laxity targets of sections 1.3 and 3.5, and an independent laxity series for I17 | a library |
| Camp CL et al. 2019 | 10.1016/j.jse.2018.09.019 | RCL and annular footprints in full | a library |
