# R22c: hand stage H2 — the individual fingers and the thumb

Research and design round, 2026-11-27, on `feature/accurate-arm-baseline` at `300a4d70`. It prepares stage H2 of R18e (`r18e-hand.md`, section 7.3), which follows the lumped grasp H1 (`line-model-round-wrist-hand.md` section 3, `grasp-round2-default.md`, `grasp-round3-grip-control.md`, `round-bone3-grasp4-labs.md`, `r19b-grip-force-control.md`, `r21c-grip-details.md`). It also uses the carpus work (`carpus-round3.md`) and the sheath friction of R18g. No code, spec, register, book, plan, ledger or registry file was changed, and no cargo was run.

Every "computed here" number comes from a script in `tools/research/r22c/` (standard library, `python3 -I`; README there):

- `r22c_ct_hand.py`: 1,303 of 1,303 values match. These are the measurements on Andreassen 2026's CT, marked **CT, computed here**.
- `r22c_arithmetic.py`: 126 of 126 values match.

**Labels**, as in R18e:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the abstract was read. Its numbers are leads, not model inputs.
- `sec.(X)`: the number was read in paper X.
- **Derived**: obtained from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no source states.

Registry ids are used where they exist (`reference/sources/hand.toml` and others). Proposed ids for new sources are in the Sources table.

**How the literature was read.** One helper agent read it through the PMC OAI service, author and lab PDFs, and the CDC/NIOSH stacks. That helper forked two sub-helpers of its own (items 5–8 below), which breaks the owner's "at most one helper" rule. I did not ask for this. It is recorded here, and their findings are kept and labelled by depth like the rest. The CT work, the arithmetic and this report are mine.

## Summary

Terms first, one line each:

- **MCP, PIP, DIP:** the knuckle (metacarpophalangeal), middle (proximal interphalangeal) and end (distal interphalangeal) joints of a finger.
- **Thumb CMC:** the trapeziometacarpal joint, a saddle between the trapezium and the first metacarpal. **IP:** the thumb's one interphalangeal joint.
- **Condyle:** one of the two rounded knobs at the head of a phalanx. **Two-sphere method:** fit a sphere to each condyle; the flexion axis is the line through the two centres.
- **Cam:** a joint surface whose radius changes round its profile, so that ligaments tighten as it turns.
- **Moment arm:** the perpendicular distance from a joint's axis to a tendon's line, equal to the tendon's excursion per radian.
- **Pulley:** A1–A5 (annular) and C1–C3 (cruciform) bands that hold the flexor tendons to the phalanges.
- **Extensor mechanism:** the tendon sheet on the back of the finger. The long extensor, interossei and lumbricals feed into it, and it ends in the central slip (middle phalanx) and the terminal tendon (end phalanx).
- **Tenodesis:** the fingers curling when the relaxed wrist extends, because the long flexor tendons are pulled taut.
- **PCSA:** physiological cross-sectional area; peak force = PCSA × 50.8 N/cm² (`saul2015`).

1. **Joint geometry was measured on three CT hands (CT, computed here; Andreassen 2026, CC BY 4.0; 2 F, 1 M, 29–39 y).** The digit bones are in the open archive. They had not been used before this round.
   - **The joint centres hold.** The proximal phalanx's base sits concentric with a sphere fitted to the metacarpal head: SD 0.72–0.79 mm, with a gap of 1.4–1.6 mm for the two cartilage layers. The middle and distal phalanges' bases sit concentric with the two-sphere axes of the heads before them: SD 0.24–0.58 mm, gap 0–0.8 mm.
   - **Link lengths, joint to joint (mm, mean (SD)):**

     | Digit | Metacarpal | Proximal | Middle | Distal (to tip) |
     |---|---|---|---|---|
     | Index | 59.7 (5.1) | 42.9 (2.7) | 23.3 (3.8) | 19.3 (0.9) |
     | Middle | 57.8 (5.9) | 47.7 (2.0) | 28.6 (2.9) | 19.9 (1.3) |
     | Ring | 50.4 (4.3) | 44.8 (2.2) | 27.2 (2.6) | 20.2 (1.4) |
     | Little | 45.4 (4.7) | 35.9 (1.7) | 19.1 (2.0) | 18.5 (1.2) |
     | Thumb | 44.4 (3.6), CMC axis to MCP | 31.8 (2.7) | — | 24.7 (1.7) |

   - **Head radii:** metacarpal heads 6.0–7.1 mm; PIP condyles 3.1–3.7 mm; DIP 2.7–3.0 mm.
   - **The metacarpal head is a cam.** Its volar profile has a radius 0.8–1.8 mm larger than the distal profile, centred 0.7–2.5 mm dorsal of it.
   - **The PIP axes are oblique.** For the index and middle fingers they tilt 9° in the coronal plane; for the middle, ring and little fingers they tilt 5–9° about the long axis. The DIP axes are within 3° of square.
2. **Thumb CMC (CT and 4DCT, computed here).**
   - The trapezium is convex in one direction (radius 6.2 (2.9) mm) and concave, mainly dorso-volar, in the other (17.5 (3.7) mm). The first metacarpal's base is the reverse: convex 5.8 (0.4) mm, concave 30 (10) mm. The arcs pair up exactly (|cos| 1.00).
   - **Axes from the saddle's shape:** flexion–extension through the trapezium, abduction–adduction through the metacarpal, as Hollister describes. They are 86 (3)° apart and 13.5 (2.7) mm apart.
   - In vivo kinematic axes (`crisco2015`, full, 44 subjects) are 56° apart (as lines) and 9.2 (2.5) mm apart. **The kinematic axes, not the saddle's curvature axes, should define the joint.**
   - In 4DCT, going from rest to grip turned the first metacarpal 37–45° on the trapezium (participant 2). The turn's axis lay within 7–18° of the abduction–adduction axis.
   - Participant 3's 76° within-trial thumb motion mixed 56° about the flexion axis with 37° of axial turn, the coupled turn that `crisco2015` also reports.
   - The second metacarpal moved at most 1.4° within a trial, which supports keeping CMC 2–3 rigid.
3. **Ranges of motion.** The finger active ranges come from 390 hands (`bk2024`, full): MCP flexion 84–87° and hyperextension 22–26°; PIP 92–97° and 13–16°; DIP 82–85° and 6–8°. The thumb CMC from 44 people in vivo (`crisco2015`, full): flexion–extension 45 (15)°, abduction–adduction 42 (10)°.
4. **Passive moments.**
   - **The MCP** has a healthy joint-only curve: four double-exponential fits (`shi2020`, full, CC BY). They rest at 52–75° and push with 0.03–0.10 N·m at 0° and −0.06 to −0.17 N·m at 90° (computed here).
   - **Wrist dependence comes from the extrinsic tendons.** Near the extension limit they give 94 % of the MCP's passive moment with the wrist extended, 14 % with it flexed (`knutson2000`, abstract).
   - **PIP stiffness** is 0.029 N·m/rad (`dionysian2005`, 89 adults, abstract; computed here).
   - **The thumb CMC** reaches its linear part by about 0.3 N·m, then 0.09–0.16 N·m/° (`kalshoven2024`, full, 10 cadavers).
   - **Ligaments:** no N/mm stiffness exists in open text for the finger collateral ligaments or volar plates.
5. **Moment arms of the extrinsic tendons at every finger joint.**
   - `franko2011` (full, 6 cadaver arms) gives per-finger, angle-dependent FDS and FDP curves. Index means: MCP FDP 15.5, FDS 16.8; PIP FDP 10.7, FDS 9.1; DIP FDP 7.7 mm. Thumb FPL: MCP 16.6, IP 11.7 mm.
   - An 1983's index values (`valerocuevas1998`, sec.) are much smaller at PIP and DIP: FDP 6.5 and 3.6 mm.
   - The CT bony floor is 3.1–4.1 mm at the PIP and 2.6–3.0 mm at the DIP. The tendon centre must lie beyond it by the volar plate plus half the tendon. An's DIP value sits only 0.6–1.0 mm off the bone **(judgement: too close)**.
6. **FDP:FDS. The target 1.6 is not like for like.**
   - It is `kursa2005`'s ratio of means for an index **fingertip press**. FDP gives 2.4 (0.7) N and FDS 1.5 (1.0) N per newton, with the finger at MCP 34°, PIP 54°, DIP 20° (full).
   - H1's 0.98 is a **power grip** on a joint that has no DIP. With one joint and least squared activation, the force ratio is r·F² for each muscle, which gives exactly 0.976 (computed here).
   - In the press, planar statics with only flexors active and the CT index lengths give per newton:
     - FDP 1.85 and FDS 1.50 on Franko's curves (FDP −0.8 SD, FDS 0.0 SD; ratio 1.23);
     - 3.25 and 2.34 on An's values (+1.2 and +0.8 SD; ratio 1.39) (derived).
   - **So H2 turns the ratio above 1 by geometry alone.** The rest of the gap depends on the DIP moment arm and on co-contraction.
   - **No in vivo FDP:FDS exists for a power grip.** The only flexed-finger estimate is model-based, 0.88 (`vigouroux2006`, abstract).
   - **Recommendation:** replace the ratio target with Kursa's per-tendon forces in Kursa's posture, each within 1 SD. That is the like-for-like test. In grip, the ratio becomes a reported outcome, not a target.
7. **Tenodesis has a measured shape.** It is roughly linear over 120° of wrist motion (`su2005`, abstract, 50 adults):
   - MCP 27 → 63°, PIP 19 → 70°, DIP 12 → 31°;
   - slopes 0.30, 0.42 and 0.16° per degree of wrist (computed here).

   H1 jumps from straight to 90° because its only passive moments are the extrinsic tendons'. H2 needs the joints' own capsule curves (item 4), with the extrinsic slack lengths fitted to Knutson's extrinsic share, as `bindermarkey2017` did (full). Beware that their model's PIP moved only 1.7–11° against Su's 51°.
8. **Extensor mechanism.** Build it as a string network solved by minimum potential energy with tension-only members, as `dogadov2025` (full) does: medial band to the central slip, lateral bands to the terminal tendon, hood, intercrossing fibres, transverse retinacular and triangular ligaments. Use `qian2014`'s regional moduli. Its validation targets stay R18e's: Lee 2008's slip-force fall from 72 to 28 %, and Valero-Cuevas 2007's ratio reversal.
9. **Intrinsics** use cadaver PCSA (R18e composite):
   - first dorsal interosseus 76 N; all interossei 341 N; lumbricals 3–6 N each;
   - adductor pollicis 203 N; thenar group 323 N; hypothenar group 118 N (computed here).

   In H2 they are lines to the proximal phalanx (ARMS style). In H3 they insert into the network.
10. **Friction.** Over a full fist the flexor turns about 270° round the pulleys. At μ 0.03 that changes its tension by **15 %** (7–33 % for μ 0.015–0.06; computed here), against 1–5 % at the wrist (R18g). In the finger, pulley friction is first order for eccentric and concentric differences, so it belongs in H2's dynamics, not only as a static option.
11. **Build plan (section 7).**
    - Bodies: 14 phalanges, the first metacarpal, and an optional fourth and fifth metacarpal.
    - Joints: revolute pairs, with a massless intermediate link for each 2-DOF joint, so that axes need not meet (thumb CMC and MCP).
    - Paths: per-finger tendon slips held by A1–A4 pulleys.
    - A tendon-network element, with joint capsule moments.
    - Validation targets (section 8): grip 402 (131) N with finger shares; key and tip pinch (Massy-Westropp 2023, 520 adults); index and thumb fingertip forces by direction (Valero-Cuevas 1998, 2003); Kursa's per-tendon forces; Su's tenodesis slopes; Knutson's wrist-dependent share.
12. **Licences.** MyoHand (Apache 2.0, derived from the non-commercial MoBL-ARMS) and ARMS ("Custom Use Agreement") stay local-only, for checks. Several new sources are CC BY-NC(-ND): only their numbers are cited, with no copies in git.

## 0. Where H1 stands, and why

- **FDP:FDS 0.98.** `arm.json` has FDS 370.6 + 130.4 N (two parts) and FDP 403.0 N. Their capacity ratio is 0.80 (computed here). The grasp has one joint, with knuckle pulleys of 12.4 and 11.5 mm.
  - Minimising the summed squared activation gives each muscle an activation proportional to r·F, so a force proportional to r·F². The ratio is then 11.5·403.0² / (12.4·(370.6² + 130.4²)) = **0.976**, the reported 0.98 exactly (computed here).
  - So the 0.98 is not a failure of tuning. It is what one joint and these capacities must give.
  - Holzbaur's per-finger compartments (`holzbaur2005` Table 1, after Lieber 1992) sum to FDS 226.6 and FDP 293.8 N: a capacity ratio of 1.30.
  - The model's own FDS and FDP are atlas-volume forces, and they put FDS above FDP. This is a second, independent cause **(judgement: recheck it against Holzbaur's and Mirakhorlo's PCSA in H2)**.
- **FPL is absent** because the thumb has no joint.
- **Tenodesis is abrupt** because nothing but the extrinsic tendons resists the grasp. The resting angle is 0° up to 30° of wrist extension and 90° at 60° (`line-model-round-wrist-hand.md`).

## 1. Joint axes and ranges

### 1.1 The CT measurements (method)

**Data.** Andreassen et al. 2026 (`andreassen2026data`, CC BY 4.0) contains static-CT surfaces of every hand bone for three right hands:

- participant 1, F 39 y;
- participant 2, M 38 y;
- participant 3, F 29 y;
- hands flat, in the radius frame.

It also has 4DCT transforms of the first metacarpal (participants 2, 3) and the second (participant 2). R19a and the carpus rounds used only the carpals. The digit bones are in the archive that `tools/research/r19a/r19a_fetch.py` extracts to `local/research-data/` and are sha256-checked there. **n = 3 hands; every SD below is between those three.**

**Method** (`r22c_ct_hand.py` docstring; all fits least squares):

| Quantity | How |
|---|---|
| Bone long axis | principal axis of least inertia of the closed surface, pointing distally |
| PIP, DIP, thumb MCP and IP axes | two-sphere method on the condyles' articular faces within 6 mm of the distal end. Each sphere's RMS residual is 0.22–0.43 mm. The axis is oriented so that + is flexion |
| Finger MCP centre | sphere over the distal-facing head within 8 mm of the end (RMS 0.46–0.59 mm) |
| MCP cam | circles fitted to the sagittal profile's distal sector (normal · L > 0.7) and volar sector (normal · V > 0.8) |
| Check of the centres | distance of the next bone's proximal articular face from the centre (MCP) or the axis (PIP, DIP): mean less the head's radius, and SD |
| Bony floor of a moment arm | the head's farthest reach volar and dorsal of the axis, within 1.5 mm of its plane |
| Thumb CMC saddle | quadric fitted to the trapezium's and the metacarpal's facing patches (vertices within 2.5 mm of the other bone; 266 and 257 vertices; RMS 0.30 and 0.24 mm); principal curvatures and directions |
| 4DCT | each metacarpal's transform relative to the trapezium, trapezoid or capitate; finite helical axes |

### 1.2 The fingers (CT, computed here; mean (SD) of 3 hands)

| | Index | Middle | Ring | Little |
|---|---|---|---|---|
| MCP head sphere radius, mm | 7.05 (0.29) | 7.02 (0.18) | 6.42 (0.24) | 6.04 (0.28) |
| — sagittal radius, distal sector | 7.15 (0.49) | 7.20 (0.50) | 7.45 (0.41) | 6.95 (0.53) |
| — sagittal radius, volar sector | 8.98 (0.78) | 7.90 (0.21) | 8.20 (0.35) | 7.05 (0.21) |
| — volar sector's centre, dorsal of the sphere centre | 2.45 (0.80) | 1.07 (0.11) | 1.77 (0.42) | 0.73 (0.39) |
| Proximal phalanx base: gap, SD about the MCP centre | 1.61, 0.73 | 1.52, 0.79 | 1.36, 0.78 | 1.44, 0.72 |
| PIP condyle radius | 3.51 (0.25) | 3.66 (0.16) | 3.38 (0.13) | 3.05 (0.06) |
| PIP condyle centres apart | 5.88 (0.41) | 6.16 (0.32) | 5.47 (0.53) | 4.41 (0.45) |
| PIP axis: deviation tilt, ° (+ the tip moves radially as it flexes) | −9.4 (4.0) | −9.1 (0.7) | −2.9 (5.3) | +1.1 (4.3) |
| PIP axis: twist tilt, ° (+ the volar face turns radially, supination) | +0.8 (2.7) | +6.1 (0.4) | +5.0 (4.4) | +9.3 (1.4) |
| PIP axis volar of the shaft axis | 1.76 (0.07) | 1.96 (0.17) | 2.02 (0.17) | 1.46 (0.11) |
| Middle phalanx base: gap, SD about the PIP axis | 0.78, 0.54 | 0.75, 0.57 | 0.72, 0.58 | 0.28, 0.49 |
| DIP condyle radius | 2.87 (0.10) | 2.96 (0.09) | 2.83 (0.26) | 2.72 (0.20) |
| DIP axis: deviation, twist tilt, ° | −3.1, −1.2 | +1.0, 0.0 | +1.7, −1.1 | +1.1, −0.7 |
| Distal phalanx base: gap, SD about the DIP axis | 0.51, 0.24 | 0.28, 0.34 | 0.11, 0.34 | −0.02, 0.29 |
| Bony floor, volar of the axis: MCP / PIP / DIP | 6.83 / 3.83 / 2.77 | 7.11 / 4.07 / 3.02 | 6.72 / 3.56 / 2.90 | 6.72 / 3.09 / 2.63 |
| Bony floor, dorsal of the axis: MCP / PIP / DIP | 7.15 / 4.97 / 3.11 | 6.94 / 5.03 / 3.29 | 7.30 / 4.78 / 2.94 | 6.83 / 4.20 / 2.53 |
| Bone volume, cm³: metacarpal / proximal / middle / distal | 6.25 / 2.94 / 1.07 / 0.39 | 5.80 / 3.51 / 1.50 / 0.47 | 3.67 / 2.71 / 1.22 / 0.46 | 3.56 / 1.88 / 0.68 / 0.31 |

All values in mm unless stated. Link lengths are in the Summary.

Reading:

- **Centres.** The bases sit concentric with the fitted centres and axes to a fraction of a millimetre. The gaps (1.4–1.6 mm at the MCP, 0–0.8 mm at the IP joints) are what two layers of cartilage leave. So the fitted centres are the joints' centres in these hands, and the scan's flat posture adds no seating error **(judgement)**.
- **The MCP cam.** The volar part of the head is flatter, with a larger radius centred dorsally. This is the shape behind `minami1984`'s measurement (abstract): the dorsal fibres of the index MCP collateral lengthen 3–4 mm from 0 to 80° of flexion, while the volar fibres shorten 1–2 mm. A single fixed MCP flexion axis is adequate for the line model's moment arms. The cam matters for H2's collateral-ligament lines **(judgement)**.
- **Oblique PIP axes.**
  - The index and middle PIP axes tilt so that flexion carries the tip about 0.16° ulnar per degree, from a tilt of −9°.
  - The middle, ring and little PIP axes twist 5–9° towards supination.
  - The literature agrees in direction: `minamikawa1993` (abstract) measured 5° adduction and 9° supination at the intact PIP over its arc.
  - n = 3, and the index's twist and the ring's tilt have SDs as large as their means. Model the measured tilts per finger, flagged as a three-hand mean **(judgement)**.
- **Bone volumes** split the index's phalanges 0.67 : 0.24 : 0.09. Binder-Markey 2017's phalanx masses (15.8, 4.9, 1.8 g; full) give 0.70 : 0.22 : 0.08. Splitting the fingers' mass by CT bone volume is therefore consistent with the one published set **(derived)**.
- **Scan posture.** The scan shows the hand as it lay: index MCP 13° from the metacarpal's long axis, PIP −1 to −9°, DIP −8 to −15°. These are angles between principal axes of curved bones, not clinical angles. The model's zero pose should be set from the axes above with the phalanges straight, not from the scan **(judgement)**.
- **Compared with the atlas.** R18e's BodyParts3D extents (index proximal phalanx 41.4, middle 25.9, distal 19.3 mm) are close to the CT's joint-to-joint lengths (42.9, 23.3, 19.3). The CT third metacarpal holds 5.80 cm³ against the atlas's 5.6 (0.61 of Kerkhof's 9.25). Kerkhof's one 60-year-old man is the outlier, not the atlas. **The CT joint centres and axes should replace the atlas-derived ones; the atlas surfaces can stay for drawing.**

### 1.3 The thumb (CT, computed here)

| | Mean (SD) |
|---|---|
| MCP condyle radius; centres apart | 5.57 (0.55); 4.55 (1.28) mm |
| MCP axis: deviation, twist tilt (deviation + away from the index) | −11.9 (3.2)°, +8.8 (4.7)° |
| IP condyle radius; centres apart | 3.68 (0.64); 6.87 (0.38) mm |
| IP axis: deviation, twist tilt | +7.1 (9.4)°, −7.1 (4.3)° |
| Bony floor volar / dorsal of the axis: MCP; IP | 6.83 / 7.00; 4.39 / 4.88 mm |
| CMC: trapezium convex radius; concave radius | 6.2 (2.9); 17.5 (3.7) mm |
| CMC: first metacarpal convex radius; concave radius | 5.83 (0.42); 29.6 (10.5) mm |
| Reciprocity: trapezium convex ∥ metacarpal concave; trapezium concave ∥ metacarpal convex | \|cos\| 1.00 (0.01); 1.00 (0.01) |
| Trapezium concave direction in the radius frame | \|y\| (dorso-volar) 0.85, \|x\| 0.21 |
| Saddle FE axis (in the trapezium) to AA axis (in the metacarpal): angle; closest distance | 86.3 (3.4)°; 13.5 (2.7) mm |
| Bone volume, cm³: metacarpal / proximal / distal | 4.50 / 2.20 / 0.87 |

**4DCT of the first metacarpal on the trapezium** (computed here):

| Trial | From static | Within the trial | Axis vs saddle FE / AA axis; split on FE, AA, long axis |
|---|---|---|---|
| P2 grip, unresisted | 36.6–37.2° | 2.1° | static → grip: 85° / 7°; 4.0°, 36.6°, 0.9° |
| P2 grip, resisted | 40.5–45.1° | 5.9° | static → grip: 77° / 18°; 7.4°, 40.7°, 9.1° |
| P3 wrist flexion–extension, resisted | 13.6–58.8° | 76.0° | within: 28° / 88°; 55.9°, 1.4°, 37.4° |

The second metacarpal (P2) moved 0.9–4.0° from the static pose and at most 1.4° within a trial, relative to the trapezoid and capitate.

Reading:

- **The saddle is incongruent and reciprocal.**
  - The trapezium is concave mainly dorso-volar and convex across, and the metacarpal's base is the reverse. Its convex arc (5.8 mm) is much tighter than the trapezium's concave one (17.5 mm).
  - That is the standard description: the axes of Hollister 1992 run, for FE, through the trapezium and, for AA, through the metacarpal.
  - The curvature axes are near-perpendicular (86°), because each surface's principal directions are perpendicular and the two surfaces are reciprocal. **So the saddle's shape cannot show the axes' non-orthogonality.**
- **The kinematic axes are measured in vivo** and are not perpendicular (`crisco2015`, full, 44 subjects aged 18–75, CT in many thumb postures):
  - The FE axis lies in the trapezium, 3.1 mm proximal and 2.1 mm dorsal of the saddle point. It is coupled with about 16° of internal rotation.
  - The AA axis lies in the metacarpal base, 9.2 (2.0) mm distal. It is coupled with about 18° of external rotation.
  - The angle between the axes is 124 (19)° (56° as lines), with a closest distance of 9.2 (2.5) mm. Hollister's cadaver value as quoted there is 73° (107°) (8°).
  - Our CT depths (FE 6.2 mm in the trapezium; AA 5.8 mm in the metacarpal) are of the same order.
  - **Recommendation:** place the CMC's two revolute axes per `crisco2015`, scaled to each subject's trapezium. Use the CT saddle only as the contact surface and as a check **(judgement)**.
- **The thumb's main motion in grip is abduction–opposition.** From rest to grip the metacarpal turned 37–45° on the trapezium, about an axis within 7–18° of the AA axis.
  - P3's large within-trial motion (76°) is FE coupled with a 37° axial turn. Crisco 2015 measures the same kind of conjunct rotation.
  - A two-axis CMC with Crisco's axes produces conjunct rotation through the axes' skew. Whether it is enough is a validation test (section 8, T-T4), not an assumption.
- **The finger CMC joints may stay rigid in H2.** The second metacarpal's motion is at most 1.4° within a grip. The fourth and fifth are not tracked in this data set. ARMS couples their flexion as one coordinate (`mcfarland2023`).

### 1.4 Ranges of motion (measured; joint limits)

| Joint | Flexion | Extension (beyond straight) | n, method | Source |
|---|---|---|---|---|
| Index MCP / PIP / DIP | 86.0 (9.2) / 97.2 (16.9) / 81.6 (13.9) | 25.7 (6.8) / 13.7 (7.8) / 6.0 (6.0) | 390 hands (116 M, 79 F, 32 (11) y), goniometer, Table 3 | `bk2024` (full, CC BY-NC-ND) |
| Middle | 86.6 (10.4) / 96.2 (15.8) / 84.5 (13.1) | 24.7 (6.7) / 15.6 (8.1) / 8.4 (6.7) | same | same |
| Ring | 84.2 (8.6) / 96.0 (15.9) / 82.1 (14.6) | 22.3 (7.1) / 16.2 (8.0) / 8.1 (6.8) | same | same |
| Little | 85.0 (8.4) / 91.8 (12.7) / 84.6 (12.9) | 26.3 (6.2) / 13.2 (8.4) / 6.8 (6.7) | same | same |
| Thumb CMC | FE 45 (15)°, AA 42 (10)° (active, in vivo) | — | 44, CT | `crisco2015` (full) |
| Thumb CMC | FE 53°, AA 42°, axial 17° | — | 19, biplane radiographs | `cooney1981` (abstract) |
| Thumb CMC (passive, at 1 N·m) | FE 63.9°, AA 67.3°; internal rotation 49.0 (18.8)°, external 34.2 (8.1)° | — | 10 cadavers (5 M, 5 F, 44.9 (14.7) y), 6-DOF robot | `kalshoven2024` (full) |
| Functional ranges | MCP 19–71, PIP 23–87, DIP 10–64° | — | 10 | `bain2015` (abstract; R18e) |

MCP ab/adduction ranges and thumb MCP/IP active ranges were not found in open text (Hume 1990 and Mallon 1991 are Access needed). Women have more range than men (`bk2024`; `mallon1991`, abstract). That is metadata for personalisation, and the default is the pooled mean (owner's data policy).

### 1.5 Joint definitions for H2 (recommendation)

| Joint | DOF | Axes | Centre | Limits (soft, through the passive moment) |
|---|---|---|---|---|
| Finger MCP | 2: flexion, then ab/adduction | flexion ⊥ the metacarpal's sagittal plane; ab/adduction ⊥ the palm, through the same centre (intersecting) | the metacarpal head's sphere centre (CT) | flexion −25…86°, `bk2024`; ab/adduction from ARMS until a measured range is read |
| Finger PIP, DIP | 1 | CT two-sphere axis with its measured tilts, per finger | midpoint of the condyle centres | `bk2024` |
| Thumb CMC | 2, non-intersecting: FE (in the trapezium), then AA (in the metacarpal) | `crisco2015` directions and offsets | — | `crisco2015` active; `kalshoven2024` passive |
| Thumb MCP | 2 (flexion; ab/adduction, small) | CT two-sphere flexion axis (tilted −12°, +9°); ab/adduction per Hollister 1995 when read | condyle midpoint | flexion: Access needed (Hume) |
| Thumb IP | 1 | CT two-sphere axis | condyle midpoint | Access needed |
| CMC 2–5 | rigid (CMC 4–5: a coupled flexion as an option) | — | — | 4DCT: ≤ 1.4° at CMC 2 |

## 2. Passive joint moments, collateral ligaments and volar plates

### 2.1 Passive moments (measured)

| Source | Joint | Values | n, method | Depth |
|---|---|---|---|---|
| `shi2020` | index MCP | τ = A(e^(−B(θ−E)) − 1) − C(e^(D(θ−F)) − 1), θ in degrees. Healthy fits: H1 (0.001, 0.097, 0.100, 0.032, 19.23, 75.34); H2 (0.006, 0.077, 0.016, 0.081, 17.33, 60.25); H3 (0.005, 0.080, 0.038, 0.046, 17.57, 55.16); H4 (0.003, 0.081, 0.055, 0.042, 20.81, 67.87); R² 0.89–0.93. Mid-range 0.033–0.047 N·m/rad | 4 healthy (and 4 stroke); stepped 90 → 0° at 2°/s with 30 s holds; wrist position as in their device | full (CC BY) |
| same, computed here | index MCP | mean (range) of the four: 0.061 (0.033–0.096) N·m at 0°; 0.031 (0.008–0.067) at 40°; 0.008 (−0.014–0.038) at 60°; −0.118 (−0.168 to −0.061) at 90°. Rest 52.3–75.0° | — | derived |
| `shi2020` quoting | index MCP stiffness | Kuo 2012 healthy 0.016–0.21 N·m/rad (n 10); Esteki & Mansour 1996 0.025–0.058 (n 3) | — | sec.(`shi2020`) |
| `kuo2012` | index MCP | capsule–ligament complex dominates; muscle–tendon units < 50 % of passive work; double exponential | 10 | abstract |
| `knutson2000` | index MCP | extrinsic share near the extension limit: 94 % (wrist +60°), 14 % (−60°); near the flexion limit: 40 % and 88 % | 8, 7 wrist angles | abstract |
| `bindermarkey2017` | MCP, PIP, DIP in a model | fitted the extrinsic slack lengths so that Hill-type passive forces reproduce Knutson's extrinsic MCP moment; intrinsic (joint) MCP moment a spline from Knutson; PIP and DIP passive moments and damping from Kamper 2002 | model, OpenSim | full |
| `dionysian2005` | PIP | 0.05 N·cm/° = 0.029 N·m/rad (computed here); higher in men, larger fingers, heavier people; no age effect | 89 adults, index/middle/ring | abstract |
| `li2006pip` | PIP | MCP 60 → 0° shifts the PIP's rest angle > 20° and raises its stiffness > 50 % (intrinsic tightness) | 8 | abstract |
| `kamper2002` | all three | with passive torques, extrinsic flexor stimulation gives DIP 63°, PIP 75°, MCP 43°; without them PIP 80°, DIP −8°, MCP −7° | model + FES | abstract |
| `kalshoven2024` | thumb CMC | linear from about 0.3 N·m; 0.09–0.16 N·m/° (largest adduction–flexion 45°, least adduction–extension 60°); internal rotation 0.07 (0.03), external rotation 0.09 (0.02) N·m/°; men 30–42 % stiffer in some directions | 10 cadavers | full |
| `schuind1992`; Kursa NIOSH report ch. 5 | tendon forces in passive and unresisted motion | 0.1–0.6 kgf (passive wrist), up to 0.9 (passive finger), 3.5 kgf unresisted active; index FDP 1.3–4.0 N, FDS 1.3–10.7 N unresisted | 5; 14 | abstract; full |

**Reading (judgement).**

- Each joint's passive moment is two parts:
  - the extrinsic tendons' passive force times their moment arms, which depends on the wrist and on the other finger joints and comes out of the line model by itself;
  - a joint-only capsule term that depends on that joint alone.
- `kamper2002` shows that without the joint term a stimulated finger takes the wrong posture (DIP −8°). That is the same defect as H1's abrupt tenodesis.
- Use Shi's mean healthy MCP curve for the joint term, recentred so that the extrinsic part plus the joint part reproduces Knutson's shares.
- PIP: linear 0.029 N·m/rad about a rest near 20–30°, with exponential walls at the `bk2024` limits.
- DIP: the PIP shape scaled by the ratio of the joints' radii (2.9/3.5, CT) **(derived; no DIP measurement found)**. ARMS likewise scaled the index finger's curves to the other fingers (R18e 2.3).
- **The thumb has no open passive curves for the MCP or IP.**

### 2.2 Collateral ligaments and volar plates

| Structure | Finding | n, method | Depth |
|---|---|---|---|
| Index MCP collateral, 0 → 80° | dorsal fibres +3–4 mm, middle +0.4–1.0 mm, volar −1 to −2 mm (cam) | cadaver | `minami1984`, abstract |
| MCP collateral and accessory collateral | dorsal and middle parts taut in flexion; accessory (volar) taut in extension | 12 fingers, micro-CT | `kataoka2011`, abstract |
| PIP | intact 5° adduction, 9° supination over the arc; 15° lateral angulation at 30 N·cm; 20° after full collateral section | 12 | `minamikawa1993`, abstract |
| PIP collateral and volar plate failure | pattern depends on loading rate; loads in closed text | cadaver series | `kiefhaber1986`, `rhee1992`, `bowers1980`, abstract |
| Thumb UCL | yield 342 N, maximum 379 N, stiffness 72 (printed "N/m", almost certainly N/mm), 7.8 mm at failure | 9 | `gil2018`, abstract |
| Thumb MCP | valgus at 30° flexion 11.5 (1.5)° intact, 18.8 (1.7)° with the proper UCL cut | 11 | `lin2021ucl`, abstract |
| Thumb CMC | 16 ligaments; dorsoradial and anterior oblique stabilise | cadaver | `bettinger1999` (R18e) |

**No open N/mm stiffness exists for any finger collateral ligament or volar plate.** H2 therefore represents them through the measured joint moments of section 2.1, not as ligament lines. The collateral lines on the CT cam geometry (with Minami's length changes as the test) are an H4/H5 item, once stiffness data are read **(judgement)**. The CT shows where the cam is (section 1.2); it does not show the ligaments.

## 3. Extrinsic tendon paths, moment arms, pulleys

### 3.1 Moment arms per joint (measured)

`franko2011` (full; 6 fresh-frozen arms, sex and age not recorded). Method: tendon excursion against angle at 10 mm/s, with the digit's other joints pinned straight. Values are mean ± SEM (SD ≈ 2.45 SEM), in mm.

| Joint | Tendon | Index | Middle | Ring | Little |
|---|---|---|---|---|---|
| MCP | FDP | 15.48 ± 1.52 | 13.06 ± 0.89 | 15.13 ± 1.25 | 12.91 ± 1.22 |
| MCP | FDS | 16.78 ± 1.65 | 13.28 ± 1.12 | 16.52 ± 1.73 | 12.45 ± 0.99 |
| PIP | FDP | 10.71 ± 0.34 | 11.81 ± 0.93 | 9.49 ± 0.55 | 8.61 ± 0.47 |
| PIP | FDS | 9.07 ± 0.45 | 8.69 ± 0.44 | 8.48 ± 0.41 | 6.77 ± 0.50 |
| DIP | FDP | 7.71 ± 0.78 | 7.77 ± 0.62 | 7.00 ± 0.99 | 8.69 ± 1.05 |

Thumb FPL: MCP 16.63 ± 2.05, IP 11.74 ± 0.63 mm.

Franko's Table 2 gives angle-dependent quadratics r(x) = a x² + b x + c, with x the joint angle in radians and the fitted range in brackets. Index:

- MCP FDP −7.1, 11.2, 11.6 [0.05–1.08];
- MCP FDS −6.6, 8.0, 14.5;
- PIP FDP 15.3, −18.0, 14.5 [0.07–1.20];
- PIP FDS 17.9, −21.6, 13.9;
- DIP FDP 41.2, −34.2, 13.3 [0.05–0.71].

The other fingers and FPL are in the helper's transcript (Access needed: check the printed signs against the PDF, because several terms lost their "x" in the text).

Their minima (computed here): index PIP FDP 9.2 mm at 34°, PIP FDS 7.4 mm at 35°, DIP FDP 6.2 mm at 24°. Most curves dip from 0 to about 45° and rise beyond.

Other sets:

- **An 1983 index**, as used by `valerocuevas1998` (sec., at MCP 45°, PIP 45°, DIP 10°; mm):
  - MCP flexion: FDP 12.0, EDC/EIP −7.77, lumbrical 7.0, DI 2.0, PI 4.0;
  - MCP adduction: FDP 2.90, EIP 0.30, EDC −1.19, lumbrical −3.84, DI −6.77, PI 4.08;
  - PIP: FDP 6.50, central slip −2.75;
  - DIP: FDP 3.64, terminal slip −1.50;
  - FDS = 1.1 × FDP at MCP flexion, 0.9 × at the PIP.
- **Lee 2015** (2nd-Hand, CC BY): index MCP means (R18e), and per-finger EDC, extensor slip and terminal tendon curves in its Fig. 4 only.
- **In vivo FDS at the MCP** (`martin2012`, full, 10 young men, 3 T MRI): index 11.2 (0.7) mm at 0°, 12.5 (1.0) at 30° flexion; neutral middle 10.8–11.5, ring 10.1–10.5, little 9.1–9.7 mm.

**Against the CT (judgement).**

- At the DIP the bony floor is 2.6–3.0 mm and at the PIP 3.1–4.1 mm. A flexor tendon's centre must lie beyond the bone by the volar plate plus half the tendon, which is at least 1.5–2 mm.
- An's DIP 3.64 mm is only 0.6–1.0 mm off the bone, and its PIP 6.5 mm is 2.7 mm off. Franko's 7.7 and 10.7 mm, measured by excursion with the skin intact and a little bowstringing, are 4.9 and 6.9 mm off.
- The in vivo MCP value (Martin, 11.2 mm) sits 4.4 mm beyond the CT's 6.8 mm floor. It is below Franko's cadaver 15.5–16.8 and close to Lee/An's 11.5–12.4.
- The evidence therefore brackets the truth. Cadaver excursion overstates; An's PIP and DIP values sit implausibly close to bone.
- **Default (judgement):**
  - **Franko's per-finger curves at the PIP and DIP**, the only per-finger measured curves.
  - **At the MCP, Lee 2015 / An (11.5–12.4 mm index)**, which the in vivo MRI supports.
  - Keep Franko's MCP as the variant to test.
  - Section 6.1 shows that the choice moves Kursa's FDP by a factor of 1.75, so the like-for-like press test decides between them.

### 3.2 Paths and pulleys

- **Representation (as R18e 4.5).** Each flexor slip is held by `held` Spool pulleys (the wrist's mechanism, `line-model-round-wrist-hand.md` section 1). There is one per joint, of radius equal to the chosen moment arm and centred on the joint axis. So excursion per radian is that radius by construction, and the pulleys stand for A1/A2 (MCP), A3 (PIP) and A4/A5 (DIP) together.
  - Franko's angle dependence can be met with a radius that varies with angle, or with two via points per phalanx at the pulley positions below **(judgement: the second is anatomical and lets bowstringing come out, but needs the pulley offsets that are still unread)**.
- **Pulley lengths** (`delasheras2024`, full, CC BY-NC-ND; 192 fingers), mean in mm with incidence:
  - A1 8.70 (100 %), A2 15.93 (100 %), C1 7.82 (76 %), A3 3.22 (90 %), A4 7.91 (100 %), C3 5.27 (40 %), A5 2.75 (52 %); C2 13 % (its value is printed inconsistently);
  - A1–A2 gap 2.76 mm.
- **A2 length** 15.8–17.1 mm (`halat2025`).
- **Thumb pulleys** (`gnanasekaran2018`, full, CC BY-NC; 55 thumbs): A1 5.1, Av 5.3–5.5, oblique 4.6, A2 5.9–6.2 mm wide; A1 to A2 19–22 mm.
- **Pulley positions relative to the joints:** Lin 1989 (via `leekamper2009`'s model, full) has offsets that need reading in the original. Access needed.
- **Friction** (R18g's composites). μ 0.03 for the intrasynovial flexors (range 0.015–0.06, `moriya2010`, `amadio2013`), 0.1 for paratenon. Over the finger's turns (computed here):

  | μ | One 90° PIP wrap | Full fist (MCP 90 + PIP 100 + DIP 80°) |
  |---|---|---|
  | 0.015 | 2.4 % | 7.3 % |
  | 0.03 | 4.8 % | 15.2 % |
  | 0.06 | 9.9 % | 32.7 % |

  That is three to five times the wrist's 1–5 % (R18g 5.4). In vivo, friction is 9 % of the eccentric PIP force in climbers (`schweizer2003`, abstract). **Friction belongs in H2's dynamics** (the item R18g left open: `Model::evaluate` needs each unit's sliding speed) **(judgement)**.

### 3.3 Muscle slips

- FDS, FDP and EDC are each split into four per-finger slips with Holzbaur's per-compartment forces, optimal fibre lengths and pennation (`holzbaur2005` Table 1, after Lieber 1992):
  - FDS I 61.2, M 91.0, R 57.9, L 16.5 N;
  - FDP I 68.3, M 81.7, R 64.1, L 79.7 N;
  - EDC 18.3, 35.3, 34.0, 13.1 N.

  Each keeps the forearm path the model has, and the slips separate in the carpal tunnel.
- Keep the model's own totals if the owner prefers. Split in Holzbaur's proportions, the model's FDS would be 135, 201, 128, 37 N and its FDP 94, 112, 88, 109 N (computed here).
- **(Judgement.)** The model's FDS total (501 N) above FDP (403 N) contradicts Holzbaur (227 against 294) and is one cause of H1's ratio. H2 should recheck both muscles' peak forces against the cadaver PCSA, as R18e did for the intrinsics, before tuning anything else.
- **FPL** gets the thumb's IP, MCP and CMC pulleys (A1, oblique, A2). Its MCP and IP moment arms come from Franko; its CMC moment arms from Smutz (via `valerocuevas2003`): CMC flexion 14.3, abduction 0.2 mm.
- **EPL, EPB, APL** end on the thumb: EPL on the distal phalanx through the thumb's extensor hood, EPB on the proximal phalanx, APL on the first metacarpal. They take Smutz's moment arms as targets. EIP and EDM join the index and little fingers' networks.

## 4. The extensor mechanism as a network

What is known (R18e section 3, now with the network models):

- **Topology** (Winslow's rhombus, `valerocuevas2007`; `dogadov2025`, full):
  - inputs: EDC (and EIP or EDM), the interossei and the lumbrical on each side;
  - members: sagittal bands, the hood, a medial band to the central slip, and lateral bands joined by the triangular ligament into the terminal tendon;
  - two families of intercrossing fibres, the transverse retinacular ligaments, and Landsmeer's oblique retinacular ligament coupling PIP and DIP.
- **Stiffness.** Regional tangent moduli from `qian2014` (19 hoods): hood 53–76 MPa, central band and slip 101 MPa, terminal 90, lateral band 105, sagittal band 55 MPa.
  - The same moduli are used in the finite-element model of `jadelis2023` (full).
  - `dogadov2025` uses E 65–157 MPa and cross-sections 0.3–1.8 mm² per band (0.01 mm² per fibre).
  - Whole-band stiffness: central band about 275 N/mm, intercrossing fascicles about 40 N/mm (`garciaelias1991b`, abstract).
- **Solver.**
  - `dogadov2025` minimises the network's potential energy (L-BFGS) with the nodes free to slide on the bones, and fits the parameters to Hurlbut & Adams's band strains.
  - `valerocuevas2007` simulated elastic strings on a rhombus.
  - With the geometry fixed and every member taut, statics are linear, so a ratio reversal needs slack members or moving nodes (R18e's Lean candidate).
- **Validation (measured):**
  - `lee2008-extensor`, 5 hands: 72 → 41 → 28 % of an 11.8 N EDC load reaches the slips, with terminal:total 0.63 (0.09);
  - `valerocuevas2007`, 2 fingers: the proximal-to-terminal ratio reverses as the interossei-to-extensor ratio sweeps at 40 N total;
  - `hu2014`, 6 men: the network lowers the intrinsics' forces by 22–61 % in pressing.

**Recommendation for H2 (judgement).**

- **H2 ships a minimal network.** Each finger gets:
  - one EDC input;
  - one interosseus pair and the lumbrical as side inputs;
  - a central slip (to the middle phalanx base) and conjoined lateral bands (to the distal phalanx base);
  - nodes held on the dorsum of the proximal and middle phalanges by held pulleys whose radii are the CT dorsal floors plus the band's thickness (PIP 4.2–5.0, DIP 2.5–3.3 mm, plus about 1 mm, `qian2014` thicknesses 1.07–1.38 mm).
- **It is solved as a static sub-problem inside each force evaluation.** Each band is tension-only, with `qian2014` stiffness times area. The nodes' positions are the unknowns, minimising elastic energy subject to the bands' attachment points on the moving phalanges.
- This replaces "EDC as the only IP extensor", the defect ARMS had (`mcfarland2023`), and gives the DIP the terminal slip's extension moment.
- The full Dogadov topology, with intercrossing fibres and the retinacular ligaments, is stage H3. It is validated against all three targets above.
- **Interface to the rest of the model.** The network is a `ForceElement` that takes the inputs' tendon tensions and the bones' poses and returns forces on the phalanges. The input muscles' paths end at the network's input nodes. The controller (`counted_by_controller`) must count it, as it counts the handle.

## 5. The intrinsic muscles

Architecture from R18e section 1.1, used as cadaver PCSA (not atlas volumes, which are 0.22–0.38 of cadaver mass for the interossei). Peak forces at 50.8 N/cm² (computed here):

| Muscle | PCSA (cm²) | Peak (N) | Optimal fibre (mm) | Source |
|---|---|---|---|---|
| Dorsal interossei 1–4 | 1.50, 1.34, 0.95, 0.91 | 76, 68, 48, 46 | 31.7, 25.1, 25.8, 25.8 (raw) | `jacobson1992` via `wang2014-lumbrical` |
| Palmar interossei (index, ring, little) | 0.75, 0.65, 0.61 | 38, 33, 31 | 25.0, 26.0, 23.6 | same |
| Lumbricals 1–4 | 0.11, 0.08, 0.08, 0.06 | 6, 4, 4, 3 | 55.4, 55.5, 56.2, 50.1 | same |
| Adductor pollicis | 4.00 (0.80) | 203 | 30.7 / 40.8 | `valerocuevas2003`; `mirakhorlo2016` |
| Opponens pollicis | 1.02 (0.35) | 52 | 29.9 | same |
| Abductor pollicis brevis | 0.68 (0.58) | 35 | 49.7 | same |
| Flexor pollicis brevis | 0.66 (0.20) | 34 | 49.6 / 23.0 | same |
| Abductor / opponens / flexor digiti minimi | 0.904 / 1.302 / 0.113 | 46 / 66 / 6 | 37.7 / 16.7 / 33.6 | `mirakhorlo2016` (one donor, F 87 y) |

All interossei together come to 341 N (the H1 lump); the thenar group to 323 N.

Paths in H2 (ARMS style, `mcfarland2023`):

- **Interossei:**
  - from the metacarpal shafts (Mirakhorlo's attachments) to the base of the proximal phalanx;
  - MCP moment arms per An 1983 (index: flexion DI 2.0, PI 4.0 mm; adduction DI −6.77, PI +4.08);
  - for the other fingers, An's attachments via Lee 2015 (2nd-Hand, CC BY paper; model files under the "MIT Use Agreement", **text to be read before use**).
  - From H2's minimal network on, a share also inserts into the lateral bands. 38 % of palmar and 75 % of dorsal interossei have more than one head going to different places (`eladoumikdachi2002a`). The share is **unmeasured**; start at Valero-Cuevas's simulation split and fit it to Lee 2008 **(judgement)**.
- **Lumbricals:** from the FDP slip, a node riding on the FDP path in the palm, to the radial lateral band. Its origin moves with FDP, which is the mechanism by which it slackens FDP (`wang2014-lumbrical`). This needs a path whose origin is a point on another muscle's path: a new path kind.
- **Thenar muscles:** to the first metacarpal (opponens) or the proximal phalanx base and sesamoids (APB, FPB, adductor), with Smutz's moment arms as the targets (R18e 1.3). The adductor sends a slip to the thumb's extensor hood (35° projection, `valerocuevas2003`).
- **Hypothenar muscles:** to the fifth digit.
- **Bounds from nerve blocks** (`kozin1999`): the intrinsics carry 49 % of grip and 85 % of key pinch. These are validation targets (section 8).

## 6. What would bring FDP:FDS to 1.6, and the tenodesis to its measured shape

### 6.1 FDP:FDS

**What 1.6 is** (`kursa2005`, full via the NIOSH copy; 15 patients, 10 F and 5 M, 41 (10) y, in open carpal tunnel release, index tendons with buckle transducers):

- an isometric fingertip press to 15 N at 1.5–15 N/s, supine, wrist 15° extended;
- posture (medium rate): MCP 34 (11)°, PIP 54 (21)°, DIP 20 (23)°; force at 61 (13)° to the distal phalanx;
- FDP 2.4 (0.7) and FDS 1.5 (1.0) N per newton, giving 1.60 as a ratio of means (computed here); no effect of rate;
- in the NIOSH report's second set (14 patients) a flexed posture gave 2.07/1.54 = 1.34 and an extended one 2.33/1.40 = 1.66 (computed here).

Posture explained only about 17 % of the FDP variance, and FDS's coefficient of variation is 0.7.

Other in vivo values:

- tip pinch FDP/tip 7.9, FDS 1.7 (`schuind1992` via Kursa);
- long-finger FDS 3.3 (1.4) per newton, 2.4 in tip pinch, 4.4 in pulp pinch (`dennerlein1998`, abstract);
- model with EMG: FDP:FDS 1.75 in a crimp grip and 0.88 in a slope grip with all joints flexed (`vigouroux2006`, abstract).

**No in vivo FDP:FDS exists for a cylinder or power grip.**

**So the H1 comparison was unlike for like.** H1 compares a power grip on a joint with no DIP against a fingertip press. The owner's rule is to replace such a target with a like-for-like one.

**Planar statics of Kursa's press** (derived, `r22c_arithmetic.py`):

- Setup: CT index links 42.9, 23.3, 19.3 mm; contact at 0.7 of the distal phalanx **(judgement)**; force at Kursa's angle; flexors only (extensors, intrinsics and passive moments off).
- The DIP fixes FDP; the PIP then fixes FDS.

| Moment-arm set | Posture | FDP per N (measured 2.4 (0.7)) | FDS per N (1.5 (1.0)) | Ratio |
|---|---|---|---|---|
| Franko 2011, at the posture's angles (PIP FDP 11.1, FDS 9.4, DIP FDP 6.4 mm) | Kursa medium | 1.85 (−0.8 SD) | 1.50 (0.0 SD) | 1.23 |
| Franko 2011, linear means | same | 1.53 (−1.2 SD) | 2.03 (+0.5 SD) | 0.76 |
| An 1983 via Valero-Cuevas 1998 | same | 3.25 (+1.2 SD) | 2.34 (+0.8 SD) | 1.39 |
| Franko at the posture | NIOSH extended (13/33/31°, 75°) | 2.04 | 1.34 | 1.52 (measured 1.66) |

Reading:

- **Geometry alone, once the DIP exists, puts FDP above FDS in the press.** With Franko's posture-dependent curves both tendons fall within 1 SD of Kursa.
- The rest of the gap comes from three things:
  - **the DIP moment arm:** FDP is set by DIP equilibrium, so FDP ∝ 1/r_DIP;
  - **the passive DIP moment**, about a quarter of the external moment (`vigouroux2006`), which lowers FDP;
  - **co-activation of the network:** interossei extending the IP joints raise both.
- **What brings the model to Kursa, in order (judgement):**
  - build the DIP and PIP with Franko's curves;
  - run Kursa's press as a test, each tendon within 1 SD;
  - only then add the network and passive moments, re-checking the same test.
- **In grip, report FDP:FDS as an outcome**, with Vigouroux's 0.88 (model) as the only comparison. Do not tune it to 1.6.
- The H1 test "FDP:FDS ≈ 1.6" should be replaced, not loosened. Its replacement is T-F1 in section 8.

### 6.2 Tenodesis

**The measured shape** (`su2005`, abstract):

- 50 adults (25 F, 25 M, 20–40 y); 3-D motion analysis of a relaxed hand from about 60° of wrist flexion to 60° of extension; approximately linear.
- Slopes (computed here, over 120°): MCP 27 → 63° (0.30°/°), PIP 19 → 70° (0.42°/°), DIP 12 → 31° (0.16°/°); total 0.88° of finger flexion per degree of wrist.

Other data:

- passive tenodesis peak tendon forces FDP 2.8 (4.8) N, FDS 2.7 (1.0) N (`edsfeldt2015`, full, 12 adults);
- active MCP range falls from 84.7 (8.6)° at neutral wrist to 25.9 (10.2)° at 80° of extension (`latz2019`, abstract, 31 adults).

**No thumb tenodesis curve was found.**

**Why H1 is abrupt and what fixes it.** In H1 the fingers' only passive resistance is the extrinsic tendons. A tendon is slack until its path reaches slack length, then stiffens steeply, so the posture jumps. Su's linear curve needs two things:

1. **The joints' own capsule moments** (section 2.1). These are smooth exponential walls around a rest angle (MCP 52–75°, `shi2020`), against which the extrinsic tendons' pull moves the equilibrium gradually.
2. **Extrinsic slack lengths that reproduce Knutson's wrist-dependent share** (`bindermarkey2017`'s method, full). This is calibration against a measurement, not a free fit. The slack lengths must still satisfy the model's operating-length rule, or it must be shown where they cannot.

Then the test is Su's three slopes and endpoints, each with Su's SDs once read (Access needed). Binder-Markey's model got the MCP right (83° → −22°) but moved the PIP only 1.7–11°, against Su's 51°. **The PIP's passive balance, between the intrinsics' tightness (`li2006pip`) and FDS/FDP, is where H2 is most likely to miss (judgement).**

## 7. Build plan for the line model

Staged so that each step is validated before the next, and every finger part ends on by default (owner's rule).

1. **Geometry from CT** (`arm_builder`, new `hand.rs`).
   - **Default subject:** read the Andreassen digit meshes (CC BY 4.0) through a committed derived table, not the meshes: joint centres, axes and link lengths per digit as the mean of the three hands, scaled to the model's hand by the ratio of the third metacarpal's length to the atlas's.
   - **Rest pose:** phalanges straight along the CT axes.
   - **Drawing:** keep the atlas bones as the drawn surfaces, transformed onto the CT axes **(judgement)**.
   - The three hands' values are recorded with subject metadata for later personalisation.
2. **Bodies and joints** (`biomech_arm::hand`, replacing `fingers`).
   - **Bodies:** 14 bodies (3 per finger, 2 for the thumb phalanges) plus the first metacarpal. The masses split the de Leva hand segment: fingers by CT bone volume, soft tissue in the same proportion (**derived**, as H1; consistent with Binder-Markey's masses).
   - **Joints:**
     - finger MCP: two revolute joints, flexion then ab/adduction, with a massless link;
     - PIP and DIP: one revolute each on the CT axes;
     - thumb CMC: two revolutes on `crisco2015`'s axes, with an intermediate link carrying the 9.2 mm offset (the existing `Joint::Revolute` with `origin_in_parent` handles non-intersecting axes);
     - thumb MCP: two revolutes; IP: one.
   - That is 4 × 4 + 5 = **21 coordinates** (ARMS has 23 with the CMC 4–5 coupling and two wrist DOF).
   - The H1 handle contact moves to the distal and middle phalanges and the palm (one contact per phalanx, `HandleContact` generalised to several bodies).
3. **Passive joint moments.** A `JointMoment` force element per coordinate:
   - MCP: Shi's mean curve, recentred (section 2.1);
   - PIP: Dionysian's stiffness with walls at the `bk2024` limits;
   - DIP: scaled;
   - thumb CMC: `kalshoven2024`.

   Damping from `bindermarkey2017` / Kamper 2002 once read (Access needed); until then, critical on each link (**chosen**, labelled).
4. **Muscles and paths.**
   - FDS, FDP, EDC split into four slips each; FPL, EPL, EPB, APL to the thumb; EIP, EDM to their fingers.
   - Paths: wrist paths kept, then held pulleys at each finger joint with Franko's (PIP, DIP) and Lee/An's (MCP) radii, angle-dependent through two via points per phalanx once the pulley offsets are read.
   - Sheath friction on these wraps, wired into the dynamics.
5. **Intrinsics.**
   - Interossei and thenar/hypothenar muscles as lines with cadaver PCSA.
   - The lumbricals need a new path kind, an origin riding on another path.
6. **Extensor network**, minimal (section 4): a `ForceElement` with an inner energy minimisation (tension-only bands, nodes on held pulleys), counted by the controller. The full topology is H3.
7. **Controller.** The grip law (grasp round 3) stays. With several contacts the squeeze is shared by the load-sharing solver (`share_load`), and the safety factor S applies to the total.
   - Expect the controller cost to rise (21 coordinates and about 40 muscles in the hand) **(judgement; to be measured)**.
   - Real-time is not required.
8. **Toggles.** `KENOMA_HAND=lumped` keeps H1 while H2 is staged. The default switches to H2 when every test in section 8 passes, and H1 is then removed (anatomy is not optional).
9. **Tissue arm.** As for H1, the hand is held closed on the handle in the tissue arm; only its mass distribution changes there.

**New code a lead should expect:**

- several-body handle contact;
- a joint-moment element;
- a path whose origin rides on another path (lumbricals);
- the network element;
- friction in `Model::evaluate`.

Everything else (revolute chains, held spools, slips) exists.

## 8. Validation targets

| # | Target | Measured value | n, method | Source (depth) | Model check |
|---|---|---|---|---|---|
| T-G1 | Maximal grip, self-selected wrist | 402.1 (131.4) N | — | `odriscoll1992` via `mcfarland2023` (sec.) | within 1 SD (H1 passes at 379 N) |
| T-G2 | Grip by finger, share | index/middle/ring/little 25/35/26/15 % (`talsania1998`, 50, abstract); 30/30/22/18 % (`amis1987`, 17, cylinders, abstract) | — | abstract | shares within the two studies' span. In newtons at 402 N: 100/139/104/60 and 121/121/88/72 (computed here) |
| T-G3 | Distal phalanx carries the largest normal force; force falls with handle diameter | — | 17 | `amis1987` (abstract) | qualitative, at 31–116 mm handles |
| T-G4 | Grip with the intrinsics blocked | −49 % (median + ulnar block), −38 % (ulnar) | 21 | `kozin1999` (abstract) | intrinsics off → grip within the band |
| T-P1 | Key (lateral) pinch, men / women, 18–25 y | 9.8 (2.2) / 7.1 (1.6) kg = 96 / 70 N | 520 | `massywestropp2023` (full, CC BY-NC-ND) | within 1 SD |
| T-P2 | Tip and palmar pinch | men 6.8 (2.1), 8.5 (2.3) kg; women 4.8 (1.7), 6.5 (1.8) kg | 520 | same | within 1 SD |
| T-P3 | Lateral pinch in the ARMS model's posture | 51.9 (20.4) N measured | — | `mcfarland2023` (R18e) | within 1 SD |
| T-P4 | Key pinch with the intrinsics blocked | −85 % | 21 | `kozin1999` | band |
| T-F1 | **Kursa's press, per tendon** (replaces "FDP:FDS ≈ 1.6") | FDP 2.4 (0.7), FDS 1.5 (1.0) N per N at MCP 34°, PIP 54°, DIP 20°, force at 61°, wrist 15° extended | 15 | `kursa2005` (full) | each within 1 SD; the ratio is reported |
| T-F2 | Index fingertip maximal force by direction, MCP 45°, PIP 45°, DIP 10° | palmar 27.9 (4.1), distal 24.3 (8.3), medial 22.9 (7.8), lateral 14.7 (4.8), dorsal 7.5 (1.5) N | 8 (27 (6) y) | `valerocuevas1998` (full) | each within 1 SD |
| T-F3 | Thumb tip maximal force, key pinch (CMC 30°, MP 17°, IP 23°) | distal 65.0 (27.9), palmar 51.9 (20.4), medial 21.3 (7.8), lateral 19.5 (4.8), dorsal 11.0 (2.2) N; opposition similar | 7 (5 F, 2 M) | `valerocuevas2003` (full) | within 1 SD. Their orthogonal-axis model was 3.5–4.7 times too weak; the CMC axes decide this test |
| T-T1 | Tenodesis slopes | MCP 0.30, PIP 0.42, DIP 0.16 °/° wrist over ±60° | 50 | `su2005` (abstract) | each within 25 % **(chosen tolerance until the SDs are read)** |
| T-T2 | Extrinsic share of the passive MCP moment | 94 / 14 % (extension limit, wrist +60 / −60°); 40 / 88 % (flexion limit) | 8 | `knutson2000` (abstract) | same side of 50 % at each corner; numbers once read |
| T-T3 | PIP rest angle shift with MCP 60 → 0° | > 20° | 8 | `li2006pip` (abstract) | > 20° |
| T-T4 | Thumb CMC: conjunct rotation | about 16° internal rotation with FE, 18° external with AA | 44 | `crisco2015` (full) | sign and size within 1 SD |
| T-M1 | Moment arms by excursion, every finger joint | Franko Tables 1–2; Lee/An at the MCP; Smutz for the thumb | 6; 7 | as section 3.1 | within 2 SD at every sampled angle |
| T-M2 | CT joint centres | bases concentric to SD ≤ 0.8 mm | 3 | CT, computed here | the model's joint centres within 1 mm of the CT means after scaling |
| T-N1 | Network slip forces | 72 → 41 → 28 % reaching the slips; terminal:total 0.63 (0.09) | 5 | `lee2008-extensor` (full) | H2: within 2 SD; H3: 1 SD |
| T-N2 | Network ratio reversal | reversal as the interossei-to-extensor ratio sweeps | 2 | `valerocuevas2007` (full) | H3 |
| T-R1 | Ranges reachable | `bk2024` active ranges | 390 | full | each joint reaches its mean under the measured maximum effort without passing the passive walls |

Kept from H1: grip 27 % weaker in wrist flexion, holding by friction, and the grip law's V1–V7. All must still pass with H2.

## 9. Licences

| Item | Licence | Use |
|---|---|---|
| Andreassen 2026 data (`andreassen2026data`) | CC BY 4.0 | measured here; derived tables may be committed with attribution. The digit meshes may also be committed (the owner approved the carpal subset on the same terms; adding the digit bones is the lead's call) |
| MyoHand / MyoArm (`myo-sim`) | repository Apache 2.0, derived from MoBL-ARMS (non-commercial) and 2nd-Hand | **local-only, for checks**; no files or numbers taken from it into git |
| ARMS hand model (`simtk-arms-hand`) | "Custom Use Agreement" (text unread) | **local-only, for checks**; numbers come from the paper (`mcfarland2023`) |
| 2nd-Hand model files (`simtk-hand-muscle`) | "MIT Use Agreement" (text unread) | the paper (CC BY) is citable; read the agreement before taking files |
| MoBL-ARMS (`simtk-upexdyn`) | Creative Commons ANC | numbers from papers only |
| `bk2024`, `delasheras2024`, `dogadov2025`, `massywestropp2023` | CC BY-NC-ND | cite; derived values may feed the model; no verbatim copies in git |
| `sala2026`, `gnanasekaran2018`, `crisco2025` | CC BY-NC | as above |
| `shi2020`, `lee2015-finger`, `hu2014` | CC BY | usable with attribution |
| NIH manuscripts (`franko2011`, `martin2012`, `bindermarkey2017`, `leekamper2009`, `kalshoven2024`, `jadelis2023`, `crisco2015`) and NIOSH public-access (`kursa2005`, the NIOSH report, `edsfeldt2015`) | read-only author copies | numbers cited |

## 10. Proposed rows, book sections, labs and Lean statements

**CSV rows** (for the lead):

- `reference/measurements/b_andreassen2026_digit_joints_r22c.csv`: per participant, digit and joint (sex, age, method "two-sphere / sphere fit on static CT"): link lengths, radii, axis tilts, bony floors, base gaps.
- `b_franko2011_digital_flexor_moment_arms.csv`: Tables 1–2 (SEM noted).
- `c_kursa2005_tendon_force_per_tip_force.csv`: per rate and posture, with n, sex and age.
- `c_su2005_tenodesis.csv`: endpoints, n 50.
- `c_bk2024_finger_rom.csv`: CC BY-NC-ND, numbers only.
- `i_shi2020_mcp_passive_fits.csv`.

**Book sections:**

- "A finger is a chain of cams and hinges": the CT axes; why the PIP axis is oblique.
- "Two tendons, three joints": why FDP works harder in a press and not necessarily in a grip; like-for-like targets.
- "The relaxed hand": tenodesis from tendons plus capsules.
- "A saddle with skewed axes": the thumb CMC; shape axes against kinematic axes.

**Labs:**

- "Press with one finger": planar finger statics, choosing moment-arm sets and watching FDP and FDS against Kursa's bars. Trivial compute.
- "Tenodesis": wrist slider, passive finger chain.
- "Capstan in a fist": friction over 270°.

**Lean statements:**

- **One-joint sharing:** with one coordinate and least squared activation, the force ratio of two muscles is (r₁F₁²)/(r₂F₂²). Provable; it is H1's 0.976.
- **DIP equilibrium:** in a planar chain where only FDP crosses the DIP with flexion moment arm r and the external force has moment M about the DIP, FDP = M/r. Provable; it bounds FDP from below once extensors can only add.
- **Saddle principal directions are perpendicular on each surface.** Provable, so curvature-derived axes from reciprocal surfaces cannot reproduce a measured 56° skew. That is why the joint uses kinematic axes.
- R18e's capstan bound applies to the fist's 270°.

## Sources

Existing registry ids used:

- hand: `andreassen2026data`, `mirakhorlo2016`, `jacobson1992`, `wang2014-lumbrical`, `valerocuevas2003`, `valerocuevas2007`, `lee2015-finger`, `lee2008-extensor`, `qian2014`, `hu2014`, `garciaelias1991a`, `garciaelias1991b`, `mcfarland2023`, `kozin1999`, `smutz1998`, `an1979`, `an1983`, `eladoumikdachi2002a`, `hollister1992`, `hollister1995`, `bain2015`, `hume1990`, `kuo2012`, `knutson2000`, `bettinger1999`, `dar2023`, `doyle1988`, `lin1989`, `halat2025`, `schuind1992`, `kursa2005`, `kong2011`, `mathiowetz1985`, `dodds2014`;
- licences and models: `myo-sim`, `simtk-hand-muscle`, `simtk-arms-hand`, `simtk-upexdyn`;
- muscles and anthropometry: `holzbaur2005`, `saul2015`, `deleva1996`;
- R18g: `moriya2010`, `amadio2013`, `schweizer2003`;
- R18e and others: `uchiyama2008`, `akhbari2019`, `crisco2011`.

New sources (proposed ids). Depth as read by the helper (section heading), or by me for the CT.

| Proposed id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| `franko2011` | Franko OI, Winters TM, Tirrell TF, Hentzen ER, Lieber RL (2011). Moment arms of the human digital flexors. J Biomech 44:1987–1990 | 10.1016/j.jbiomech.2011.04.025; PMC3124620 | NIH manuscript | full |
| `martin2012` | Martin JR, Latash ML, Zatsiorsky VM (2012). Effects of the index finger position and force production on the flexor digitorum superficialis moment arms at the metacarpophalangeal joints — a magnetic resonance imaging study. Clin Biomech 27:453–459 | 10.1016/j.clinbiomech.2011.11.008; PMC3328664 | NIH manuscript | full |
| `valerocuevas1998` | Valero-Cuevas FJ, Zajac FE, Burgar CG (1998). Large index-fingertip forces are produced by subject-independent patterns of muscle excitation. J Biomech 31:693–703 | 10.1016/S0021-9290(98)00082-7; valerolab.org | author copy | full |
| `bindermarkey2017` | Binder-Markey BI, Murray WM (2017). Incorporating the length-dependent passive-force generating muscle properties of the extrinsic finger muscles into a wrist and finger biomechanical musculoskeletal model. J Biomech 61:250–257 | PMC5597339 | NIH manuscript | full |
| `shi2020` | Shi XQ et al. (2020). A robot-aided method for quantifying the passive stiffness of the index MCP joint (healthy and stroke). Front Bioeng Biotechnol 8:592637 | 10.3389/fbioe.2020.592637; PMC7775510 | CC BY | full (Tables 2–4) |
| `leekamper2009` | Lee SW, Kamper DG (2009). Modeling of multiarticular muscles: importance of inclusion of tendon–pulley interactions in the finger. IEEE TBME 56:2253–2262 | 10.1109/TBME.2009.2019119; PMC6151132 | NIH manuscript | full |
| `kalshoven2024` | Kalshoven JM et al. (2024). Thumb carpometacarpal joint stiffness and range of motion measured with a 6-DOF robot. J Biomech 166:112129 | 10.1016/j.jbiomech.2024.112129; PMC11154835 | NIH manuscript | full |
| `kursa2006niosh` | Kursa K, Rempel D, et al. In vivo flexor tendon forces (NIOSH final report PB2006-101716) | stacks.cdc.gov/view/cdc/218306 | US government | full (ch. 2, 5) |
| `edsfeldt2015` | Edsfeldt S, Rempel D, Kursa K, Diao E, Lattanza L (2015). In vivo flexor tendon forces generated during different rehabilitation exercises. J Hand Surg Eur 40:705–710 | 10.1177/1753193415591491; stacks.cdc.gov/view/cdc/202170 | NIOSH public access | full |
| `su2005` | Su FC, Chou YL, Yang CS, Lin GT, An KN (2005). Movement of finger joints induced by synergistic wrist motion. Clin Biomech 20:491–497 | 10.1016/j.clinbiomech.2005.01.002 | closed | abstract |
| `esteki1996` | Esteki A, Mansour JM (1996). An experimentally based nonlinear viscoelastic model of joint passive moment. J Biomech 29:443–450 | 10.1016/0021-9290(95)00081-x | closed | abstract |
| `kamper2002` | Kamper DG, Hornby TG, Rymer WZ (2002). Extrinsic flexor muscles generate concurrent flexion of all three finger joints. J Biomech 35:1581–1589 | 10.1016/S0021-9290(02)00229-4 | closed | abstract |
| `dionysian2005` | Dionysian E, Kabo JM, Dorey FJ, Meals RA (2005). Proximal interphalangeal joint stiffness: measurement and analysis. J Hand Surg Am 30:573–579 | 10.1016/j.jhsa.2004.10.010 | closed | abstract |
| `li2006pip` | Li ZM et al. (2006). Intrinsic tightness and PIP joint passive properties. J Orthop Res 24 | 10.1002/jor.20046 | closed | abstract |
| `dennerlein1998` | Dennerlein JT, Diao E, Mote CD, Rempel DM (1998). Tensions of the flexor digitorum superficialis are higher than a current model predicts. J Biomech 31:295–301 | 10.1016/S0021-9290(98)00006-2 | closed | abstract |
| `vigouroux2006` | Vigouroux L, Quaine F, Labarre-Vila A, Moutet F (2006). Estimation of finger muscle tendon tensions and pulley forces during specific sport-climbing grip techniques. J Biomech 39:2583–2592 | 10.1016/j.jbiomech.2005.08.027 | closed | abstract |
| `latz2019` | Latz D et al. (2019). Active MCP range against wrist extension | PMC6436119 | — | abstract |
| `bk2024` | B K et al. (2024). Normative finger active range of motion in 390 hands | PMC11436331 | CC BY-NC-ND | full (Table 3) |
| `mallon1991` | Mallon WJ, Brown HR, Nunley JA (1991). Digital ranges of motion: normal values in young adults. J Hand Surg Am 16:882–887 | 10.1016/S0363-5023(10)80155-8 | closed | abstract |
| `cooney1981` | Cooney WP, Lucca MJ, Chao EY, Linscheid RL (1981). The kinesiology of the thumb trapeziometacarpal joint. JBJS Am 63:1371–1381 | PMID 7320028 | closed | abstract |
| `crisco2015` | Crisco JJ, Halilaj E, Moore DC, Patel T, Weiss APC, Ladd AL (2015). In vivo kinematics of the trapeziometacarpal joint during thumb extension–flexion and abduction–adduction. J Hand Surg Am 40:289–296 | PMC4306611 | NIH manuscript | full |
| `crisco2025` | Crisco JJ et al. (2025). Thumb motion against CMC motion | PMC13159719 | CC BY-NC | full |
| `white2018cmc` | White et al. (2018). Passive thumb CMC range, 96 subjects | — | closed | abstract |
| `minami1984` | Minami A, An KN, Cooney WP, Linscheid RL, Chao EY (1984). Ligamentous structures of the metacarpophalangeal joint: a quantitative anatomic study. J Orthop Res 1:361–368 | — | closed | abstract |
| `kataoka2011` | Kataoka T et al. (2011). Micro-CT of the MCP collateral ligaments | — | closed | abstract |
| `minamikawa1993` | Minamikawa Y et al. (1993). Stability and constraint of the proximal interphalangeal joint. J Hand Surg Am 18:198–204 | — | closed | abstract |
| `kiefhaber1986`, `rhee1992`, `bowers1980` | PIP collateral and volar plate failure studies | — | closed | abstract |
| `gil2018` | Gil JA et al. (2018). Thumb UCL biomechanics | — | closed | abstract |
| `lin2021ucl` | Lin et al. (2021). Thumb MCP valgus after UCL section | — | closed | abstract |
| `talsania1998` | Talsania JS, Kozin SH (1998). Normal digital contribution to grip strength assessed by a computerized digital dynamometer. J Hand Surg Br 23:162–166 | — | closed | abstract |
| `amis1987` | Amis AA (1987). Variation of finger forces in maximal isometric grasp tests on a range of cylinder diameters. J Biomed Eng 9:313–320 | — | closed | abstract |
| `radwin1992` | Radwin RG, Oh S, Jensen TR, Webster JG (1992). External finger forces in submaximal five-finger static pinch prehension. Ergonomics 35:275–288 | — | closed | abstract |
| `li1998sharing` | Li ZM, Latash ML, Zatsiorsky VM (1998). Force sharing among fingers as a model of the redundancy problem. Exp Brain Res 119:276–286 | — | closed | abstract |
| `massywestropp2023` | Massy-Westropp N et al. (2023). Pinch strength norms, 520 adults | PMC10264857 | CC BY-NC-ND | full |
| `sala2026` | Sala et al. (2026). Grip and pinch norms, 813 adults | PMC13142744 | CC BY-NC | full |
| `odriscoll1992` | O'Driscoll SW et al. (1992). The relationship between wrist position, grasp size, and grip strength. J Hand Surg Am 17:169–177 | — | closed | sec.(`mcfarland2023`) |
| `dogadov2025` | Dogadov A et al. (2025). Extensor-mechanism string network model | PMC12271525 | CC BY-NC-ND | full |
| `jadelis2023` | Jadelis CT et al. (2023). Finite-element extensor mechanism cosimulated with a multibody finger | PMC10528231 | NIH manuscript | full |
| `delasheras2024` | De Las Heras et al. (2024). Digital flexor pulley lengths, 192 fingers | PMC11161822 | CC BY-NC-ND | full |
| `gnanasekaran2018` | Gnanasekaran et al. (2018). Thumb pulleys, 55 thumbs | PMC6026824 | CC BY-NC | full |
| `francispester2021` | Francis-Pester FW et al. (2021). Finger flexor and extensor moment arms against angle, 9 cadavers. J Biomech 116:110180 | 10.1016/j.jbiomech.2020.110180 | closed | abstract |
| `kociolek2011` | Kociolek AM, Keir PJ (2011). Modelling tendon excursions and moment arms of the finger flexors: anatomic fidelity versus function. J Biomech 44:1967–1973 | 10.1016/j.jbiomech.2011.05.002 | closed | abstract |
| `thoreson2020` | Thoreson et al. (2020). FPL as a wrist flexor, 8 cadavers | — | closed | abstract |
| `pearlman2004` | Pearlman JL, Roach SS, Valero-Cuevas FJ (2004). The fundamental thumb-tip force vectors produced by the muscles of the thumb. J Orthop Res 22:306–312 | — | closed | abstract |
| `buchholz1992` | Buchholz B, Armstrong TJ, Goldstein SA (1992). Anthropometric data for describing the kinematics of the human hand. Ergonomics 35:261–273 | 10.1080/00140139208967812 | closed | record (search only) |

The thin citations (authors "et al.", titles paraphrased) were taken from the helper's report. They must be completed from the records when registered.

## Access needed

| Citation | What it would give | Who to ask |
|---|---|---|
| Su 2005 (`su2005`) | per-joint tenodesis slopes with SDs and per-subject spread: T-T1's tolerance | library |
| Knutson 2000; Kuo & Deshpande 2012; Esteki & Mansour 1996 | MCP passive curves and fitted parameters per wrist angle: T-T2 numbers, the joint-only curve | library |
| Kamper 2002; Kamper & Rymer 2000 | PIP/DIP passive stiffness and damping (control subjects) | library |
| Dionysian 2005; Li 2006 | PIP curves by finger and sex | library |
| Hume 1990; Mallon 1991 | thumb MCP/IP active ranges; MCP ab/adduction | library |
| Hollister 1992, 1995 (the axis angles in Santos & Valero-Cuevas 2006 Table I, an image) | thumb MCP and IP axis directions | read the lab PDF's table image |
| An 1983; Francis-Pester 2021 (its data set); Fowler 2001; Lee 2008 ESMA | moment-arm curves for the extensors and intrinsics, all fingers | library; Francis-Pester's authors for the data |
| Franko 2011 PDF | check of Table 2's printed signs (terms that lost their "x") | PMC PDF |
| Lin 1989; Doyle 1988 | pulley positions relative to the joints, for anatomical via points | library |
| Minami 1984; Kataoka 2011; Rhee 1992; Kiefhaber 1986; Shaw & Morris 1992 | collateral and volar plate lengths, stiffness, failure | library |
| Schuind 1992; Dennerlein 1998 | per-task in vivo tendon forces with postures | library |
| Talsania 1998; Amis 1987; Kong & Lowe 2005; Li 1998; Mathiowetz 1985 | per-finger forces in newtons, by sex | library |
| Pearlman 2004 | thumb-tip force vectors per muscle | library |
| BHaM data set (Diaz 2026, Sci Data, PMC13111597) | pinch, grip and anthropometry for 726 adults, and EMG/kinematics for 30 in 19 tasks: possibly an open data set for every grip target; licence to check | read the record |
| Buchholz 1992 | joint-centre regressions on hand length (personalisation) | library |
| Uchiyama 1995 | human finger pulley friction (R18g's open item) | library |
| ARMS and 2nd-Hand use agreements | whether their paths may be read for checks | SimTK project pages |
