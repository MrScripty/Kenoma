# Hand round H2g: the thenar muscles from measured lines, the pinch's contact, the hypothenar and index levers, the abduction norms

Lane H, round H2g, 2026-11-28. Base: `feature/accurate-arm-baseline` at `a379fbce` (R28a merged). Inputs: `r28a-hand-gaps.md` (its ranked plan, section 7), `hand-h2f.md`, `hand-h2e.md` and `tools/research/r28a/` (the `mirakhorlo2016data` tables, CC BY 4.0).

The lead's brief: do R28a's ranked plan in order, committing as you go; compare the three index-abduction protocols and pool those that match the model's test (never loosen); make H2 the default only if every measured hand test passes and the curl runs.

**Labels.**
- **Measured:** printed by this round's runs (measure profile): `--test hand_h2`, `--test hand_h2_grip`, and `--test hand_h2_curl -- --ignored`, each with `--nocapture`.
- **Derived:** computed from sourced values plus a stated assumption. Every `mirakhorlo2016data` value is derived, n = 1 (one fresh-frozen right arm, F 87 y, Optotrak).
- **Judgement:** no source gives it.
- **Timing:** the CPU limit was 45 W. No wall time is compared.

One helper read the three abduction papers in full (told not to fork; it did not). Its quotes for the decision in section 5 were checked against the registry's notes.

## Summary

| Step | Outcome |
|---|---|
| 1. Thenar muscles and FPL from measured lines | **Built.**<br>– The origins and the lines across the CMC's axial rotation come from `mirakhorlo2016data`. They are mapped onto the model's first and third metacarpals by their landmarks and joint axes (`tools/research/h2g/h2g_thenar_map.py`).<br>– FPB and the adductor are split into their two heads.<br>– The CMC's flexion and abduction stay on `smutz1998`'s pulleys.<br>**Every thenar head and FPL now pronates.** At the CMC's zero: OP +5.95, APB +7.03, FPB +11.84 / +8.51, AdP +3.64 / +5.88, FPL +3.21 mm. These are the donor's values times the bones' length ratio, 47.5 / 44.5. Before: OP −7.2, APB −5.9, FPB −7.2, AdP +0.8, FPL −7.0 mm.<br>– New test, passes.<br>– T-M1 passes, with `smutz1998`'s signs asserted. The script finds 14 of 14 signs as R28a did. |
| 2. Thumb IP, FPL and CMC flexion | **The pinch's contact was not physical.** In the tip pinch the index pushed the thumb pulp's nail side, so its push flexed the thumb's IP (+19.1 mm per N) and FPL carried nothing.<br>**Now each pulp is a ball,** and the force runs along the line of the balls' centres, as a gauge's flat jaws give. The posture must put the contact on the thumb pulp's volar half.<br>**Pinches:** tip 0.27 kg, palmar 0.47 kg, key 0.00 kg (norms 5.80, 7.50, 8.45 kg). All three fail. With step 1 alone and the old contact: 1.12 / 0.00 / 0.09 kg. With the new contact and without step 1: 0 / 0 / 0.<br>**FPL is not the limit.** It carries 22–27 N of a 126–162 N ceiling, with IP levers of 12.5–16.9 mm.<br>**The thumb's base is.** Force at the IP (reported against `li2003thumbmotor`, abstract): flexion 0.6 N against 104.8 N, extension 16.8 against 26.0, abduction 4.2 against 59.9, adduction 1.4 against 48.4. With the CMC's flexion held, flexion rises to 22 N. |
| 3. Hypothenar levers; the curl | **ADM** 5.70 / −7.46 mm (was judged 2.0 / −6.77). **FDM** 7.52 / −3.61 mm (was 7.0 / −1.0). Both derived, n = 1.<br>**The 8.5 kg curl on H2 still stops at t = 0.** The same 9 muscles are at their ceiling. The little MCP's shortfall falls from 0.097 to 0.079 N·m. |
| 4. Index intrinsics as a variant | Variant `index-intrinsics-mirakhorlo`: FDI 9.78 / 4.71, PI −7.99 / 3.01, lumbrical 7.28 / 4.90 mm.<br>– Abduction **falls** to 21.1 / 22.9 N (from 21.6 / 23.5). The long extensors now bind, not the FDI (95 of 141 N).<br>– T-F2 lateral 11.5 → 8.3 N (−1.3 SD, fails).<br>– **Not adopted.** |
| 5. Load-dependent extensor network | **Not built; reported.** On `valerocuevas2007`'s input-ratio sweep, the model's fixed shares give a central-to-terminal ratio of 2.59 → 0.60 (12:1 → 0:1). The cadaver fingers kept about 2.05 → 2.25 (`tools/research/h2g/h2g_network_sweep.py`). The extensor's own shares (`lee2008-extensor`) send most of ED to the terminal tendon. |
| Abduction norms (lead's rule) | **Pooled:** `tracy2015` and `cho2026himdna` both hold the hand fixed as the model does: 26.8 (14.1) N, n 75.<br>**Printed only:** `sars2018` (no fixation; the subject holds the transducer).<br>**The model: 22.3 N, −0.32 SD. Passes.** |
| Default | **H1 stays the default.** H2 fails T-F2 (palmar, medial, dorsal), the pinches and the curl. No H1 number moves (section 7). |

## 1. The thenar muscles and FPL from measured lines

### 1.1 The mapping (`tools/research/h2g/h2g_thenar_map.py`, derived)

**First metacarpal frame.**
- Origin: the base landmark MC1b.
- y: along MC1b → MC1h, distally.
- x: the thumb MCP's functional flexion axis (Table 3), turned so that flexion is positive, and made square to y.
- z = x × y.
- Coordinates are divided by the donor's bone length, 44.5 mm.
- **On the model** the same frame is built from:
  - the atlas first metacarpal's base and long axis (the axis of the CMC's axial rotation);
  - the CT thumb-MCP flexion axis, square to it;
  - the bone's extent along that axis, 47.5 mm.
- Both frames share the long axis. So a line's lever about the axial rotation maps exactly, times 47.5 / 44.5 = 1.067, whatever the second axis.

**Hand frame.**
- From the third metacarpal's base and long axis, with the second metacarpal's base for the radial direction.
- The donor's bone is 54.0 mm, the atlas's 68.3 mm.
- It places the origins on the hand. They set only path length, which the slack takes up.

**What is laid** (`MeasuredLineSpec` in `crates/arm_builder/src/hand.rs`; the spec's `measured` entries):
- The origin centroid, on the hand: the path's first point.
- Past the CMC's two pulleys:
  - the same origin seen from the metacarpal, laid at the CMC's zero on the link before the axial rotation;
  - then a point of the measured line on the metacarpal:
    - OP: its insertion centroid, at half the bone's length;
    - the muscles that end on the proximal phalanx: the line's point level with the head;
    - FPL: its two printed via points (carpus, first metacarpal).
- The MCP's pulley follows.
- **So the segment across the axial rotation is the measured line.** FE and AA keep `smutz1998`'s pulleys (R28a: add via points rather than move the measured ends).
- `--check spec.toml` confirms that the spec carries the script's numbers (0 differences).

**FPB and the adductor are split into their heads** (the volume rules already name them so):
- PCSA is `valerocuevas2003`'s whole muscle, shared as the donor's heads (Table 2 of `mirakhorlo2016`):
  - FPB: superficial 0.37 cm², deep 0.29 cm² (21.0 : 16.5);
  - adductor: oblique 2.83 cm², transverse 1.17 cm² (129.3 : 53.3).
- Fibre lengths are the donor's per head: 49.6 / 23.0 and 30.7 / 40.8 mm. H2f used the means.
- Each head keeps the whole muscle's `smutz1998` CMC arms and `valerocuevas2003` MCP arms **(judgement: neither source parts the heads)**.
- The transverse head's 24° pennation is left out, as for every intrinsic **(judgement)**.

### 1.2 The levers (measured; new test `the_thenar_muscles_and_fpl_pronate_the_first_metacarpal_as_measured`)

| Muscle | Donor (R28a) | Model, CMC zero | Model, atlas posture | Tested band | H2f, CMC zero |
|---|---|---|---|---|---|
| Opponens pollicis | +5.58 | **+5.95** | +6.22 | +4.20 to +6.58 | −7.21 |
| Abductor pollicis brevis | +6.59 | **+7.03** | +7.06 | +4.70 to +8.60 | −5.91 |
| FPB superficial | +11.10 | **+11.84** | +12.46 | +10.10 to +12.10 | −7.24 (one FPB) |
| FPB deep | +7.98 | **+8.51** | +9.50 | +6.98 to +8.98 | |
| Adductor, oblique | +3.41 | **+3.64** | +5.74 | +2.41 to +4.41 | +0.81 (one AdP) |
| Adductor, transverse | +5.52 | **+5.88** | +9.64 | +4.10 to +6.80 | |
| FPL | +3.01 | **+3.21** | +4.92 | +2.01 to +4.01 | −7.00 |

All values in mm, internal rotation positive.

**The test's band:**
- the spread over the donor's printed origin–insertion pairs;
- at least ±1 mm about the centroid line **(judgement: one donor; the footprints are several millimetres across, `havelkova2020data`)**.

**At the CMC's zero the band tests the construction:** its sign conventions and its mapping. The levers there are the donor's by design. In other postures they follow the geometry.

T-M1 passes with every flexion and abduction moment arm on `smutz1998`'s value. It now also asserts their signs.

### 1.3 What step 1 alone did

With H2f's pinch contact (before step 2):
- tip 0.0 → 10.9 N (1.12 kg, −2.17 SD);
- palmar 0.0 → 0.0;
- key 0.0 → 0.9 N.

## 2. The thumb's IP, FPL and CMC-flexion balance

### 2.1 The old contact was not physical (measured)

**The tip pinch with step 1 in place:**
- FPL carried 0 N of 131 N. EPL carried 40 N, APL 37 N.
- The pinch's moment on the thumb per newton was +19.1 mm at the IP and +22.0 mm at the MCP. **It flexed both**: a push against a pulp should extend them.
- **The cause:** H2f's contact pushed along the index pad's normal wherever the thumb's pad faced. Only the two pad points were made to meet. At the posture found, the thumb pulp's volar side faced away from the index pulp.

**The first fix tried: opposed pad normals as a constraint.** It drove the postures far from every measured one (thumb MCP 60°, index PIP 97°) and gave 0 kg. A tip pinch meets at the curved tips, not with the pulps parallel, so that constraint is not like for like either.

### 2.2 The contact like a gauge's jaws (`hand_h2_grip.rs`)

**The contact model:**
- Each pulp is a ball of the pad's thickness (6 mm), centred on the bone's line 0.8 of the way to the tip **(judgement, as before)**.
- Against a flat jaw, the jaw's normal passes through the ball's centre. So:
  - tip and palmar pinch push along the line through the two balls' centres;
  - key pinch pushes square to the index's side.
- The least-change posture search accepts only contacts on the thumb pulp's volar half.
- The jaws' thickness is left at zero, as before **(judgement; `massywestropp2023`'s gauge is not described in the registry)**.

| Pinch | Contact, from the thumb's / the index's volar pole | Force | Norm (pooled) | FPL (of its ceiling) | EPL | Pinch's moment on the CMC rotation per N |
|---|---|---|---|---|---|---|
| Tip | 90° / 62° | **2.6 N = 0.27 kg (−2.57 SD)** | 5.80 (2.16) kg | 27 of 134 N | 64 of 64 N, at its ceiling | +21.0 mm |
| Palmar | 60° / 83° | **4.6 N = 0.47 kg (−3.07 SD)** | 7.50 (2.29) | 22 of 162 | 63 of 65 | +0.8 |
| Key | 26° | **0.0 kg (−3.60 SD)** | 8.45 (2.35) | 0 of 152 | 0 of 66 | +8.7 |

**At the measured postures**, before the least-change search, the contact lies 117° (tip), 48° (palmar) and 16° (key) from the thumb pulp's volar pole. The tip pinch's measured postures, put together on this model (`cooney1981`, `valerocuevas2003` and `chao1989`, from different people), do not bring the pulps face to face. The search moves the thumb's CMC abduction by +17.5° and its rotation by −6.5°.

**The same contact without step 1** (the arm.json of H2f, run this round): 0 / 0 / 0 kg. With the old contact and step 1: 1.12 / 0.00 / 0.09 kg.

### 2.3 The thumb's force at its IP (reported against `li2003thumbmotor`)

**The new report** (`the_thumbs_force_at_its_ip_compared_with_li2003`):
- the force applied at the IP's centre, so that only the CMC's and MCP's muscles hold it;
- the CMC at its zero and the MCP and IP straight **(judgement: the abstract gives no posture)**.

| Direction | Model | `li2003thumbmotor` (abstract, 8 adults) | Highest with one coordinate held |
|---|---|---|---|
| Flexion | **0.6 N** | 104.8 (14.2) N | 22.0 N (CMC flexion held) |
| Extension | 16.8 | 26.0 | 25.7 (IP held) |
| Abduction | 4.2 | 59.9 | 31.0 (MCP abduction held) |
| Adduction | 1.4 | 48.4 | 16.5 (CMC flexion held) |

With H2f's arm.json every direction was 0.0 N.

**Reading:**
- The pinch gap is not FPL's strength or lever, and not the IP:
  - FPL sits at 0.75–1.01 of its optimal fibre length and carries 22–27 N of 126–162 N;
  - its IP levers (12.5–16.9 mm) are `franko2011`'s, and T-M1 passes.
- **The thumb's base cannot balance a load.** At the IP, without any contact geometry, the model's CMC and MCP hold 1–17 N where people hold 26–105 N.
- **The CMC's flexion balance binds first**, in three of the four directions. The axial rotation and the MCP's abduction bind next.
- **Each pinch pronates the first metacarpal** (+0.8 to +21.0 mm per newton).
  - Only EPL and APL turn it back.
  - Since step 1 every thenar muscle pronates, as measured.
  - EPL is at its ceiling in the tip and palmar pinches.
- **The joints' own passive moments are left out of these LPs**, as in H2f. The CMC's measured axial stiffness (`kalshoven2024`, 0.07 and 0.09 N·m/°) is large against these levers. A joint that deflects a few degrees under the pinch would hold part of the axial moment. That is the next like-for-like question (section 8).

## 3. The hypothenar levers and the curl

**Spec changes** (derived, n = 1; R28a section 1.2, about the donor's functional little-MCP axes):
- abductor digiti minimi: MCP flexion 5.70 mm, ulnar deviation 7.46 mm (judged 2.0 and 6.77 before);
- flexor digiti minimi: 7.52 and 3.61 mm (7.0 and 1.0).
- Opponens digiti minimi ends on the fifth metacarpal, which is rigid in H2. It stays out.

**The dynamic 8.5 kg curl on H2 (measured): it still stops at t = 0.**
- The integration's first derivative sees FDS ring's activation at 1.0000001, as in H2d–H2f.
- The same 9 muscles are at their ceiling: FDS ring, FDS little (both parts), DI1, DI2, lumbricals 1, 2 and 4, and FDM.

| Shortfall at the start | H2f | H2g |
|---|---|---|
| Little MCP | +0.097 N·m | **+0.079** |
| Little PIP | +0.077 | +0.082 |
| Little DIP | −0.191 | −0.181 |
| Middle PIP | −0.134 | −0.134 |
| Middle MCP | +0.099 | +0.099 |

**Reading:**
- ADM's larger flexion lever takes a fifth off the little MCP's shortfall, not R28a's full 0.196 N·m:
  - ADM also abducts;
  - FDM (6.6 N, one 87-year-old donor) stays at its ceiling.
- What binds is still the little and ring fingers' FDS slips, which R26a and R26b own.

## 4. The index intrinsics' levers as a variant

**Variant `index-intrinsics-mirakhorlo`** (`models/arm/variants.toml`):
- First dorsal interosseous: abduction 9.78 mm, flexion 4.71 mm.
- The palmar interosseous to the index: adduction 7.99 mm, flexion 3.01 mm. The donor's PI2; her first palmar interosseous is absent.
- First lumbrical: radial 7.28 mm, flexion 4.90 mm.
- These replace an1983's values at MCP 45°, through `valerocuevas1998`.

**How it is built:**
- Variants can now replace `[[hand.intrinsics]]` moment arms (`hand_arms`, `crates/arm_builder/src/variants.rs`).
- `hand_h2.rs` reads the variant `KENOMA_VARIANT` names.

| Test | Committed (an1983) | Variant | Measured |
|---|---|---|---|
| Abduction, straight / 5° | 21.6 / 23.5 N | **21.1 / 22.9 N** | pooled 26.8 (14.1) |
| T-F2 palmar | 38.8 N (+2.7 SD) | 40.1 (+3.0) | 27.9 (4.1) |
| T-F2 distal | 31.1 (+0.8) | 33.2 (+1.1, fails) | 24.3 (8.3) |
| T-F2 medial | 2.2 (−2.7) | 4.2 (−2.4) | 22.9 (7.8) |
| T-F2 lateral | 11.5 (−0.7) | **8.3 (−1.3, fails)** | 14.7 (4.8) |
| T-F2 dorsal | 4.1 (−2.3) | 4.1 (−2.3) | 7.5 (1.5) |

**Why the longer abduction lever lowers abduction** (measured):
- The FDI's larger flexion lever (4.71 mm, against 2.0) must be balanced at the MCP by the long extensors.
- ED (40 N) and EI (36 N) reach their ceiling, and the FDI stops at 95 of 141 N.
- R28a's 31 N assumed the FDI alone limits. In the model it does not (derived there; measured here).

The variant is reported, not adopted. It fails two T-F2 directions the committed model passes.

## 5. The index-abduction norms: like for like (the lead's decision)

**The model's test:**
- The index is straight. In one case the knuckle is 5° abducted.
- The force is square to the proximal phalanx at the PIP.
- **The hand is fixed:** only the index's own four coordinates are balanced, by the index's eight muscles.
- The wrist is at the reference pose.

**The three protocols** (helper, full texts; quotes in the helper's notes):

| | `sars2018` | `tracy2015` (Study 1) | `cho2026himdna` |
|---|---|---|---|
| Subjects | 51 (26 M, 25 F), 19–77 y; right hand the target | 27 (12 M, 15 F), 18–30 y; non-dominant hand; sedentary | 48 (21 M, 27 F), 20–39 y; hand not stated |
| Index | "extended"; MCP and start angle not stated | strapped to an orthosis at 5° of abduction | PIP between two plates; angles not stated |
| Wrist, forearm, elbow | wrist not stated; forearm mid-prone; elbow about 135°, arm free | wrist not stated; forearm pronated, palm down; elbow 90°, vacuum pillow | wrist not stated; forearm 60° pronated; elbow 90°, on the table |
| Thumb, fingers 3–5 | thumb taped to fingers 3–5 | fingers 3–5 immobilised; thumb behind a rigid stop | dorsum strapped to a plate; thumb not described |
| **Fixation** | **none: the subject holds the transducer** | orthosis and load cell | palm on a plate, dorsum strapped |
| Force | C-shaped wedge over the PIP, a bar parallel to the finger | perpendicular to the index, in line with the PIP; 1-axis load cell | uniaxial load cell on a linear guide, at the PIP |
| Effort | 10 s MVCs, visual feedback, encouraged; highest of all | 3 s ramp and 3 s hold, strong encouragement, visual feedback; highest peak | about 3 s, encouraged; highest of 3 |
| Index abduction | right M 43.0 (11.2), F 32.0 (6.6) N | 41.0 (12.7) N | M 23.4 (6.4), F 15.3 (3.8) N |

**Decision** (the lead's rule):
- **`tracy2015` and `cho2026himdna` match the model's setup.** The hand and the other digits are held, and the force is measured square to the index at the PIP.
- They are pooled: subject-weighted mean, and the SD of all 75 subjects together:
  - groups 27 at 41.0 (12.7) N, 21 at 23.4 (6.4) N and 27 at 15.3 (3.8) N;
  - **26.8 (14.1) N** (computed by `pooled_groups` in the test).
- **`sars2018` is a printed reference:** pooled 37.6 (10.7) N, n 51. Its hand is not fixed: the subject holds the transducer with the thumb taped to the other fingers, so the reaction runs through the subject's own grip.
- **Unlike conditions left in the pooled target:**
  - Tracy tests the non-dominant hand and Cho does not say which.
  - The two forearm postures differ (palm down against 60° of pronation).
  - Neither study's subjects are a match for the atlas man.
  - These are recorded, not corrected.
- **No author explains why Cho's values are half the others'.** The pooled SD carries the two studies' difference; it is not a loosening of either.

**The model:**
- Weighted like the subjects: 27 at Tracy's 5° and 48 at Cho's start, taken straight **(judgement: Cho gives no angle)**.
- 22.3 N, **−0.32 SD: passes.**
- Against `sars2018`'s 37.6 (10.7) N it would be −1.50 SD (printed).

## 6. A load-dependent extensor network (step 5): reported, not built

**What `valerocuevas2007` measured** (R28a section 5):
- two cadaver middle fingers in T-F2's posture;
- ED, DI2 and DI3 loaded with 40 N in all, the interosseous-to-extensor ratio swept from 12:1 to 0:1;
- the central-to-terminal tension ratio stayed about 2.05 → 1.85 → 2.25.

**The model's fixed shares on the same sweep** (`h2g_network_sweep.py`; the two interossei loaded equally, judgement):

| DI : ED | 12:1 | 6:1 | 3:1 | 1:1 | 1:3 | 0:1 |
|---|---|---|---|---|---|---|
| Central : terminal | 2.59 | 2.36 | 2.03 | 1.42 | 0.96 | **0.60** |

**Reading:**
- With the interossei dominant the model is near the cadavers' ratio.
- With the extensor alone it sends 62 % of the net's tension to the terminal tendon, where the cadavers sent about 31 %.
- The extensor's shares come from `lee2008-extensor`: the index, 11.8 N, nine postures.
- The two measurements are not like for like: different fingers, loads and boundary conditions.
- So the network should be load-dependent: R22c's string network, validated on this sweep and on `lee2008-extensor`'s slip forces.
- That is a build of its own. It was not started this round, so that steps 1–4 and the norms could be finished and checked.
- `park2020pipextension` (9 fingers) supports a larger EDC share of PIP extension. It is not yet a test.

## 7. The default, and what moved

**H1 stays the default.** H2 fails:
- T-F2 palmar (+2.7 SD), medial (−2.7) and dorsal (−2.3);
- the three pinches;
- the curl's start.

Index abduction now passes on the like-for-like target.

**What moved:**
- **H1:** nothing. The changes are in the H2 hand (`arm.json`'s `hand` key) and in the H2 tests. The grasp, grip-law and curl tests read H1's lumped grasp.
- **H2:**
  - the thenar paths and heads, and FPL's line across the CMC;
  - the hypothenar arms;
  - the pinch contact;
  - the abduction target.
- **T-G1 grip, T-G2 finger shares, the share steering and the grip law are unchanged:** 344 N at the best wrist, 27/44/24/5 %. The thumb is not in the grip LP.

## 8. For the next hand round

1. **The thumb base's balance** (the pinches).
   - Add the CMC's measured passive restraint (`kalshoven2024`) to the pinch and IP-force LPs as a deflection under load: the posture yields until the joint carries its share. Report the deflection against `kalshoven2024`'s ranges.
   - Check the CMC flexion balance's limit muscle by muscle, against `li2003thumbmotor`'s envelope.
   - The full text of `li2003thumbmotor` is a data request; it would make the envelope a test.
2. **The tip pinch's posture.**
   - The measured postures from three studies do not face the pulps on this model (117°).
   - A single-study tip-pinch posture of the thumb and index together (`halilaj2014`'s CT, or BHaM) would remove the mixing.
3. **The extensor network**, load-dependent, as in section 6.
4. **The little and ring FDS slips** for the curl: R26a and R26b's lane.

**Data requests** (added to `data-requests.md`):
- the jaw thickness and geometry of `massywestropp2023`'s pinch gauge;
- the hand tested in `cho2026himdna`.

## 9. Checks

**Hand tests** (measure profile):

| File | Passed | Failed |
|---|---|---|
| `hand_h2` | 11, including the new lever test and the abduction test (now passing on the pooled target) | 1: T-F2 (palmar, medial, dorsal), a measured miss, not loosened |
| `hand_h2_grip` | 6, including the new IP-force report | 1: the pinches |
| `hand_h2_curl` (ignored, long) | — | fails at t = 0 |
| `hand_h2` with `KENOMA_VARIANT=index-intrinsics-mirakhorlo` | 11 | 1: T-F2 (lateral and distal now fail as well) |

**Workspace tests** (`cargo test --workspace --profile measure --no-fail-fast`, on `cf04a71d`): **1,428 passed, 32 failed, 116 ignored.**
- **This round's two failures**, both measured misses, neither loosened:
  - T-F2, `the_index_fingertips_largest_forces_lie_within_the_measured_spread`;
  - `pinch_between_the_thumb_and_the_index_against_the_norms`.
- `the_index_abducts_with_its_measured_strength` now passes: it failed in H2f, and its target is now the like-for-like pooled one (section 5).
- **The other 30 are the base's list** (`hand-h2f.md` section 5.1), the same names:
  - wrist strength ×3 and fibre ranges ×2;
  - `grasp.rs` ×2 (H1; unchanged numbers);
  - the real elbow ×2, the tissue muscle held at both ends, and the weight curl;
  - `arm_catchup` ×3;
  - `arm_part` ×10;
  - the interfaces-remesh laboratory;
  - `joints` ×5.

**Other checks:**
- `cargo clippy --profile measure -p biomech_arm -p arm_builder --all-targets -- -D warnings`: clean, after fixing three lints in the new test code.
- rustfmt on the changed Rust files.
- `arm_builder --check`: ok (exit 0).
- `arm_builder --volume --check`: not run. Nothing the volume reads changed; the H2 muscles are not in the volume.
- `python3 tools/book/sources.py check`: 2,227 sources ok.
- `python3 -I tools/research/h2g/h2g_thenar_map.py --check models/arm/spec.toml`: 0 differences.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- Proofs: not touched.

**Build size:** the measure profile only. The variant's `models/arm/variants/index-intrinsics-mirakhorlo/` is git-ignored.

**Load:** the machine was shared with several other lanes' runs at 45 W, so no wall time is reported.

**After merging the working branch at `969ffc55`** (joint round 19: the relaxed elbow, CT joint spaces; no hand or model-file change):
- the ledger and book-pass conflicts were append-only, and both sides were kept;
- `hand_h2` was re-run: 11 passed and 1 failed (T-F2), the same numbers;
- `hand_h2_grip` was re-run: 6 passed and 1 failed (the pinches, 0.27 / 0.47 / 0.00 kg);
- `arm_builder --check`: ok; `sources.py check`: 2,238 ok;
- the workspace, clippy, the book and labcheck were not re-run after the merge. The merged files are joint round 19's, checked there.

## Sources

No new registry entries. **Registry ids used:**
- `mirakhorlo2016data`, `mirakhorlo2016`;
- `smutz1998`, `valerocuevas2003`, `valerocuevas1998`, `an1983`, `franko2011`;
- `kalshoven2024`, `cooney1981`, `chao1989`, `nataraj2015`, `massywestropp2023`, `li2003thumbmotor`;
- `sars2018`, `tracy2015`, `cho2026himdna`, `nishikawa2024`;
- `valerocuevas2007`, `lee2008-extensor`, `park2020pipextension`;
- `havelkova2020data`, `holzbaur2007vol`, `jacobson1992`.

**Register:** `spec.toml:hand.intrinsics*` (H2g note, and a `mirakhorlo2016data` candidate).
