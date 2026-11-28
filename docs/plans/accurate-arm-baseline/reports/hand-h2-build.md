# Hand stage H2, build round: the individual fingers and the thumb

Lane H, 2026-11-28. Base: `feature/accurate-arm-baseline` at `bb53dbe1` (joint round 15, part 2). The design is R22c's (`r22c-hand-h2.md`), which itself follows R18e section 7.3. The two other inputs are the grip control of grasp rounds 2 and 3 (`grasp-round2-default.md`, `grasp-round3-grip-control.md`) and the carpus seat of joint round 15 (section 7).

**Labels.**
- **Measured** numbers are printed by this round's runs.
- **Computed here** numbers come from this round's scripts.
- **Derived** means computed from sourced values plus a stated assumption.
- **Judgement** or **chosen** means no source gives the value.
- Registry ids are in `reference/sources/`. This round's new ids are in `hand-h2.toml` (table at the end).

**Terms** (R22c's summary has more):
- **MCP, PIP, DIP:** a finger's knuckle, middle and end joints.
- **CMC:** the thumb's saddle joint on the trapezium.
- **Held pulley:** a cylinder on a joint's axis that a tendon cannot leave. The tendon's excursion per radian of joint turn is then exactly the cylinder's radius, its moment arm.
- **Slip:** one finger's share of a muscle with tendons to several fingers.

## Summary

| Brief item | Outcome |
|---|---|
| Andreassen 2026's digit meshes committed, reproducibly | **Done.** All 57 meshes (3 hands × 19 digit bones), CC BY 4.0. They sit beside the carpal meshes in `models/ct/andreassen2026/original/`. `tools/research/hand2/copy_digit_meshes.py` copies them byte for byte from the checked local download, verifying each sha256 before and after. The manifest script (`tools/research/carpus1/andreassen_manifest.py`, 128 of 128 files) and the attribution files cover them. R22c's 1,303 CT values reproduce from the committed copy. |
| Joints from the CT hands (mean of the three) | **Done.** A derived table, `models/ct/andreassen2026/digit_joints_h2.json`, is written by `tools/research/hand2/digit_joints.py` with R22c's methods. It holds every hand's values with its metadata, plus the mean. The builder lays the mean on the atlas metacarpals, scaled by the third metacarpal (×1.0685). That gives 21 coordinates: per finger MCP flexion and deviation, PIP and DIP; for the thumb CMC FE and AA on `crisco2015`'s skewed axes, MCP flexion and abduction, and IP. Every coordinate is zero with the digit straight. The reference is the posture the atlas draws. |
| Tendons, pulleys, extensor mechanism | **Tendons and pulleys done.** FDS (both parts), FDP and ED are split into four slips each. FPL, EPL, EPB, APL, EI and EDM go to their digits: 22 tendons in all. Each joint has a held pulley whose radius is the measured moment arm (R22c section 3.1's defaults). **The extensor network is not built** (R22c section 4's minimal network): the ED slips extend all three joints, as ARMS did. |
| Muscles at measured PCSA, specific tension | **Done**, 17 intrinsic muscles at cadaver PCSA. **Difference reported, not chosen silently:** R22c section 5 used 50.8 N/cm² (`saul2015`). The model's rule is 58.7 N/cm² (the muscle refit round), and the builder uses the model's. So every intrinsic is 15.6 % stronger than R22c's table: all interossei 394 against 341 N; adductor pollicis 235 against 203 N. Each muscle's provenance gives both numbers. |
| Validation tests | **Built** (`crates/biomech_arm/tests/hand_h2.rs`, 7 tests). **4 pass and 3 fail** (section 2): T-M2 and T-M1 against Table 1, Lee and Smutz pass. Franko's angle-dependent curves fail (12 of 84 samples outside 2 SD). Kursa's press fails on FDP (1.64 N per N, −1.1 SD), as R22c predicted for constant moment arms. Valero-Cuevas's fingertip forces are 2–4 SD weak, which is what an arm without the extensor network gives. Tenodesis is smooth and curls the measured way; it is reported, not judged, because `su2005` is an abstract. |
| Made the default? | **No: H2 stays staged** behind `ArmDefinition::with_hand` (section 4). Three measured tests fail. The handle contact on several phalanges, which the grip law needs, is not built, so T-G1, T-P1–T-P4 and T-G4 cannot be run yet. |
| The grip law and the 8.5 kg curl | **Unchanged and still working.** The default hand is H1. `arm.json` gains only the `hand` key, which nothing reads unless `with_hand` is called. The grasp tests and the weight-curl lab move by nothing (section 5). |
| R22c's proposed ids | **Registered** (`reference/sources/hand-h2.toml`): `franko2011`, `martin2012`, `valerocuevas1998`, `shi2020`, `dionysian2005`, `kalshoven2024`, `crisco2015`, `bk2024`, `kursa2006niosh`, `su2005`, `massywestropp2023`, and `halilaj2013` (crisco2015's frame). |

## 1. What was built

### 1.1 Data

- **The digit meshes.** The owner approved the carpal subset on 2026-11-18. R22c left adding the digits to the lead, and the lead's brief asks for them. The licence record (`LICENSE-AND-ATTRIBUTION.md`) now covers 87 meshes and 41 transform CSVs.
- **The joint table** (`digit_joints_h2.json`). It holds, per hand and as the mean, everything in bone frames, so that the builder can lay the digit out straight:
  - each metacarpal's base-to-head vector and head radius;
  - each phalanx's joint-to-next-joint vector, the next joint's axis, and its centroid;
  - R22c's bony floors;
  - the CT volumes of all 27 hand bones;
  - for the thumb: the metacarpal's MCP axis and its two CMC axes.
- **The phalanx frames.** Each phalanx's volar direction is its own head's, across the condyles' spread, not the scan's +y. The fingers of a flat hand lie turned up to about 20° about their long axes (the arch). Using +y would have tilted the DIP axes 18–23°. With the heads' own frames, the table's axis tilts are R22c's: index PIP −9.4° deviation and +0.8° twist; the DIP axes within 3° of square.
- **The thumb CMC.** The axes are `crisco2015`'s mean kinematic axes, read for this round in full from the NIHMS manuscript (44 subjects in vivo):
  - FE: 63° radial of dorsal, elevated 21° proximally, through 3.1 mm proximal and 2.1 mm dorsal of the saddle;
  - AA: 4° ulnar of volar, elevated 25° distally, through 9.2 mm distal and 0.6 mm ulnar.

  They are laid in each CT trapezium's frame, built from R22c's saddle fit as `halilaj2013` builds it **(judgement: the facing patch's centroid stands for the saddle's inflection point)**. On the CT hands they come out 54.0° apart as lines and 10.1 mm apart (Crisco 56 (19)° and 9.2 (2.5) mm). The saddle's own curvature axes are kept in the table for comparison.

### 1.2 Builder (`crates/arm_builder/src/hand.rs`, `[hand]` of `spec.toml`)

- **Laying the table on the atlas.** Each atlas metacarpal (seated with the hand) gets the CT script's frame: long axis by least inertia, the hand's palmar direction made perpendicular to it, and their cross product. Its base is the proximal end.
  - The CT chain is laid from there, scaled by 61.8/57.8 mm (atlas against CT third metacarpal, base to head centre).
  - The MCP centres land 0.8–2.9 mm from the atlas heads' own sphere centres: index 1.21, middle 0.79, ring 1.21, little 2.86 mm (built-report).
  - The distal carpal row's seat is read from `carpus_seating_jr15.json` by the builder's seated atlas; no number from it is copied. The trapezium's turned pose is the one used to orient the thumb's axes.
- **The posture the atlas draws** (reference angles):
  - index MCP 11.9° flexion, 3.1° radial deviation, PIP 19.4°, DIP 9.4°;
  - middle 10.9, 2.2, 8.3, 17.8°;
  - ring 10.2, 4.6, 14.9, 24.4°;
  - little 9.1, 4.0, 10.3, 10.0°;
  - thumb MCP 18.0° and −3.4°, IP 2.6°.
- **Link lengths** (MCP to PIP, PIP to DIP, DIP to tip):
  - index 45.8, 24.8, 20.6 mm;
  - middle 50.9, 30.6, 21.3 mm;
  - ring 47.9, 29.1, 21.6 mm;
  - little 38.3, 20.3, 19.7 mm.
- **Masses** (derived, R22c section 7). The segment's 0.3965 kg is shared as the CT hands' 27 bone volumes share it: the digits take 0.1731 kg. Each body's inertia is its atlas surface's, scaled to that mass (soft tissue's spread left out, as in H1).
- **Tendons.**
  - Shares come from `holzbaur2005`'s compartment forces; the model's own totals are kept.
  - MCP moment arms are `lee2015-finger`'s index values (FDS 12.4, FDP 11.5, ED −7.4 mm), scaled per finger by `martin2012`'s in vivo FDS ratios (1, 0.996, 0.920, 0.839).
  - PIP and DIP moment arms are `franko2011` Table 1 means.
  - The extensors' PIP and DIP pulleys are the CT dorsal floor plus the hood's 1.2 mm.
  - The thumb has `smutz1998`'s moment arms at the CMC and `franko2011`'s FPL at its MCP and IP.
  - Sideways moment arms at the knuckle are an offset along the flexion axis: the index from `lee2015-finger`; the other fingers centred (judgement).
  - Each tendon keeps its muscle's path to its first point on the hand. The extensors, whose atlas ends lie at the knuckles, instead keep a point on the same line 0.4 of the way from the wrist (chosen), so their line across the wrist is kept.
- **Intrinsics.**
  - Finger: seven interossei and four lumbricals (`jacobson1992`), plus ADM and FDM (`mirakhorlo2016`).
  - Thumb: adductor pollicis, FPB, APB and opponens (`valerocuevas2003`).
  - Finger MCP moment arms are `an1983`'s index values as `valerocuevas1998` lists them.
  - Opponens digiti minimi is left out: the fifth metacarpal is rigid in H2.
  - The lumbricals' origin is fixed in the palm. A path whose origin rides on FDP is not built.
- **Passive joint moments** (`biomech_arm::hand::JointMoment`, one per coordinate):
  - MCP: the mean of `shi2020`'s four healthy fits;
  - PIP: `dionysian2005`'s 0.029 N·m/rad about 25°;
  - DIP: scaled by 2.9/3.5;
  - thumb CMC: `kalshoven2024`'s toe and linear stiffness;
  - MCP deviation and the thumb's MCP and IP: chosen;
  - walls of 0.3 N·m/rad beyond each range (chosen).
- **The parameter register** has the hand's entries (`models/arm/register/arm.toml`).

### 1.3 Library (`crates/biomech_arm/src/hand.rs`)

- `HandDefinition` is written into `arm.json` as `hand`, beside the grasp.
- `ArmDefinition::with_hand()` adds the bodies and the landmarks (`index_tip` … `thumb_tip`). It splits each source muscle into its slips: forearm path kept, peak force times share, and each slip's slack length moved so that its fibres keep their length in the reference pose. It adds the intrinsics, each with its operating length set over its named coordinate's range, as H1's lumped intrinsic was.
- The hand body gives up the digits' mass, centre and inertia, so the segment's are kept exactly (test: 3e-16 m).
- `Arm::assemble` adds the joint moments whenever the digits are present.
- **Staging toggle:** H2 is on only through `with_hand()`. The default arm, H1's grasp and `KENOMA_HAND` are untouched. H1 is not removed (it stays until H2 is the default).

## 2. Against the measurements (measured; `cargo test -p biomech_arm --test hand_h2 -- --nocapture`)

| # | Target (source, n) | Model | Verdict |
|---|---|---|---|
| T-M2 | link lengths, the CT means after scaling (3 hands) | equal to 0.01 mm | **pass** (by construction) |
| T-M2 | thumb CMC axes 56 (19)° as lines, 9.2 (2.5) mm apart (`crisco2015`, 44) | 54.1°, 10.7 mm | **pass** |
| T-M1 | PIP and DIP flexors within 2 SD of `franko2011` Table 1 (6 arms) at 0, 20, 40, 60, 80° | equal to the means at every angle (held pulleys) | **pass** |
| T-M1 | index MCP within 2 SD (An's 2.5 mm) of `lee2015-finger` | FDS 12.29–12.40, FDP 10.61–11.50, ED −7.40 mm | **pass** |
| T-M1 | thumb: FPL MCP 16.63, IP 11.74 mm (`franko2011`); all 8 thumb muscles at the CMC within 2 SD of `smutz1998` (7 hands) | 16.58, 11.74 mm; CMC equal to Smutz | **pass** |
| T-M1 | `franko2011` Table 2's curves at 7 angles across each fitted range, 2 SD | **12 of 84 samples outside** (the constant pulley misses the curves' dip and rise at the ends of their ranges) | **FAIL** |
| T-F1 | Kursa's press: FDP 2.4 (0.7), FDS 1.5 (1.0) N per N (`kursa2005`, 15) | FDP 1.64 (−1.1 SD), FDS 2.13 (+0.6 SD); FDP:FDS 0.77 | **FAIL** on FDP |
| T-F2 | index fingertip maximal force, palmar 27.9 (4.1), distal 24.3 (8.3), medial 22.9 (7.8), lateral 14.7 (4.8), dorsal 7.5 (1.5) N (`valerocuevas1998`, 8) | 12.6, 7.8, 0.7, 1.9, 1.0 N (−3.7, −2.0, −2.9, −2.7, −4.3 SD) | **FAIL** |
| T-T1 | tenodesis slopes 0.30, 0.42, 0.16 °/° (`su2005`, 50; abstract) | 0.14, 0.56, 0.25 °/°; smooth, curling as the wrist extends (MCP 54.5 → 71.3°, PIP −9.3 → 57.7°, DIP −6.8 → 23.3° from 60° flexion to 60° extension) | **reported** (an abstract cannot be an acceptance target); the qualitative test passes |

**The 12 curve misses** all lie at the ends of the curves' fitted ranges (measured):
- near straight (3–4°): every PIP flexor but FDP of the middle finger, and the index's FDP at the DIP. For example, the index's FDP at the PIP is 10.71 against 13.31 mm, 2 SD 1.67 mm.
- deep in flexion (69–76°): the index's and little finger's FDP at the PIP and their FDS. For example, the index's FDP at 69° is 10.71 against 14.93 mm.
- In between, the constant mean lies within 2 SD of every curve.

**Reading.**

- **T-F1 fails as R22c predicted.**
  - R22c's planar statics with constant Franko means gave FDP 1.53 (−1.2 SD) and FDS 2.03. The model, with its real 3-D geometry, gives 1.64 and 2.13.
  - FDP is set by DIP equilibrium, so it varies as 1/r_DIP. Franko's curve at the press's 20° of DIP flexion is 6.4 mm, against the constant 7.71 mm, and gives FDP 1.85 (R22c).
  - So the missing piece is the **angle-dependent moment arm** (R22c section 3.1's default), which this round's held pulleys do not have (section 3).
  - In this press **FDP:FDS is 0.77**. It was H1's unlike 0.98, against 1.6 measured. It is a reported outcome, not a target (R22c section 6.1).
- **T-F2 is weak because the extensor network is missing.**
  - Pressing palmarly, FDP and FDS over-flex the MCP against the IP joints. Their MCP moment arms are 11–12 mm against the PIP's 9–11 mm and the DIP's 7.7 mm.
  - The solution saturates extensor indicis (29 of 30 N), the first palmar interosseus (44 of 44 N) and the lumbrical (6 of 6 N), and the force stops at 12.6 N.
  - In the finger, the interossei and lumbricals reach the IP joints through the lateral bands. That is what the network gives (R22c section 4; `hu2014`: the network lowers the intrinsics' forces by 22–61 % in pressing).
  - The direction frame is a judgement: the distal phalanx's own frame, palmar perpendicular in its flexion plane.
- **The tenodesis is no longer abrupt.**
  - H1's grasp jumped from straight to 90°. H2's MCP, PIP and DIP move smoothly over 120° of wrist motion, as the joints' own moments now resist the extrinsic tendons.
  - The PIP and DIP slopes run about 35–55 % high and the MCP's 55 % low. This is consistent with R22c's warning that the PIP's passive balance is where H2 would miss.
  - The calibration R22c names is not done: extrinsic slack lengths fitted to `knutson2000`'s wrist-dependent share (T-T2). Knutson is read as an abstract only.
  - Gravity is left out of this relaxed balance (judgement: Su's hand orientation is not in the abstract).
- **FDP at the index MCP falls to 10.61 mm at 85°**, near the joint's 86° limit, against 11.50 elsewhere. It is still within 2 SD. The likely cause is the pulley's turn window, centred on the range, meeting the deviation offset near the end **(judgement, not traced)**.

## 3. Where the build departs from R22c's design (reported, not hidden)

1. **Constant, not angle-dependent, moment arms.**
   - R22c recommends Franko's per-finger curves at the PIP and DIP, through a radius that varies with angle or two via points per phalanx. The second needs Lin 1989's pulley offsets: access needed.
   - A held pulley here has one radius. Representing the curves needs either a path element whose excursion is a polynomial in the joint angle, or the via points.
   - It decides T-F1 and the curve test.
2. **No extensor network.** R22c section 4's minimal network (one EDC input, interosseus and lumbrical side inputs, a central slip, conjoined lateral bands, nodes on held pulleys solved by energy minimisation) is not built. It decides T-F2, the IP joints' extension and `lee2008-extensor`'s slip forces (T-N1).
3. **No several-body handle contact.** The grip law (grasp round 3) holds an angle on one grasp coordinate. H2 has 21. The handle contact on the middle and distal phalanges and the palm, with the squeeze shared among them (R22c section 7 step 7), is not built. So T-G1–T-G4 and the pinch targets are not run, and the grip law and the curl cannot yet run on H2.
4. **No lumbrical origin riding on FDP** (a new path kind). The lumbricals arise from a fixed point in the palm.
5. **No sheath friction in the dynamics.** The hand's pulleys carry `sheath_friction`'s coefficients for the static capstan option, as the wrist's do. R22c section 3.2 wants friction in `Model::evaluate`, which needs sliding speeds.
6. **Specific tension:** 58.7 N/cm² (the model's rule), not R22c's 50.8 (summary table).
7. **The long flexors' totals are the model's** (FDS 501 > FDP 403 N). R22c (judgement) flags this as one cause of H1's ratio, against `holzbaur2005`'s 227 and 294 N. It is left for the forearm-share round, which owns those shares. The slips are split at build time, so they follow whatever totals that round sets.
8. **Thumb MCP and IP ranges are chosen** (`hume1990`, `mallon1991`: access needed). The thumb's MCP abduction axis is chosen square to the flexion axis and the bone (`hollister1995` unread).

## 4. Why H2 is not the default yet

The owner's rule makes every validated part default-on. H2 is not yet validated:

- three measured tests fail (the curves, T-F1, T-F2);
- the grip targets cannot run without the several-body handle.

Switching now would also drop the measured grip law. It runs on H1's one coordinate, and H1 meets V1–V7 and grip 379 N (`odriscoll1992`: 402 (131) N).

**In order (judgement), to make H2 the default:**
1. Angle-dependent moment arms at the PIP and DIP (T-F1, the curves).
2. The minimal extensor network (T-F2, T-N1).
3. The several-body handle contact and the grip law on it: T-G1–T-G4, T-P1–T-P4, then the curls. Then remove H1.

## 5. The grip law and the 8.5 kg curl

- Both run on the default arm, which this round does not change.
- `arm.json` changes only by the added `hand` key: every other key is byte-identical to the base. `with_hand` is not called by any existing run, and `Arm::assemble` adds the joint moments only when the digits are present.
- The grasp's tests (S 1.67, μ 0.45, 27 N/mm) and the weight-curl lab (8.5 kg) pass with the base's numbers (section 6). Their numbers do not change.

## 6. Checks

**Workspace tests:** measure profile, on `71e16b65` before merging the base (the merge brought only documents and research scripts). Result: **1,360 passed, 33 failed, 106 ignored.**

- **3 are this round's H2 tests**, each failing on a measurement (section 2):
  - `moment_arms_follow_frankos_curves_at_every_sampled_angle`;
  - `kursas_press_loads_each_flexor_within_its_measured_spread`;
  - `the_index_fingertips_largest_forces_lie_within_the_measured_spread`.

  They block H2 from becoming the default. None was loosened.
- **30 are not this round's.** They are the failures joint round 15 lists on the base (the base itself was not re-run here). None reads the hand: `with_hand` is called only by `hand_h2.rs`, and the default arm's definition is unchanged except for the added key.
  - **Model checks:**
    - wrist strength ×3;
    - palmaris longus's fibre range (`fibre_lengths_stay_within_reach_over_the_ranges_of_motion`);
    - supraspinatus (`shoulder_fibre_lengths_over_the_ranges_of_motion`);
    - `no_stature_puts_brachioradialis_and_biceps_both_inside_the_measured_range`;
    - `arm_part`'s nine (`every_path_is_in_the_chapter_tables…`, the fit-to-person and joint-levers tests);
    - beside-the-bodies, held tendons;
    - `the_laboratory_reproduces_the_chapter`;
    - the real elbow's moment arms and agreement;
    - nerves round 1's three (median strain, ulnar strain and excursion).
  - **Chapter numbers joint round 15 moved:**
    - the weight curl (the 8.5 kg too-fast curl's shortfall);
    - grip strength;
    - grasp;
    - bone bending;
    - six freedoms;
    - ligament bundles;
    - joint balance ×2 (`opening_under_a_moment…`, `valgus_stiffness_of_the_joint…`).
  - That is the base's 28 plus nerves round 1's three, less the anatomy chapter's triceps quote, which passes here.
- **The grasp and the curl:**
  - `grasp.rs` 9 of 9 and the whole-arm grasp runs pass.
  - The weight-curl and grip chapter tests fail on the base's quoted numbers, as joint round 15 lists. This round moves neither.

**Other checks:**
- `cargo clippy -p biomech_arm -p arm_builder --all-targets -D warnings`: clean. rustfmt applied to the three new files.
- `arm_builder --check`: passes, after the merge.
- `python3 tools/book/sources.py check`: 2,085 sources ok; 0 entries without a licence class.
- `copy_digit_meshes.py --check`: 57 of 57, with and without the local download. `andreassen_manifest.py`: 128 of 128. `digit_joints.py`: matches. `r22c_ct_hand.py` on the committed copy: 1,303 of 1,303.
- `./book/build.sh`: built (WASM and mdBook). Labcheck: 109 laboratories, 0 failed.
- Proofs: not touched.

## 7. For the owner

1. **Which comes first:** angle-dependent moment arms, the extensor network, or the several-body handle? All three are needed before H2 can be the default. The order in section 4 is a judgement.
2. **Specific tension for the intrinsics:** the model's 58.7 N/cm² was used, not R22c's 50.8. Is that right for the hand's muscles, which were not part of the refit's 67 comparisons?
3. **The long flexors' totals** (FDS above FDP against Holzbaur's cadavers): for the forearm-share round, or for H2?
4. **The digit meshes in git:** the 57 CC BY 4.0 meshes (13 MB) were committed on the lead's brief, on the carpal subset's terms. Keep them?

## Sources

New in `reference/sources/hand-h2.toml` (R22c's proposed ids, with its read depth):

| Id | Citation | Read | Used for |
|---|---|---|---|
| `franko2011` | Franko et al. 2011, J Biomech 44:1987 (PMC3124620) | full (re-read this round) | PIP/DIP and FPL pulleys; T-M1; the curves |
| `martin2012` | Martin et al. 2012, Clin Biomech 27:453 (PMC3328664) | full | the MCP pulleys' finger ratios |
| `valerocuevas1998` | Valero-Cuevas et al. 1998, J Biomech 31:693 | full | T-F2; an1983's intrinsic moment arms |
| `shi2020` | Shi et al. 2020, Front Bioeng Biotechnol 8:592637 (CC BY) | full | MCP passive moment |
| `dionysian2005` | Dionysian et al. 2005, J Hand Surg Am 30:573 | abstract | PIP/DIP passive moment |
| `kalshoven2024` | Kalshoven et al. 2024, J Biomech 166:112129 | full | thumb CMC ranges and passive moment |
| `crisco2015` | Crisco et al. 2015, J Hand Surg Am 40:289 (PMC4306611) | full (re-read this round) | thumb CMC axes; T-M2 |
| `halilaj2013` | Halilaj et al. 2013, J Biomech 46:1031 | registry | crisco2015's trapezial frame |
| `bk2024` | Normative finger ROM, 390 hands (PMC11436331; CC BY-NC-ND) | full | finger ranges |
| `kursa2006niosh` | Kursa, Rempel et al., NIOSH report PB2006-101716 | full | Kursa's second set (R22c) |
| `su2005` | Su et al. 2005, Clin Biomech 20:491 | abstract | tenodesis, reported |
| `massywestropp2023` | Pinch norms, 520 adults (PMC10264857; CC BY-NC-ND) | full | T-P1/T-P2, for the handle stage |

Registry ids used: `andreassen2026data`, `holzbaur2005`, `lee2015-finger`, `an1983`, `smutz1998`, `valerocuevas2003`, `jacobson1992`, `wang2014-lumbrical`, `mirakhorlo2016`, `qian2014`, `kursa2005`, `saul2015`, `deleva1996`, `bodyparts3d-2009`, `hume1990`, `knutson2000`, `mcfarland2023`, `odriscoll1992`.

The thin citations R22c took from its helper (`bk2024`, `massywestropp2023`) still need completing from their records.
