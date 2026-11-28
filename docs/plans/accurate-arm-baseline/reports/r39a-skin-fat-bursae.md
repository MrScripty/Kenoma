# R39a: the parameters of soft-tissue rounds ST2 (fat) and ST3 (skin), and the bursae

Research lane R39a. Written on 2026-11-28 on branch `worktree-agent-ad7b411662fd71392`, from `feature/accurate-arm-baseline` (fast-forwarded before work). **Research only (low-resource mode): no cargo, build, test, simulation or solver code was run or changed.**

**Why this was asked.**
- R25a designed ST2 (the cubital fossa fat and the three fat pads as bodies) and ST3 (the skin membrane on a prism fat layer, the fat sliding on the fascia, the olecranon bursa).
- R27a chose ST3's like-for-like targets: T-A5 (girth, OpenArm), T-A6 (the flexors' section, `akagi2011`), T-S11 (elbow skin strain, `obropta2015thesis`) and T-F7 (slip through the fat, `yamada2024`). It also took the skin's fibre direction from `lakhani2021`.
- ST1 left the bursae frictionless because no arm bursa's friction has been measured.
- R25b settled the arm's fat shear modulus: 6.68 kPa, fitted on all 95 MULTIS subjects.

The lead asked for the remaining constants, measured in living people and upper limb first. For each: a value, its label and SD, which of R27a's targets it can be compared with like for like, and a rank by what the ST2 and ST3 results depend on. Tests must stay independent of the parameters.

**What was done.**
- Read R25a, R25b, R27a, R14h, R14e, R14f, R18g (sheath friction), the ST1 report and `models/arm/register/tissue.toml`.
  - The register holds no skin, fat or bursa entry yet: those tissues have no spec keys.
  - ST1's bursa rows are notes in `models/arm/tissue-interfaces.toml`.
- Searched the literature.
  - Read in full this round: `elouneg2025` (author copy, kept git-ignored) and `kirby2022`.
  - Read `lakhani2021` again for what its moduli ranges mean.
  - Abstracts via Europe PMC.
  - One helper (told not to fork) took the bursae and the fat pads; its key readings are re-checked here against Crossref and Europe PMC.
- Computed every derived number in `tools/research/r39a/r39a_checks.py` (standard library, `python3 -I`; 58 values, all agree; exit 1 on a mismatch).
- Registered 19 sources (three proposed by R14 reports and never registered) in `reference/sources/r39a.toml`. Listed the data requests in `data-requests.md`, and wrote a ledger entry.

**Labels.** As R25a and R27a:
- **measured**: from a source or data read in full;
- **lead**: from an abstract or a partial reading; not an acceptance target;
- **derived**: obtained by arithmetic or a model on measured values;
- **judged**: a reading no source states;
- **analogue**: measured on another tissue or site and used for want of the real one.

"Computed here" means `r39a_checks.py`, with its section letter.

**Jargon.**
- *Membrane*: a sheet that carries load only in its own plane, in tension.
- *GOH law*: the fibre-reinforced energy of R25a 3.7. It has a soft matrix (shear modulus μ) and one fibre family with stiffness k₁, stiffening exponent k₂ and dispersion κ. κ = 0 means aligned fibres; 1/3 means no preferred direction.
- *Pre-stretch λ₀*: how far skin in the body is stretched beyond its unloaded size.
- *Tension field*: a membrane that goes slack, rather than buckling, when compressed.
- *Toe and linear regions*: skin's stress–strain curve is soft at first (the toe), while the collagen is crimped. It stiffens and runs straighter (the linear region) once the fibres are drawn taut.
- *Shear-wave elastography (SWE)*: ultrasound times a shear wave through tissue. The shear modulus is μ = ρc², where ρ is density and c the wave speed.
- *Ring (annular) suction*: a ring-shaped opening pulls the skin, and a camera tracks how a drawn circle deforms into an ellipse. The ellipse's short axis is the stiff direction.
- *S T0 / S T1*: R25a's interface laws. S T0 is a tied normal with no friction. S T1 adds loose tissue's saturating shear: a stiffness k_t up to a cap τ_max.

## Summary

1. **Skin fibre direction on the volar forearm: the measurements disagree, and posture is part of the reason.**
   - The full texts give three different answers:
     - `lakhani2021` (12 men, suction with DIC, elbow at about 90°): the stiff direction lies 69.7 ± 10.4° from the limb axis;
     - `elouneg2025` (30 volunteers, ring suction): 35.6 ± 10.1° in the 7 men and 21.7 ± 9.4° in the 23 women (computed here, A1; sex p = 0.021);
     - `kirby2022` (5 volunteers, wave elastography): near 90° in two, inclined in three.
   - `khatyr2004` (abstract) gives 5°.
   - `gahagnon2012` (abstract) found the forearm's anisotropy reversed between the bent and the straight elbow. Natural tension, set by the posture, decides much of the measured direction.
   - The chosen input stays Lakhani's 70°. Pooling the men of the two full texts gives 57.1° (A3), and that is a genuine question for the lead (section 7).
2. **The anisotropy is weak at small strain.**
   - `lakhani2021`'s ranges are minimum and maximum directions. In the toe the ratio is only 1.15 ± 0.04 (0.52 against 0.59 MPa); in the linear region it is 1.85 ± 0.31 (3.09 against 5.52 MPa).
   - Small-strain wave measures give 1.93 (`liang2010`, lead) and 1.98 (`kirby2022`, one subject).
   - R25a's fibre constants came from Khatyr's ratio of about 5 (k₁ 0.13 MPa). In a strip model they give 2.1 at small strain and 5.7–7.8 at the in vivo operating stretch (B4). That is three to four times Lakhani's measured ratio, so the default skin is too anisotropic.
   - **Proposed (derived):**
     - k₁ = 30 kPa from the small-strain ratio 1.93 of the wave measures, not from Lakhani, so that T-S13 stays a check;
     - k₂ = 7.4 so that the fibre tangent still reaches the ex vivo 76 MPa at a stretch of 1.3 (B3);
     - matrix μ 40 kPa unchanged (range 19–60, B2, B5).
3. **The skin's hoop law matters for the girth target T-A5.**
   - When the mid-arm girth rises by T-A5's 6.6 %, the skin's extra hoop tension presses on the arm with 2.5–10.9 mmHg. The figure depends on whether the hoop runs along or across the fibres, on k₁ and on λ₀ (B7).
   - That is the size of the resting compartment pressure (8 mmHg, R14g2).
   - So the upper arm's fibre direction, which no study has measured, ranks high for ST3.
4. **Pre-stretch.** No new arm measurement exists. The leads stand: in vivo tension of 5.6–11.4 N/m (`flynn2011`) and 13.5 kPa of pre-stress, which is 17.6–19.0 N/m over the MULTIS thickness (`diridollou2000`; B6). The composite stays 10 N/m (5–20) and λ₀ 1.05 / 1.08 (judged).
   - **Independence fix:** R14h 10.3 sets the slack over the olecranon "by test T3", which is Obropta's strain map, now T-S11. That would make T-S11 a calibration.
   - The slack should instead be set by a rule fixed before the run: the olecranon patch is stress-free at full extension (judged, the visible folds).
5. **Fat.**
   - *Thickness:* μ 6.68 kPa is settled. MULTIS remains the geometry, and T-F1 is an identity at build.
     - An independent no-compression ultrasound study (`storchle2018`, 10 young men, 216 random sites) gives upper-arm 3.00 ± 1.25 mm and forearm 1.15 ± 0.59 mm.
     - MULTIS's young lean men are 1.82 and 2.25 times thicker (C2). The sites and boundary definitions are not like for like, but probe compression would thin MULTIS, not thicken it. The difference is unexplained and is flagged.
   - *The elbow profile:* R25b's measured nine-donor profile should replace the interpolation. That turns T-F2 into a build identity, which should be said plainly.
6. **The fat pads.**
   - *Geometry:* the volume rule's 3.42 cm³ against the nine donors' 3.23 ± 0.65 cm³ (R25b). Keep the rule, so that T-F6 stays a check.
   - *Stiffness:* no elbow pad has ever been tested. The in vivo analogue is Hoffa's fat pad by SWE in 34 young adults: μ 4.0–4.35 kPa at rest (`komatsu2026`; D1). It is 2.3 kPa in `katayama2021`, and about 12 kPa once SWE's known underestimate is corrected (D2, D3).
   - The arm's fat μ of 6.68 kPa lies inside that range. **Proposed: μ_pad = 6.68 kPa (analogue), with 0.5×–2× sensitivity.** The 10× case becomes a large-strain bound only.
   - *Pad–triceps face:* this is capsule and loose tissue, not a synovial wall. So S T1 (R14i's loose-tissue constants) is the like-for-like law, with S T0 as the bracket.
7. **The cubital fossa fat is the largest ST2 input error.** The `elbow_fat` label holds 19.7 cm³. The fat that lies in the fossa, under the fascia, measures 2.9–4.1 cm³ on the nine donors (R25b). ST2 must split the label before it builds the body.
8. **The bursae.**
   - *Friction:* still no friction has been measured on any bursa (helper, section 3).
     - The only human gliding measurement through a bursa (`ernstbrunner2024`, 4 cadaver shoulders) gives 2.1–4.1 N for the whole arch, including impingement. It is not a coefficient.
     - Analogues for synovial-lined walls: synovium 0.042 ± 0.024 (`gangi2024`), human sheath 0.044–0.061 (`moriya2010`), review 0.02–0.03 (`amadio2013`).
     - Default: frictionless (as ST1). Sensitivity μ 0.03 (0.015–0.06; analogue, R18g's composite).
   - *Geometry:*
     - healthy gap 0 (≤ 0.2 mm, derived, R14e);
     - a visible healthy bursa elsewhere has 0.75–0.8 ± 0.3 mm between its walls (subacromial, `soker2017`, lead);
     - the wall is a single cell layer (`minkwitz2021`);
     - no healthy olecranon or bicipitoradial bursa size or area has been measured.
   - The bursae rank last for ST2 and ST3: T-B3 already shows under 1 % effect.

## 1. Skin

### 1.1 Thickness by site

| Source | Site | Value (mm) | Subjects, method | Depth | Use |
|---|---|---|---|---|---|
| `neumann2018` (R14h 1.2) | 24 arm sites | upper arm 1.41, forearm 1.30 (model's man); residual SD 0.13–0.31 by side | 100 adults, 14L5 probe at < 2.2 N | full | **the default** (measured); T-S1 is an identity at build |
| `elouneg2025` Table 1 | volar left forearm | men 1.351 ± 0.070 (7), women 1.117 ± 0.088 (23) (A4) | 30, 18–50 y, high-frequency ultrasound | full | independent check of T-S1's volar forearm site (men 1.00–1.25 by MULTIS's level; R9b table) |
| `lakhani2021` | volar forearm | 1.10–1.25 (estimated from BMI, not measured) | 12 men | full | not a measurement |
| `wang2023skin` (R14h) | 4 arm sites | dermis 0.92–1.34 | 189 adults, 20–50 MHz | full (via R10a) | personalisation |

The default is unchanged. Membrane stiffness scales with h, so the residual SD of 0.13–0.31 mm (10–20 %) carries straight into the in-plane stiffness.

### 1.2 In-plane stiffness and anisotropy

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| In-plane E across the stiff axis | 130 kPa | 63, extensometer, FE inversion | lead | `khatyr2004` |
| In-plane E, taut-membrane fit to suction | 129 ± 88 kPa | 10 men, volar forearm | lead | `diridollou2000` |
| Dermis μ = 2C₁₀ (suction with ultrasound) | 18.8 ± 7.2 kPa (B5) | 10, 19–24 y, volar forearm | lead | `hendriks2003` |
| Same, 6 mm aperture | 59 ± 42 kPa (B5) | 4 of 13, 29–47 y | lead | `hendriks2004` |
| Dermis E by surface waves | 27–52 kPa | 2 | full | `feng2022oce` |
| Toe modulus, min / max direction | 0.52 ± 0.09 / 0.59 ± 0.11 MPa (ratio 1.15 ± 0.04) | 12 men, 26–31 y, 30 mm suction, DIC, stress up to 5 kPa | full | `lakhani2021` |
| Linear modulus, min / max direction | 3.09 ± 0.47 / 5.52 ± 1.13 MPa (ratio 1.85 ± 0.31), strain about 10 % | same | full | `lakhani2021` |
| Small-strain anisotropy, wave elastography | 1.93 | volar forearm | lead | `liang2010` |
| Same | E_L/E_T 1.98 (subject 4) | 5 (2 M, 3 F, 28–32 y), AμT-OCE with PS-OCT | full | `kirby2022` |
| Extensometer anisotropy | E₁/E₂ ≈ 5.1 | 63 | lead | `khatyr2004` |
| Torsion E | 0.42 MPa young, 0.85 MPa old | 138, 3–89 y | lead | `agache1980` |

**What follows (computed here, B3–B4).** The membrane is modelled as a strip stretched along one direction, with the other in-plane direction held and the thickness free. This is not Lakhani's suction geometry, so the comparison is indicative only.

| Constant set | Small-strain ratio | Ratio at the in vivo operating stretch 1.155–1.188 | Along-fibre tangent there |
|---|---|---|---|
| R25a default: μ 40 kPa, k₁ 0.13 MPa, k₂ 5, κ 0.14 | 2.09 | 5.7–7.8 | 0.85–1.16 MPa |
| Proposed: μ 43 kPa, k₁ 30 kPa, k₂ 7.4, κ 0.14 | 1.23 | 2.3–3.0 | 0.36–0.47 MPa |
| Measured (`lakhani2021`) | 1.15 (toe) | 1.85 (linear, about 10 % strain) | 3.1–5.5 MPa (apparent) |

**Reading (judged).**
- In living forearm skin the fibre family alone does not make the anisotropy. The pre-tension does much of it: Lakhani's own reading, and Gahagnon's reversal with posture.
- A one-family GOH law with Khatyr's ratio overstates the anisotropy three- to fourfold.
- The proposed set is closer on the ratio, but neither set reaches Lakhani's apparent linear modulus in strip mode.
- Whether that gap is real or an artefact of suction against strip loading can only be told by modelling the suction test itself. That check is R27a's ST0 item 4; it is not yet built.

**Proposed constants** (section 5 gives the full table):
- *Matrix μ:* 40 kPa (± 20 kPa SD; range 19–60), derived.
  - Basis: 3μ ≈ the in-plane E across the axis, 129–130 kPa (two independent leads that agree).
  - Hendriks's dermis values (19–59 kPa) bracket it.
  - It is consistent with R25b's fat fit, which assumed the skin's E across the limb at 0.13 MPa. The proposed set gives 0.155–0.172 MPa (B4), within R25b's tested range of 0.05–0.657 MPa.
- *k₁:* 30 kPa (range 5–130), derived from the small-strain wave ratio 1.93 as (E₁ − E₂)/4.
  - Lakhani's toe ratio (1.15) would give 5 kPa; Khatyr's would give 132 kPa.
- *k₂:* 7.4 (range 5–10.6), derived. With k₁ it sets the fibre tangent at a stretch of 1.3 to 76 MPa, inside the ex vivo 40–160 MPa (B3).
- *κ:* 0.14 (0.10–0.17), measured ex vivo, unchanged (`niannaidh2012b`).
  - A larger κ lowers the large-strain anisotropy towards Lakhani's 1.85.
  - κ must not be fitted to T-S13, or T-S13 stops being a check.

### 1.3 Fibre direction

| Site | Value (from the limb axis) | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Volar forearm | 69.7 ± 10.4° (A2) | 12 men, Indo-Aryan, 26–31 y; elbow about 90°, forearm on a table | full | `lakhani2021` (**the chosen input**) |
| Volar left forearm | men 35.6 ± 10.1° (7), women 21.7 ± 9.4° (23); all 24.9 ± 11.1° (A1); within-subject day-to-day spread 14–20° | 30, 18–50 y, CutiScan ring suction, 21 pressures per series | full | `elouneg2025` |
| Forearm | Langer's lines near 90° in 2 of 5; about 30° or 60° inclined in the rest | 5, OCE + PS-OCT | full | `kirby2022` |
| Volar forearm | across the forearm and along Langer's line stiffer than along the forearm | young men and women, myotonometer | lead | `rosicka2021` |
| Forearm | 5.3 ± 5.8° | 63 | lead | `khatyr2004` |
| Volar forearm | anisotropy reverses between bent and straight elbow | — | lead | `gahagnon2012` |
| Upper arm | none measured; posterior upper arm: individual lines differ from the maps | — | lead | `laiacona2019` |

- **Default (as briefed):** the volar forearm at 70° ± 10° (measured, `lakhani2021`).
  - The upper arm and the elbow take the major principal direction of the pre-stretch solution (judged, R25a).
- **The alternative** is 57.1° (A3): the n-weighted mean of the men in the two full texts. The owner's rule (the default is the mean of the measured distribution) points to it; the brief points to Lakhani. That is the question in section 7.
- **Like for like.** Lakhani tested at elbow about 90°; Elouneg's elbow angle is not stated in the parts read; `gahagnon2012` shows the angle matters. A model's direction check must be read at the tested posture.

### 1.4 Pre-stretch and in vivo tension

| Quantity | Value | Subjects | Depth | Source |
|---|---|---|---|---|
| Pre-stress (taut-membrane fit) | 13.5 ± 5 kPa; × MULTIS h = 17.6–19.0 N/m (B6) | 10 men, volar forearm | lead | `diridollou2000` |
| Largest in vivo tension | 6.2 (lower anterior forearm), 11.4 (upper anterior forearm), 5.6 N/m (posterior upper arm); mean 7.7 (B6) | not in the abstract | lead | `flynn2011` |
| Excision shrinkage | 9 % along Langer's lines, 5 % across | Ridge and Wright 1966, as quoted | as quoted | R14h 4 |

- **Default:** unchanged, 10 N/m (5–20) at mid-flexion, λ₀ 1.05 along the fibres and 1.08 across (1.02–1.12). Judged composite, R14h 4.
- No arm excision study was found, and none newer than these leads. The full texts are requested: Flynn 2011, and Alexander & Cook 1977 on natural tension.

### 1.5 How each skin input meets R27a's targets (independence)

| Input | Taken from | Target that would become a calibration if tuned to it | What this round proposes |
|---|---|---|---|
| Fibre direction, volar forearm | `lakhani2021` | T-S13's angle | Say so. T-S13's direction half becomes a calibration. The independent direction check is `elouneg2025` at its own posture, with the men compared against the men |
| Anisotropy ratio, k₁ | `kirby2022`, `liang2010` (waves) | none | T-S13's ratio and moduli stay checks |
| Olecranon slack (λ₀ → 1) | R14h 10.3 "set by T3" | **T-S11** (`obropta2015thesis`) | Set it by the rule "stress-free at full extension over the olecranon patch" before any run. Never tune it to T-S11 |
| Fat–fascia k_t, τ_max | fitted to `choi2023` (T-S5) | T-S5 (accepted as calibration) | **T-F7** (`yamada2024`) and T-S6 (`kulesh2015`) must pass without refitting |
| Skin thickness | `neumann2018` | T-S1 (identity) | `elouneg2025` gives an independent volar-forearm check |
| Skin moduli vs Cutometer | — | — | T-S12 (`fujimoto2023`) stays independent; `hendriks2003/2004` are a different suction study |
| T-A5, T-A6 | — | — | No skin or fat input comes from OpenArm or `akagi2011`. Both stay independent |

## 2. Subcutaneous fat, the elbow's fat pads and the cubital fossa

### 2.1 Thickness by site and sex

| Source | Upper arm (mm) | Forearm (mm) | Subjects, method | Depth |
|---|---|---|---|---|
| `neumann2018` (R25a 2.1) | 5.46 (sites 2.26–8.69) | 2.59 (1.63–3.45) | 13 men 18–35 y, BMI 18.5–25; hand-held ultrasound at 24 fixed sites | full: **the default** |
| MULTIS regression (R25a) | men 4.45, women 9.84 at 52 y, BMI 23 | men 2.55, women 4.27 | 100 | full |
| `storchle2018` Table 5 | 3.00 ± 1.25 with fibrous strands, 2.38 ± 0.99 without (C1) | 1.15 ± 0.59 / 0.99 ± 0.49 | 10 men, 20–31 y, BMI 20–28.4; 216 random whole-body sites, 5 mm gel, no compression | full |
| R25b M1 (nine cadaver arms) | ultrasound 9.14 ± 3.13, CT 11.00 ± 3.74 | 4.05 ± 1.40, 4.30 ± 1.44 | 4 F / 5 M, 39–65 y | measured |
| R25b M1, elbow ring (CT) | over the olecranon 0.38 (0.0–1.5); medial epicondyle 5.4; cubital fossa 4.9 | — | nine donors | measured |

**Reading.**
- MULTIS's young lean men are 1.82 times Störchle's men on the upper arm and 2.25 times on the forearm (C2). The two are not like for like.
  - MULTIS reads at fixed sites at the segment thirds on four sides.
  - Störchle reads at random sites, weighted by surface area.
- Probe compression would make MULTIS thinner, not thicker, so it does not explain the gap. **Unexplained, flagged** (a data request asks for both methods in the same subjects).
- The default stays MULTIS, because its subgroup matches the model's man and T-F3's μ was fitted to MULTIS's own thicknesses.
- **The elbow:** R25b's profile is measured and should replace R25a's interpolation. **T-F2 then becomes a build identity**, and no independent elbow-fat target remains in living people (data request).

### 2.2 The fat pads

| Quantity | Value | Subjects | Depth | Source |
|---|---|---|---|---|
| Volume, three pads | 3.23 ± 0.65 cm³ (anterior 1.28–2.72, posterior 0.82–1.84) | nine cadaver arms, CT seeds | measured | R25b M3 |
| Fossa to posterior capsule at 90° | 8.9 ± 1.1 (supinated), 9.6 ± 1.1 mm (pronated) | 10 elbows, 5 volunteers | full | `yamamoto2026` (T-F5) |
| Posterior pad's motion in active extension | into the fossa, then proximally | 40, 20 y | full | `kato2025` (T-F4) |
| Pads seen on ultrasound | present in all normal elbows (no dimensions) | 40 normal elbows | lead | Miles & Lamont 1989 (not registered: no numbers) |
| **Stiffness, elbow** | **none measured** | — | — | — |
| Hoffa's pad, SWE at rest (analogue) | 2.04–2.13 m/s at 0°, so μ = ρc² = 4.0–4.35 kPa (D1); 2.0–2.7 m/s over 0–135° | 34, 20 y | full | `komatsu2026` |
| Hoffa's pad, SWE (analogue) | 7.0 ± 2.2 kPa at rest (μ about 2.3 kPa read as E, D3); 62.0 ± 30.1 kPa under a 10 % quadriceps contraction | 12 (7 M, 5 F), 21.5 y | full | `katayama2021` |
| SWE against mechanics (heel) | SWE underestimates the initial μ by 64 ± 16 % (correction: 12.1 kPa, D2) | 5 | lead | `chatzistergos2018` |
| Heel pad (upper analogue) | whole pad 31.8 ± 6.3 kPa (SWE) | 20 | lead | `lin2015heel` |
| Knee pads, osteoarthritic | compressive modulus 35–84 kPa at large strain | patients | lead | `pettenuzzo2025` |

**Proposed for ST2.**
- *μ_pad:* 6.68 kPa (analogue: the arm's own fat; 1.54 times the Hoffa SWE value, D4, and inside 2.3–12 kPa).
  - Sensitivity 0.5× and 2×. Keep the 10× case only as a bound for large-strain fibro-adipose behaviour.
  - *Why not a softer value:* the Hoffa SWE values are the in vivo, rest-state like for like. SWE reads low against mechanics, and μ_fat came from mechanics (indentation).
- *Geometry:* the volume rule (3.42 cm³; within 6 % of the donors). Do not refit to the donors, so that T-F6 stays a check.
  - The volume rule uses `yamamoto2026`'s 9.6 mm reach. T-F5 then checks the depth that the solved 90° pose produces; it does not compare the build with the data.
- *Interfaces:* bonded to the fossa floor.
  - Against the triceps (posterior) and brachialis (anterior): the capsule plus loose areolar tissue. `yamamoto2026` describes loose tissue between the articularis complex and triceps.
  - So the like-for-like law is **S T1 with R14i's loose-tissue constants** (k_t 2 × 10⁶ Pa/m, τ_max 300 Pa; derived), with S T0 as the bracket (judged). R25a had S T0.
  - Over a few cm², τ_max gives under 0.1 N, which is negligible for the triceps but may change the pad's sliding order (T-F4).

### 2.3 Cubital fossa fat

- The label `elbow_fat` holds 19.7 cm³, including the fat round the olecranon outside the fascia.
- The fascia-roofed fossa fat on the nine donors is 2.9 ± 1.3 (4 mm envelope) to 4.1 ± 1.5 cm³ (12 mm), measured semi-automatically (R25b M3).
- **ST2 must split the label** before building the body:
  - the fossa body, about 3–4 cm³;
  - the posterior part, which becomes ST3's subcutaneous layer.
- Material: μ_fat 6.68 kPa (R25b; derived, arm-specific).

### 2.4 The fat–fascia interface's slip

| Quantity | Value | Subjects | Depth | Source | Role |
|---|---|---|---|---|---|
| Skin slide over the elbow axis | 19, 34, 51, 79 mm | 40 | full | `choi2023` | **calibrates** k_t, τ_max (T-S5) |
| Slip through the fat under ±7.5 mm skin shear | 0.8–1.1 at about 2 mm depth; 0.1–0.3 at 4–5 mm | 5 men | full | `yamada2024` | **T-F7**, independent |
| Skin, fascia, muscle displacement in rotation | Tables 1, 3 | 34 cadaver pairs | full | `kulesh2015` | T-S6, independent |
| Superficial fascia against muscle (thigh) | 0.72 ± 0.81 mm against 5.70 ± 2.43 mm | — | full | `wilke2020` | analogue only |
| Tangential tie stiffness per area | **none measured** | — | — | — | — |

**Proposed:** S T1, with prior k_t 2 × 10⁶ Pa/m (5 × 10⁵–10⁷) and τ_max 300 Pa (30–1000) from R14i (derived), fitted to `choi2023` only.
- Bonded at the creases (judged; crease positions from `itamura2009`, lead) and at the epicondyles.
- S T0 over the olecranon bursa.

## 3. The bursae

### 3.1 Friction and lubrication

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| **Any bursa's friction coefficient** | **none found** (no tribometer test on bursal tissue; no PRG4 or viscosity value for any human bursa) | — | — | helper's search |
| Gliding resistance under the intact coracoacromial arch (bursa intact) | peak 4.1 N (internal rotation), 2.1 N (external); 2.8 N after acromioplasty, 0.9 N after acromionectomy | 4 fresh-frozen shoulders, 4 women, 62.5 y; cuff loads 3.5–10 N | full (helper) | `ernstbrunner2024` |
| Synovium on glass (analogue) | 0.042 ± 0.024 | human knee synovium, 5 men, 29 y | partial | `gangi2024` |
| Human FDP in its A2 pulley (analogue) | 0.044–0.061 (computed, R18g) | 60 tendons, 15 cadavers, 80.6 y | full | `moriya2010` |
| Review of sheaths (analogue) | 0.02–0.03 | — | full | `amadio2013` |
| Hyaluronan, olecranon bursa | 35–72 nmol hexosamine; no free fluid | cadavers | lead | `canoso1983` |
| Bursa pressure against angle | olecranon bursa pressure flat to about 60° flexion, then rising | 7 bursitis patients | lead | Canoso 1980 (not registered: no numbers) |

**Proposed:**
- *Default (unchanged):* frictionless (S T0 for the subcutaneous and subtendinous olecranon bursae; unilateral frictionless contact for the bicipitoradial).
- *Sensitivity:* Coulomb μ 0.03 (0.015–0.06), analogue: R18g's intrasynovial composite, which sits between synovium on glass and the human sheath.
- 0.1 stays the degraded-wall bound (`gangi2024`'s proteoglycan-depleted 0.14).
- **Like for like:** Ernstbrunner's newtons cannot be turned into a μ, because the normal force on the arch was not measured. They are not used.

### 3.2 Geometry

| Quantity | Value | Subjects | Depth | Source |
|---|---|---|---|---|
| Healthy elbow bursa gap | not visible; derived ≤ 0.2 mm, model 0 | — | derived | R14e 2 |
| Subacromial bursa, walls + fluid (upper analogue) | 0.8 ± 0.3 mm adducted, 0.9 ± 0.3 abducted (ratio 1.2 ± 0.1) | 54 healthy | lead | `soker2017` |
| Same | 0.67 ± 0.32; 0.7 ± 0.2 mm | 23; 100 | lead; partial | `daghir2012`, `kim2016sasd` |
| Subacromial bursa extent | 5.6 ± 1.6 × 6.0 ± 1.6 cm (snippet, unverified) | 16 embalmed shoulders, 78.6 y | lead | `kennedy2022` |
| Healthy bursa wall | one cell layer of synoviocytes on organised fibrous tissue | 5 instability patients, 28.8 y | full (helper) | `minkwitz2021` |
| Olecranon bursa capacity | 0.1 ml at 15–20 y; 3.5 ml at 50–80 y | 63 cadavers | full | `chen1987` |
| Bicipitoradial bursa (distended) | 4 ml, 1.8 × 2.5 cm | 8 cadavers | lead | `skaf1999` |
| Healthy olecranon or bicipitoradial bursa size, area or wall | **none found** | — | — | — |

**Proposed:**
- No bursa body and no bursa label, as R25a: the wall is a cell layer and the gap is zero.
- The olecranon bursa's area stays a derived output of the S T0 run. It is the skin region whose slip exceeds its surroundings' by more than 5 mm (R14e 6).

## 4. Proposed parameters, ranked by what ST2 and ST3 depend on

Rank 1 decides the most results; the "Depends" column names the targets it moves. SD is the spread used for sensitivity: a measured spread, or a judged one if marked so.

| Rank | Round | Parameter | Value | SD / range | Label | Basis | Depends |
|---|---|---|---|---|---|---|---|
| 1 | ST3 | Fat–fascia S T1 τ_max, k_t | 300 Pa; 2 × 10⁶ Pa/m (prior), then fitted | 30–1000; 5 × 10⁵–10⁷ | derived, fitted to `choi2023` | R14i; T-S5 | T-S5 (calibration), **T-F7**, T-S11, T-S6, T-A5 |
| 2 | ST3 | Skin rest shape: λ₀ along / across; olecranon slack | 1.05 / 1.08; stress-free at full extension over the olecranon | 1.02–1.12 | judged | R14h 4, 10.3 (rule changed here) | **T-S11**, T-A5 (elbow), T-S8 |
| 3 | ST3 | Skin fibre direction (forearm; upper arm) | 70° from the axis on the volar forearm; principal pre-stress direction elsewhere | ± 10° (measured); alternative 57° | measured (forearm); judged (upper arm) | `lakhani2021`; R25a | **T-A5** (hoop: 2.5–10.9 mmHg, B7), T-S4, T-S13 |
| 4 | ST3 | Skin fibre k₁, k₂ | 30 kPa, 7.4 | k₁ 5–130 kPa; k₂ 5–10.6 | derived | wave ratio 1.93 (`kirby2022`, `liang2010`); ex vivo 76 MPa at 1.3 | T-A5, T-S11 (amplitude), T-S12, T-S13 |
| 5 | ST2 | Cubital fossa fat body volume (label split) | 2.9–4.1 cm³ | ± 1.3–1.5 cm³ | measured | R25b M3 | T-A5 (elbow girth), ST2 cost |
| 6 | ST3 | Fat thickness over the elbow | R25b M1 profile scaled by the upper-arm mean | donor spread | measured (cadaver) | R25b | T-A5 (elbow), T-S11; T-F2 becomes identity |
| 7 | ST3 | Skin thickness h | MULTIS by site (1.0–1.95 mm) | residual SD 0.13–0.31 mm | measured | `neumann2018` | all membrane stiffness; T-S1 identity |
| 8 | ST3 | Skin matrix μ | 40 kPa | ± 20 (19–60) | derived | `khatyr2004`, `diridollou2000` (leads); `hendriks2003/2004` | T-S12, T-F3 consistency (R25b assumed across E 0.13 MPa) |
| 9 | ST3 | Dispersion κ | 0.14 | 0.10–0.17 | measured ex vivo | `niannaidh2012b` | T-S13's ratio |
| 10 | ST2 | Fat pad μ | 6.68 kPa | 0.5–2×; 10× bound | analogue | `komatsu2026`, `katayama2021`; R25b | T-F4, T-F5, the triceps without the obstacle |
| 11 | ST2 | Pad outer face law | S T1 (R14i constants) | S T0 bracket | judged | `yamamoto2026` (loose tissue) | T-F4 |
| 12 | ST3 | Crease ties | bonded along the cubital crease | — | judged | `francalancia2026`, `itamura2009` (leads) | T-S11 (cubital compression) |
| 13 | ST2 / ST3 | Fat μ | 6.68 kPa | SE ×/1.05; 4.3–8.4 | derived (settled) | R25b | T-F3, T-F7 |
| 14 | ST3 | Bursa friction | 0 | μ 0.03 (0.015–0.06) | analogue | `gangi2024`, `moriya2010`, `amadio2013` | T-B3 (< 1 %) |
| 15 | ST3 | Bursa gap | 0 | ≤ 0.2 mm | derived | R14e | T-B1 |

**Proposed register entries.** When ST3 adds the `[soft_tissue]` spec keys, each of rows 1–4 and 7–15 gets a `[[parameter]]` entry with these candidates. No entry is written now, because the keys do not exist and `sources.py check` would reject an orphan.

## 5. Ranked plan for ST2 and ST3

### ST2: the cubital fossa fat and the three fat pads

1. **Split `elbow_fat`.**
   - The fascia-roofed fossa body, checked against R25b's 2.9–4.1 cm³. Re-estimate R25a's 540 bricks from it: about a fifth (judged).
   - The posterior remainder goes to ST3's subcutaneous layer.
2. **Build the three pads from the volume rule** (3.42 cm³).
   - μ 6.68 kPa (analogue), bonded to the fossa floor.
   - S T1 against the triceps and brachialis, with an S T0 bracket.
   - Retire the rigid obstacle.
3. **Run the sensitivity cases:** μ_pad × 0.5 and × 2, with the 10× bound reported but not used for acceptance.
4. **Gate:**
   - T-F4 (`kato2025`, active extension from 90°);
   - T-F5 (depth at 90°, the stated rotation);
   - T-F6 (volume against the nine donors);
   - the triceps' medial head no longer pressing into the fossa;
   - the curl's claims and contact checks.

   T-A5's elbow girth waits for ST3, because a tape needs the skin.

### ST3: the skin membrane on the prism fat layer

0. **Before the arm run** (ST0, standalone, Python closed forms):
   - (a) the GOH strip and suction checks for both constant sets against T-S12 (`fujimoto2023`) and T-S13's ratio and moduli (`lakhani2021`). Report, do not fit;
   - (b) choose k₁ by section 1.2's rule (the wave ratio), whatever (a) shows;
   - (c) transcribe `kulesh2015` Tables 1 and 3 (R27a 7.2).
1. **Geometry.**
   - Skin h from MULTIS.
   - Fat thickness from MULTIS, with R25b's measured elbow profile at the elbow. T-F2 is then declared a build identity.
   - Crease lines bonded.
2. **Rest shape.** λ₀ 1.05 / 1.08 at mid-flexion, so that the tension is 10 N/m (5–20). The olecranon patch is stress-free at full extension, fixed before any run.
3. **Fibre field.** 70° on the volar forearm; the principal pre-stress direction elsewhere.
   - Two bracket runs on the upper arm: hoop along and hoop across the fibres. T-A5 moves by up to about 8 mmHg of hoop pressure between them (B7).
4. **Fat and bursa.**
   - Fat as the prism layer at μ 6.68 kPa. T-F3 is refit in the solver's neo-Hookean law and refined to 1 mm under the probe (R25b).
   - Fat–fascia S T1 fitted to `choi2023` only.
   - Olecranon bursa S T0.
5. **Gate, in R27a's order:**
   - **T-A5, T-S11, T-F7, T-S6** (when forearm rotation exists), **T-A6**;
   - then T-S4, T-S8, T-F1 and T-S1 (identities), T-F3 (after its fit), the curl and the contact checks.
   - T-F7 and T-S11 must pass without touching the fitted τ_max or the slack rule.
6. **Report the sensitivities:** τ_max and k_t across their ranges; λ₀ 1.02–1.12; the two k₁ sets; the fibre alternative (57°); bursa μ 0.03.

## 6. What is missing, said plainly

- **Skin:**
  - in vivo in-plane constants in full text for any arm site (`flynn2011`, `khatyr2004`, `kvistedal2009` are closed);
  - the upper arm's stiff direction and its change with elbow angle;
  - in vivo arm skin tension in full text.
- **Fat:**
  - why MULTIS and Störchle differ by a factor of about 2;
  - the elbow's fat thickness in living people;
  - the fat–fascia tie's stiffness per area.
- **Fat pads:** no geometry in living people (MRI or ultrasound dimensions); no stiffness of any elbow pad.
- **Bursae:** no friction, lubricin, viscosity, area or wall thickness for any healthy human bursa.

## 7. For the lead

- **Volar forearm fibre direction: 70° (`lakhani2021`, 12 men, chosen) or 57° (both full texts' men, n-weighted; `elouneg2025`'s 7 men sit at 36°)?**
  - The owner's rule (the mean of the measured distribution) favours 57°.
  - R27a's choice favours Lakhani's direct match to Kraissl's lines at the posture the curl uses.
  - Whichever is chosen, the other study becomes the independent check, and it fails at about 20–35°.

## Data requests (listed in `data-requests.md`, not sent)

- Section 1.R39a:
  - in vivo directional skin moduli and stiff direction at the upper arm and the elbow, at 0° and 90°, both sexes;
  - the same subjects measured with MULTIS's protocol and with Störchle's no-compression protocol;
  - elbow fat-pad SWE in living adults;
  - fat thickness at the elbow in living adults (an independent T-F2);
  - a tribometer test of any human bursa's wall, with PRG4 content.
- Section 2 (blocked full texts):
  - `kennedy2022` Table 1 (to verify the 5.6 × 6.0 cm extent);
  - Canoso 1983 (bursa surface areas);
  - Alexander & Cook 1977 (natural skin tension);
  - van Doesburg 2012 (healthy sliding ratios).
- Section 3 (dataset): `elouneg2022data`, the FEMTO-ST annular-suction data set. Size and licence are to be read first.

## Sources

Registered in `reference/sources/r39a.toml`:

| Id | Read | Use |
|---|---|---|
| `elouneg2025` | full (author copy, kept local) | forearm direction by sex; skin thickness |
| `elouneg2022data` | registry | data request |
| `kirby2022` | full, CC BY | small-strain anisotropy; direction |
| `gahagnon2012` | abstract | posture reverses the anisotropy |
| `rosicka2021` | abstract | direction (lead) |
| `hendriks2003`, `hendriks2004` | abstract | dermis μ range |
| `komatsu2026` | full, CC BY | fat-pad analogue |
| `katayama2021` | full (helper), CC BY-NC-ND | fat-pad analogue |
| `chatzistergos2018`, `lin2015heel` | abstract | SWE bias; upper analogue |
| `ernstbrunner2024` | full (helper), CC BY-NC-ND | subacromial gliding resistance |
| `kennedy2022`, `soker2017` | abstract | subacromial size and thickness |
| `minkwitz2021` | full (helper), CC BY | bursa wall |
| `feng2022oce`, `kvistedal2009`, `kim2016sasd` | full (R14h); abstract; partial (R14e) | proposed by R14 reports and never registered until now |

Already registered and used: `lakhani2021`, `khatyr2004`, `diridollou2000`, `flynn2011`, `liang2010`, `feng2022oce`, `agache1980`, `niannaidh2012b`, `laiacona2019`, `neumann2018`, `wang2023skin`, `storchle2018`, `choi2023`, `yamada2024`, `kulesh2015`, `wilke2020`, `yamamoto2026`, `kato2025`, `pettenuzzo2025`, `gangi2024`, `moriya2010`, `amadio2013`, `canoso1983`, `chen1987`, `skaf1999`, `daghir2012`, `kim2016sasd`, `fujimoto2023`, `obropta2015thesis`, `itamura2009`, `francalancia2026`.

Named but not registered (no numbers taken): Miles & Lamont 1989; Canoso 1980; van Doesburg 2012 (abstract had no control values); Alexander & Cook 1977.
