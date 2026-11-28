# Nerves round 1 (lane N): the arm's nerves as sliding lines

2026-11-27, on `worktree-agent-adc4d0b2653021cec` (base `300a4d70`; `feature/accurate-arm-baseline` at `8efebc42` merged before the checks). Source: `reports/r18a-nerves.md` (R18a), approved by the owner: tension-only lines through rings at the measured fixed points, one-way coupled, R18a's composite law. Tissue round 17's coarse trunks (`models/arm/volume/nerve-paths.json`) are left as they are; R18b's bundles are not built here (section 6).

## Summary

| Item | Result |
|---|---|
| Model | **Built** (`biomech_arm::nerves`, `models/arm/nerves/`): eight lines (median with the anterior interosseous, ulnar, radial with the posterior interosseous and superficial radial, musculocutaneous, axillary), each from its spinal root to its end, through rings at R18a's fixed points carried by the bones, held on cylinders at the elbow at the nerve's own offset from the axis. One-way coupled: they read the pose and push nothing back. |
| Law | R18a's composite: in situ strain 0.08 in the reference pose, exponential toe to 0.18, then 15 MPa. A = 1.583 kPa, B = 31.67, σ(0.18) = 0.47 MPa, as R18a computed (unit test). |
| Corrections of the annotations | Applied, each recorded in `nerves.json` with how far it moved the point: AIN origin 32.9 mm, median palmar branch 49.1 mm, dorsal ulnar branch 24.3 mm (R18a 2.3 gave 35–50, 49.1, 24.2), radial division 14.0 mm, and the added fixed points (section 2). |
| Outputs | Each line's strain, strain beyond in situ against R18a's thresholds, stress, tension and its would-be moment; the excursion at every station. Pressure is **not computed** (no tunnel walls); its thresholds are carried for a later model. |
| Validation | **6 pass, 3 fail** (section 3). Pass: median excursion in the distal forearm (3.99 mm against 3.8 ± 1.2, living), in the upper arm (5.55 mm, under 10.4), the landmarks, the in situ strain, the one-way coupling. **Fail:** the median's strain change over the elbow (2.21 % against 1.0–1.1 %, living), the ulnar's in the cubital segment (2.05 % against 9.3 ± 2.6 %, cadaver), the ulnar excursion above the epicondyle (11.3 mm at 3 cm against 7 ± 3). |
| Committed motions | Run on the recorded tissue curl, the line model's 2 kg curl and its three wrist motions. No line passes a threshold (largest: ulnar +2.8 % beyond in situ, against 6 % for conduction). The largest nerve moment is **0.19 %** of the forearm's gravity moment (R18a's bound: 2.5 %). |
| Book | No section or lab this round; book-pass items in section 7. |

## 1. What was built

- **`models/arm/nerves/nerve-spec.toml`**: every value the nerves use, with its source, kind (measured, pooled, derived, judged) and note: the law, the thresholds, the cross-sections and each landmark.
- **`tools/meshes/nerves_from_annotations.py`** (`python3 -I`, standard library; `--check` reproduces the file): reads the AnatomicMaps `human-nerves` annotations (Apache-2.0, commit `4e64bd1b`, sha256 checked; fetched by `tools/research/r18a/r18a_human_nerves_fetch.py` into the git-ignored `local/research-data/human-nerves/`), the spec, the atlas landmarks, the brachial artery's centreline (`vessels_interim/centrelines.json`) and `arm.json`, and writes **`models/arm/nerves/nerves.json`**: for each line its stations (a point on a body in the reference pose, with its kind, provenance, note and how far it moved), its held cylinders, the law, thresholds and areas. The output names the data set, commit, licence and hash.
- **`crates/biomech_arm/src/nerves.rs`**: `NerveFile` (the file), `NerveLaw`, `NerveSet::on(arm, file)` / `NerveSet::atlas(arm)` (the lines as paths on the arm's skeleton, slack lengths set so that each carries 0.08 in the reference pose), `NerveSet::state(arm, q)` → `NerveState` (per line: length, strain, strain beyond in situ, stress, tension, moments, thresholds passed, per station: excursion and arc), `excursion_beyond` (the excursion at a place between stations). The module's only hook is `pub mod nerves;` in `lib.rs`; tissue, carpus and bone files are read, not changed (`carpus::PROXIMAL_ROW`, `PISIFORM` for the bodies; a rigid-wrist arm carries those stations on the radius and the hand).
- **`crates/biomech_arm/tests/nerves.rs`**: the landmarks, the validation targets, the committed motions.

**How a line works.**
- A line runs through its stations as a muscle path does (the same `path_on`, the same wraps). Its ends are **ties**; the other stations are frictionless **rings**, so its tension, and with one cross-section its strain, are the same all along it.
- **Excursion** at a station: the material that lay there in the reference pose now lies at stretch × its reference arc; the excursion is how far that is beyond the station's present arc (distal positive).
- **Branches.** The radial nerve's division is the nerve's own material: it slides to where the trunk's pull equals the branches' (each branch half the trunk's area, judged; no measured split). The anterior interosseous nerve is a passenger: its origin slides with the median, which it does not hold back.
- **At the elbow** each nerve crossing it is held on a cylinder about the flexion axis on the humerus, of radius its own offset from the axis square to the axis and the humerus: median 11.0 mm (the corrected pronator point; R18a 2.2 gives 12.2 at the annotation), ulnar 9.7 mm behind (the cubital tunnel point), radial branches 11.3 mm (the division). Held (no bowstring), the bed changes by the radius times the turn: R18a's pin-and-wrap with each nerve's own distance.
- **At the wrist** the median runs at the FDS tendons' held radius plus the flattened nerve's half-thickness (12.4 mm palmar, derived), on the proximal row at the radiocarpal centre and on the hand at the annotated division's level; the ulnar nerve through Guyon's canal on the pisiform. So the two-row carpus moves them as it moves the tendons.

**Why the lines start at the roots and end in the fingers.** Ending them on the cords and in the palm (the first build) made every millimetre of bed change a larger strain and left too little to slide: the median's distal-forearm excursion was 2.37 mm (fails 3.8 ± 1.2) and its strain change 3.5 %. Run to the C5–C8 roots (where they leave the foramina, along their trunk, division and cord in the annotations) and to the annotated digital ends, the median's excursion is 3.99 mm (passes) and its strain change 2.21 %. The ends are anatomical, not judged; which root each line follows is judged (C7 for the median and radial, C8 the ulnar, C6 the musculocutaneous, C5 the axillary). The plexus is carried by the thorax and the fingers by the hand, as the arm has them.

## 2. The corrections and the added fixed points

| Station | Where | Kind, source | Moved from the annotation |
|---|---|---|---|
| Median and ulnar in the upper arm | held 3–8 mm from the brachial artery's centreline | judged (R18a 2.4), `mukai2020` | 0–5.4 mm |
| Arcade of Struthers | 48.2 mm from the medial epicondyle on the ulnar course | measured, `patra2026` (37 limbs; R18a section 8 wrote "about 8 cm") | added |
| Cubital tunnel | medial epicondyle–olecranon midpoint, on the humerus | judged (R18a 8) | 4.6 mm |
| Between the heads of flexor carpi ulnaris | 30 mm below the inter-epicondylar line | **judged**: no measured distance | added |
| Between the heads of pronator teres | where the median's course passes nearest the ulnar head's line in `arm.json` | derived | added |
| Anterior interosseous origin | 47.1 mm below the inter-epicondylar line | pooled, `ankolekar2021` (44) and `caetano2018ain` (50) | 32.9 mm |
| FDS arch | 75 mm from the medial epicondyle | measured, `caetano2018fds` (50) | added |
| Median palmar branch | 48.6 mm above the mid-styloid level | measured, `contimica2016` | 49.1 mm |
| Dorsal ulnar branch | 51 mm above the mid-styloid level | measured, `root2013` | 24.3 mm |
| Radial division | 8.6 mm **above** the flexion axis | pooled, `qawasmi2025pin` (6.7 mm below, 29 fresh) and `theeuwes2017` (20.9 mm above the epicondyle, 20 embalmed) | 14.0 mm |
| Arcade of Frohse | 33.7 mm below the axis (22 mm below the radiocapitellar joint) | measured, `qawasmi2025pin` | added |
| Supinator exit (PIN's end) | 38 mm below the arcade | measured, `thomas2000` | the annotated end moved down |
| SRN emergence, SRN division | 85.9 and 55.7 mm above the radial styloid | pooled `samarakoon2011` + `folberg2009`; measured | added; 3.6 mm |
| Coracobrachialis entry (MCN) | 51.1 mm along the coracobrachialis line | measured, `singh2020mcn` | added |
| Carpal tunnel, Guyon's canal | section 1; Guyon's bifurcation 24.5 mm distal (`depukat2017`), its canal 5 mm radial of the pisiform (judged) | derived / judged | added |
| Axillary nerve round the neck | annotation | not corrected: the atlas landmarks hold no lateral acromion | — |

The radial division is the one place where the two measured series disagree in sign about the elbow axis; their subject-weighted mean puts it on the humerus, so its branches, not the trunk, cross the elbow.

## 3. Validation (R18a section 7)

Like for like where the paper allows: the paper's motion and pose are set; the quantity it measured is computed. Pass bands are the measured mean ± SD. Failing tests are left failing.

| Target | Model | Measured | Result |
|---|---|---|---|
| Median excursion, distal forearm, elbow 90° → 0°, living (`tomazin2026`, full, 20) | 3.99 mm | 3.8 ± 1.2 | **pass** |
| Median excursion, upper arm, elbow 90° → 0°, living (`dilley2003`, abstract) | 5.55 mm | up to 10.4 | **pass** |
| Median strain change over the elbow, living (`dilley2003`, abstract) | +2.21 % | +1.0 to +1.1 % per joint | **FAIL** |
| Ulnar strain change, Struthers to the cubital tunnel, 0° → 90°, shoulder 60°, cadaver (`mihata2025`, full, 7) | +2.05 % | +9.3 ± 2.6 % (SD from SEM) | **FAIL** |
| Ulnar excursion 3 cm and 14 cm above the epicondyle, 0° → full flexion, cadaver (`novak2012`, abstract, 11) | 11.3 and 8.1 mm (12.2 at the tunnel) | 7 ± 3 and 2 ± 2 (about 0 at the epicondyle) | **FAIL** (3 cm; 14 cm not reached) |

Reported without a pass band (abstract-level cadaver means, or no spread printed):

| Target | Model | Measured |
|---|---|---|
| Median at the elbow, full elbow motion (`wright1996`) | 13.1 mm | 12.3 |
| Median at the wrist, 60° extension → 65° flexion (`wright1996`) | 19.1 mm against the radius (5.5 in the tunnel) | 19.6 |
| Ulnar at the elbow, 10° → 90° (`wright2001`) | 7.0 mm | 5.1 |
| Ulnar at the wrist (`wright2001`) | 24.4 mm against the ulna (7.8 in Guyon's canal) | 13.6 |
| Radial at the elbow, 10° → 90° (`wright2005`) | 10.5 mm (lateral septum) | 8.8 |
| Ulnar strain 2 cm above the epicondyle, 0° → 125°, ULNT3-like pose (`nagashima2022`, full, 6) | +2.85 % | +13.2 % |
| Ulnar strain, wrist 60° flexion → 60° extension at 90° (`mihata2025`) | +3.89 % | +2.8 % |

**What the failures say.**
- With frictionless rings the strain is the same along a line, so the model cannot concentrate it over the joint. The cadaver series measure strain in the segment over the joint (9–28 %, R18a 4.2); the living series (median) about 1 % per joint. The model's 2.0–2.2 % lies between: too high for the living median, too low for the cadaver ulnar segment, and its excursions fall off with distance from the joint too slowly (novak2012).
- What would localise it is a bed that holds the nerve with a shear stiffness (paraneurium; R18a 4.4, 6): no source measures it (R18a: "failure"), so it is not invented. The two limits are clear: frictionless gives the uniform 2 %; a nerve tied at Struthers and at the FCU heads would take the whole bed change, 9.7 mm × π/2 = 15.3 mm over 90°, in the 81 mm between them: about 20 % (arithmetic here).
- The living median's strain is lower than the model's because in the body much of the bed change is taken by straightening a wavy course (R18a 4.4, `dilley2007`, `julius2004`): slack the line does not have.

## 4. The committed motions

`the_nerves_on_the_committed_motions` runs the recorded tissue curl (`models/arm/recordings/elbow-curl.kenrun`, its 35 frames) and the line model's motions along their minimum-jerk targets (the tracked runs follow them within 1.5°): the 2 kg curl (20° → 110°) and, at 90° of elbow flexion with 2 kg, wrist 40° extension ↔ 40° flexion and 15° radial → 25° ulnar deviation.

| Motion | Median, beyond in situ | Ulnar | Radial (trunk / PIN / SRN) | Excursions (mm) |
|---|---|---|---|---|
| Tissue curl, recorded | −2.23 to −0.16 % | +0.14 to +2.07 % | −3.2 / −5.0 / −2.1 % at most | cubital 7.9, Struthers 6.9, pronator 7.5, FDS arch 6.9, carpal tunnel 2.9, Frohse ≈ 2 |
| Line curl | the same to 0.05 % | the same | the same | the same to 0.01 mm |
| Wrist extension ↔ flexion | −2.76 to −0.81 % | +0.36 to +2.81 % | unchanged | carpal tunnel 3.5, FDS arch 9.9, cubital 10.1, Guyon 5.1 |
| Wrist deviation | −1.79 % | +1.06 to +2.12 % | unchanged | Guyon 11.4, carpal tunnel 6.0, cubital 4.4 |

- **Thresholds:** no line passes any (largest: ulnar +2.81 % beyond in situ against 6 % for conduction).
- **Slack:** the anterior interosseous nerve goes slack in flexion and in wrist flexion; the posterior interosseous nearly so at 110°. The musculocutaneous and axillary nerves do not change (no shoulder motion in these runs).
- **One-way coupling:** the largest nerve moment about the elbow or the wrist in any of them is 0.0043 N·m, **0.19 %** of the forearm and hand's 2.30 N·m gravity moment (from the skeleton). The tension is small because the lines stay in the toe (0.15 N in the median at 8 %).

## 5. Limits and judgements

- **Uniform strain** (section 3): the main limit. The data for a sliding bed with shear are missing.
- **One root per nerve** and the plexus on the thorax: the nerves do not see the neck or the girdle. Shoulder motion moves their humeral parts only.
- **Judged geometry:** the cubital tunnel's exit 30 mm below the inter-epicondylar line, Guyon's canal 5 mm radial of the pisiform, the median centred in the carpal tunnel, each nerve's moment arm about the elbow taken from its corrected point. The ulnar nerve's wrist excursion (24 mm against 13.6) points at the Guyon geometry.
- **Branch areas:** the radial division halves its trunk's area between its branches; the anterior interosseous nerve has no registered cross-section and carries no tension figure. The musculocutaneous area (`bae2021`, R14f) is not in the registry, so its tension is not reported.
- **Relaxation and rate** (R18a 3.2) are not applied: over seconds they change the stress, not the strain, and the strain is what the thresholds are on.
- **Pressure** is not computed. The cubital and carpal tunnels' areas need walls; R18a section 8 step 5 (Peshin's carpal tunnel CAD, a solid median nerve with Main's Ogden law) is the way to it.
- **The coarse trunks** of tissue round 17 (`models/arm/volume/nerve-paths.json`) still give the volume's filler minimum. Feeding the corrected lines to it changes the volume build and was outside this lane.

## 6. For the owner

1. **A bed that holds the nerve.** Frictionless rings give uniform strain; the cadaver strain over the joint needs a shear stiffness of the paraneurium, which no source measures. Should a measurement be sought (data request), or a judged shear stiffness be bracketed between the frictionless and tied limits and reported as a range?
2. **Nerves in the volume:** should the corrected lines replace the coarse trunks in the volume's filler minimum (`arm_volume`), in the volume lane?
3. **The radial division** sits above the flexion axis by the pooled mean of two series that disagree by 27 mm; keep the pool, or take the fresh series (`qawasmi2025pin`) alone?

## 7. Book-pass items

- **A cable that slides** (R18a's first proposed section): why a frictionless line's strain is uniform, why the excursion at a ring depends on where the ring lies along the bed, and why the ends matter (cords and palm against roots and fingertips: 2.4 against 4.0 mm in the distal forearm, 3.5 against 2.2 % strain). Numbers from section 3.
- **Who carries the load?**: the nerves' largest moment, 0.19 % of the gravity moment in the committed motions (R18a's 2.5 % bound).
- **Toe regions and thresholds:** the composite law's A = 1.583 kPa, B = 31.67, σ(0.18) = 0.47 MPa; the thresholds table; no committed motion passes a threshold.
- **Lab candidates** (R18a section 10): "Pin, wrap or slide" can be driven by `NerveSet` directly (one line, the elbow's angle); "How much does the nerve push back?" by `LineState::moments`.
- **Lean** (R18a 10): the length of a tension-only line through frictionless rings as the sum of its spans, and its strain monotone in each span; the held wrap's length change r·Δθ.

## 8. Checks

- Workspace tests: 33 failing, 3 of them this round's (section 3); the other 30 are in files this round does not touch (`atlas_forearm` 4, `atlas_shoulder` 1, `tissue_muscles` 1, and the labs' chapter numbers: `arm_catchup` 4, `arm_part` 9, `interfaces_remesh` 1, `joints` 2).
- Clippy clean (workspace, all targets); rustfmt clean on the new files.
- `arm_builder --check`, `nerves_from_annotations.py --check`, `sources.py check`: ok. Book built; labcheck 109, 0 failed.

## Sources

Registry ids: `anatomicmaps2024`, `kwan1992`, `wall1992`, `clark1992`, `lundborg1973`, `lundborg1982`, `gelberman1983`, `rydevik1981`, `dahlin1984`, `stouthandel2020`, `kerns2019`, `perruisseaucarrier2024`, `singh2025nerve`, `sunderland1961`, `orozco2021`, `mihata2025`, `georgeu2005`, `fisse2021`, `chen2014radial`, `li2023ct`, `mukai2020`, `patra2026`, `odriscoll1991`, `ankolekar2021`, `caetano2018ain`, `caetano2018fds`, `contimica2016`, `root2013`, `qawasmi2025pin`, `theeuwes2017`, `thomas2000`, `samarakoon2011`, `folberg2009`, `singh2020mcn`, `rosen1998`, `depukat2017`, `gulihar2008`, `ikemoto2015`, `dasilva2025rn`, `tomazin2026`, `dilley2003`, `novak2012`, `nagashima2022`, `wright1996`, `wright2001`, `wright2005`. Not in the registry: `bae2021` (R14f's proposed id, not used). No new sources.
