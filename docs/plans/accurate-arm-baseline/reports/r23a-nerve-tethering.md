# R23a: what holds a nerve in its bed

Research round R23a, collected on 2026-11-27 by one agent and one delegated literature helper (sections 4 and 5). Source: `reports/nerves-round1.md`, whose nerves are frictionless sliding lines, so their strain is the same all along the line. It fails three of nine measured comparisons:

- the median strain change over the elbow: 2.21 % against 1.0–1.1 %;
- the ulnar cubital-segment strain: 2.05 % against `mihata2025`'s 9.3 ± 2.6 %;
- the ulnar excursion 3 cm above the epicondyle: 11.3 mm against `novak2012`'s 7 ± 3 (and 8.1 mm at 14 cm against 2 ± 2, in the same test).

It also builds on `reports/r18a-nerves.md` (R18a) and R18g section 2.4 (the carpal tunnel's subsynovial tissue).

No code, spec, registry, book, plan or ledger file was changed, and no cargo was run. Every "computed here" number comes from one of two scripts in `tools/research/r23a/` (`python3 -I`, standard library; see its README):

- `r23a_arithmetic.py`: 41 of 41 values match.
- `r23a_nerve_bed.py`: 60 of 60 values match. It uses `nerve_bed.py`, the one-dimensional model of section 3.

**Labels**, as in R18a:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the abstract was read. Its numbers are leads.
- `secondary`: the value is quoted in another paper that was read.
- **Derived**: from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no single source states.

## Summary

1. **One failing target was read wrongly.**
   - `dilley2003`'s 1.0–1.1 % is not a strain over the elbow. The abstract gives the **forearm** strain added by 40° of wrist extension (1.1 %, SEM 0.2) and by 80° of shoulder abduction (1.0 %, SEM 0.2). For elbow extension it gives only an excursion (10.4 mm). Abstract read through QxMD.
   - `julius2004` (full) describes the group's method. Strain is the slope of nerve movement against distance along the arm, between ultrasound sites in the forearm.
   - So the round 1 test compares the whole line's strain for elbow motion with a forearm strain for wrist motion: unlike conditions.
   - **Like-for-like replacement:** compute the model's forearm strain the same way (the difference in excursion between two forearm stations over their distance) for 40° of wrist extension.
     - Frictionless line: **1.02 %**. Proposed living bed: **1.09 %**. Measured: 1.1 % (SEM 0.2). Both pass (computed here).
2. **Measured bed resistance exists. It is animal or embalmed, and it is tens of newtons per metre.** Here *f* is the resistance per unit length, the force needed to slide a metre of nerve through its bed.
   - Rat sciatic, uninjured, pulled along its course: **38.1 ± 6.2 N/m** (`smit2004`, full, n 14).
   - Human median, embalmed: from `kleinrensink1995` (full, 10 arms), tension falls along the forearm by **16.5 and 21.0 N/m**, for elbow extension and wrist extension respectively. Along the upper arm it hardly changes (1.2 and 2.8 N/m, not significant).
   - The carpal tunnel's subsynovial tissue (SSCT, R18g's derived law) spread round the flattened median nerve: **33 N/m** (22–78).
   - All three are computed here.
   - No shear stiffness of the human paraneurium, no friction coefficient, and no force–displacement curve of a living nerve in its bed was found.
3. **Strain concentrates because of the bed, because of the nerve's own compliance at joints, and because of where the bed changes length.**
   - **Bed:** cutting the native paraneurium in rats removes a twofold regional strain difference (`foran2018`, full manuscript). The **paraneurium** is the loose tissue around a nerve that lets it glide; it is also called the mesoneurium.
   - **Nerve compliance:** rat nerves are half as stiff where they cross a joint and strain twice as much there, in situ and also once excised (`phillips2004`, full in the Smit thesis).
   - With R18a's exponential toe, though, a compliant segment does not concentrate strain *changes*. Δε = Δln T / B, whatever A is (derived). The **toe** is the soft first part of the stress–strain curve; T is the tension, and A and B are the toe's constants.
4. **Proposed model (derived): an elastic-plastic bed along the whole line**, with
   - a limit *f* per unit length,
   - a slip δ = 5 mm to reach that limit (R18g's SSCT, by analogy),
   - and two measured conditions:
     - **Living (the default): f = 0.05 N/m.** Fitted to `tomazin2026`'s mean (0.055) and to `dilley2003`'s mean (0.057). The living window is 0–0.28 N/m.
     - **Cadaver: f = 18.7 N/m**, the mean of Kleinrensink's two human gradients. It lies inside the window fitted to the three cadaver targets (from 11.2 N/m).
   - With these values, all nine tests pass:
     - `mihata2025`: **7.29 %** (band 6.7–11.9);
     - `novak2012`: **7.22 mm** at 3 cm and **1.19 mm** at 14 cm;
     - the six that passed still pass: the median excursions are 3.82 and 5.18 mm, and the largest moment is 0.13 % (living) and 1.04 % (cadaver) of the gravity moment.
   - **Why two conditions:** the composite law's in situ tension is only 0.15 N (median). Any resistance above 0.43 N/m stops the living median sliding the measured 3.8 mm (computed here). The cadaver strain profiles need at least 11 N/m. One value cannot fit both, which matches R18a's finding that cadaver and living strains differ three- to fivefold.
5. **Radial division.**
   - Both series measure the real SRN/PIN fork (both read in full): Qawasmi by caliper in fresh, extended arms from the radiocapitellar joint; Theeuwes on radiographs of soft-embalmed arms from a line through the medial epicondyle, posture not stated.
   - Each has reporting errors:
     - Qawasmi's SD, "95 % CI" and range are mutually impossible.
     - Theeuwes' lateral-view summary does not match its own table: 3.37 cm by the table, 4.16 cm printed.
   - A third full read (`caetano2020rb`, 30 embalmed arms, 12 mm above the intercondylar line) lies between them.
   - **Recommendation:** the subject-weighted mean of the three full reads on the model's forearm axis, **13.2 mm proximal to the flexion axis** (pooled SD 17.7 mm). Round 1 had 8.6 mm with two series. Inverse-variance weighting is rejected because it would be set by Qawasmi's impossible SD.
6. **Tunnel pressures** (section 5, for when the tunnels get walls):
   - **Carpal tunnel, healthy:** 2.5 mmHg at neutral, about 30 mmHg at 90° flexion or extension (`gelberman1981`). The lowest is 8 ± 4 at 2° extension (`weiss1995`). Fingertip load adds about 5 mmHg per newton (`rempel1997`).
   - **Cubital tunnel, on the nerve under the FCU arcade in patients:** 9 mmHg extended, 63 mmHg at 120° (`werner1985`, full).
   - Thresholds: 30 mmHg (paraesthesia) and 40–50 mmHg (block).

**Questions for the owner.**

1. Should the nerve model carry a **cadaver condition** (bed f = 18.7 N/m), used only for the cadaver comparisons, so that they are like for like? The other way is to keep one living model and mark `mihata2025` and `novak2012` as cadaver references printed without an assertion. The first keeps the tests asserting. The second keeps the model to one bed.
2. Replace the median elbow target with the `dilley2003` wrist-extension forearm strain (section 3.5)? The band would be ±SEM until the full text gives n. That is stricter than ±SD, so nothing is loosened.

## 1. Measured gliding resistance and tethering

### 1.1 Forces and resistances

| Source | Tissue, subjects | Method | Numbers | Per unit length (computed here) | Depth |
|---|---|---|---|---|---|
| `smit2004` (Smit X, van Neck JW, Afoke A, Hovius SER 2004, J Neurosurg 101:648; chapter 6 of Smit 2006 thesis) | rat sciatic, female Wistar, about 200 g; uninjured contralateral nerves of the 14 crush-group rats | 10 mm segment left attached, nerve dissected free above and below, clamped and pulled along its course over a pulley at 29 mm/min; peak force | 38.83 ± 1.69 g (SEM) native; 122.56 ± 15.47 g after neurolysis (6 weeks); 230 (crush), 297 (transection) | **38.1 N/m (SD 6.2)** native; 120 N/m after neurolysis | full (thesis, EUR repository) |
| `miyatake2026` (J Orthop Surg Res 21:329, PMC13270854, CC BY-NC-ND) | rat sciatic, n 7 contralateral controls; sex and weight not given | nerve pulled **perpendicular** to its bed with a gauge | 0.91 ± 0.11 N control; 3.10 ± 0.18 N at 6 weeks of adhesion | none (a peel; attached length not given) | full (numbers only) |
| `kleinrensink1995` | human median, 5 bodies (10 arms), embalmed 48–60 h post mortem and stored 3 months | buckle transducers at Ax (2 cm below the cords' junction), PP (2 cm above the pronator passage), Wr (2 cm above the radial styloid); 22 positions | change in tension (N) for elbow 90° → extension: Ax 8.73, PP 8.44, Wr 4.81. For hand neutral → 70° dorsiflexion: 3.04 / 3.72 / 8.34. Shoulder position changes Ax, not Wr. A tight band at the pronator changed nothing significantly | forearm (PP–Wr, 220.2 mm along the model's median): **16.5** and **21.0 N/m** (mean 18.7). Upper arm (Ax–PP, 245.5 mm): 1.2 and 2.8 N/m. Of the elbow's change 57 % reaches the wrist; of the wrist's 36 % reaches the axilla | full |
| `miller2025ulnar` | human ulnar, cadaver forearm; n not in the abstract | percutaneous markers, fluoroscopy; elbow and wrist ranges in a jig | in situ "constraint tension" 0.54–4.28 N, differing between constraint sites (p 0.020 with elbow angle); strain consistent across four sites | — | abstract |
| SSCT, carpal tunnel (R18g 2.4 from `filius2017`, `yoshii2008`) | human, 8 hands (74 y) and 10 fresh-frozen (78 y) | FDS3 pulled through intact or cut SSCT | τ_max 3 kPa (2–7), k_t 6 × 10⁵ Pa/m (derived in R18g). With 40 mm of FDS pull the median nerve moved 8.3 / 9.3 / 5.8 mm at 60° extension, neutral and 60° flexion (`yoshii2008`), so the tunnel couples it to the tendons | round the median (8.3 mm², width/thickness 2.0, perimeter 11.1 mm): **33 N/m** (22–78); stiffness 6.7 N/m per mm of slip; slip to the limit **δ = 5.0 mm**. The FDS3 analogue: 0.78 N over 25 mm = 31 N/m | full (via R18g) |

**Reading (judgement).**
- Three independent measures land at 16–38 N/m: a rat nerve pulled out of its bed, the tension gradient along an embalmed human forearm, and the SSCT law spread over a nerve's perimeter.
- Kleinrensink's gradient is a lower bound on the bed's limit, because the nerve may not have slid along the whole segment.
- Kleinrensink's pattern is the clearest human evidence of **where** the resistance lies:
  - along the upper arm the tension hardly changes, where the median runs in the neurovascular sheath and gives off no branches;
  - along the forearm it falls by 3.6–4.6 N, where the median gives its muscular branches and passes the pronator and the FDS arch.
- The tensions there (8 N) are far beyond the composite law's toe (0.15 N in situ; section 3). Embalmed tissue is stiffer.

### 1.2 The paraneurium (mesoneurium)

- **Role, measured in rats** (`foran2018`, Foran IM, Hussey V, Patel RA, Sung J, Shah SB 2018, J Hand Surg Eur 43(3):316–323; full author manuscript, eScholarship):
  - 12 male Lewis rats, 10 weeks old, sciatic nerve with 5 ink marks about 4 mm apart, imaged from knee 90° and ankle plantarflexed to knee 0° and ankle dorsiflexed.
  - **Native:** strain distal-femoral 23.91 % (SEM 5.4) against mid-femoral 12.41 % (SEM 4.07), p < 0.001.
  - **After cutting the paraneurium:** no regional difference, and the average strain is unchanged (17.6 → 18.5 %).
  - Adhesions re-formed the same gradient within 6 weeks.
  - So the bed sets **where** the strain goes, not how much there is on average.
- **Smith 1966** (via `foran2018`): a nerve in situ stretches more than an isolated one, "mainly the mesoneurium".
- **Millesi** (`millesi1990`, `millesi1995`, abstracts): the gliding apparatus, and a fibrotic paraneurium compressing "like a stocking that is too tight". Qualitative.
- **Core and sheath:** `georgeu2005` (abstract) describes a shear plane between core and sheath inside the rat nerve. No value usable here.
- **Living, by ultrasound:** `tomazin2026` (full) measured the median nerve's shear strain against the tissue around it at the wrist. Elbow motion gave the largest excursion (3.8 ± 1.2 mm; 3.6 relative to deep tissue) with the lowest normalised shear strain. The shear strain is normalised by the relative displacement, so no force follows from it.
- **Not found:** paraneurium thickness, shear modulus or friction coefficient in human tissue.

### 1.3 Branches as tethers

| Source | Subjects | Finding | Depth |
|---|---|---|---|
| `lee2023fcu` (Lee WS et al. 2023, J Korean Neurosurg Soc, PMC9837487, CC BY-NC) | 21 transpositions for cubital tunnel syndrome, intraoperative, stimulation-confirmed | 1.8 (0–3) ulnar branches round the elbow. Medial-head FCU branch 16.3 ± 8.6 mm (0–35) distal to the ME, lateral-head 19.5 ± 9.5 mm | abstract |
| `felder2019` (Felder JM, Mackinnon SE, Patterson MM 2019, Hand, PMC6900688) | 10 cadavers | FCU branches are one of 7 structures that stop a straight-line transposition; they had to be freed for up to 6 cm | abstract |
| `bekler2009` (Clin Orthop Relat Res, PMC2600974) | 18 limbs | ulnar branches to the medial head of triceps above the epicondyles in 17 of 18 | abstract |
| `mahan2015` | 7 fresh arms | suturing the ulnar nerve to the cubital retinaculum stopped its sliding and raised the distal segment's strain by more than 50 % | abstract |
| `vinitpairot2019` | 30 fresh-frozen elbows | restricted gliding raises strain, by 69 % in a phone-use posture | abstract |
| `foran2016` | patients with cubital tunnel syndrome, intraoperative | circumferential decompression or transposition gave about 68 % higher strain than simple decompression in extension; the reverse in flexion | abstract |

**No force–displacement or stiffness of a branch as a tether was found.** Branch tethers can be placed (the levels above) but not given a stiffness from data. Kleinrensink's upper-arm/forearm pattern is consistent with the branches carrying the forearm's resistance (judgement).

## 2. Measured regional strain and excursion profiles

### 2.1 Ulnar nerve at the elbow

| Source | Subjects | Motion | Profile | Depth |
|---|---|---|---|---|
| `mihata2025` | 7 fresh-frozen (2 F / 5 M, 66 y) | extension → 90°, shoulder 60° | Struthers → cubital tunnel entry, six 1 cm segments: +9.3 % on average (SEM 1.0), **distal segment 14.1 %** | full |
| `nagashima2021` (Nagashima M, Omokawa S et al. 2021, Appl Sci 11:6487, CC BY) | 4 fresh-frozen limbs; displacement sensor at 8 points 20 mm apart | elbow flexion 0 → 120° | excursion largest **2 cm above the ME (10.5 mm)**; small and not different between points distal to the ME. Strain 2–4 cm above: 15 % (0–60°) against 3 % (60–120°); 6–8 cm above: 5 % against 9 % | abstract (full text refused by the publisher's server) |
| `nagashima2022` | 6 fresh-frozen, 77 y | 0 → 125°, ULNT3 | +13.2 % at a 15 mm gauge 2 cm above the ME | full (R18a) |
| `novak2012` | 11 fresh | extension → full flexion | 0 at the ME / 7 ± 3 mm at 3 cm / 2 ± 2 mm at 14 cm | abstract (R18a) |
| `toby1998` | 20 unembalmed | to full flexion | 0–14 %, peak behind the ME | abstract |
| `mahan2015` | 7 fresh | flexion with wrist extension | articular segment 28 ± 1 %, 11.6 ± 1.8 mm distal translation | abstract |
| `wright2001` | 10 arms | 10 → 90° | 5.1 mm at the elbow, ≥ 15 % | abstract |
| `dilley2007` (and the group's 2005 abstract, secondary in a search) | living | 90° elbow flexion | 0.7 ± 0.2 mm in the forearm (n 4), 0.2 ± 0.1 mm in the upper arm (n 1): "remarkably little"; the nerve straightens instead | abstract |

### 2.2 Median nerve

| Source | Subjects | Motion | Profile | Depth |
|---|---|---|---|---|
| `wright1996` | 10 arms of 5 fresh-frozen | elbow; wrist; shoulder; fingers | at the elbow: 12.3 ± 4.2 mm in flexion, 0 in the resting position; at the wrist 9.2 ± 1.38 (extension) + 10.4 ± 1.50 (flexion). Strain at the elbow 13.3 % (shoulder), 14.8 % (wrist), 10.3 % (fingers); not measurable with elbow motion (wrinkling) | abstract (now with SDs) |
| `kleinrensink1995` | 10 embalmed arms | as 1.1 | the tension change falls away from the moving joint along the forearm, not along the upper arm | full |
| `dilley2003` | living, healthy; n not in the abstract | wrist 40° extension; shoulder 80° abduction; neck 35° side flexion; elbow extension | **forearm strain** +1.1 (SEM 0.2), +1.0 (0.2), +0.1 (0.1) %; elbow extension: excursion up to 10.4 mm, no strain given; total 2.5–3.0 % estimated for the full ULNT position | abstract (QxMD) |
| `julius2004` | 14 healthy | shoulder protraction | strain = slope of excursion against distance along the arm; +0.7 % | full (method) |
| `tomazin2026` | 20 healthy (13 F, 31.9 y) | elbow 90° → 0° | 3.8 ± 1.2 mm at the wrist | full |
| `wilgis1986` (Hand Clin 2:761) | cadaver; n not seen | full elbow and wrist motion | elbow motion 7.3 mm (median) and 9.8 mm (ulnar); just above the wrist 14.5 and 13.8 mm | secondary (review quoting it) |

### 2.3 What produces the concentration

1. **The bed's resistance.**
   - Cutting the native paraneurium removes the regional difference (`foran2018`).
   - Tension measured at three sites decays away from the moving joint (`kleinrensink1995`).
   - Tethering moves the high strain (`mahan2015`, `vinitpairot2019`).
   - The ulnar excursions fall off over centimetres above the ME (`nagashima2021`, `novak2012`). A frictionless line cannot do that: its excursion falls linearly to its root, about 80 cm away.
2. **The nerve's own compliance at joints.**
   - `phillips2004` (Phillips JB, Smit X, De Zoysa N, Afoke A, Brown RA 2004; full in the Smit thesis): male Wistar rats, 200–250 g.
     - Median nerve: the joint region strained more than twice as much as the non-joint region 2 mm distal, in situ (n 5) and also once excised (n 6). So the difference is intrinsic to the nerve.
     - Sciatic nerve: 5–10 times more strain over the hip than either side.
     - Joint : non-joint stiffness 0.5 ± 0.07 (median, n 6) and 0.8 ± 0.02 (sciatic, n 5). No histological cause was found.
   - **But with R18a's exponential toe** (σ = A(e^(Bε) − 1)), a segment with half the stiffness (half of A) carries the same tension at a strain larger by ln 2 / B = 2.2 %, and the same strain **change** for a given change of tension (Δε = Δln T / B). So a compliant joint segment shifts the in situ strain, not the change (derived).
   - Above the toe (ε > 0.18) a half-stiff segment doubles the strain change. Adding the compliance needs B, not A, to vary along the nerve; the data cannot set that.
3. **Where the bed changes length.**
   - The bed lengthens over the joint, by the nerve's distance from the axis times the turn. That distance is uncertain for the ulnar nerve:
     - round 1 uses 9.74 mm (the posterior offset square to the axis);
     - R18a's annotation lever was 13.3 mm;
     - the retinaculum lengthens by 45 % (`schuind1995`).
   - The concentration grows with this distance (section 3.4).
4. **Slack in the living (R18a 4.4).**
   - The living ulnar nerve barely slides with flexion and straightens instead (`dilley2007`).
   - The living median slides almost as a frictionless line would (`tomazin2026`, section 3).
   - The model has no waviness, so it cannot reproduce the living ulnar nerve (section 3.6).

## 3. Proposed model and the calculation

### 3.1 The model (`nerve_bed.py`)

- **The line.** One dimension along the nerve's reference arc s, from the root tie (s = 0) to the fingertip tie, through round 1's stations (read from `nerves.json`).
- **The law.** R18a's composite (A = 1.583 kPa, B = 31.67, σ(0.18) = 0.47 MPa; in situ strain 0.08 in the reference pose).
- **Where the bed lengthens.** When a joint turns, the bed lengthens by radius × turn (round 1's held cylinders), spread evenly over the span between the stations either side (judgement):
  - median at the elbow: 64.7 mm between "medial to biceps, above the elbow" and the pronator heads, radius 11.0 mm;
  - ulnar at the elbow: 31.9 mm between the cubital tunnel and the FCU heads, radius 9.74 mm;
  - median at the wrist: the carpal tunnel, radius 12.36 mm.
- **The bed's shear.** Per unit length of nerve:
  - elastic at f/δ up to the limit f, then sliding at f;
  - the slip is remembered, and the solution follows the path from the reference pose (elbow 11.9°) to the test's start and then its end.
- **f = 0 is round 1.** The script reproduces its Rust results:

| Quantity, frictionless | 1-D (computed here) | Round 1 (Rust) |
|---|---|---|
| median distal-forearm excursion, 90° → 0° | 4.00 mm | 3.99 |
| median upper-arm excursion | 5.56 | 5.55 |
| median strain change | 2.21 % | 2.21 |
| ulnar Struthers → tunnel strain change, 0° → 90° | 2.07 % | 2.05 (with the shoulder at 60°) |
| ulnar excursion 0° → 140°, at the tunnel / 3 cm / 14 cm | 12.31 / 11.42 / 8.14 | 12.2 / 11.3 / 8.1 |

### 3.2 What the toe law implies

- In the reference pose the median carries **0.15 N** (σ(0.08) × 8.3 mm²) and the ulnar 0.11 N, with a tangent modulus of 0.63 MPa (computed here).
- A bed resisting at f over a length ℓ holds back f·ℓ. Over a 0.2 m forearm, 1 N/m already exceeds the whole in situ tension.
- So with this law **a living nerve can slide centimetres only if f is below about 0.4 N/m**:
  - at f = 0.43 N/m the median's distal-forearm excursion falls to 2.6 mm, the lower edge of `tomazin2026` (computed here);
  - at f = 5 N/m it is 0.25 mm and the elbow span strains by 18.6 % (exploratory run).
- The cadaver profiles need the opposite (section 3.4).
- This scaling holds for this law: f_living scales with the in situ tension. A toe three times stiffer would allow about three times the resistance (judgement).

### 3.3 Living condition (the default): f = 0.05 N/m, δ = 5 mm (derived)

- **Fit.** The f that gives `tomazin2026`'s mean 3.8 mm is 0.055 N/m. The f that gives `dilley2003`'s mean forearm strain of 1.1 % for wrist extension is 0.057 N/m. Two independent living measurements agree; 0.05 is taken.
- **Window.** f stays inside Tomazin's band below 0.43 N/m, and inside Dilley's ±SEM below 0.28 N/m.
- **No measurement of a living bed exists.** The value is derived from the excursions and labelled so.

| Test (round 1) | Measured | Living model (computed here) | Result |
|---|---|---|---|
| median excursion, distal forearm, 90° → 0° (`tomazin2026`) | 3.8 ± 1.2 mm | 3.82 | pass |
| median excursion, upper arm (`dilley2003`) | ≤ 10.4 mm | 5.18 | pass |
| in situ strain in the reference pose | 0.08 | 0.08 (no shear in the reference pose) | pass |
| landmarks | — | unchanged | pass |
| committed motions, moment ≤ 3 % of gravity's | — | largest 0.13 % (median 0.17 N) | pass |
| reported comparisons (printed only) | — | — | pass |
| **replacement:** median forearm strain, wrist 0 → 40° extension (`dilley2003`) | 1.1 (SEM 0.2) % | **1.09** (frictionless 1.02) | pass |
| median whole-line strain change, 90° → 0° | (no measurement) | 2.21 | printed only |

- **Posture caveat.** Dilley's posture for the 40° test is not in the abstract (its conclusion assumes the shoulder abducted 90° and the elbow straight). The model's wrist test is run at the reference elbow (11.9°).
- **Living ulnar.** Under the living bed it still slides as in round 1 (11.3 mm at 3 cm, 0° → 140°). That disagrees with `dilley2007`'s abstract (under 1 mm), whose cause is straightening (section 2.3, item 4), not friction.

### 3.4 Cadaver condition: f = 18.7 N/m, δ = 5 mm

- **The value.** f is the mean of Kleinrensink's two human forearm gradients (embalmed, measured). It is the only human value, and it lies between the SSCT analogue (33) and the rat pull-out (38) below it.
- **The fitted window.** The `mihata2025` strain enters its band from **f = 11.2 N/m** (computed here). Upward, `novak2012`'s 3 cm excursion was still in band at 60 N/m (5.92 mm, exploratory run, not in the script).

| Test | Measured (cadaver) | Cadaver model (computed here) | Result |
|---|---|---|---|
| ulnar Struthers → tunnel strain change, 0° → 90° (`mihata2025`) | 9.3 ± 2.6 % | **7.29** | pass |
| ulnar excursion 3 cm above the tunnel, 0° → 140° (`novak2012`) | 7 ± 3 mm | **7.22** | pass |
| ulnar excursion 14 cm above (same test) | 2 ± 2 mm | **1.19** | pass |
| largest ulnar tension at 140°; its moment | — | 2.45 N; 1.04 % of the gravity moment | under R18a's 3 % |

**Reported without a band, in the cadaver condition (computed here):**

| Comparison | Measured | Model | Reading |
|---|---|---|---|
| ulnar at the tunnel, 10° → 90° (`wright2001`) | 5.1 mm | 5.58 | agrees (frictionless 7.0) |
| ulnar 2 cm above, 0° → 120° (`nagashima2021`) | 10.5 mm | 6.58 | low |
| ulnar 15 mm gauge 2 cm above, 0° → 125° (`nagashima2022`) | +13.2 % | +9.24 | low |
| median at the elbow, 0° → 140° (`wright1996`) | 12.3 mm in flexion | −1.87 | **conflict**: in flexion the median's bed shortens, and a held, tension-only line goes slack locally instead of sliding. Wright dissected the nerve to mark it; how much of the bed survived is not in the abstract |
| median tension change at PP / Wr, 90° → 0° (`kleinrensink1995`) | 8.44 / 4.81 N | 0.28 / 0.00 N | the toe law carries a tenth of the embalmed tension, so the change dies out within centimetres. The gradient, not the magnitude, is what was taken |

**Sensitivity (computed here):**

- **δ = 1 mm:** mihata 8.12 %, novak 6.81 / 0.30 mm. **δ = 10 mm:** 6.48 % (just below the band's 6.7), 7.74 / 2.02 mm. δ is analogical (R18g's SSCT), and the mihata strain leaves its band somewhere between δ = 5 and 10 mm.
- **Where the bed acts.** With the bed only distal of the arcade of Struthers, mihata gives 5.54 % (fail) and the 14 cm excursion 8.20 mm (fail). The resistance must act along the upper arm too. For the ulnar nerve that is consistent with its septum and collateral vessels. It contrasts with the embalmed median's free upper arm, so a regional f is a later refinement (judgement).
- **The ulnar nerve's distance from the axis.** With 13.3 mm (R18a's annotation lever) instead of 9.74: mihata 9.03 %, `nagashima2021` 9.66 mm, novak 10.80 mm at 3 cm (just out of band) and 2.74 mm at 14 cm. The geometry matters about as much as the bed.

### 3.5 The nine tests under the proposal

| Round 1 test | Now | Proposal |
|---|---|---|
| in situ strain; landmarks; median distal-forearm and upper-arm excursions; committed motions; reported comparisons | pass | living condition: pass (3.3) |
| median strain change over the elbow, 1.0–1.1 % | fail (unlike conditions) | **replace** with the forearm strain for 40° wrist extension, 1.1 % ± 0.2 (SEM band until n is known): 1.09, pass |
| ulnar cubital segment, `mihata2025` | fail | cadaver condition: 7.29 %, pass |
| ulnar excursion at 3 and 14 cm, `novak2012` | fail | cadaver condition: 7.22 and 1.19 mm, pass |

### 3.6 Discrete tethers, and what to build

- **Discrete tethers at branch points** have no measured stiffness. Round 1's limit (tied at Struthers and the FCU heads) gives about 20 %, beyond every measurement. A distributed bed reaches the cadaver profiles with a value inside the measured 16–38 N/m, so it is the proposal (judgement). Tethers can be added at the measured branch levels (1.3) when a branch's force–displacement is measured.
- **For the implementing round:**
  - an optional bed on `NerveSet`, with f per unit length (per region, uniform for now), δ, and a condition (living by default, cadaver for the cadaver tests);
  - an incremental solve along each motion, because the bed has memory;
  - the excursion as now (material at the station in the reference pose);
  - still one-way coupled: the largest moment is 1.04 % even in the cadaver condition.
- **Limits:**
  - the 1-D reduction puts each bed change on a span (judged);
  - the shoulder's effect is not in the 1-D script (the Rust line carries it: 2.05 against 2.07 %);
  - no waviness, so the living ulnar nerve is not reproduced;
  - the cadaver bed is embalmed and fresh-frozen tissue mixed; nothing measured separates them.

## 4. The radial nerve's division level

### 4.1 What the two series measured

| | `qawasmi2025pin` | `theeuwes2017` |
|---|---|---|
| Specimens | 29 fresh-frozen limbs, 17 M / 12 F, 59–78 y (68.5) | 20 arms of 10 donors embalmed with AnubiFiX (a soft fixation keeping joints mobile), 57–89 y (72). The text says 6 F / 4 M; the per-arm table says 5 M / 5 F |
| Event | the visible SRN/PIN fork | "the bifurcation of the radial nerve in the superficial and deep branch", clipped beside the nerve |
| Landmark and axis | caliper, "vertical distance" to the midpoint of the radiocapitellar joint (RCJ), in an opened anterior field | AP radiograph: to the line perpendicular to the humeral shaft through the medial epicondyle; calibration bar, ImageJ |
| Posture | elbow fully extended, forearm fully supinated | **not reported**; dissected supine |
| Result | 5 ± 3 mm proximal to the RCJ | 2.09 ± 1.43 cm proximal (re-computed from the table: mean 2.09, SD 1.43, median 2.32, range −0.42 to 4.87 cm) |
| Reporting problems | the "95 % CI 2–8" is ±1 SD (the true CI would be about 3.9–6.1 mm); a range of "0–30" mm cannot go with an SD of 3; the discussion prints 3.2 | lateral-view summary 4.16 ± 1.94 cm, but the table gives **3.37 ± 1.94** (computed here). Lateral minus AP for the same clip: 2.26 cm in the first five donors, 0.29 cm in the last five, which suggests the procedure changed between batches |
| Depth | full | full |

**Why the methods differ by about 2–3 cm (judgement, from the helper's reads):**

1. **Landmark.** The RCJ lies about 12 mm distal to the flexion axis. The epicondyles lie near or above it: in the atlas, on the forearm axis, the ME is 9.9 mm and the inter-epicondylar line 8.8 mm proximal to the axis (computed here).
2. **Axis.** A caliper "vertical" distance in an opened field is not the same as a projection on the shaft.
3. **Posture.** The nerve lies in front of the axis, so flexion shortens its bed and slides it against bone. Theeuwes does not state the posture.
4. **Definition of the fork.** The fascicle groups run in a common sheath above the visible fork. The more epineurium is split, or the more brachioradialis is retracted, the higher the fork appears. No source quantifies this.
5. **Fixation.** Formalin shrinks and stiffens; AnubiFiX less so; fresh least.
6. **True spread.** Left–right differences within a person have a median of 18 mm (`benham2012`, abstract) and reach 30 mm in Theeuwes' table.
7. **Not radiographic magnification.** Under about 1 mm at 2 cm.

### 4.2 Other series

| Source | n, tissue | Landmark, posture | Division | On the model's axis (distal +) | Depth |
|---|---|---|---|---|---|
| `qawasmi2025pin` | 29 fresh | RCJ; extension | 5 ± 3 mm proximal | **+6.7** | full |
| `theeuwes2017` | 20 soft-embalmed | ME perpendicular; posture not stated | 20.9 ± 14.3 mm proximal | **−30.8** | full |
| `caetano2020rb` (Caetano EB et al. 2020, Rev Bras Ortop 55:764, PMC7748920, CC BY-NC-ND) | 30 limbs of 15 males, glycerin–formaldehyde | intercondylar line; extension, pronation; caliper | 12 mm (0–23) proximal, never distal | **−20.8** | full |
| `prasartritha1993` | 60 fresh | "elbow joint line" (ambiguous) | 13 mm proximal | −1.3 (if the RCJ) or −21.8 (if the epicondyles) | abstract |
| `cox2010` | ? | RCJ | 10 mm proximal | +1.7 | secondary (Qawasmi) |
| `abrams1992` | 20 fresh | lateral epicondyle | at it in 8/20, within 21 mm in all | — (no mean) | abstract |
| `nair2020` | 14 formalin cadavers (28 limbs; J Taibah Univ Med Sci 15:358, PMC7564898) | biepicondylar line | above 18, at it 6, below 4 | — (no mean) | full (helper) |
| `benham2012` | 18 embalmed cadavers (36 limbs) | lateral epicondyle | both sides of it | — | abstract |
| `thomas2000`, `ozkan1999` | 31; 60 | supinator edge; arcade of Frohse | 36 ± 7 mm above the supinator; 46 mm above the arcade | about +2 and +13 only by combining studies | abstract |

No series in living people (ultrasound) was found.

### 4.3 Recommended pooling

- **Owner's rule:** the default is the mean of the measured distribution. Pooling the subjects of the series that give a mean and a defined landmark means weighting each series' mean by its n.
- **The common frame** is round 1's builder's: the level on the forearm axis from the elbow's flexion axis.
  - The RCJ is 11.7 mm distal (R18a 1.4, derived).
  - The ME is 9.9 mm proximal and the inter-epicondylar line 8.8 mm proximal, from the atlas landmarks (computed here).

| Pool | Level (computed here) |
|---|---|
| Round 1: `qawasmi2025pin` + `theeuwes2017`, n-weighted | −8.6 mm |
| **Recommended: the three full reads (`qawasmi2025pin`, `theeuwes2017`, `caetano2020rb`), n-weighted, n 79** | **−13.2 mm** (13.2 mm proximal to the axis); pooled SD 17.7 mm (within-series SDs plus the spread of the means; Caetano's SD taken as range/4, judged) |
| Adding `prasartritha1993` (abstract), read from the RCJ / from the epicondyles | −8.1 / −16.9 mm |
| Fresh only (Qawasmi + Prasartritha, RCJ reading) | +1.3 mm |
| Inverse-variance weighting, for contrast | −0.2 mm: set by Qawasmi's SD of 3 mm, which its own range contradicts. **Not recommended** |

- **Effect on the model.** Every pool except "fresh only" keeps the division proximal to the axis. So, as in round 1, the branches and not the trunk cross the elbow.
- **Changes to make.** Moving from −8.6 to −13.2 mm changes the spec's `radial_division_below_axis` and the builder's correction by 4.6 mm. The test `the_corrected_landmarks_lie_where_the_measurements_put_them` would have to add Caetano's term.
- **Record the subject metadata:** fresh / AnubiFiX / formalin, posture, landmark.
- Prasartritha's 60 fresh arms would be the largest series. Their landmark needs the full text (Access needed).

## 5. Nerve pressure in the tunnels

Read by the helper. 1 kPa = 7.50 mmHg.

### 5.1 Carpal tunnel, healthy subjects

| Source | n, method | Posture → pressure (mmHg) | Depth |
|---|---|---|---|
| `gelberman1981` | 12 controls; wick catheter; passive | neutral 2.5; 90° flexion 31; 90° extension 30 | abstract |
| `weiss1995` | 20 controls; saline catheter, electrogoniometer, active | lowest 8 ± 4, at 2 ± 9° extension and 2 ± 6° ulnar deviation | abstract |
| `rempel1997` | 15 healthy; saline catheter; forearm pronated, fingers straight; index press 0–12 N at 10 wrist postures | load adds independently of posture, about 0.7 kPa (5.3 mmHg, computed here) per N; radial deviation 28 against ulnar 15 | abstract + secondary |
| `keir1998pinch` | 20 healthy; catheter; wrist at its lowest posture | press 0 / 5 / 10 / 15 N: 7.8 / 14.1 / 20.0 / 33.8; pinch at the same forces: 14.2 / 29.9 / 41.9 / 49.7 | abstract |
| `keir1998finger` | 14 healthy; MCP 0 / 45 / 90° | straight fingers (MCP 0°) higher than 45° at every deviation and from 10° flexion through extension; above 30 beyond 10° extension | abstract + secondary |
| `rempel1998rot` | 17 healthy; full pronation to supination | full supination 34; full pronation 14; 45° pronation 13; maximum 55 (supination, MCP 90°); minimum 12 (45° pronation, MCP 45°) | abstract + secondary |
| `werner1997` | 7 healthy; slit catheter | lowest at a neutral wrist, relaxed fingers, semi-pronation; supination 14 → pronation 8; fist 12 | abstract + secondary |
| `keir2007` | 37 healthy; slow active motion | 25th-percentile angle to reach 30 mmHg: extension 32.7° (CI 27.2–38.1), flexion 48.6° (37.7–59.4), radial 21.8°, ulnar 14.5° | abstract |
| `rempel2008` (PMC2649727) | 20 healthy typists, 29.8 y; 20 G saline catheter at the hook of the hamate | static / typing: 15° flexion 10.5 / 14.3; 0° 9.0 / 14.3; 15° extension 10.5 / 17.3; 30° extension 17.3 / 23.3; 38° extension 24.8 / 30.0. Typing adds 4.0 ± 2.2 | full |
| `luchetti1989`, `okutsu1989` | 4 and 16 controls; infusion | 13; 14.3 at rest | abstract / secondary |

**Carpal tunnel syndrome** (for contrast, not for a healthy default):
- `gelberman1981` (15): 32 / 94 / 110 at neutral / 90° flexion / 90° extension.
- `okutsu1989` (46): resting 43.0, falling to 6.2 after release; grip above 200.
- `luchetti1989`: the middle of the canal is about 50 % higher than its ends.

### 5.2 Cubital tunnel

| Source | n, method | Posture → pressure (mmHg) | Depth |
|---|---|---|---|
| `werner1985` (Werner CO, Ohlin P, Elmqvist D 1985, Acta Orthop Scand 56:404) | 10 patients (9 M, 40–65 y), intraoperative under general anaesthesia; 1.5 mm saline-perfused catheter on the nerve under the FCU arcade | extended at rest 9 (0–19); 120° flexion at rest 63 (2–187), a rise of 54 (computed here); with FCU tetanus 92 extended, 209 flexed | full |
| `iba2006` | 8 patients, 62 y; fibre-optic micro-transducer | at 130°: 105 / 29 / 18 at 1 / 2 / 3 cm distal to Osborne's ligament's proximal edge; flexion above extension at 1 and 2 cm | abstract |
| `gelberman1998` | 20 cadavers; ultrasound-guided catheters, 0–130° in 10° steps, intra- and extraneural | intraneural above extraneural at 90–130° (+45 % at 130°); tunnel area −30 to −41 %, nerve area −33 to −50 % | abstract (the mmHg values seen were snippets only) |
| `pechan1975` | cadaver, intraneural | about 46 in the "ulnar nerve manoeuvre"; elbow flexion contributes most | snippet |
| `macnicol1982` | fresh cadavers | rises significantly beyond 90°, more with shoulder abduction; release halves it at full flexion | abstract |

### 5.3 Other tunnels and thresholds

- **Radial tunnel** (`werner1980`, intraoperative, abstract): the supinator's edge presses 40–50 mmHg on the PIN in passive stretch, about four times that with contraction.
- **Lacertus fibrosus** (`archambault2023`, 7 fresh limbs, abstract, already in R18a): 669 mmHg before release, 77 after.
- **Thresholds:**
  - `lundborg1982` (16 volunteers): 30 mmHg gives paraesthesia and mild conduction change; 60–90 mmHg gives rapid block.
  - `szabo1984`: the critical level is 40–50 mmHg in people with normal blood pressure, 30 below diastolic.
  - Ergonomic practice treats 30 mmHg as the limit (`keir2007`).
  - These agree with round 1's carried thresholds.
- **For the walled tunnels (judgement):**
  - **Healthy carpal tunnel targets:** `gelberman1981`'s posture series (2.5 → 30) and `weiss1995`'s minimum, with `rempel2008` (full, healthy, by angle) the best like-for-like set.
  - **Cubital tunnel:** the healthy data are cadaver (`gelberman1998`, closed) or patients (`werner1985`). A healthy living cubital pressure was not found.

## Sources

Registry ids already present: `kleinrensink1995`, `dilley2003`, `dilley2007`, `tomazin2026`, `julius2004`, `mihata2025`, `novak2012`, `nagashima2022`, `wright1996`, `wright2001`, `mahan2015`, `vinitpairot2019`, `phillips2004`, `filius2017`, `yoshii2008`, `millesi1990`, `millesi1995`, `georgeu2005`, `miller2025ulnar`, `qawasmi2025pin`, `theeuwes2017`, `cox2010`, `thomas2000`, `gelberman1981`, `weiss1995`, `gelberman1998`, `lundborg1982`, `archambault2023`, `li2023ct`, `toby1998`, `grewal2000`, `schuind1995`, `osamura2007`. (The registry's `caetano2020` is the radial tunnel paper, PMC7048573, not the one used here.)

Proposed new ids:

| Id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| smit2004 | Smit X, van Neck JW, Afoke A, Hovius SER (2004). Reduction of neural adhesions by biodegradable autocrosslinked hyaluronic acid gel after injury of peripheral nerves. J Neurosurg 101(4):648–652 (chapter 6, with added data, of Smit X 2006, *Struggle at the site of nerve injury*, PhD thesis, Erasmus University Rotterdam) | 10.3171/jns.2004.101.4.0648; https://repub.eur.nl/pub/8033 | thesis: repository copy, licence not stated (numbers only) | full (thesis) |
| miyatake2026 | Miyatake K, Tsujiku S, Choe H, et al. (2026). Ultrasound-guided hydrorelease/hydrodissection reduces gliding resistance in a rat sciatic nerve adhesion model. J Orthop Surg Res 21:329 | 10.1186/s13018-026-06816-1; PMC13270854 | CC BY-NC-ND 4.0 (numbers only) | full |
| foran2018 | Foran IM, Hussey V, Patel RA, Sung J, Shah SB (2018). Native paraneurial tissue and paraneurial adhesions alter nerve strain distribution in rat sciatic nerves. J Hand Surg Eur 43(3):316–323 (online 2017) | 10.1177/1753193417734433; https://escholarship.org/uc/item/3h11n3gm | author manuscript | full |
| foran2016 | Foran I, Vaz K, Sikora-Klak J, Ward SR, Hentzen ER, Shah SB (2016). Regional ulnar nerve strain following decompression and anterior subcutaneous transposition in patients with cubital tunnel syndrome. J Hand Surg Am 41(10):e343–e350 | 10.1016/j.jhsa.2016.07.095 | closed | abstract |
| nagashima2021 | Nagashima M, Omokawa S, Nakanishi Y, Mahakkanukrauh P, Hasegawa H, Tanaka Y (2021). A cadaveric study of ulnar nerve movement and strain around the elbow joint. Appl Sci 11(14):6487 | 10.3390/app11146487 | CC BY 4.0 | abstract (server refused the full text) |
| lee2023fcu | Lee WS, Yang HJ, Park SB, Son YJ, Hong N, Lee SH (2023). Location of ulnar nerve branches to the flexor carpi ulnaris during surgery for cubital tunnel syndrome. J Korean Neurosurg Soc | 10.3340/jkns.2022.0128; PMC9837487 | CC BY-NC | abstract |
| felder2019 | Felder JM, Mackinnon SE, Patterson MM (2019). The 7 structures distal to the elbow that are critical to successful anterior transposition of the ulnar nerve. Hand | 10.1177/1558944718771390; PMC6900688 | — | abstract |
| bekler2009 | Bekler H, Wolfe VM, Rosenwasser MP (2009). A cadaveric study of ulnar nerve innervation of the medial head of triceps brachii. Clin Orthop Relat Res | 10.1007/s11999-008-0535-6; PMC2600974 | — | abstract |
| wilgis1986 | Wilgis EF, Murphy R (1986). The significance of longitudinal excursion in peripheral nerves. Hand Clin 2(4):761–766 | — | closed | secondary |
| caetano2020rb | Caetano EB, Vieira LA, Sabongi Neto JJ, Caetano MBF, Picin CP, Silva Júnior LCND (2020). Anatomical study of the motor branches of the radial nerve in the forearm. Rev Bras Ortop 55(6):764–770 | 10.1055/s-0040-1713403; PMC7748920 | CC BY-NC-ND | full (helper) |
| nair2020 | Nair S, Ankolekar VH, Hosapatna M, D'Souza A (2020). A morphologic and histologic study of the radial nerve and its branches at potential compression sites. J Taibah Univ Med Sci 15:358–362 | 10.1016/j.jtumed.2020.07.009; PMC7564898 | CC BY-NC-ND | full (helper) |
| prasartritha1993 | Prasartritha T, Liupolvanish P, Rojanakit A (1993). A study of the posterior interosseous nerve and the radial tunnel in 30 Thai cadavers. J Hand Surg Am 18(1):107–112 | 10.1016/0363-5023(93)90253-Y | closed | abstract |
| abrams1992 | Abrams RA, Brown RA, Botte MJ (1992). The superficial branch of the radial nerve: an anatomic study with surgical implications. J Hand Surg Am 17(6):1037–1041 | 10.1016/S0363-5023(09)91056-5 | closed | abstract |
| ozkan1999 | Ozkan M, Bacakoğlu AK, Gül O, Ekin A, Mağden O (1999). Anatomic study of posterior interosseous nerve in the arcade of Frohse. J Shoulder Elbow Surg 8(6):617–620 | 10.1016/S1058-2746(99)90100-3 | closed | abstract |
| benham2012 | Benham A, Introwicz B, Waterfield J, Sim J, Derricott H, Mahon M (2012). Intra-individual variations in the bifurcation of the radial nerve and the length of the posterior interosseous nerve. Man Ther 17(1):22–26 | 10.1016/j.math.2011.07.009 | closed | abstract |
| rempel1997 | Rempel D, Keir PJ, Smutz WP, Hargens A (1997). Effects of static fingertip loading on carpal tunnel pressure. J Orthop Res 15(3):422–426 | 10.1002/jor.1100150315 | closed | abstract + secondary |
| keir1998pinch | Keir PJ, Bach JM, Rempel DM (1998). Fingertip loading and carpal tunnel pressure: differences between a pinching and a pressing task. J Orthop Res 16(1):112–115 | 10.1002/jor.1100160119 | closed | abstract |
| keir1998finger | Keir PJ, Bach JM, Rempel DM (1998). Effects of finger posture on carpal tunnel pressure during wrist motion. J Hand Surg Am 23(6):1004–1009 | 10.1016/S0363-5023(98)80007-5 | closed | abstract + secondary |
| rempel1998rot | Rempel D, Bach JM, Gordon L, So Y (1998). Effects of forearm pronation/supination on carpal tunnel pressure. J Hand Surg Am 23(1):38–42 | 10.1016/S0363-5023(98)80086-5 | closed | abstract + secondary |
| werner1997 | Werner R, Armstrong TJ, Bir C, Aylard MK (1997). Intracarpal canal pressures: the role of finger, hand, wrist and forearm position. Clin Biomech 12(1):44–51 | 10.1016/S0268-0033(96)00044-7 | closed | abstract + secondary |
| keir2007 | Keir PJ, Bach JM, Hudes M, Rempel DM (2007). Guidelines for wrist posture based on carpal tunnel pressure thresholds. Hum Factors 49(1):88–99 | 10.1518/001872007779598127 | closed | abstract |
| rempel2008 | Rempel DM, Keir PJ, Bach JM (2008). Effect of wrist posture on carpal tunnel pressure while typing. J Orthop Res 26(9):1269–1273 | 10.1002/jor.20599; PMC2649727 | NIH author manuscript | full |
| luchetti1989 | Luchetti R, Schoenhuber R, De Cicco G, et al. (1989). Carpal-tunnel pressure. Acta Orthop Scand 60(4):397–399 | 10.3109/17453678909149305 | closed | abstract |
| okutsu1989 | Okutsu I, Ninomiya S, Hamanaka I, Kuroshima N, Inanami H (1989). Measurement of pressure in the carpal canal before and after endoscopic management of carpal tunnel syndrome. J Bone Joint Surg Am 71(5):679–683 | 10.2106/00004623-198971050-00006 | closed | secondary (`li2023ct`) |
| werner1985 | Werner CO, Ohlin P, Elmqvist D (1985). Pressures recorded in ulnar neuropathy. Acta Orthop Scand 56(5):404–406 | actaorthop.org archive | free archive, licence not checked | full (helper) |
| iba2006 | Iba K, Wada T, Aoki M, et al. (2006). Intraoperative measurement of pressure adjacent to the ulnar nerve in patients with cubital tunnel syndrome. J Hand Surg Am 31(4):553–558 | 10.1016/j.jhsa.2006.01.009 | closed | abstract |
| pechan1975 | Pechan J, Julis I (1975). The pressure measurement in the ulnar nerve. J Biomech 8(1):75–79 | 10.1016/0021-9290(75)90045-7 | closed | snippet |
| macnicol1982 | Macnicol MF (1982). Extraneural pressures affecting the ulnar nerve at the elbow. Hand 14(1):5–11 | 10.1016/S0072-968X(82)80030-2 | closed | abstract |
| werner1980 | Werner CO, Haeffner F, Rosén I (1980). Direct recording of local pressure in the radial tunnel during passive stretch and active contraction of the supinator muscle. Arch Orthop Trauma Surg 96(4):299–301 | 10.1007/BF00432870 | closed | abstract |
| szabo1984 | Szabo RM, Gelberman RH (1984). Peripheral nerve compression: etiology, critical pressure threshold, and clinical assessment. Orthopedics 7(9):1461–1466 | 10.3928/0147-7447-19840901-11 | closed | abstract |

The helper's other leads (`werner1983`, `gelberman1984`, `luchetti1994`, `yoshida2004`, `keir1999mouse`, `weresch2011`, `li2026`, `ochi2011`, `ochi2013`) are reported in its notes. They are not needed for a healthy default and are not proposed here.

## Access needed

| Citation | What it would give | Who to ask |
|---|---|---|
| Dilley A et al. (2003). Clin Biomech 18(10):899–907, 10.1016/S0268-0033(03)00176-1 | n and SD for the forearm strain with 40° wrist extension and its arm posture (the replacement target's band); any elbow-extension strain | library |
| Nagashima M et al. (2021). Appl Sci 11:6487 (open, CC BY; the publisher's server refused automated fetches) | ulnar excursion at 8 points 20 mm apart and strain by segment and angle: the best regional profile for the cadaver bed | download by hand |
| Novak CB et al. (2012). J Hand Surg Am 37(6):1163–1167 | what "0 at the epicondyle" was measured against; per-angle values | library |
| Miller MC et al. (2025). Ann Biomed Eng 53(7):1732–1739 | n, sites and constraint tension per site: a human bed resistance in situ | library |
| Mahan MA et al. (2015). Neurosurgery 76(6):747–755; Vinitpairot C (2019) | segment strains native and tethered | library |
| Foran I et al. (2016). J Hand Surg Am 41(10):e343 | living regional ulnar strain in patients | library |
| Millesi H et al. (1990, 1995) | any measurement of the gliding apparatus | library |
| Prasartritha T et al. (1993); Konjengbam M (2004); Cox CL (2010); Benham A (2012) | division-level landmark definitions, SDs (section 4) | library |
| Gelberman RH et al. (1998). JBJS Am 80(4):492–501; Pechan & Julis (1975); Macnicol (1982) | cubital tunnel pressure by angle in mmHg | library |
| Rempel 1997, Keir 1998 (two), Rempel 1998, Werner 1997, Keir 2007, Weiss 1995 | carpal tunnel pressure tables by posture and load | library |
| Wright TW et al. (1996) full text | whether the median was freed from its bed to mark it (the conflict of 3.4) | library |
