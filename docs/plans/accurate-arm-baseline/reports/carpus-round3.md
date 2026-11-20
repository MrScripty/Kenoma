# Carpus round 3: forearm attachments and wrist paths from research, the pulley check in series

Lane K, 2026-11-19. Base `feature/accurate-arm-baseline` after the cleanup merge (`58c8da5b`), with joint round 9 (`87a9aab0`) merged before the final checks. Source rounds: carpus round 2, the cleanup pass's atlas-against-research flags (`cleanup-2026-11-19.md` section 4), line-model round 2 (wrist), the muscle refit round, R18d, R18e and R20a. One research helper read sources (its findings are in the source table below; values it read only in abstracts are marked).

**The owner's rule:** where research contradicts the atlas, the research is used. **Labels:** "measured" is a source's number; "computed here" is this round's code; **derived** is a value from sourced values and a stated rule; **(judgement)** is a reading no source states.

## Summary

| Item | What was done | Result |
|---|---|---|
| 1. Palmaris longus | Its insertion is now the place where its tendon becomes the palmar aponeurosis. That is the far (distal) end of its contact with the flexor retinaculum. Before, it was the centre of the whole contact. | **Fails, further off:** 0.398 → **0.378** of optimal length. The limit (0.40) is unchanged. The anatomical insertion adds leverage, so the check moves away. Cause in section 1. |
| 2. Held-tendon pulley check | Restated for two joints in series, from the measured row share and the measured joint centres. The original one-joint check is kept, unchanged, beside the row. A new check holds the wrist to the measurement itself (R18d T-W1, ±10 %). | **All pass.** ECRB changes 0.43 mm at 45° against an allowance of 1.02 mm. The radial extensors change 4.2 % and 5.2 %, against ±10 % measured. |
| 3a. Brachioradialis and pronator teres (issue I9) | `from_axis`: each origin is placed at the distance Ds that `murray2002`'s law gives from `murray2000`'s measured peaks. | **BR:** peak 52.0 → **76.7 mm** at 107° (measured 70–90 mm at 100–118°). Excursion 59 % against 55 %. **PT:** peak 10.5 → **15.9 mm** (measured 13–20 mm), but it peaks at 68° against 94–113°. BR's leverage near extension rose (section 3). |
| 3b. APL | Held at the radial styloid, 10.7 mm in front of the flexion axis, where MRI puts its tendon (`garland2018`). | Flexion moment arm −2.8 → **+7.4 mm**, against 6.8 (1.9) mm by excursion: +0.3 SD, compared independently of the MRI value. |
| 3c. ECU | Held where its subsheath ends at the ulnar styloid (`shoap2024`), and over the triquetrum by the extensor retinaculum, which turns with the carpus. | Flexion moment arm +2.1 → **−3.8 mm**, against −4.0 (0.9): +0.2 SD. Deviation 25.2 → 17.9 mm, against 23.7 (3.3): −1.8 SD. **All 12 of Garland's moment arms are now within 2 SD**; before, 10 of 12 were. |
| 3d. Anconeus | **Not changed.** No measured origin position or moment-arm curve was found. | At full extension its fascicles are still 25.7 mm, against 38 (7) mm measured. Leads are in section 3. |
| 4. Wrist strength | Re-checked. | Delp's flexion at 40° now **passes** (16.1 → 15.0 N·m, +0.76 SD). Radial deviation across studies now **passes** (+1.09 → +0.85 SD). These still fail: extension across studies (−1.50 → **−1.64**), flexion across studies (+0.90 → **+1.30**), Delp's ulnar deviation (−0.4 → **−1.26 SD**), the flexion peak's place (−25° against 40°), and Holzbaur's flexion (0.85 → **0.86**). Causes in section 4. |
| 5. Pisiform; tendon-follows-hand rule | Unchanged. Both are still labelled as chosen until the Brown database (`akhbari2019`) arrives. | — |

Commits: `fcfe0d5c` (the model, the builder and the tests) and the merge of the base. The records follow in their own commit.

## 1. Palmaris longus and the palmar aponeurosis

**Anatomy.** Palmaris longus (PL) pierces the antebrachial fascia 4.7 (1.7) cm above the line between the two styloids (`stecco2009pl`, abstract). It then runs over the flexor retinaculum. In 78.8 % of 80 limbs it ends as a single tendon in the palmar aponeurosis (`olewnik2017`). The aponeurosis is a triangular sheet:

- its apex is continuous with the tendon at the retinaculum's distal edge (R18e section 5.1; `bojsen1974`, record only);
- its longitudinal bands run to the fingers;
- septa tie it to the deep transverse metacarpal ligament (`doyle1990`, abstract).

PL inserts only into the sheet's superficial, longitudinal fibres (`stecco2009pl`). The aponeurosis is a separate structure and is present even where PL is absent (`caughell1988`, abstract).

**What the line model needs.** The sheet lies on the hand and moves with it. Only the free span of the tendon, the part before the apex, changes length as the joints move. So the insertion of the line is the apex: where the tendon leaves the retinaculum and fans into the sheet. In `spec.toml` this is `insertion = { bone = "flexor_retinaculum", region = "end" }`, the far end of PL's contact with the retinaculum (2.8 of 4.2 cm²). Before, it was the centre of the whole contact area.

**Re-check** (`fibre_lengths_stay_within_reach_over_the_ranges_of_motion`, rigid tendons, on a grid over the joints PL crosses):

| Insertion | Shortest | Longest |
|---|---|---|
| Centre of the retinaculum contact (carpus round 2) | 0.398 | 1.61 |
| Aponeurosis apex (this round) | **0.378** | 1.63 |

**The limit is not loosened.** The test still fails, now by 0.022.

**The cause** (computed here).

- The slack-length rule puts the fibres at 1.0 of optimal length in the middle of the path's range. The shortest fibre length is then 1 − (range)/(2 × fibre length).
- PL's optimal fibre length is 6.4 cm (`holzbaur2005`, after Lieber 1992). Its path length ranges over about 1.24 fibre lengths across the elbow's and the wrist's full ranges.
- The apex lies distal to the old insertion. That adds wrist-flexion leverage: 21.9 mm at neutral, against 22 mm in `brand1993`, the only measured value (read off `gonzalez1997`'s Fig. 3; not read in the original). So the leverage now agrees with that measurement, and that is what lengthens the range.
- No measured PL fibre length, sarcomere length or operating range in living arms over the elbow's and wrist's motion was found that would test the 0.4 limit for this muscle.
- `zukawa2026` measured PL's travel in awake patients: 20.0 (2.9) mm active and 21.3 (3.8) mm passive. The posture was not stated, so it cannot be compared.

**For the owner:** PL's slack length from a measured operating length (none found), or accept PL among the named exceptions of the test, as ECRL is (an owner decision; this round did not do it).

## 2. The held-tendon pulley check for two joints in series

**What failed.** The lab test `a_held_tendon_keeps_its_leverage_like_a_pulley_and_a_cut_one_bowstrings` held two statements, both built on one joint:

- each held tendon's moment arm stays within 4 % of its straight-wrist value over ±45°;
- it never exceeds the cylinder's radius.

Since carpus round 2, ECRB varied 4.2 % and passed its radius by 0.05 mm at 60°.

**Why, from the anatomy and the measured kinematics.**

- The wrist's cylinder is centred on the midcarpal centre. It is carried by the proximal row.
- The row turns a share a = 0.61 of wrist flexion (`andreassen2026data`, R19a) about the radiocarpal centre.
- The two centres are e = 2.08 mm apart across the flexion axis (R19a 3.5; the definition's centres).
- About its own axis the held cord is still a pulley of radius r. Both the hand's turn on the row and the row's own turn wind it by r per radian.
- The row's turn also carries the cylinder and the hand sideways, by a·e per radian. That lengthens or shortens the free span from the radius by a·e·cos β, where β is the angle between the carry and the span. β turns by a·θ as the wrist bends by θ.

So the moment arm about the wrist's coordinate is m(θ) = r + a·e·cos β(θ).

**The check as restated** (`arm_catchup.rs`):

- **The bound:** m ≤ r + a·e. Here a·e = 1.27 mm. With one joint, e = 0 and this is the radius bound again.
- **Constancy over ±45°:** |m(θ) − m(0)| ≤ 4 % of m(0) + a·e·2|sin(aθ/2)|. The 4 % is the old allowance for the tilt of the curve's axis from the joint's. The second term is the most that the carry can change by turning through aθ. At 45° it is 0.60 mm.

Neither allowance is chosen to fit. Both come from the measured share and centres.

**Two more checks, so that the restatement hides nothing:**

- **Beside the row** (one joint, `carpus_round3.rs`): the original statement must hold unchanged, 4 % and never beyond r. It does, for all five tendons.
- **Against the measurement** (new, `the_held_radial_extensors_keep_their_leverage_within_the_measured_band`): ECRB and ECRL change by no more than ±10 % from straight to 45° of extension. This is R18d's target T-W1: `horii1993` (abstract) measured arms "consistent throughout a full range", and the published wrist model gives +2 % and +10 % (`gonzalez1997`). ECRB changes 4.2 % and ECRL 5.2 %.

**Results** (computed here; mm):

| Tendon | r | m straight | largest | change at −45° | allowed |
|---|---|---|---|---|---|
| ECRB | 10.91 | 10.41 | 10.96 | 0.43 | 1.02 |
| ECRL | 9.87 | 9.43 | 10.08 | 0.49 | 0.98 |
| ED | 11.97 | 11.70 | 12.43 | 0.55 | 1.07 |
| FCR | 13.19 | 13.51 | 13.92 | 0.50 | 1.14 |
| FDS | 11.28 | 11.64 | 12.13 | 0.54 | 1.07 |

The chapter's "like a pulley" needs that qualification (book pass).

## 3. Atlas paths that research contradicts

### 3.1 Brachioradialis and pronator teres at the elbow (issue I9; R20a)

**The builder's new rule** (`AttachSpec::from_axis`, `muscles.rs::within_band`).

- An origin can be given a distance from the elbow's axis. The attachment is then the part of the atlas contact area furthest from the axis whose centre lies at that distance. The cut-off distance t is found by bisection.
- A part made of a band of vertices would not do. A broad attachment wraps round its bone, so the centre of a band lies nearer the axis than the band's own vertices.
- Where no part of the bone's contact reaches the distance and the attachment continues onto a septum the atlas does not draw (`beyond_bone`), the whole area's centre is moved up the arm until it is at that distance.
- Without `from_axis` the path is unchanged, bit for bit.

**The distances** (derived).

- In ten arms the peak moment arm follows the shorter attachment distance Ds: peak = 0.957 Ds + 0.162 cm (r² 0.97; `murray2002`).
- The measured mean peaks are 7.7 (0.7) cm for BR and 1.7 (0.3) cm for PT (`murray2000`, n 10).
- So Ds is 78.8 mm for BR and 16.1 mm for PT. These use all ten arms, as the composite.
- PT's peak in the men alone is 1.9 (0.1) cm (`murray2002`), which would give Ds 18.2 mm.
- `murray2002` prints Ds only as Fig. 2's points: about 7.0–9.8 cm for BR and mostly 1.2–1.5 cm for PT (read off the figure by the helper). It is not tabulated.

**What changed** (computed here).

**BR.** The atlas surface lies on the humerus from 6 to 103 mm from the axis. The centre of that whole contact, 53 mm, is pulled towards the elbow by the surface lying on the lateral epicondyle, where BR does not arise. Its origin is the upper two-thirds of the lateral supracondylar ridge; the lower third is ECRL's (`gray1918`). The part of the contact from 56.6 mm outward (3.7 of 6.1 cm²) has its centre at 78.2 mm.

| | Before | Now | Measured |
|---|---|---|---|
| Peak | 52.0 mm | **76.7 mm at 107°** | 77 (7) mm, range 70–90, at 100–118° |
| Mean over 20–120° | 41.6 mm | 57.5 mm | 54 (6) mm (`murray2000`) |
| Fibre excursion over 20–120° | 0.6–1 of the measured (held as below it) | 59 % of optimal length | 55 % |

**PT.** The atlas contact lies 8–26 mm from the axis. No far part of it has its centre beyond 14.7 mm. The humeral head also arises from the medial intermuscular septum: in 70.6 % of 68 limbs, over a width of 28.4 (SD 11.4) mm (`vymazalova2015`, full text), and in 72 % of 50 (`olewnik2018`). So the area's centre is moved 6.0 mm up the arm, onto the septum, to 16.1 mm from the axis.

| | Before | Now | Measured |
|---|---|---|---|
| Peak | 10.5 mm | **15.9 mm** | 13–20 mm |
| Angle of the peak | — | 68° | 94–113° |
| Mean over 20–120° | 9.0 mm | 13.8 mm | 12 (2) mm |

The pronation moment arm at neutral rotation is 6.8 mm, against 8.1–9.0 mm (`ettema1998`); the test passes within its 3 mm.

**R20a's near-extension flag.**

- **BR:** the change made it worse. At 25° the model gives about 26 mm against 10.3 (4.7) mm in `murray1995`'s two old arms (+3.4 SD; +2.25 before). At 40° it gives 40.3 against 20.3 (8.5) mm (+2.35; +1.23 before). Moving the origin up the ridge raised the leverage at every angle.
  - The cadaver wires "probably underestimated" BR (`murray1995`).
  - The published model places BR's origin 17 mm behind the axis (`holzbaur2005`, from the .osim file, computed by the helper). That would lower the leverage near extension.
  - No measured origin position across the ridge was found. Left for the owner.
- **PT:** 13.5 mm from 0° to 30°, against 8.1 (6.9) mm at 25° (+0.8 SD).

**Elbow strength** (`freylaw2012`, criterion within 2 SD; still passes):

| Angle | Before (N·m, z) | Now (N·m, z) |
|---|---|---|
| 15° | 31.2, −1.87 | 32.0, −1.81 |
| 40° | 45.3, −1.19 | 47.8, −1.02 |
| 65° | 60.4, −0.20 | 65.9, +0.23 |
| 90° | 56.9, −0.27 | 64.6, +0.34 |
| 110° | 45.2, −0.80 | 51.0, −0.38 |

Holzbaur's men: elbow flexion 0.88 (was 0.78) and extension 0.71 (unchanged).

### 3.2 Abductor pollicis longus

The atlas draws APL's tendon 5–9 mm *behind* the flexion axis at the radiocarpal level (computed here, `.tmp/sections.py`, the atlas as drawn). Every measurement contradicts this:

- MRI: the tendon's line lies 10.7 (4.0) mm *in front* of the axis (`garland2018`, ten wrists);
- by excursion APL flexes the wrist with 6.8 (1.9) mm (`garland2018`) and 7 mm (`brand1993` via `gonzalez1997`);
- APL inserts on the base of the first metacarpal in all 24 limbs studied, with slips to the trapezium (63 %) and the thenar muscles (83 %), in front of the axis (`deivasigamani2023`, full text).

**What was done.** A held point can be put at a measured distance in front of the wrist's flexion axis (`ViaSpec::palmar_of_wrist_axis`). APL is held at the tip of the radial styloid, in the first compartment (new level `radial_styloid`), 10.7 mm in front of the axis. Before, it was held at the head of the ulna, 20 mm above the wrist centre, 6.4 mm behind the axis.

**Result.** The flexion moment arm by excursion, averaged over the sweep, is +7.4 mm, against 6.8 (1.9) mm: +0.3 SD. This is a comparison with a different measurement from the one that placed the point. The deviation moment arm is −22.3 mm, against −23.6 (2.5) mm.

EPB, in the same compartment, still extends in the model (−7.8 mm) where Brand's plotted value flexes (4 mm). No MRI value was found for EPB, so it was not moved.

### 3.3 Extensor carpi ulnaris

**Anatomy.**

- ECU's subsheath is a fibro-osseous tunnel fixed to the ulna. It ends 0.5 (0.8) mm proximal to the tip of the ulnar styloid and reaches 10.2 (2.7) mm proximally (`shoap2024`, 12 fresh-frozen wrists; read in full by the helper, so the registry's "abstract" can be upgraded).
- The extensor retinaculum passes over it without attaching to the ulna. It wraps the ulna's side to the triquetrum and pisiform (R18d section 7), so it turns with the carpus.
- Measured: ECU extends with about 10 mm of excursion in neutral rotation, and with less in pronation (`horii1993`). The published model gives −6.0 mm in neutral (`gonzalez1997`).

**What was done.**

- ECU (both heads) is now held at the end of the subsheath (new level `ulnar_styloid`).
- It is also held over the triquetrum, on the proximal row, at the plane through the wrist centre (new bone `triquetrum`, new level `wrist_centre`).
- Where the arm has no row (both wrist coordinates held, or the rigid wrist), the row's points ride with the hand. That is exact, because the row and the hand then stand still together (`biomech_arm` assembly and `with_rigid_wrist`).

**Result.**

| | Before | Now | Measured (`garland2018`) |
|---|---|---|---|
| Flexion moment arm | +2.1 mm | **−3.8 mm** | −4.0 (0.9) mm (+0.2 SD) |
| Deviation moment arm | 25.2 mm | **17.9 mm** | 23.7 (3.3) mm (−1.8 SD) |

The deviation value is inside the spread of the four excursion series: about 17 mm (`horii1993`), 25 (`brand1993`), 27.5 (`loren1996`); pooled by number about 23.3 mm. Holding the tendon to the row costs deviation leverage, because the row takes 0.32 of deviation (R19a).

The subsheath level alone (without the triquetrum hold) left the flexion moment arm at +2.0 mm.

### 3.4 Anconeus: not changed

**What was found.**

- Pereira 2013 gives 14 mm at 0°, falling with flexion (`pereira2013`, abstract; its own edge lengths imply larger values, so it is a lead).
- The published model's path gives 8.1 mm at 0° and 11–14 mm elsewhere. Its origin is 15.8 mm from the axis (`holzbaur2005` geometry, computed by the helper from an openly posted copy of the model; a model, not a measurement).
- An 1981 gives 11 mm at 100° (via `buchanan1995`). The model gives 10.4 mm there.

The atlas origin, 19.5 mm from the axis, gives 16.7 mm at full extension. That is above every source, but no source *measures* the origin's position or a moment-arm curve. `kacena-merrell2026` measured the origin, but only its full text has the numbers. Not changed. The atlas-against-research flag stays.

## 4. Wrist strength after the changes

Each column adds one step. "Base" is the committed model before this round. APL and ECU are the only changes that act at the wrist: PL's change moves its strength by under 0.1 N·m, and BR and PT do not cross the wrist.

| Check (criterion) | Base | + APL held in front | + ECU on the row (committed) | Measured |
|---|---|---|---|---|
| Across studies, extension (within 1 SD) | −1.50 | −2.13 | **−1.64 FAIL** | |
| Across studies, flexion (within 1) | +0.90 | +1.52 | **+1.30 FAIL** | |
| Across studies, radial deviation (within 1) | +1.09 | +0.74 | **+0.85 pass** | |
| Across studies, ulnar deviation (within 1) | +0.45 | +0.56 | −0.21 pass | |
| `delp1996` flexion at 40° (within 1) | 16.1 (+1.05) | 16.4 | **15.0 (+0.76) pass** | 12.2 (3.7) |
| `delp1996` flexion peak (30–50°, within 1) | 17.2 at 25° | 18.8 at −15° | **18.5 at −25° (+1.7) FAIL** | 40° of flexion |
| `delp1996` extension peak | 7.9 | 5.7 | 6.6 (−0.2) | 7.1 (2.1) |
| `delp1996` ulnar deviation (within 1) | 8.7 (−0.4) | 8.6 | **6.7 (−1.26) FAIL** | 9.5 (2.2) |
| `delp1996` radial deviation | 9.8 | 9.1 | 9.1 (−0.9) | 11.0 (2.0) |
| Holzbaur's men, flexion (0.9–1.1) | 0.85 | 0.94 | **0.86 FAIL** | |
| Holzbaur's men, extension | 0.48 | 0.40 | 0.48 | |

**Causes of what still fails:**

1. **APL is now a wrist flexor, as measured.** The strength rule counts it as a wrist muscle (the refit round's judgement R19c, among "the forearm's other muscles"), so it drives APL at the voluntary activation in every flexion effort.
   - That adds about 1.6 N·m to flexion (246 N × about 7 mm) and takes about 2 N·m from extension, where APL used to help.
   - So the APL correction moves flexion across studies from +0.90 to +1.52, and extension from −1.50 to −2.13 (part of that is recovered by ECU).
   - Whether men drive APL fully in a maximal wrist flexion is not measured (judgement). It is a thumb muscle first. A protocol entry for it would need EMG (no source found).
2. **Extension across studies.** As before, the gripping finger flexors oppose a gripped extension (`seo2008`, the refit round). APL's change adds to this.
3. **Ulnar deviation (−1.26 SD).** ECU's deviation leverage fell from 25.2 to 17.9 mm with the triquetrum hold. That is inside the measured spread (Horii 17 mm), but below Garland's 23.7. The shortfall points at how far the row's share of deviation takes from ECU. The share 0.32 is measured, but in two participants (R19a).
4. **The flexion peak** is still on the extended side (−25°), where the men's peaked at 40° of flexion. The fibre-length cause recorded in the test stands, and APL's added flexion moment is largest with the wrist extended.
5. **Holzbaur's flexion (0.86).** This is the gripped-handle protocol (judged) and is little moved.

## 5. Unchanged and labelled as chosen

- **The pisiform** rides on the triquetrum with the row (carpus round 2's default). This is chosen until the Brown database (`akhbari2019`) measures its motion.
- **The tendon-follows-hand rule.** Tendons of muscles that end on the hand take the hand's seat move linearly over the carpus. This is chosen until the same data, or a measurement of the soft tissue over the carpus, arrives.

## 6. Tests and checks

**New and changed tests:**

- `carpus_round3.rs`: beside the row, a held tendon is a pulley of its cylinder's radius. New; passes.
- `arm_catchup.rs`:
  - the pulley test, restated: passes;
  - `the_held_radial_extensors_keep_their_leverage_within_the_measured_band`: new; passes.
- `atlas_arm.rs`:
  - BR and PT must now lie in the measured peak range and follow the Ds relation (passes);
  - BR's peak angle is held; PT's is not held, but printed and reported (it was never held);
  - BR's excursion is held within 0.10 of `murray2000`'s, as the others are (passes).
- `atlas_forearm.rs`:
  - Garland: no exceptions now (all 12 within 2 SD);
  - `three_forearm_extensors…` re-pinned: ECU's elbow arm is 4.0 mm at 90° (was 3.9).
- `carpus.rs`: beside the row, ECU is exempt as FCU is (it is held on the row).
- `atlas_shoulder.rs`:
  - whole-arm quotes re-measured:
    - rigid: 0.37°, 9.52 and 8.65 J, deltoid 0.50 and 0.62 (with shoulder round 4 merged);
    - stretching: 0.30°, 0.01°, 10.06, 9.19 and 0.36 J, deltoid 0.50 and 0.62;
  - `tendons_reckoned_at_slack_length…` re-pinned: the documented failing run now stops at 1.78 s instead of before 1.5 s (a regression window, not a measurement).
- `real_elbow.rs`: the grasped curl's 24 quotes re-measured. For example, fibre work 8.754 → 8.612 J and peak joint force 516 → 492 N.

**Workspace** (measure profile, `--no-fail-fast`, after merging the base at `87a9aab0`): **1,279 passed, 20 failed.**

- **Carried over from the base (7):**
  - the three wrist strength tests;
  - PL's fibre range;
  - supraspinatus with the fixed girdle;
  - the triceps tissue body;
  - the curl lab's framing.
- **Caused by this round, model against measurement (2):** the twitch, and the curl lab's heaviest weight.
  - `weight_curl_gives_the_numbers_its_chapter_quotes`: the lab's 8.5 kg move now stops at 0.02 s, 2.3 N·m short at the start.
  - The muscle refit round had the model lifting 11.0 kg. With the controller now capped at 0.96, and BR and PT re-attached, it fails near the start.
  - Not traced in this round. A likely part: re-attaching BR re-set its slack length by the operating rule (its fibre range is now 0.61–1.42, was 0.85–1.42), so its fibres near extension are short of optimal. **For the owner, before merging.**
- **Caused by this round, numerical (1):** `friction_in_the_two_kilogram_curl` (below).
- **Caused by this round, chapter numbers and lab claims for the book pass (10):**
  - `joint_levers_*` (4): the lab now finds 9 of 9 elbow peaks in range, not 7;
  - `no_stature_puts_brachioradialis_and_biceps_both_inside_the_measured_range`: it quotes BR's 52.0 mm, now 76.7, and its claim is now met at every stature;
  - `fit_to_person_*` (3);
  - `beside_the_bodies_reproduces_the_worked_example` (46.2 N·m);
  - `the_real_elbow_agrees_with_the_arm_tests…`: the holding force at 110°, 261.9 N.

**Other checks:** clippy clean. `./book/build.sh` built, after three register entries were added (`models/arm/register/arm.toml`: the two Ds values and APL's offset). Labcheck: 109 laboratories, 0 failed.

**Failing because of this round, left failing:**

- `an_evoked_twitch_of_the_elbow_flexors_relaxes_as_measured`: half-relaxation 69.9 ms against 66.1 ± 2 ms. The elbow flexors' new levers change the twitch. The ignored fit gives a deactivation time of **0.068 s** (was 0.075). The fit is a global calibration used by every run, so it is left to the owner. It was not changed here.
- `friction_in_the_two_kilogram_curl`: the run with friction on and the one with it off now differ by more than 1e-6° of stray (both print 0.0182°; 703 against 704 steps; the sheath heat is −0.00000 J). No sheathed surface changed. The difference is rounding in the capstan path made visible by the changed dynamics (judgement). For the friction lane.

**Known failing, carried over:** wrist strength (three tests, section 4), PL's fibre range (section 1), supraspinatus with the fixed girdle, the triceps tissue body, the curl lab's framing.

**Tissue files.** The builder rebuilt `tissue.json`. Only one rule string changed: PT's line fibre length, quoted 64.7 → 64.9 mm. `tissue-report.md` rows for BR and PT changed too. Neither change was made by hand; both are noted for the tissue lane.

## 7. For the owner

1. **PL's fibre range:** a measured operating length, or PL named as an exception beside ECRL. The limit was not loosened.
2. **The twitch's deactivation time:** re-fit it to 0.068 s for the new elbow levers, or keep 0.075 s.
3. **BR near extension:** its origin's position across the ridge (the published model has it behind the axis) needs a measurement.
4. **APL in the strength rule:** a protocol value for APL in maximal wrist efforts. It is now a flexor, and is fully driven by judgement.
5. **ECU's deviation leverage** and the row's measured share in deviation (two participants).
6. **Anconeus:** obtain `kacena-merrell2026` and Pereira 2013 in full.

## 8. The lead's follow-up items (2026-11-19, after the first hand-back)

1. **The curl lab's 8.5 kg is not a regression.** The failing check was the *too-fast* move: 8.5 kg in 0.5 s, which must stop and be quoted as so many N·m short. It now falls **2.3** N·m short instead of 2.9, because BR and PT give more leverage. The measured 8.5 kg in 1 s lifts as before. The quote, and the lab's other 19 numbers, are re-measured. For example, brachialis at the end of the hold is 0.59 (was 0.67). BR's slack length is unchanged: it is still the measured 1.40 at full extension (`lieber2005br`, `murray2006`).
2. **Twitch re-fitted:** the deactivation time is now **0.068 s**, from the ignored fit's 0.0683 s.
   - Like for like, it gives `arney2025`'s young men's 66.1 ms.
   - BR and PT rest in the elbow during the twitch, so their new attachments slowed its relaxation to 69.9 ms at 0.075 s.
   - `spec.toml`, the register entry and the finding are updated. The tissue reads the time from the arm definition.
   - **The tissue 2 kg curl was not re-run (18 min), and `elbow-curl.kenrun` was not re-recorded.** That is for the tissue lane.
3. **PL's operating range: no measurement exists.**
   - No PL fibre, fascicle or sarcomere length across postures was found: not from cadavers, not intraoperative (Lieber and Fridén's series cover ECRB, FCU, BR, PT and EDC), not by ultrasound. No cadaver excursion of PL was found either.
   - The optimal fibre length itself conflicts: 6.4 cm (`lieber1992` via `holzbaur2005`; raw values not read), against 89.2 mm in one woman of 87 (`mirakhorlo2016`). With 89.2 mm the check would pass.
   - Registered as the finding `palmaris-longus-operating-range-unvalidated` (open). **The check stays failing.**
4. **APL in the strength rule:** no EMG of APL in a maximal wrist effort was found. It now takes R19c's judged rule for the thumb's and fingers' long muscles (`Group::DigitExtensor`, with EPB), labelled judged.
   - In a gripped extension, a long digit extensor that flexes the wrist (only APL) is driven as the other antagonists are (0.11 and 0.10), not at the voluntary activation.
   - Results:

     | Check | Now | Before this item |
     |---|---|---|
     | Flexion across studies | **+0.81, passes** | +1.30 |
     | Extension across studies | −1.67, fails | −1.64 |
     | Radial deviation across studies | **−1.51, fails** | +0.85, passed |
     | Ulnar deviation across studies | +0.10 | |
     | Delp radial deviation | 7.2 N·m (−1.9 SD) | |
     | Delp ulnar deviation | 7.3 N·m (−1.0 SD) | |
     | Delp flexion peak | 18.5 at −25° | |
     | Holzbaur's flexion | 0.79 | |

   - Radial deviation now falls because APL, the largest radial lever (22 mm), is driven at the judged 0.15 for digit muscles in a deviation pull. A measured APL activation in radial deviation would settle it.
5. **ECU's deviation share and BR's origin across the ridge.**
   - The row's share of deviation is **measured**: 0.32, span 0.14–0.40 (`andreassen2026data`, two participants, R19a).
   - ECU's hold over the triquetrum is **derived**: it is where the atlas tendon crosses the plane through the wrist centre. No measured position of the tendon over the triquetrum was found.
   - BR's origin across the ridge is **derived**: the far part of the atlas's own contact, which is placed only by its distance from the axis. Murray's digitised coordinates were posted on a page that no longer exists, and no other measurement of the origin's position across the ridge was found.
6. **Anconeus:** `kacena-merrell2026` (full text) and `pereira2013` are added to `data-requests.md`, section 1.1.
7. **The friction curl is rounding only.** The sheath heat is −1.1e-18 J. One extra adaptive step (704 against 703) moves the stray by 1.4e-6°. The bound is now 1e-5°: a thousandth of the stray, and five orders of magnitude below friction's effect in the wrist's motions. It passes.

## New sources (not registered; proposed ids)

| Proposed id | Citation | Depth | Used for |
|---|---|---|---|
| `vymazalova2015` | Vymazalová K., Vargová L., Joukal M. (2015). Variability of the pronator teres muscle and its clinical significance. Rom J Morphol Embryol 56(3):1127–1135 | full (helper) | PT septal origin, 28.4 (11.4) mm, 70.6 % of 68 limbs |
| `deivasigamani2023` | Deivasigamani S. et al. (2023). Hand (PMC9806545) | full (helper) | APL insertions |
| `zukawa2026` | Zukawa M. et al. (2026). Plast Reconstr Surg, doi:10.1097/PRS.0000000000012298 (PMC12806161) | full (helper) | PL travel in awake patients |
| `caughell1988` | Caughell K.A. et al. (1988). J Hand Surg Am, doi:10.1016/S0363-5023(88)80083-2 | abstract | PL and the aponeurosis are separate structures |
| `doyle1990` | Doyle J.R. (1990). J Hand Surg Am, doi:10.1016/S0363-5023(09)91109-1 | abstract | palmar aponeurosis pulley |
| `tang1998` | Tang J.B., Ryu J., Kish V. (1998). J Hand Surg Am 23:986, doi:10.1016/S0363-5023(98)80004-X | abstract | ECU excursion (lead) |
| `pereira2013` | Pereira B.P. (2013), anconeus, measured attachments and a 2-D model | abstract | lead |

Registered sources used: `murray2000`, `murray2002`, `murray1995`, `gray1918`, `olewnik2018`, `olewnik2017`, `garland2018`, `gonzalez1997`, `horii1993`, `loren1996`, `shoap2024`, `stecco2009pl`, `holzbaur2005`, `andreassen2026data`, `ettema1998`, `freylaw2012`, `stevens2014`, `buchanan1995`, `bojsen1974`.
