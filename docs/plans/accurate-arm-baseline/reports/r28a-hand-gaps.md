# R28a: the hand's missing measurements (research only)

Research round, 2026-11-28, on `feature/accurate-arm-baseline` at `c7a0d396` (after hand H2f). No Rust, spec, register, book or proof file was changed, and no cargo was run.

**Why this round.** Six build rounds (`hand-h2-build.md`, `hand-h2b.md` to `hand-h2f.md`) have left H2 (the fingers and the thumb) failing these tests:
- T-F2 palmar, medial and dorsal;
- index abduction (`sars2018`, `tracy2015`);
- the three pinches;
- the dynamic 8.5 kg curl.

This round looks for the measurements that would settle each one, rather than running another build.

**Labels:**
- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the abstract was read; its numbers are leads.
- `helper`: read in full by this round's one helper (told not to fork; it did not), not re-read by me.
- **Derived**: computed from measured values plus a stated assumption.
- **(judgement)**: no source states it.

Every computed number comes from `tools/research/r28a/` (README there). `r28a_checks.py` runs 70 checks, 70 match, and exits 1 on any mismatch. New registry ids are in `reference/sources/hand-r28a.toml` (Sources table at the end).

**Terms:**
- **CMC:** the thumb's base joint (trapezium and first metacarpal).
- **Axial rotation:** the first metacarpal turning about its own long axis. Pronation (internal rotation) is positive; it turns the thumb's pad towards the fingers.
- **Lever** (moment arm): a muscle's shortening per radian of joint turn.
- **Thenar muscles:** opponens pollicis (OP), abductor pollicis brevis (APB), flexor pollicis brevis (FPB, superficial and deep heads) and adductor pollicis (AdP, oblique and transverse heads).
- **Hypothenar muscles:** abductor, flexor and opponens digiti minimi (ADM, FDM, ODM).

## Summary

**The main find.** `mirakhorlo2016`'s figshare supplement (`mirakhorlo2016data`, CC BY 4.0; one fresh-frozen right arm, F 87 y, Optotrak) prints **measured 3-D origins, insertions and via points for every hand muscle**, in one frame with the landmarks and functional joint axes. The registry recorded these tables as "not read". On them (derived, n = 1, in the digitised posture):
- **Every thenar head and FPL is a pronator** about the first metacarpal's long axis: OP +5.6, APB +6.6, FPB +11.1 and +8.0, AdP +3.4 and +5.5, FPL +3.0 mm.
- **The model has the opposite sign for four of them**, from its chosen origins: OP −7.2, APB −5.9, FPB −7.2, FPL −7.0 mm.
- The frame and sign conventions are checked against `smutz1998`'s flexion and abduction actions: 14 of 14 signs agree.
- The measured origins lie 25–44 mm **ulnar** of the metacarpal's base, on the retinaculum and carpus. The model lays them 35–55 mm **proximal along the digit**.

| Failing test | Likeliest missing piece | Measurement that settles it |
|---|---|---|
| Pinches (0 kg) | 1. Thenar paths with the wrong sign about the axial rotation: the origins are chosen, not measured.<br>2. Then the IP and CMC-flexion balances. H2f bounds the rotation's share: with it held, tip is 1.7 kg (−1.88 SD). | 1. `mirakhorlo2016data`'s attachments (now read; n = 1).<br>2. Per-muscle thumb-tip force vectors (Pearlman 2004, Towles 2008: closed); the thumb's force envelope at the IP (`li2003thumbmotor`, abstract: flexion 104.8 (14.2) N); pinch EMG (`johanson2001thumbemg`, helper; BHaM raw data). |
| Index abduction (−1.4 SD) | 1. The first dorsal interosseous's lever: the model has 6.77 mm (an1983, at MCP 45°), the test is at 0°. Mirakhorlo's straight-line value is 9.78 mm, which would give about 31 N (derived).<br>2. **The measurements disagree by about 1.8×** (below). | 1. A like-for-like FDI abduction lever near 0° (`infantolino2010`'s 2.1 mm is geometrically implausible, section 2).<br>2. Owner question on the conflicting norms. |
| T-F2 medial and dorsal | The fixed-share extensor network. Measured sharing changes with posture and with the input ratio (`valerocuevas2007`; `park2020pipextension`), and EDC is co-active in every direction (`lee2020fingeremg`). Dorsal (4.1 against 7.5 N) also tests the extensors' capacity directly. | Central-slip and terminal tensions under ED and interosseous loads at the T-F2 posture (`valerocuevas2007`, 2 fingers). Per-joint finger extension torques (Yu 2010, Li 2000: closed). |
| T-F2 palmar (+2.7 SD) | Each finger's long-flexor slip capacity (H2c: 1.4–2.2× Holzbaur's); the forearm lane. | Per-compartment FDP and FDS size, in vivo or cadaver (Lieber 1992: closed). |
| 8.5 kg curl | 1. The little finger's MCP flexors: ADM's MCP flexion lever is judged at 2.0 mm; Mirakhorlo gives 5.7 mm, which adds up to 0.20 N·m against a 0.097 N·m shortfall (derived). FDM's PCSA (0.113 cm², 87-year-old donor) is an eighth of ADM's.<br>2. The pads' contact shares (distal 33 % against Kong's 55 %). | 1. `mirakhorlo2016data` (now read); hypothenar PCSA from `jacobson1992` (closed).<br>2. Per-finger, per-phalanx contact shares with SDs. **Passive moments are ruled out** (`qin2010passive`, helper: 0–3.5 N·cm, far below active torque). |

**Not found in open text:**
- any measured lever about the CMC's axial rotation;
- any in vivo axial-rotation torque capacity;
- any per-joint (MCP, PIP, DIP) flexion and extension strength per finger. The papers exist but are closed (Li 2000, 2001; Yu 2010; Shinohara 2003; Bourbonnais & Duval 1991).

**Data sets:**
- `havelkova2020data` (CC BY 4.0, about 5 MB; 16 dissections and one cadaver MRI): attachment surfaces, but no bones; its 12 intrinsic-muscle files use a different scale and frame from the other 37.
- `usc-handmri` (CC BY 4.0): four living hands in 12 poses at 0.5 mm. Its size is not published and download goes through a form, so it is the owner's decision.
- `diaz2026-bham` (Kaggle, licence unread; login needed): fine-wire thumb EMG and kinematics in lateral and tip pinch, 30 adults.

**The ranked plan is in section 7.**

## 1. The thenar and hypothenar muscles: attachments and levers

### 1.1 What is measured, and where

| Source | n, method | What it has | Use |
|---|---|---|---|
| `mirakhorlo2016data`, Tables 3, 4, 7 (full; CC BY 4.0) | 1 fresh-frozen right arm, F 87 y; Optotrak digitising; functional axes fitted to motion | Origins, insertions and via points of all 48 muscles; 47 landmarks; 24 joint axes (direction and pivot) in one frame (mm, from the ulnar styloid) | **Model input candidate** (measured, n = 1). Copied to `tools/research/r28a/out/` |
| `havelkova2020data` (full README and tables; CC BY 4.0; Zenodo 4485931, about 5 MB) | 16 dissections (attachment maps and dimensions, mean (SD)), plus one cadaver's MRI | Attachment and mid-belly surfaces (STL) and k-means line points for 25 muscle complexes. Table 1: footprint sizes, e.g. OP origin 22.0 (2.2) × 4.0 (0.8) mm, insertion 39.0 (1.1) × 18.0 (1.1) mm; APB length 62.4 (2.7) mm | Footprint sizes (measured, n = 16). Positions are not usable yet: no bone surfaces or joint axes are deposited, and the 12 intrinsic-muscle files hold coordinates of tens (mm-like) while the other 37 hold values under 1.2, a different scale and frame (computed here); the README says centimetres. Data request |
| `karakostis2021` (full, CC BY) | Opponens entheses digitised on human and fossil trapezia and first metacarpals | Landmark definitions; cites `smutz1998`'s OP flexion lever 12.3–12.9 mm over 20° | Lead (flexion only) |
| `williamshatala2016` (H2f) | 23 cadavers | OP enthesis size only | Not usable |
| `wu2009thumb`, `wohlman2013`, ARMS (`mcfarland2023`), Nakajima 2022, Smith & Towles 2025 | Models | Two-axis CMCs; paths from `an1979` adjusted to `smutz1998` | Leads, not measurements |
| `an1979`, Cooney & Chao 1977, `cooney1984opposition` | Cadaver tendon coordinates; tendon-transfer levers including rotation | — | Closed: data request |

**Two misprints are flagged in the copied table (judgement):**
- FPB deep's second origin (9.1, 124.3, 118.6) lies 150 mm from every other thumb point. It is left out.
- FDM's "insertion" lies at the carpus (y −21) and its "origin" at the PP5 base (y −92). They are read swapped.

### 1.2 The levers (derived, n = 1; `r28a_thumb_levers.py`)

**Method:**
- A straight line runs from the centroid of the printed origins to the centroid of the printed insertions. No via point is printed for the thenar muscles.
- FPL and APL use their printed via points across the CMC.
- Lever = d · ((P − c) × f), with:
  - d, c: the measured axis (direction and a point on it);
  - P: the muscle's point on the distal bone;
  - f: the unit line towards the proximal point.
- **Signs are fixed by kinematics**, not by the printed axis directions:
  - flexion moves the metacarpal head ulnarly;
  - abduction moves it palmarly;
  - pronation is the right-hand turn about the long axis pointing proximally. That is the model's `thumb_cmc_rotation`, and it is `kalshoven2024`'s +Y.
- **The frame, from the landmarks:** +x radial (radial styloid), +y proximal (the third metacarpal's head-to-base direction is +0.999 y), +z dorsal (the index hood lies at z +6.9 mm, FDP at −4.0).
- The first metacarpal measures 44.5 mm base to head. The CT's 44.4 (3.6) mm (R22c) matches.
- The CMC's functional axes are 85.1° apart. The flexion axis lies 31.9° from the long axis.

| Muscle | CMC flexion | CMC abduction | **Axial rotation** (pronation +) | Model's axial lever at the CMC zero (H2f) | `smutz1998` FE / AA (via `valerocuevas2003`) |
|---|---|---|---|---|---|
| OP | +3.3 | +6.5 | **+5.6** (pairs +4.2 to +6.5) | −7.21 | 12.9 / 4.8 |
| APB | +7.8 | +5.1 | **+6.6** (+4.7 to +8.6) | −5.91 | 3.93 / 16.5 |
| FPB superficial | +14.6 | +2.4 | **+11.1** | −7.24 (one FPB) | 13.5 / 10.5 |
| FPB deep | +7.8 | −0.1 | **+8.0** | | |
| AdP oblique | +7.9 | −4.7 | **+3.4** (+2.7 to +4.1) | +0.81 | 32.0 / −18.8 |
| AdP transverse | +16.0 | −9.5 | **+5.5** (+4.1 to +6.8) | | |
| FPL (at the CMC) | +2.1 | +5.0 | **+3.0** | −7.00 | 14.3 / 0.2 |
| APL | −17.2 | +5.7 | −0.6 | −12.24 | −7.17 / 10.5 |

All values in mm. "Pairs" is the spread over every printed origin–insertion pair.

**Reading:**
- **Signs.** On flexion and abduction, 14 of 14 signs agree with `smutz1998`'s actions. FPB deep's −0.1 mm of abduction is the one exception; it is essentially zero. So the frame and conventions are right, and the axial signs can be trusted to the same degree.
- **Opponents.** All seven thenar heads and FPL pronate. Four of the model's six levers have the opposite sign. This is what the anatomy texts say (H2f section 3.2) and what the model's construction cannot give.
- **Magnitudes.** The FE and AA magnitudes differ from `smutz1998` by up to a factor of 7 (FPL flexion 2.1 against 14.3 mm). That is to be expected from straight lines in one specimen, with no wrapping and with axes fitted to that specimen. **Keep `smutz1998` as T-M1's targets for FE and AA. Take the axial levers' signs and order of size from this geometry** (judgement).
- **Where the attachments lie.** In a frame on the first metacarpal (`out/r28a_thenar_attachments_mc1_frame.csv`), the origins are 25.5 (OP), 30.6 (APB), 31–37 (FPB), 33.8 (AdP oblique) and 44.1 mm (AdP transverse) ulnar of the base. They are within +11 to −14 mm of it along the axis. The OP inserts along the shaft, its centroid at 0.50 of the bone's length.
  - The model's `origin_mm` puts these origins 35–55 mm proximal **along the digit's line**, then routes them over the CMC's two pulleys. So their axial levers are by-products of the pulley offsets (H2f section 3.2).
  - The measured lines run almost square to the metacarpal and pull its palmar face ulnarly. That is pronation.
- **The posture is the cadaver's as digitised** (hand flat, judgement from the landmarks). H2f found the model's levers change with posture (OP 0 → −7 mm).
  - The data request below asks the authors for the thumb's digitised joint angles.
  - The model should compute levers from its own geometry once its origins are the measured ones. It should then report them beside these values, not test against them (n = 1).

**Hypothenar and index MCP (derived, n = 1; model values from `models/arm/spec.toml`):**

| Muscle | Lever | This round | Model | Model's basis |
|---|---|---|---|---|
| ADM | little MCP flexion / abduction | 5.70 / −7.46 | 2.0 / −6.77 | judged (a dorsal interosseus's values) |
| FDM | little MCP flexion / abduction | 7.52 / −3.61 | 7.0 / −1.0 | judged |
| First dorsal interosseous | index MCP abduction / flexion | 9.78 / 4.71 | 6.77 / 2.0 | an1983 at MCP 45° |
| Palmar interosseous to the index | adduction / flexion | −7.99 / 3.01 | −4.08 / 4.0 | an1983 |
| First lumbrical | radial / flexion | 7.28 / 4.90 | 3.84 / 7.0 | an1983 |
| Thumb MCP flexion: APB / FPB superficial / FPB deep / AdP oblique | | 0.62 / 6.60 / 9.18 / 7.36 | APB 0.7, FPB 5.3, AdP 4.9 | `valerocuevas2003` |

All values in mm. The index levers run from the printed via point over the knuckle to the insertion.

## 2. Index abduction and T-F2's sideways forces

**The model.** Abduction is 21.6 N at the PIP. The first dorsal interosseous is at its ceiling (139 N, in vivo size), on a lever of 6.77 mm (H2f).

**The lever:**
- `an1983`'s 6.77 mm is measured at MCP 45°, as `valerocuevas1998` lists it. Both abduction tests have the finger straight.
- `mirakhorlo2016data`'s straight line gives 9.78 mm. If the FDI alone limits (derived), that gives 21.6 × 9.78 / 6.77 = **31.2 N**: −0.59 SD against `sars2018` and −0.77 SD against `tracy2015`. Both would pass.
- `infantolino2010` (full; 8 embalmed hands, 5 M and 4 F, mean 67 y; excursion over 20° of abduction) measured **2.1 (0.5) mm**. That would give 6.7 N.
  - The CT index metacarpal head has a radius of 7.05 mm (R22c). A tendon passing radial of the head therefore sits at least about 7 mm from a dorso-palmar axis through the head's centre.
  - So 2.1 mm cannot be the lever of a tendon beside the joint **(judgement)**. It is recorded, not used.

**The measured strengths disagree** (computed here):

| Source | n, method | Index abduction |
|---|---|---|
| `sars2018` (full) | 51 adults, wedge over the PIP, thumb taped | men 43.0 (11.2), women 32.0 (6.6) N |
| `tracy2015` (full) | 27 young adults, orthosis, force at the PIP | 41.0 (12.7) N |
| `cho2026himdna` (full, CC BY; Table 2 re-read here) | 48 adults, 21 M / 27 F, 20–39 y; load cell against the PIP, hand strapped, forearm 60° pronated | men 23.4 (6.4), women 15.3 (3.8) N; hand-held dynamometer 24.5 / 16.1 N. Pooled **18.8 (6.5) N** |
| `pataky2007radioulnar` (helper) | 23 young adults, force at the fingertip, fingers extended | men's index radial moment 2.53 N·m = 33.5 N at the pad's 75.5 mm |
| `mcgee2020` (helper) | 607 adults, Rotterdam myometer | men 21–29 y 74.3 (18.4) N; lever and test style unread |

- Sars's men are 1.84 times Cho's, at the same PIP contact.
- The model's 21.6 N is +0.43 SD on Cho's pooled distribution; 31.2 N would be +1.91 SD there.
- **No model value lies within 1 SD of all three.** The protocols differ in fixation, forearm posture and whether the thumb is free. Which protocol is like for like with the model's isolated index is the owner's question (section 8).

**T-F2 medial (2.2 N against 22.9 (7.8)) and dorsal (4.1 against 7.5 (1.5)).** H2f found medial limited by the index's long extensors (ED and EI at their ceiling in the fully extended wrist). Dorsal asks the same extensors directly. Both point at the extensor side, section 5.

## 3. The 8.5 kg curl

The start fails with nine muscles at their ceiling. The largest shortfalls are at the little finger's DIP (−0.191 of +0.102 N·m) and the middle finger's PIP (−0.134 of +0.650). The little MCP is short by 0.097 N·m (H2f).

**Joints or muscles?**
- **Passive joint moments do not limit.** `qin2010passive` (helper; 10 adults, index) measured passive MCP torque of 0–1.6 N·cm with the wrist neutral and up to 3.5 N·cm with it extended 30°. That is two orders below active torque. `bindermarkey2017` notes that passive data exist only for the index. Passive moments matter for posture, not for strength.
- **The negative DIP and PIP shortfalls mean too much flexion** (judgement). The long flexors are recruited for the knuckles because the knuckles' own flexors are at their ceiling. The DIPs then cannot shed the surplus, because the pads carry less than the measured share (distal 33 % against `kong2005grip`'s 55 %; H2f).
- **The little finger's MCP flexors are thin in the model.**
  - FDM is 0.113 cm² (6.6 N), from one 87-year-old donor. That is 0.125 of the same donor's ADM.
  - ADM's MCP flexion lever is judged at 2.0 mm. `mirakhorlo2016data` gives 5.70 mm. At ADM's 53.1 N that adds up to **0.196 N·m**, twice the little MCP's shortfall (derived; only if ADM is not otherwise needed).
  - FDM's lever (7.5 against 7.0 mm) is about right.
- **Per-finger strength, measured.** `pataky2007radioulnar` (helper): the ring and little fingers' single-finger flexion forces are 57–64 % of the index's. `amis1987` (abstract): the distal phalanges carry significantly more of a cylinder grasp than the middle or proximal ones.
- **No open per-joint MCP, PIP or DIP flexion and extension torques per finger exist** (helper; Yu 2010, Li 2000/2001 and Shinohara 2003 are closed). The test that would settle "joint or muscle" directly is therefore a data request.

## 4. The pinches

**What H2f bounds.** With the axial rotation held, tip pinch is 17.1 N (1.7 kg, −1.88 SD). With the IP also held, it is 36.5 N (−0.96 SD). Correcting the axial levers can at most remove the rotation's limit. **The IP balance (FPL) and the CMC flexion balance bind next.**

**Measured inputs and targets for those:**
- **Thumb strength without the IP.** `li2003thumbmotor` (abstract; 8 adults, force at the IP in 16 directions): flexion 104.8 (14.2) N; extension 26.0, abduction 59.9 and adduction 48.4 N (computed from its percentages). Applied at the IP, it tests the CMC and MCP alone, which separates them from the IP. Abstract only, so it is a lead until the full text is read.
- **Pinch EMG** (`johanson2001thumbemg`, helper; 7 adults, fine wire, 9 muscles, maximal effort; bar charts read ±3 %). Key pinch with the IP extended, stable task:
  - AdP 73 %, first dorsal interosseous 59 %, FPB 55 %, FPL 44 %, APL 38 %, OP 32 %, EPL 14 %, APB 7 %, EPB 6 %;
  - opposition pinch: OP 52 %, APB 48 %, EPL 43 %.
  
  Patterns to report against, not targets (read off figures). `kerkhof2016thumbemg` (helper; 11 women): APL is about 95 % active in every task, and the wires cut force by 11–18 %.
- **Postures.**
  - `halilaj2014` (helper; 46 adults, CT at 80 % effort): key pinch CMC flexion +5.9 (7.6)°, internal rotation +5.4 (8.3)°.
  - `cooney1981` (full): tip pinch pronation 18.7 (9)°.
  - `goislard2023forcelength` (helper; 18 adults): index PIP 38.4 (8.9)° and DIP 41.6 (9.8)° in pulp pinch.
- **The axial-rotation moment capacity** has no open measurement. `bourbonnais1991` measured CMC torques (12 women; closed).
- **Raw data.** `diaz2026-bham` (30 adults, 18–91 y) has fine-wire EMG of FPL, EPL, EPB, APL, FPB, AdP, OP and the first dorsal interosseous, with 6-axis thumb-tip force and OpenSim joint angles, in lateral and tip pinch at 100 % and 50 % MVC. It is on Kaggle; its licence is not in DataCite and download needs a login. Data request.

## 5. The extensor mechanism's load sharing

The model splits each hood input in fixed shares. A floating-net input sends 74.2 % to the central slip (0.7779 / 1.048, computed). The long extensors' shares follow `lee2008-extensor`.

**Measured:**
- **`valerocuevas2007`** (full in the registry; figure read by the helper): two cadaver middle fingers in T-F2's posture, ED + DI2 + DI3 = 40 N, the interosseous-to-extensor ratio swept from 12:1 to 0:1.
  - The central-to-terminal tension ratio runs about 2.05 → 1.85 → 2.25, so the central slip takes 64.9–69.2 % (computed). The response is nonlinear.
  - The model's fixed 74 % and this are not like for like, because the inputs differ (judgement). But the measurement shows the share moves with the input mix.
- **`park2020pipextension`** (helper; CC BY; 9 cadaver middle fingers, men, 72.5 y): EDC contributes more to PIP extension than the intrinsics. The intrinsics' share falls with MCP flexion (not significant).
- **`lee2020fingeremg`** (helper; 10 adults, intramuscular EMG at 25 % force, 6 directions, 9 postures): EDC was the only muscle above 10 % in every direction (32.9 % dorsal, 38.1 % radial).
- **`lee2008-extensor`** (abstract as the helper read it): posture changed the effective moment arms in 7 of 20 conditions.
- `dogadov2025` (CC BY-NC-ND; model identified on Hurlbut & Adams 1995's strains): the feasible force set changes shape with posture and load.

**Reading (judgement).** The fixed shares are not what is measured. T-F2 medial and dorsal, and the curl's PIP and DIP surpluses, all ask the network to extend the IP joints under load. So the network is the likeliest common piece. The decisive like-for-like test is `valerocuevas2007`'s own sweep, rebuilt on the model's middle finger with its posture and input ratios.

## 6. Data sets that would let us measure the thumb ourselves

| Set | Licence | Content; subjects | Size | Status |
|---|---|---|---|---|
| `mirakhorlo2016data` (figshare 4434791) | CC BY 4.0 | Coordinate tables (above); 1 F 87 y | about 14 MB (Suppl2.docx, 154 kB, used) | **Read**; local copy in `local/research-data/r28a/` |
| `havelkova2020data` (Zenodo 4485931) | CC BY 4.0 | Attachment surfaces and line points, 25 complexes; 16 dissections, 1 MRI cadaver | about 5 MB | Read; bones and frames missing (data request) |
| `usc-handmri` (Wang, Matcuk, Barbič 2020) | CC BY 4.0 (page) | 4 living adults (M 28, F 48, M 45, F 26 y; heights and masses given) × 12 poses; 3 T PD CUBE, 0.5 mm isotropic, 16-bit PNG; no segmentations listed | **Not published**; each file redirects to a form. Likely over 200 MB in all (judgement) | **Owner's decision** (size, and the form asks for details) |
| `diaz2026-bham` (Kaggle 10.34740/kaggle/ds/7895310) | Article CC BY-NC-ND; data licence unread | 726-adult pinch and grip population; 30-adult EMG, kinematics and kinetics; 15 with shoulder-to-wrist MRI (forearm muscles only) | Unread (login) | Data request |
| Barbič group's segmented hand (Zheng 2022, `zheng2022hand`) | Unknown | 17 muscles, 10 tendons, 6 ligaments segmented from `usc-handmri` | — | Data request |
| PIANO / NIMBLE hand MRI (R22a) | No licence on the data | 35 subjects | — | Local only, if ever |

Andreassen 2026 (CT, CC BY) has the bones but no muscles. With `usc-handmri` the thenar origins and insertions could be measured in vivo on four hands, and the first metacarpal's axial turn across 12 poses. That is the route to an n > 1 default.

## 7. Ranked plan for the next hand build round

1. **Thenar paths from measured attachments** (the pinches).
   - Lay OP, APB, FPB (both heads) and AdP (both heads) from `mirakhorlo2016data`'s origins and insertions. Map them by landmarks (first metacarpal base and head, third metacarpal base) and scale them to the CT hand. They replace `origin_mm` (chosen).
   - Keep `smutz1998`'s FE and AA as T-M1's targets. If straight lines miss them, add via points rather than move the measured ends.
   - Report the axial levers beside this round's (signs positive for all seven heads and FPL). Do not test them (n = 1).
   - Re-run the pinches and print each thumb coordinate's balance. H2f's bound says tip can reach at most 1.7 kg from this alone.
2. **The thumb's IP and CMC-flexion balance** (the pinches). Diagnose FPL at the tip-pinch posture: its activation, force–length point and in vivo size against `holzbaur2007vol`'s FPL (17.1 cm³ against 9.35 cadaver). Add `li2003thumbmotor`'s envelope at the IP as a reported comparison until its full text is read. Compare the LP's muscle pattern with `johanson2001thumbemg` (reported).
3. **The little finger's MCP flexors** (the curl): ADM's MCP levers from `mirakhorlo2016data` (5.70 / −7.46 mm, derived, replacing the judged 2.0 / −6.77). Re-run the curl's start and print the shortfalls.
4. **Index intrinsics' levers as a variant** (abduction, T-F2): FDI 9.78, PI −7.99 and the lumbrical's 7.28 / 4.90 mm against an1983's MCP-45° values. Run both abduction tests and T-F2 on each. Only after the owner answers the norm conflict in section 8 should either become the default.
5. **A load-dependent extensor network** (T-F2 medial and dorsal, the curl's PIP and DIP). Replace the fixed shares with R22c's string network. Validate against `valerocuevas2007`'s ratio sweep and `lee2008-extensor`'s slip forces.
6. **Data.** Owner decisions on `usc-handmri` and BHaM; library requests below.

## 8. For the owner

**A real question.** The index abduction norms disagree by about 1.8× between protocols:
- `sars2018` and `tracy2015`, about 41 N;
- `cho2026himdna`, 18.8 (6.5) N, n 48.

No model can lie within 1 SD of all of them. Should `cho2026himdna` be added as a third abduction test, which would leave the three in conflict? Or should the tests be kept to the protocols whose fixation matches the model's isolated, strapped index, which would be Cho's and Tracy's? The tests are not loosened either way.

**Data requests** (added to `data-requests.md`; listed, not sent):
- Mirakhorlo/Veeger (TU Delft, VU): the thumb's and fingers' joint angles as digitised; confirmation of the FPB-deep second origin and the FDM origin/insertion swap.
- Havelková et al. (Plzeň): the bone surfaces and segment frames for `havelkova2020data`, and the frame of the 12 intrinsic-muscle files.
- BHaM (Nichols lab, Florida): the Kaggle data's licence and file list.
- USC (Barbič): data size; whether the segmented meshes of Zheng 2022 can be released. **Download is the owner's decision.**
- Library: `an1979`, Cooney & Chao 1977, `cooney1984opposition` (thumb tendon coordinates and rotation levers); Pearlman 2004 and Towles 2008 (thumb-tip force vectors per muscle); `bourbonnais1991` (CMC torques); `li2003thumbmotor`'s full text; `infantolino2014` (in vivo FDI force and lever); `jacobson1992` (hypothenar PCSA); Yu 2010, Li 2000, Li 2001 and Shinohara 2003 (per-joint finger strength).

## 9. Checks

- `python3 -I tools/research/r28a/mirakhorlo_tables.py …/Suppl2.docx`: 24 axes, 47 landmarks, 269 muscle points (sha256 checked).
- `python3 -I tools/research/r28a/r28a_thumb_levers.py`: the tables in section 1.2.
- `python3 -I tools/research/r28a/r28a_checks.py`: 70 of 70 match, 0 mismatches.
- `python3 tools/book/sources.py check`: 2,216 sources ok.
- No Rust, book, lab or proof file was touched, so the workspace tests, clippy, builder, book build and labcheck were not run (research round).
- Downloads sit in new directories under the main checkout's git-ignored `local/research-data/r28a/` (and `r28a-helper/`). Nothing was run inside them. Every reader used `python3 -I`, with the scripts outside.

## Sources

New in `reference/sources/hand-r28a.toml`:

| Id | Citation | Read | Used for |
|---|---|---|---|
| `mirakhorlo2016data` | Mirakhorlo et al. 2016, supplementary tables, figshare 10.6084/m9.figshare.4434791.v1 (CC BY 4.0) | full (Tables 3, 4, 7) | thenar, hypothenar and index levers (derived) |
| `havelkova2020data` | Havelková L, Zítka T, Fiala P, Rybarova M, Tupý R, Kalis V (2021). Data for: Geometrical parameters for musculoskeletal modeling of hand. Zenodo 10.5281/zenodo.4485931 (CC BY 4.0) | full (README, Tables 1, 5) | footprint sizes; data request |
| `usc-handmri` | Wang B, Matcuk G, Barbič J (2020). Hand MRI dataset, USC (CC BY 4.0) | registry (pages) | data set for the owner |
| `zheng2022hand` | Zheng M, Wang B, Huang J, Barbič J (2022). Simulation of hand anatomy using medical imaging. ACM TOG 41(6):273 | registry | segmentations (request) |
| `cho2026himdna` | Cho et al. (2026). Ann Biomed Eng, PMC13649930 (CC BY 4.0) | full (Table 2) | abduction norm conflict |
| `pataky2007radioulnar` | Pataky TC, Latash ML, Zatsiorsky VM (2007). Exp Brain Res 179:301 | helper | per-finger strength |
| `johanson2001thumbemg` | Johanson ME, Valero-Cuevas FJ, Hentz VR (2001). J Hand Surg 26A:698 | helper | pinch EMG patterns |
| `kerkhof2016thumbemg` | Kerkhof FD et al. (2016). J Electromyogr Kinesiol 30:131 | helper | EMG caveats |
| `goislard2023forcelength` | Goislard de Monsabert B et al. (2023). Ann Biomed Eng | helper | pinch index angles |
| `qin2010passive` | Qin J, Lee D, Li Z, Chen H, Dennerlein JT (2010). J Biomech 43:1358 | helper | passive moments ruled out |
| `park2020pipextension` | Park et al. (2020). Biomed Res Int, PMC7327553 (CC BY) | helper | extensor sharing |
| `lee2020fingeremg` | Lee et al. (2020). PMC7500380 | helper | EDC co-activation |
| `li2003thumbmotor` | Li ZM, Goitz RJ (2003). Technol Health Care 11:233 | abstract | thumb envelope at the IP |
| `karakostis2021` | Karakostis FA et al. (2021). Curr Biol 31:1317 (CC BY) | full (methods passages) | OP flexion lever, lead |
| `bourbonnais1991` | Bourbonnais D, Duval P (1991). Med Biol Eng Comput | registry | CMC torque (request) |
| `cooney1984opposition` | Cooney WP, Linscheid RL, An KN (1984). J Hand Surg Am 9:777 | not read | rotation levers (request) |
| `pearlman2004` | Pearlman JL, Roach SS, Valero-Cuevas FJ (2004). J Orthop Res 22:306 | registry | thumb-tip vectors (request) |
| `towles2008` | Towles JD, Hentz VR, Murray WM (2008). Clin Biomech 23:387 | registry | thumb-tip vectors (request) |
| `bindermarkey2017`, `dogadov2025` | proposed in R22c, registered only now | full (R22c) | passive data; network model |

**Registry ids used:** `mirakhorlo2016` (note extended: Tables S3, S4 and S7 now read), `smutz1998`, `valerocuevas2003`, `valerocuevas1998`, `an1983`, `an1979`, `kalshoven2024`, `crisco2015`, `cooney1981`, `halilaj2014`, `sars2018`, `tracy2015`, `infantolino2010`, `infantolino2014`, `mcgee2020`, `kong2005grip`, `amis1987`, `valerocuevas2007`, `lee2008-extensor`, `diaz2026-bham`, `holzbaur2007vol`, `jacobson1992`, `williamshatala2016`, `wu2009thumb`, `wohlman2013`, `mcfarland2023`.
