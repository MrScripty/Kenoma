# R41a: the thenar and hypothenar muscles' living size, the thumb's measured strength, and where the thumb's deficit lies (research only)

Research lane R41a, 2026-11-28, on `feature/accurate-arm-baseline` (fast-forwarded). Low-resource mode: no cargo, no build, no test, no simulation. Inputs: `hand-h2h.md` (branch `worktree-agent-aca543b510ed8a9bb`, read with `git show`), `hand-h2f.md`, `hand-h2g.md`, `r28a-hand-gaps.md`, `book/src/arm/thumb.md` and `fingers.md`, `models/arm/spec.toml` and `models/arm/arm.json` (read only).

**Why this round.** The staged hand H2 pinches 0.27, 0.47 and 0.00 kg against 5.80, 7.50 and 8.45 kg. At the thumb's IP it holds 0.6 / 16.8 / 4.2 / 1.4 N (flexion / extension / abduction / adduction) where `li2003thumbmotor`'s eight adults held 104.8 / 26.0 / 59.9 / 48.4 N, and the CMC's flexion balance binds first (H2g). One lead was untested: the thenar muscles still have cadaver sizes, while H2f scaled the other intrinsics by 1.573.

**Labels.** *Measured*: printed by a study. *Derived*: computed here from measured values plus a stated assumption (scripts in `tools/research/r41a/`). *Judged*: no source gives it. *Helper*: read in full by this lane's one research helper (told not to fork; it did not) and not re-read by me. Read depths are in `reference/sources/r41a.toml`.

**Terms.**
- **PCSA** (physiological cross-section): a muscle's volume divided by its fibre length. It sets the muscle's strength. **ACSA** (anatomical cross-section) is the area of one slice across the belly. The two are not the same thing, and their ratio differs from muscle to muscle.
- **Thenar muscles**: APB (abductor pollicis brevis), FPB (flexor pollicis brevis, two heads), OP (opponens pollicis) and AdP (adductor pollicis, two heads). **Hypothenar muscles**: ADM, FDM and ODM (the abductor, flexor and opponens of the little finger).
- **LP** (linear programme): the model's way of finding the largest force the muscles can hold. Each muscle pulls between zero and its ceiling, and every joint must balance.
- **Cone of the LP**: the set of joint-moment combinations the muscles can make at all, whatever their size.

## Summary

| Question | Answer |
|---|---|
| 1. The thenar and hypothenar muscles' living size | **The 1.573 ratio holds as a general size factor where volume can be compared with volume.** Two comparisons:<br>– all the hand's intrinsic muscles, MRI of 9 young women (`hsu2009thesis`), against `jacobson1992`'s summed cadaver masses: 1.56;<br>– the thenar group, Dixon MRI of 13 young controls (`naarding2021`): 1.58 (contractile 1.45).<br>The single-muscle ultrasound ratios (1.27 to 3.6) compare ACSA with PCSA, so they are not like for like.<br>**Two findings change the proposal:**<br>– the model's adductor, 4.00 cm², is *not* `jacobson1992`'s (1.94 cm², n 9). Its series is unidentified, so it should not be scaled by a ratio built on Jacobson;<br>– FDM is 0.113 cm² from one 87-year-old donor, against Jacobson's 0.54 cm² (n 9).<br>**Proposed (derived):** APB 1.03, FPB 0.99, OP 1.63 cm²; AdP 4.03 (unchanged in effect); ADM 1.40; FDM 0.78; ODM 1.76 cm² (ODM is not modelled). |
| 2. Measured thumb strength by direction | **`valerocuevas2003` Table 3** (re-read in full): 7 adults, thumb-tip force in five directions, in two measured postures, through a point contact. It is the best like-for-like test, and the same lab's protocol as T-F2.<br>**`li2004block`** (full, CC BY; 6 men): the force envelope at the mid-proximal phalanx with the IP braced, 20,628 (7,747) N². A median-nerve block takes away 27.9 % of the force on average, a measurement of the median thenar muscles' share that does not depend on size.<br>`li2003thumbmotor` (abstract) loads the thumb at the IP. It is not poolable with Li 2004.<br>**No measured CMC or MCP moment by direction exists in open text.** |
| 3. Would the living sizes close the deficit? | **No. This is proved, not estimated.** The LP's largest force grows at most in proportion to the largest factor applied to any muscle's ceiling. So with every thenar ceiling × 1.573:<br>– tip ≤ 0.42 kg (−2.49 SD);<br>– palmar ≤ 0.74 kg (−2.95 SD);<br>– key stays 0.00 kg exactly.<br>**A replica of H2g's IP-force LP** (pure Python, from `spec.toml` and `arm.json`; it matches H2g's five non-zero diagnostics within 10 %) shows that flexion, abduction and adduction lie *outside the LP's cone*. They stay at 0 even with every thumb muscle × 100.<br>**The deficit is in the levers relative to the axes.** `smutz1998`'s CMC moment arms were measured about orthogonal axes, with flexion parallel to the MCP's. The model applies them about `crisco2015`'s axes, which lie 67° from the MCP's flexion axis. A force at the IP then asks 0.90 mm of CMC flexion per mm of MCP flexion. Every thenar muscle gives 2.5–6.5, and only FPL gives less (0.86); FPL is held to 28 N by EPL at the IP.<br>The passive restraint, the thumb's hood and the sizes each change little. |
| 4. BHaM | **CC BY 4.0** (Kaggle's public API). 808 files; 58.8 GB compressed. One 97.6 GB HDF5 holds the 30-adult biomechanics set and a 19.7 GB one the 726-adult population set; the small CSVs download separately.<br>Tip and lateral pinch at 100 % and 50 % MVC, 6-axis thumb-tip force, thumb markers on every segment, OpenSim joint angles, fine-wire EMG of 8 thumb muscles (not APB).<br>Its MRI volumes are forearm muscles only. **The download is the owner's call** (disk). |

**Ranked plan for H2h's resumption: section 5.**

## 1. The thenar and hypothenar muscles' living size

### 1.1 In-vivo measurements (healthy living adults)

| Muscle or group | Value | Subjects | Method | Source (read) |
|---|---|---|---|---|
| All intrinsic hand muscles | **57.9 (SE 3.9) cm³**; mid-metacarpal muscle CSA 8.4 (0.4) cm². Older women 43.4 (2.7) cm³ | 9 young women, 23.9 (1.6) y; 11 older women, 71.4 (1.6) y | 1.5 T, T1 spin echo, 1 mm slices. Every muscle-intensity voxel from the distal radius to the fingertips, so palmaris brevis and stray extrinsic bellies are included (a small upward bias) | `hsu2009thesis` (helper; Table 3 re-read by me) |
| Thenar group (APB + FPB + OP) | **13.0 cm³** (median; IQR 7.6–15.8); contractile 11.9 | 13 controls, median 15.7 y (range 9.5–25.4), sex not stated | 3 T 4-point Dixon, 4 mm slices. The dorsal border at FPL's tendon probably leaves out part of deep FPB | `naarding2021` (helper; CC BY-NC-ND) |
| Thenar group, largest CSA | 2.97 (0.49) cm² | 18 MRI patients without CTS (7 M, 11 F), 42.7 y | 1.5 T, at the first CMC | `yi2021thenar` (H2f) |
| APB | ACSA 1.59 (0.22) cm² | 20 controls (10 M, 10 F), 52.7 y | Ultrasound, mid-metacarpal | `lee2016apb` (H2f) |
| OP / APB | ACSA ratio 1.20 (scaled CSAs 0.48 / 0.40) | 14 controls, 23–78 y | Ultrasound, thenar short axis | `pridgen2016poster` (helper) |
| ADM | ACSA 1.13 (0.28) cm² | Lee's 20 controls | Ultrasound | `lee2016apb` |
| ADM | ACSA 2.48 (0.39) cm²; force 27.1 (7.2) N | 10 men, 27 (5) y | 12 MHz, proximal third of the fifth metacarpal (may include FDM and ODM) | `richardson2026adm` (helper; CC BY-NC-ND) |
| AdP + part of the first dorsal interosseous | ACSA 423 (144) mm²; force 152.4 (50.6) N | 27 adults (10 M, 17 F), 18–39 y | Profile of the first web space, checked against CT and MRI | `newton1992thesis` (helper) |
| First dorsal interosseous | 2.36 cm² (`nishikawa2024`, 27); 2.78 (`ro2025`, 17); 1.93 (`cleary2022`) | | Ultrasound, mid-belly | H2e |

**Not found in open text:**
- FPB, OP, AdP (or its heads), FDM or ODM, each alone;
- any per-muscle MRI volume of an intrinsic muscle in adults;
- any fibre length by diffusion imaging (DTI).

The best per-muscle set, `mohseny2015` (ultrasound of ADM, the first dorsal interosseous, APB and OP in 31 adults, with strength), is closed (section 6).

### 1.2 Cadaver series

| Source | Donors | AdP | APB | FPB | OP | ADM | FDM | ODM | First dorsal interosseous |
|---|---|---|---|---|---|---|---|---|---|
| `jacobson1992` Table I (**re-read by me** from the page image), PCSA cm² (SD) | 9 limbs | **1.94 (0.39)** | 0.68 (0.28) | 0.66 (0.20) | 1.02 (0.35) | 0.89 (0.49) | 0.54 (0.36) | 1.10 (0.43) | 1.50 (0.40) |
| `mirakhorlo2016` Table 2 (helper) | 1 F, 87 y | 1.293 + 0.533 | 0.438 | 0.210 + 0.165 | 1.171 | 0.904 | 0.113 | 1.302 | 0.621 + 1.109 |
| `stamenkovic2014` (helper) | 10 embalmed (7 M, 3 F), 74.5 y | 2.01 + 1.18 = 3.19 | — | — | — | — | — | — | — |
| Linscheid 1991 / Brand 1981, through `wu2014pipetting` (helper) | ? | 1.3 + 0.9 | 1.5 | 1.3 | 2.8 | — | — | — | — |
| **Model now** (`spec.toml`) | | **4.00** (`valerocuevas2003`) | 0.68 | 0.66 | 1.02 | 0.904 | 0.113 | not modelled | 2.36 (in vivo) |

**Readings:**
- `valerocuevas2003`'s APB, FPB and OP are exactly Jacobson's. **Its adductor, 4.00 (0.80) cm², is not.** It is about twice Jacobson's 1.94, and the paper cites Jacobson, Lieber 1992 and Brand 1981 without saying which gave which.
- Jacobson's text gives AdP's mass as 1.94 g and its PCSA as 1.10 cm². Both conflict with Table I; the table is taken.
- `stamenkovic2014`'s stated volumes exceed its wet masses, an internal inconsistency (helper).
- **The cadaver series disagree by about 2×.** Chao 1989's summed intrinsic volume is 76.2 (35.9) cm³, quoted by `hsu2009thesis`, against Jacobson's 37.0 (derived, mass ÷ 1.0567). The Linscheid/Brand thenar PCSAs are about twice Jacobson's.

### 1.3 Is 1.573 general, or muscle-specific?

| Comparison | Ratio | Like for like? |
|---|---|---|
| All intrinsics: `hsu2009thesis` young women / `jacobson1992` summed | **1.56** (`mirakhorlo2016` summed: 1.58) | Yes: volume against volume. Women only, and the threshold adds a little |
| The same, older women (71 y) / Jacobson | 1.17 | Yes. The young / old difference (25 %) is the size of the age effect |
| Thenar group: `naarding2021` / Jacobson's APB + FPB + OP volume (8.23 cm³) | **1.58** (contractile 1.45) | Yes. Mostly adolescents, with part of deep FPB left out, so probably low for adults |
| All intrinsics: Hsu / Chao 1989 | 0.76 | Yes, but Chao's series is about twice Jacobson's |
| First dorsal interosseous: `nishikawa2024` / Jacobson (H2f's factor) | 1.573 | No: ACSA against PCSA |
| APB: `lee2016apb` / Jacobson | 2.34 | No |
| ADM: `lee2016apb` / Jacobson; `richardson2026adm` / Jacobson | 1.27; 2.79 | No |
| Thenar group: `yi2021thenar` ACSA / Jacobson's summed PCSA | 1.26 | No |

**Why ACSA / PCSA cannot settle it** (helper's argument; I checked the algebra):
- The ratio of largest ACSA to PCSA is about k × (fibre length / muscle length) ÷ cos(pennation), where k (the largest slice over the mean slice) is unmeasured.
- Jacobson's fibre-to-muscle length ratios run from 0.41 (ODM) to 0.73 (FPB), with the first dorsal interosseous at 0.51. So the ACSA / PCSA ratios scatter by muscle design, not by in-vivo against cadaver.

**Conclusion (judgement on measured ratios).**
- **The factor is general within the Jacobson series**: two volume-to-volume comparisons give 1.56–1.58.
- **It belongs to the series it was built on.** It should scale Jacobson's values (APB, FPB, OP, ADM, FDM, ODM). It should not scale the adductor's 4.00 cm², whose series is unknown and may be one of the larger ones that Hsu's MRI does not exceed.
- Part of the in-vivo / cadaver gap is age: cadaver donors are 75–87 y, against 16–53 y in vivo.

### 1.4 Proposed sizes (`tools/research/r41a/r41a_sizes.py`)

Default = the subject-weighted mean of every cadaver series with the muscle × 1.573 (derived). Jacobson alone × 1.573 is given as a check.

| Muscle | Now | Proposed PCSA, cm² | Jacobson alone × 1.573 | Peak at 58.7 N/cm² | Label |
|---|---|---|---|---|---|
| AdP (whole) | 4.00 | **4.03** (Jacobson 9, Stamenkovic 10, Mirakhorlo 1: 2.559 × 1.573). Without Stamenkovic: 3.03 | 3.05 | 237 N | derived. **Keep 4.00** (within 1 %); correct the note's source to "series unidentified" |
| AdP oblique / transverse | 2.83 / 1.17 | 2.85 / 1.18 (Mirakhorlo's head shares, as now) | | | derived |
| APB | 0.68 | **1.03** | 1.07 | 61 N | derived |
| FPB (superficial / deep) | 0.66 (0.37 / 0.29) | **0.99** (0.56 / 0.44, Mirakhorlo's shares) | 1.04 | 58 N | derived |
| OP | 1.02 | **1.63** | 1.60 | 96 N | derived |
| ADM | 0.904 | **1.40** | 1.40 | 82 N | derived |
| FDM | **0.113** | **0.78** | 0.85 | 46 N (now 7 N) | derived |
| ODM | not modelled | 1.76 | 1.73 | — | derived (the fifth metacarpal is rigid in H2) |

**FDM is worth more than the thenar change.**
- FDM is at its ceiling in the H2 curl, whose start fails (H2g).
- The little MCP is short by 0.079 N·m. The extra 39 N on FDM's 7.52 mm flexion lever adds up to 0.29 N·m (derived; only if FDM's other balances allow it).

## 2. The thumb's measured strength by direction

### 2.1 What exists

| Source | Subjects | Protocol | What is measured | Use |
|---|---|---|---|---|
| **`valerocuevas2003` Table 3** (full, re-read) | 7 adults (5 F, 2 M), 28.6 (6.5) y | Right dominant thumb. Wrist 45° extension, 0° ulnar deviation, forearm neutral, elbow flexed in a trough, fingers round a fixed dowel. Thimble with 5 mm brass beads: a low-friction point contact, no tip torque. Best of 3 × 10 s | Thumb-tip force, key / opposition, N, mean (SD):<br>dorsal 11.0 (2.2) / 11.5 (2.7)<br>palmar 51.9 (20.4) / 47.8 (27.2)<br>distal 65.0 (27.9) / 56.0 (34.1)<br>medial 21.3 (7.8) / 20.7 (6.9)<br>lateral 19.5 (4.8) / 36.6 (21.5) | **Test candidate T-P3** (2.3) |
| **`li2004block`** (full, CC BY 2.0) | 6 men, 26.9 (5.1) y | Shoulder about 60° abducted, forearm mid-prone holding a dowel, elbow 90°, wrist 20° extension and 0° ulnar deviation. **IP braced straight.** Ring at the middle of the proximal phalanx, MCP flexed about 15°. 15 circumferential maximal trials in the plane square to the thumb | Envelope area 20,628 (7,747) N².<br>After a median block (APB, OP, superficial FPB) the area is 51.9 % and the force falls 27.9 % on average: flexion 33.5, abduction 41.2, adduction 17.3, extension 21.2 %.<br>Quadrant forces in a figure only | **Test candidates T-P4 and T-P5** (2.3) |
| `li2003thumbmotor` (abstract) | 8 adults | Force "at the IP", 16 directions; posture not given | Flexion 104.8 (14.2) N; extension, abduction and adduction 24.8, 57.2 and 46.2 % of it; area 12,142 (3,149) N² | Report only (abstract) |
| `mcgee2020` (full, earlier lane) | 607 adults; dominant hand, n 255 M / 341 F | RIHM myometer, seated, elbow on a table. The contact point and break-or-make are not in the text (a manualised protocol, McGee 2017) | Thumb CMC palmar abduction M 70.0 (23.3), F 44.6 (14.4) N; thumb MP flexion M 89.3 (27.7), F 61.2 (17.7) N | Print only, until the protocol is read |
| `kuxhaus2005` (full) | 10–16 per plane | Key posture, thimble on a 6-axis sensor | Shapes of the force hull only (no newtons) | Lead |
| `bourbonnais1991` | 12 women | CMC torques in 8 directions | Closed | Data request (standing) |
| `neyroud2016` (helper) | 24 adults (8 F, 16 M), 28 y | Ulnar-nerve stimulation; force at the proximal phalanx, elbow 90°, lever not given | AdP force 52.9–62.2 N | Lead: a stimulated, size-only test once the lever is known |

**No measured CMC or MCP moment, by joint and direction, was found in open text.** The only per-joint values are model-derived (Wang 2016, H2h's helper).

### 2.2 Pooling, like for like

- **Key and opposition are not pooled.** They are different postures. Each direction is its own target, as in T-F2.
- **`li2003thumbmotor` and `li2004block` are not pooled.** The load points differ (the IP against the mid-proximal phalanx), and their envelope areas differ accordingly: 12,142 against 20,628 N² (n 8 and 6).
- **The sexes are pooled as published.** Valero-Cuevas gives only the 7 together. Li's are all men.
- `massywestropp2023`'s pinch norms stay as they are. They are a gauge protocol, and nothing here replaces them.

### 2.3 Proposed tests (additions; nothing loosened)

**T-P3: the thumb tip's force in five directions** (`valerocuevas2003` Table 3). It is the thumb's twin of T-F2, which uses the same lab's index protocol.
- **Posture:**
  - the paper's measured thumb angles for each posture;
  - wrist 45° extended, ulnar deviation 0°, forearm neutral;
  - the fingers closed round a dowel. The index is not in the loop, so the pinch's contact geometry and the mixing of three studies' postures drop out.
- **Load:** a point force on the distal phalanx at the bead's place. The LP maximises the component along each direction (palmar, distal, lateral, dorsal, medial in the distal phalanx's frame). The off-axis component is held to the paper's tolerance (about 16° as extracted, to be confirmed).
- **Pass:** within 1 SD in each of the 10 cells. The model is scaled to the subjects only by what the paper gives (judgement, as `delp1996` is used unscaled).
- **Caveats** (each listed as a data request):
  - The thumb angles are clinical: between bone axes, with abduction shared 3:1 between CMC and MCP. Mapping them onto Crisco's axes is a judgement. Report the result over ±1 SD of each angle.
  - The paper conflicts with itself on the key posture's CMC. Fig. 1 says "extended 30°"; Table 1 says flexion 30°.

**T-P4: the force envelope at the proximal phalanx** (`li2004block`).
- **Protocol:** Li's posture. IP braced (its row dropped from the LP), ring at mid-proximal-phalanx, MCP 15°, wrist 20° extended.
- **Measure:** the envelope's area over 360°, against 20,628 (7,747) N².
- This replaces the IP-force *report's* posture, which was a judgement, with a measured protocol. The report stays as a print.

**T-P5: the median block** (`li2004block`). It needs no size calibration.
- Run T-P4 with APB, OP and superficial FPB removed.
- Compare the fall: 27.9 % on average; 33.5 / 41.2 / 17.3 / 21.2 % by direction.
- This tests the median thenar muscles' share against the others. That is the one measured check on the *relative* thenar sizes found here.

**The pinches (T-P1, T-P2) stay as they are.** For a like-for-like pinch with its own posture, BHaM's tip and lateral pinch (section 4) would give posture and force in the same 30 people.

## 3. The quick estimate: sizes, levers, posture or passive restraint?

### 3.1 An exact bound on what sizes can do

**The LP** is: largest t with R f = t g, 0 ≤ f ≤ F, where R holds the moment arms, g the moment per newton of load, and F the muscle ceilings.
- Multiply every ceiling by k, and the answer is exactly k × t.
- Raising some ceilings by at most k raises t by at most k: t only grows with the bounds.

**For the pinches** (the posture search does not depend on muscle size):

| Pinch | Now | Every thenar ceiling × 1.573 (bound) | Section 1.4's sizes (largest factor 1.60; bound) | Norm |
|---|---|---|---|---|
| Tip | 0.27 kg (−2.57 SD) | ≤ 0.42 kg (≤ −2.49 SD) | ≤ 0.43 kg | 5.80 (2.16) |
| Palmar | 0.47 kg (−3.07 SD) | ≤ 0.74 kg (≤ −2.95 SD) | ≤ 0.75 kg | 7.50 (2.29) |
| Key | 0.00 kg | **0.00 kg** | 0.00 kg | 8.45 (2.35) |

**Sizes cannot close the deficit.** This needs no replica and no model run.

### 3.2 A replica of H2g's IP-force report (`tools/research/r41a/r41a_ip_force.py`)

**Method:**
- The thumb's six axes come from `arm.json`, turned from the atlas pose to the CMC's zero (MCP and IP straight), as the test poses it.
- Moment arms come from `spec.toml`. The axial levers are H2g's (thenar heads, FPL) and H2f's (EPL, EPB, APL) at the CMC's zero.
- Each muscle's ceiling is its peak force in `arm.json` (AdP oblique 166.1 N, FPL 160.2, EPL 64.6, APL 161.3, ...).
- The load is H2g's: a force at the IP's centre. "Flexion" is the IP centre's motion per radian of MCP flexion.
- The LP is a two-phase simplex in pure Python.

**Check against H2g's printed values** (N):

| | Replica | H2g |
|---|---|---|
| Flexion, CMC flexion held | 22.7 | 22.0 |
| Extension | 17.7 | 16.8 |
| Extension, IP held | 25.0 | 25.7 |
| Abduction, MCP abduction held | 31.3 | 31.0 |
| Adduction, CMC flexion held | 18.2 | 16.5 |
| Flexion / abduction / adduction, all free | 0.0 / 0.0 / 0.0 | 0.6 / 4.2 / 1.4 |

The replica's moment arms are constant, and its ceilings ignore force–length. So it is within about 10 % where forces are non-zero, and reads a sliver as zero.

**What-ifs** (flexion / extension / abduction / adduction, N; Li 2003 measured 104.8 / 26.0 / 59.9 / 48.4):

| Change | Result |
|---|---|
| As built | 0.0 / 17.7 / 0.0 / 0.0 |
| Thenar × 1.573, × 2, × 4 | 0.0 / 17.7 / 0.0 / 0.0 (every case) |
| Every thumb muscle × 100 | 0.0 / 1,769 / 0.0 / 0.0: **the three directions are outside the cone** |
| Passive CMC axial rotation, up to ±1 N·m (Kalshoven's range end) | 0.0 / 19.1 / 20.8 / 0.0 |
| Passive CMC flexion, abduction and rotation, each up to ±1 N·m | 13.9 / 19.1 / 24.3 / 13.3 |
| Thumb hood: APB and the oblique adductor extend the IP (`valerocuevas2003`'s 30° and 35° slips; upper bound, judged) | 0.0 / 14.2 / 0.0 / 1.2 |
| FPL's IP lever 8.0 mm (`valerocuevas2003`) instead of 11.74 (`franko2011`) | 0.0 / 13.6 / 0.0 / 0.0 |
| **CMC axes made orthogonal**: flexion parallel to the MCP's, abduction square to it and the long axis; Smutz's arms unchanged | 0.0 / 0.0 / 0.0 / 0.0, but flexion with the IP braced **95.0 N** (with the rotation also held 101.9) |

### 3.3 Why the CMC's flexion balance binds (derived from the replica)

- **What the load asks.** At the CMC's zero, `crisco2015`'s flexion axis lies 66.8° from the MCP's flexion axis (54.1° from the CMC's abduction axis). A push in the MCP's flexion direction at the IP asks, per newton:
  - 30.2 mm of CMC flexion;
  - 30.7 mm of CMC *adduction*;
  - 33.6 mm of MCP flexion.

  So the load needs **0.90** mm of CMC flexion per mm of MCP flexion.
- **What the muscles give.** Their CMC-flexion / MCP-flexion lever ratios are AdP 6.53, APB 5.61, FPB 2.55 and EPB 1.51; FPL 0.86 and EPL 0.87.
  - Only FPL flexes the MCP without too much CMC flexion.
  - FPL is held at the IP by EPL, the only IP extensor: FPL ≤ 64.6 × 5.2 / 11.74 = 28.6 N.
  - Every muscle that could cancel the surplus CMC flexion also extends the MCP (EPB, EPL) or abducts and supinates the CMC (APL).
- **So the flexion direction lies outside the cone.** Holding the CMC's flexion (removing its balance) gives 22.7 N, as H2g found.
- **In an orthogonal description** like Smutz's and Valero-Cuevas's, the same push asks 73.1 mm of CMC flexion per 33.6 mm of MCP flexion (ratio 2.2), inside the muscles' span. Flexion then reaches 95 N once the IP is braced: Li 2004's protocol, and −0.7 SD on Li 2003's 104.8 (14.2), though at a different load point.

**Reading** (derived; the judgement is marked):
1. **The thumb's deficit is in the levers relative to the axes, not in the sizes.** The CMC moment arms were measured about one kinematic description (`smutz1998`: orthogonal, intersecting axes, flexion parallel to the MCP's) and are applied about another (`crisco2015`: skewed, offset axes). A moment arm belongs to its axis. Built "about each axis in that axis's own sense" (`thumb.md`), the model's levers pass T-M1 but do not mean the same thing.
   - This is exactly `valerocuevas2003`'s conclusion. Their own orthogonal model was short by 3.5–4.7× at 35.4 N/cm², and they put it on the kinematic description.
2. **Orthogonal axes alone do not fix everything.** In the replica they help flexion but make extension and adduction infeasible. So simply swapping the axes is not a repair.
   - **The like-for-like repair:** moment arms about the model's own (Crisco) axes, from measured 3-D tendon paths. That is `an1979` or Cooney & Chao 1977 (closed, standing requests), or `mirakhorlo2016data`'s lines (n 1) computed about Crisco's axes rather than the donor's functional axes. A path model gives this by excursion once its origins and via points are measured; H2g already did this for the axial rotation.
3. **Passive restraint helps only in combination.**
   - The full ±1 N·m about all three CMC coordinates (an upper bound: Kalshoven measured that much only at the range's ends) gives 13.9 / 19.1 / 24.3 / 13.3 N.
   - About the rotation alone it frees abduction (20.8 N) and nothing else.
   - In the tip pinch the axial moment at the norm would be 21.0 mm/N × 56.9 N = 1.19 N·m. That is beyond the 1 N·m at which Kalshoven's joints already reached their measured range ends (49.0° pronation). So the passive restraint cannot carry the tip pinch's twist alone; the muscles must, or the contact lever is too large.
   - In the palmar pinch the twist is only 0.8 mm/N, yet it fails too. The palmar failure is in the flexion, abduction and MCP balances, not the twist.
4. **The thumb's hood** (APB and the oblique adductor reaching the IP extensor, left out of the model) does not help in this load case. It is an anatomical omission, not this deficit's cause.

**Limits:**
- Constant moment arms. Ceilings without force–length.
- The MCP's two joints are turned proximal first (judgement).
- The orthogonal axes are a construct through the model's own joint centres. They are a diagnostic, not a proposal.
- Only the IP-force load was replicated, not the pinches (their contact search needs the Rust model). The bound in 3.1 covers the pinches without a replica.

## 4. BHaM's licence and contents (listing only; nothing downloaded)

Checked through Kaggle's public, unauthenticated API (`tools/research/r41a/bham_listing.py`). The web page refuses automated fetches.

- **Licence:** "Attribution 4.0 International (CC BY 4.0)". Version 6, updated 2026-02-08.
  - The article is CC BY-NC-ND (`diaz2026-bham`).
  - The OpenSim models inside keep the MoBL-ARMS and ARMS licences.
- **Size:** 808 files, 58.8 GB compressed.
  - `BiomechanicsDataset.hdf5`, 97.6 GB: 30 adults. 14 young (18–39 y, 7 M, 7 F), 2 middle-aged, 14 older (6 M, 8 F).
  - `PopulationDataset.hdf5`, 19.7 GB: 726 adults, pinch and grip.
  - Small files that download separately: `MuscleVolumeMeasurements.csv` (96 kB; 15 adults, 17 forearm muscles, **no hand muscles**), `Demographics.csv`, `HandImageMeasurements.csv`, `HandImagePoints.csv`, `MichiganHandFunction.csv`, `DataHeaderDictionary.xlsx`, `BiomechanicsCollectionNotes.pdf`, 30 scaled OpenSim models and a generic one.
- **Poses and tasks** (article):
  - isometric lateral pinch, tip pinch, jar grasp and index flexion at 100 % and 50 % MVC; closing-jar twist;
  - seven range-of-motion tasks;
  - clinical pinch-gauge lateral and tip pinch and Jamar grip;
  - elbow and wrist MVC and isokinetic tasks on a Biodex.
- **Joints and signals:**
  - **Thumb:** 6 markers on the first metacarpal and 3 each on its proximal and distal phalanges, so the CMC, MCP and IP are tracked in full.
  - **Fingers:** one marker per segment (the index's MCP, PIP and DIP angles, coarser).
  - Thumb-tip 6-axis force (Mini40), with axes given per task.
  - Fine-wire EMG of FPL, EPL, EPB, APL, FPB, AdP, OP and the first dorsal interosseous. **APB is not recorded.**
  - OpenSim inverse-kinematics angles.
- **Use:** the open single-study source of a tip and lateral pinch posture *with its own force*, in the same people. That is the like-for-like pinch test R28a and H2g asked for. It also gives EMG patterns to report the LP's muscle pattern against.
- **Owner's decision:** the needed data sit in a 97.6 GB file. Downloading it is a disk question for the owner, not for a lane. No partial download of the HDF5 was found.

## 5. Ranked plan for H2h's resumption

1. **Size changes, cheap and independent** (derived; section 1.4).
   - Set APB 1.03, FPB 0.99 (0.56 / 0.44), OP 1.63 cm².
   - Keep AdP at 4.00 cm², and correct its note: the source series is unidentified; Jacobson's is 1.94, and the pooled cadaver mean × 1.573 is 4.03.
   - Set ADM 1.40 and **FDM 0.78 cm²**.
   - Re-run the pinches and the IP report (expect at most +60 %, section 3.1), the curl's start (FDM was at its ceiling; expect the little MCP's 0.079 N·m shortfall to go), and T-F2.
   - These are measured-based defaults, not a fix for the pinch.
2. **Moment arms about the model's own CMC axes** (the deficit's cause, section 3.3).
   - Compute the thenar, FPL, EPL, EPB and APL levers about `crisco2015`'s FE and AA axes from measured lines: `mirakhorlo2016data` (n 1, CC BY), and `an1979` / Cooney & Chao 1977 if obtained.
   - Report them beside `smutz1998`'s, and decide with the owner which T-M1 should test. Smutz's numbers are about other axes, so testing Crisco-axis levers against them is not like for like.
   - This is a real question for the owner (section 6).
3. **Decision 1 of H2h: the CMC's passive restraint**, as designed (posed offset; free columns with deflection).
   - The replica bounds its effect: alone it frees abduction (about 21 N) and, with all three CMC coordinates, about 14 N of flexion. It belongs in the model, but it will not close the gap without step 2.
4. **Add the like-for-like tests T-P3, T-P4 and T-P5** (section 2.3).
   - Keep the pinches and the IP report unchanged.
   - Move the IP report's posture to `li2004block`'s protocol: IP braced, mid-proximal phalanx, MCP 15°, wrist 20°.
5. **Decision 2 of H2h, muscle by muscle**, now with the replica's diagnosis to confirm in the Rust LP:
   - the load's CMC-flexion / MCP-flexion ratio (0.90 at the CMC's zero);
   - each muscle's lever ratio;
   - FPL limited by EPL at the IP.
6. **The thumb's extensor hood** (APB and the oblique adductor to EPL; `valerocuevas2003` Fig. 4). An anatomical omission. Build it with the finger network's load-dependent rework (H2h decision 4), not for the pinch.
7. **Data:** the owner's call on BHaM's 97.6 GB file; the requests below.

## 6. Data requests (listed in `data-requests.md` section 1.R41a; not sent)

- **Library:** `mohseny2015` (in-vivo ultrasound of ADM, the first dorsal interosseous, APB and OP, 31 adults, with strength); `karademir2023` (thenar morphometry; whether controls are reported); Fujino 2019, J Med Ultrason 46:489 (APB, 40 adults); `phillips1998adductor` (AdP force and CSA, 43 young women); Jenkins 2013 (thenar MRI volumes, 11 controls; standing); Linscheid 1991, Clin Anat 4:256, and Brand 1981, J Hand Surg 6:209 (the source of the 4.00 cm² adductor); McGee 2017's manualised RIHM protocol (the thumb tests' contact point and break or make).
- **Valero-Cuevas lab:** the key posture's CMC sign (Fig. 1 "extended 30" against Table 1 "flexion 30"); the bead positions on the thimble; the off-axis tolerance; the source of the adductor's 4.00 cm².
- **Li lab (Pittsburgh / Arizona):** the `li2004block` quadrant forces as numbers; Li 2003's load point and posture (whether the IP was braced).
- **Owner:** BHaM's `BiomechanicsDataset.hdf5` (97.6 GB, CC BY 4.0), or ask the authors for a per-task extract (tip and lateral pinch force and thumb angles).
- **A real question for the owner** (section 5 step 2): when the CMC's levers are recomputed about Crisco's axes, should T-M1 keep testing against `smutz1998` (measured about different axes)? Or should it test the excursion-based levers against values derived about the same axes from measured lines, keeping Smutz as a printed reference?

## 7. Checks

- `python3 -I tools/research/r41a/r41a_ip_force.py`: the replica and its what-ifs (sections 3.2–3.3).
- `python3 -I tools/research/r41a/r41a_sizes.py`: the size table (section 1.4).
- `python3 -I tools/research/r41a/bham_listing.py`: the BHaM listing (section 4).
- After merging the working branch (`cb33af76`): `python3 tools/book/sources.py check` 2,356 sources ok; `sources.py render` ok; `mdbook build book` built (search-index size warning only).
- **The full book build (`./book/build.sh`) and labcheck were NOT run.** No cargo, no workspace tests, no simulation. No Rust, spec, register, book chapter or proof file was changed.
- Downloads: `local/research-data/r41a/kuxhaus2005/` (author PDF) and the helper's `local/research-data/r41a-helper/` (git-ignored). Nothing was run inside them; scripts live in `tools/research/r41a/`.

## Sources

New in `reference/sources/r41a.toml`: `kuxhaus2005`, `li2004block`, `bham2025data`, `hsu2009thesis`, `naarding2021`, `stamenkovic2014`, `richardson2026adm`, `neyroud2016`, `newton1992thesis`, `pridgen2016poster`, `wu2014pipetting`, `mohseny2015`, `karademir2023`, `phillips1998adductor`.

**Registry updates:**
- `jacobson1992`: now read in full; Table I transcribed in the notes.
- `valerocuevas2003`: Table 3, protocol and Table 1 postures added.
- `diaz2026-bham`: Kaggle licence checked.

**Registry ids used:** `valerocuevas2003`, `jacobson1992`, `mirakhorlo2016`, `mirakhorlo2016data`, `nishikawa2024`, `ro2025`, `cleary2022`, `yi2021thenar`, `lee2016apb`, `li2003thumbmotor`, `mcgee2020`, `bourbonnais1991`, `smutz1998`, `crisco2015`, `kalshoven2024`, `franko2011`, `massywestropp2023`, `diaz2026-bham`, `an1979`, `delp1996`.
