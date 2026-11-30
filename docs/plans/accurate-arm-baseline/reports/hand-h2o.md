# Hand round H2o: every small hand muscle on 2.7 µm; the pulp pinch at one study's measured posture

Lane H, round H2o, 2026-11-29. Base: `feature/accurate-arm-baseline` at `614c3c59` (H2n merged), fast-forwarded. Inputs: `hand-h2n.md`, `hand-h2m.md`, `data-requests.md` 1.H2l–1.H2n and the roadmap, all read. One research helper searched for whole-hand pinch postures and read `massywestropp2023`'s methods (section 2.1). Its downloads are in git-ignored `local/research-data/h2o-helper/`, and none is committed. H2o re-read these sources itself: `jacobson1992` Table I (page image, p. 806), `mirakhorlo2016` Table 2 (PDF text, p. 46), and `goislard2014`'s Table 3.1 and methods (thesis text, pp. 62 and 82–86).

**Labels.**
- *Measured*: a source's number, or a number this round's runs printed (`cargo test --profile measure`, or the scripts named).
- *Derived*: computed from measured numbers by a stated rule.
- *Judged*: no source gives it.

**Timing.** The CPU limit was 45 W throughout. No solver cost or wall time is compared.

**Terms.**
- **Sarcomere length**: the length of a muscle fibre's repeating contractile unit. A fibre's optimal length is its measured length rescaled to a standard sarcomere length; the model uses 2.7 µm, and `jacobson1992` used 2.2 µm.
- **PCSA**: physiological cross-sectional area, a muscle's volume over its fibre length. It sets the muscle's peak force (58.7 N/cm²).
- **Pulp pinch**: the thumb's pad pressed on the index's pad (Massy-Westropp's "2-point" pinch, the model's "tip" pinch). **Three-jaw chuck**: the thumb's pad against the index's and the middle finger's together (Massy-Westropp's "3-point", the norm the model's "palmar" pinch is compared with).
- **Collapse motion**: H2m's Farkas certificate, a virtual motion along which no muscle with capacity lengthens while the pinch's load does work.

## Summary

| Task | Outcome |
|---|---|
| 1. Jacobson-based values on 2.7 µm | **Adopted (derived; `tools/research/h2o/intrinsic_architecture.py --check` passes).** H2n's rule applied to every Jacobson-based hand muscle. Fibre lengths: Jacobson's × 2.7/2.2, pooled with Mirakhorlo's donor 9 : 1. PCSAs: Jacobson's × 2.2/2.7 (a PCSA is a volume over a fibre length), pooled with the donor 9 : 1, × 1.573. Moved: the 6 interossei's and 4 lumbricals' fibre lengths and PCSAs, ADM's fibre length and PCSA, FDM's PCSA, and the PCSAs of APB, OP and both FPB heads (table in section 1.2). The first dorsal interosseous's PCSA (living, `nishikawa2024`) and the adductor's (`valerocuevas2003`) are not Jacobson-based and did not move. |
| 1. One exception | **FDM keeps the donor's 33.6 mm fibre (judged).** The pooled 48.2 mm is longer than FDM's path, which is the same donor's measured line, so the builder refuses it. Data request. |
| 1. Tests | Every value that moved is in section 1.3. The same 8 hand tests fail as on the base, by name and cause. T-F2's distal force falls 30.0 → 24.3 N (+0.7 → −0.0 SD; passes either way). The index's other directions and the grip tests move by at most 0.1 N. T-P4 −1.66 → −1.73 SD; T-P5 −1.61 → −1.66 SD. In T-P3, the key pinch's distal cell rose to 52.4 N (−0.45 SD) but stopped at the 30-round cap, so it is not counted. |
| 1. H1's lumped interossei | **Not changed; a decision for the lead.** H1 sums the seven cadaver PCSAs (6.71 cm², Jacobson at 2.2 µm, unscaled). On H2's rule they sum to 9.20 cm². Bringing H1 to that rule would raise the default grip and move chapter quotes. |
| 2. A whole-hand pinch posture | **Found for the pulp pinch only: `goislard2014`.** Ten right-handed men, 25.5 y, pinching as hard as they could between jaws 5.5 cm apart. Every thumb and index joint was measured in the same hands, with the CMC in Cooney's frame (the model's own). The CMC's pronation and the contact points were not reported. No whole-hand study was found for the key pinch or the three-jaw chuck. Nataraj's angles cannot be used: its Table 1 values are fitted intercepts outside the tested range, and its CMC frame is a calibration block's (section 2.1). |
| 2. The norms are not what the test said | **Found (helper; methods read in full).** Massy-Westropp's "3-point" pinch is a three-jaw chuck (thumb against index and middle). The model's two-digit palmar pinch is therefore **not like for like** with its norm. It is kept failing and marked as such, pending a measured three-digit pinch. Its "2-point" is the pulp pinch, which the model's tip pinch now matches. |
| 2. The pulp pinch at the measured posture | **Built.** Both pads press flat jaws 5.5 cm apart, along one shared line, and meet them by the least change in the study's own SDs. Every joint moved at most 0.74 SD (the CMC's flexion, +5.6°). The CMC ends at 14.4°, inside its range. The thumb MCP's measured 13.5° is held at the chosen +10° range end. |
| 3. Tests | **Pulp (tip) pinch 0.24 kg, −2.58 SD.** It was 0.72 kg on the task-1 model at the old postures, which met only at the CMC's flexion stop. **The new pinch needs no CMC restraint**: no collapse motion, and 2.32 N is held unrestrained. So the old 0.6–0.7 kg leaned on the stop, a fault. The new value is an honest failure. Palmar 0.80 kg (−2.92), key 0.71 kg (−3.29), at the old mixed postures. T-P3 0 of 10 counted; T-P4 −1.73; T-P5 −1.66 SD; `valerio2024` unchanged; T-F2 fails (medial, dorsal, palmar) as before. All fail; none loosened. |
| 3. What binds in the measured posture | The index's long extensors are at their ceilings (ED 32 / 32 N, EI 35 / 35 N), then the thumb MCP's sideways balance (2.5× short at the norm). The demand per newton about the CMC's flexion agrees with Goislard's own inverse dynamics (74.9 against 73.5 mm). About the MCP's sideways axis it is 1.6 times theirs (40.3 against 25.7 mm), from the contact 54° off the thumb pad's centre. In this posture FPB deep sits at 0.64 l₀ (0.34–0.43 before), FPB superficial at 0.80, APB and OP at 0.86. |
| Default | **H1 stays the default.** Only arm.json's `hand` key changed, so no H1 number moved. |

## 1. Every Jacobson-based hand muscle on 2.7 µm

### 1.1 The rule (derived; `tools/research/h2o/intrinsic_architecture.py`)

- **Fibre length.** Jacobson's Table I value × 2.7/2.2, pooled by subjects with `mirakhorlo2016`'s, (9 × J + 1 × M) / 10.
  - Where the donor had two heads and the model one line (the first dorsal interosseous: heads from MC1, 39.6 mm, 2.6 g, and from MC2, 19.6 mm, 2.3 g), the donor's whole muscle is the mass-weighted mean, 30.2 mm.
  - The thenar lines are H2n's (`thenar_fibres.py`, same rule; its check still passes).
- **PCSA.** Jacobson's PCSA = mass / (ρ × fibre length at 2.2 µm). On the model's 2.7 µm it is × 2.2/2.7.
  - Mirakhorlo's PCSAs are already mass / (ρ × optimal fibre length at 2.7 µm) (its eq. 1).
  - The two are pooled 9 : 1 and scaled by 1.573. R41a section 1.3 established 1.573 as a living-to-cadaver *volume* ratio (`hsu2009thesis` 1.56, Mirakhorlo 1.58, `naarding2021` thenar 1.58). A volume ratio does not depend on the normalisation, so 1.573 stays.
  - H2f had derived 1.573 as `nishikawa2024`'s living ACSA over Jacobson's PCSA. On that reading the renormalisation would cancel. R41a showed that ACSA over PCSA is not like for like, so the volume reading is taken.
  - FPB's heads keep the donor's shares (21.0 : 16.5 mm²), as H2h set them.
- **Pennation.** Jacobson's method (Sacks and Roy) includes the pennation cosine and Mirakhorlo's equation does not. Both are taken as printed, as H2h did (judged). The intrinsics carry no pennation in the model.
- **Sex.** `jacobson1992` does not report its donors' sex, and Mirakhorlo's donor is a woman of 87. The sexes cannot be weighted equally; the notes say so.
- **Why the forearm is the reference.** The forearm's peak forces are living volumes over `holzbaur2005`'s 2.7 µm optimal lengths, and the specific tension was fitted on them (H2n section 1.4).

### 1.2 The sources (re-read by H2o)

| Line (model) | Jacobson row | J fibre mm (SD), 2.2 µm | J PCSA cm² | Mirakhorlo row: fibre mm, mass g, PCSA mm² |
|---|---|---|---|---|
| first dorsal interosseous | DI1 | 31.7 (2.8) | 1.50 | 1MC1 39.6, 2.6, 62.1; 1MC2 19.6, 2.3, 110.9 |
| first palmar interosseous (index) | PI2 | 25.0 (5.0) | 0.75 | Palmar Interosseus II 25.6, 1.4, 51.7 |
| second dorsal interosseous | DI2 | 25.1 (6.3) | 1.34 | Dorsal Interosseus 2 19.9, 2.6, 123.5 |
| third dorsal interosseous | DI3 | 25.8 (3.4) | 0.95 | Dorsal Interosseus 3 16.9, 2.0, 112.2 |
| second palmar interosseous (ring) | PI3 | 26.0 (4.3) | 0.65 | Palmar Interosseus III 20.9, 1.3, 58.9 |
| fourth dorsal interosseous | DI4 | 25.8 (3.4) | 0.91 | Dorsal Interosseus IV 18.2, 2.2, 114.2 |
| third palmar interosseous (little) | PI4 | 23.6 (2.6) | 0.61 | Palmar Interosseus V 17.6, 1.2, 64.6 |
| lumbricals 1–4 | Lum1–4 | 55.4, 55.5, 56.2, 50.1 | 0.11, 0.08, 0.08, 0.06 | 78.4, 73.7, 68.8, 61.1 mm; 7.2, 12.8, 11.0, 7.7 mm² |
| abductor digiti minimi | AbDM | 46.2 (7.2) | 0.89 | 37.7, 3.6, 90.4 |
| flexor digiti minimi | FDM | 40.6 (13.7) | 0.54 | 33.6, 0.4, 11.3 |
| APB / OP / FPB (PCSA only) | AbPB / OpP / FPB | | 0.68 / 1.02 / 0.66 | 43.8 / 117.1 / 21.0 + 16.5 mm² |

- Mirakhorlo's DI2 and DI3 rows print origins MC3/MC4 and MC2/MC3, the reverse of the usual anatomy. They were matched by name; their masses, 2.6 and 2.0 g, match Jacobson's 2.65 and 2.01 g.
- Jacobson's text gives the lumbricals' fibres as "40 to 48 mm" and the thenar group's as "34 to 41 mm"; Table I gives 50.1–56.2 and up to 46.2 mm. As before (R41a), the table is used.

### 1.3 Every value that moved (`models/arm/spec.toml [[hand.intrinsics]]`, rebuilt `arm.json`)

| Line | Optimal fibre, mm | PCSA, cm² |
|---|---|---|
| first dorsal interosseous | 31.7 → **38.0** | 2.36 (living; unchanged) |
| first palmar interosseous | 25.0 → **30.2** | 1.18 → **0.95** |
| second dorsal interosseous | 25.1 → **29.7** | 2.11 → **1.74** |
| third dorsal interosseous | 25.8 → **30.2** | 1.49 → **1.27** |
| second palmar interosseous | 26.0 → **30.8** | 1.02 → **0.84** |
| fourth dorsal interosseous | 25.8 → **30.3** | 1.43 → **1.23** |
| third palmar interosseous | 23.6 → **27.8** | 0.96 → **0.81** |
| lumbrical 1 | 55.4 → **69.0** | 0.173 → **0.138** |
| lumbrical 2 | 55.5 → **68.7** | 0.126 → **0.112** |
| lumbrical 3 | 56.2 → **69.0** | 0.126 → **0.110** |
| lumbrical 4 | 50.1 → **61.4** | 0.094 → **0.081** |
| abductor digiti minimi | 37.7 → **54.8** | 1.40 → **1.17** |
| flexor digiti minimi | 33.6 (kept; section 1.4) | 0.78 → **0.64** |
| abductor pollicis brevis | 50.9 (H2n) | 1.03 → **0.85** |
| opponens pollicis | 42.2 (H2n) | 1.63 → **1.36** |
| FPB superficial / deep | 58.4 / 27.1 (H2n) | 0.56 / 0.44 → **0.46 / 0.36** |

The slack lengths follow by the existing rule at assembly (`with_hand`). arm.json's placeholder slacks equal l₀. No lever, attachment, range or other muscle moved.

### 1.4 FDM's fibre (judged)

On the first build with the pooled 48.2 mm, `with_hand` refused the model: "flexor_digiti_minimi's path is shorter than its fibres". Twenty-nine hand tests then could not assemble. FDM's path is the same donor's measured line (`mirakhorlo2016data`, origin and insertion read swapped, R28a), and in her it held 33.6 mm of fibre and 6 mm of tendon. The pooled fibre cannot fit it. FDM therefore keeps her 33.6 mm, and its PCSA is pooled.

Jacobson's FDM has the widest spread in Table I (40.6, SD 13.7 mm), so it is the muscle where the one donor's path and the series' mean are least compatible. Data request: per-limb FDM fibre and muscle lengths.

### 1.5 The tests on this model (measure profile; the base is `614c3c59`)

All of `grasp`, `hand_h2`, `hand_h2k`, `hand_h2_curl` and `hand_h2_grip` were run on the base and on the task-1 model, with output. Every printed line that differs:

| Quantity | Base | Task 1 |
|---|---|---|
| T-F2 distal (`valerocuevas1998`, 24.3 (8.3) N) | 30.0 N (+0.7) | **24.3 N (−0.0)**; the interossei carry less (FDI 34 → 27 N, FPI 69 → 56 N) |
| T-F2 palmar / medial / lateral / dorsal | 37.7 / 2.2 / 11.6 / 4.1 N | unchanged (FDP 104 → 103 N in the palmar pattern) |
| Index abduction at the PIP | 21.7 N (−0.37) | 21.7 N (5° abducted 22.9 → 22.8 N) |
| Relaxed finger curl (tenodesis) | MCP 63.8°, PIP 24.8° … | PIP and DIP +0.1° |
| Tip pinch, CMC free (old postures) | 0.60 kg (−2.41) | 0.72 kg (−2.35); unrestrained 0.35 → 0.29 kg; with the CMC's moment posed: infeasible |
| Palmar pinch | 1.07 kg (−2.80) | 0.80 kg (−2.92) |
| Key pinch | 0.71 kg (−3.29) | 0.71 kg (−3.29) |
| T-P3 (10 cells) | key palmar 15.9, distal 35.7, lateral 7.4; opposition palmar 17.2, distal 17.0, lateral 6.5 N | key palmar **22.3** (2 rounds), distal **52.4 (−0.45 SD, at the 30-round cap)**, lateral 7.3; opposition palmar 19.8, distal 16.0, lateral 6.0 N; the dorsal and medial cells unchanged |
| T-P4 | 7,793 N² (−1.66); abduction 71.2 N | **7,218 N² (−1.73)**; abduction 59.4 N |
| T-P5 | 3,517 N² (−1.61), 45.1 % | **3,274 N² (−1.66), 45.4 %** |
| IP report (li2003, CMC free) F / E / Ab / Ad | 13.4 / 19.0 / 29.9 / 16.7 N | 11.4 / 19.0 / 25.4 / 16.7 N |
| H1 grip, held-wrist grip, Kursa's press, `valerio2024` | | unchanged |

- **T-P3's key distal cell.** It is within 1 SD, but the deflection loop stopped at its 30-round cap without settling, so the value is wherever the iteration stopped. It is not counted as a pass, and T-P3 is 0 of 10.
- **The tip pinch's rise at the old postures (0.60 → 0.72 kg)** rested on the CMC's flexion stop. Task 2 removes that posture.

## 2. Like-for-like pinch postures

### 2.1 What was searched (helper; the chosen study re-read by H2o)

| Source | Read | Subjects (sex) | Pinch, effort, object | Frame | Used? |
|---|---|---|---|---|---|
| `goislard2014` (thesis ch. 3, Table 3.1) | **full (H2o re-read Table 3.1 and the methods)** | 10 right-handed men, 25.5 (3.2) y | pulp pinch, maximal, 6 s, best of 3; jaws 5.5 cm apart; about 66 N per digit | CMC in Cooney's trapezium frame (from MC3 by Cooney's fixed rotation), Euler F/A/P | **yes, the tip (pulp) pinch** |
| `vigouroux2011width` (Domalain thesis ch. 6) | full (helper) | 10, sex not reported | thumb–index hold of 0.5 kg, widths 3.5–7.5 cm, not maximal | Cooney | no (not maximal); it supports 5.5 cm as the strongest width |
| `nataraj2015` | full (helper) | 13 men | pad to pad against elastic bands, under 20 N | own frames from a calibration block | **no longer used for the tip pinch.** Table 1 is the intercepts of quadratics against band number (1–5 tested), extrapolated to 0. The palmar pinch's thumb still uses them (marked) |
| `nataraj2013a` | full (helper, PMC) | 6 (1 F, 5 M) | cyclic tip pinch, no object; Table 2 averaged over the cycle | CMC1 = MC1 relative to the MC2 cluster, zeroed on a calibration block | no. Converting Nataraj's CMC to Cooney's needs the trapezium-to-MC2 rotation and each subject's calibration pose; neither is printed |
| `nataraj2013b` | full (helper) | 5 men | static pad-to-pad pinch, 20 mm span, 1–10 N | as above | no (low force; frame); a cross-check only |
| `shimawaki2020` | full (helper) | 10 men | light tip pinch of 2, 10, 30 mm cylinders, CT | planar bone-axis angles; TMC only as a helical rotation | no (no Cooney CMC); data request |
| Domalain 2011 (J Hand Surg Am 36:1944) | full (helper) | 11, sex not reported | cyclic pulp pinch, no object | Cooney from MC3 | no (no force, thumb in figures) |
| `halilaj2014` | part (helper) | 46 (22 M, 24 F) | key pinch at 80 % on a pinch-meter-like jig, CT | trapezial | no (thumb only; change from unloaded, not posture) |
| Gryson et al. 2023 (J Hand Surg Eur 48:1229); Goislard de Monsabert et al. 2023 (Ann Biomed Eng 51:2453) | abstract | ?; 18 | maximal pinches with a dynamometer; maximal pinch in four wrist postures | — | leads (data requests) |
| Cooney and Chao 1977, Kuo 2009 and 2014, Yokogawa 2004, Lee and Jung 2016 | abstract | | thumb only, workspace, or no CMC | | no |

**`massywestropp2023`'s protocol** (helper; methods and Figs 1 and 3):
- **Subjects:** 250 men and 270 women, 18–65 y (the norms used are 18–25 y).
- **Gauge and posture:** a spring gauge, make and jaw size not stated (it looks like a B&L dial gauge in the photographs: the helper's inference). Positioned "according to the ASHT Clinical Assessment Guidelines"; the angles are not restated.
- **Trials:** one per pinch, verbal encouragement.
- **The pinches:** "2-point" = pincer or pulp pinch; "3-point" = three-jaw chuck and palmar, the thumb against the index **and middle**; lateral = key.
- **Photographs:** 212 participants were photographed pinching (to judge hyperextension), with no angles reported.

### 2.2 The posture (measured; `goislard2014` Table 3.1, pulp-pinch column, mean (SD) degrees)

| Joint | Measured | Model coordinate (sign) | After the pads met | Moved, in the study's SD |
|---|---|---|---|---|
| Thumb CMC flexion | 8.8 (7.6) | `thumb_cmc_flexion` (+) | 14.4 | +0.74 |
| Thumb CMC abduction | −6.2 (8.3) | `thumb_cmc_abduction` (+) | −5.4 | +0.10 |
| Thumb CMC pronation | not reported; `cooney1981` tip pinch 18.7 (9) (judged) | `thumb_cmc_rotation`, less the conjunct rotation | 17.6 (coordinate) | −0.06 |
| Thumb MCP flexion | 4.8 (7.3) | `thumb_mcp_flexion` | 6.5 | +0.23 |
| Thumb MCP abduction | 13.5 (12.1) | `thumb_mcp_abduction`; held at the chosen +10° range end | 10.0 | 0 |
| Thumb IP | 22.4 (23.2) | `thumb_ip_flexion` | 28.0 | +0.24 |
| Index MCP flexion | 58.4 (7.5) | `index_mcp_flexion` | 60.8 | +0.32 |
| Index MCP abduction | −7.9 (8.3) | `index_mcp_deviation` (+ abduction, as H2h took Nataraj's) | −5.6 | +0.28 |
| Index PIP | 4.4 (12.1) | `index_pip_flexion` | 7.8 | +0.28 |
| Index DIP | 24.9 (10.2) | `index_dip_flexion` | 26.6 | +0.16 |

- **Signs.** Goislard's flexion, abduction and pronation are positive, as the model's are. A check: their net muscle moment at the thumb MCP's abduction in the pinch is +1.70 N·m, the sign the model's pinch asks there.
- **The contact** (judged, built in `pulps_across`). Each pulp is H2g's ball, and each presses one of two flat jaws 5.5 cm apart. A held object with two contacts balances only if their pushes share a line, so the line through the balls' centres is the jaws' normal, and the centres lie 55 mm plus two pads' thickness apart along it.
  - At the measured posture the pads are 12.0 mm from that, and the line is 43° from the thumb pad's centre.
  - After the search: 54° round the thumb's pad and 76° round the index's. Where on the pads they pressed was not measured (data request: the jaws' centres of pressure).
- **The search.** The least change is now weighted by each coordinate's measured SD: the minimum-norm step W Jᵀ (J W Jᵀ)⁻¹ miss, with W the squared SDs. The best of the same grid of CMC starts is kept. The palmar and key pinches have no measured SDs from one study, so they keep the plain least change in degrees (equal weights), as before.
- **Where the study differs from the strength source:**
  - subjects: 10 men, against 250 men and 270 women, with the norm pooled with the sexes weighted equally;
  - set-up: an instrumented object 5.5 cm wide, seized and raised at a comfortable height, against a seated spring gauge in the ASHT position with an unprinted jaw gap;
  - trials: best of 3, against 1.
  - Their men pinched about 66 N per digit; Massy-Westropp's young men 6.8 kg, 66.7 N.

### 2.3 The code (`crates/biomech_arm/tests/hand_h2_grip.rs`)

- `PinchPosture` and `measured_pinches()` hold the three pinches' postures, their SDs (when one study gives them), the jaws' gap and the norms. They are shared by `pinch_between_the_thumb_and_the_index_against_the_norms` and the collapse export, so the two cannot drift apart.
- `pulps_across` puts the pulps on two jaws a given gap apart; `pulp_to_pulp` is the zero-gap case.
- `pads_to` takes the moving coordinates' spreads, and `deflected_pinch` re-meets the pads in the same spreads.
- The test prints each move in the study's SDs, and any measured angle held at a range end.
- The palmar pinch's comment and print say it is not like for like.
- No assertion was changed or loosened. The test still asks each pinch for 1 SD of its pooled norm, the pads met, and the contact on the pads' volar halves.

## 3. The tests (measured, measure profile; "base" `614c3c59`, "final" this round's model and test)

| Test | Measured | Base | **Final** | Verdict |
|---|---|---|---|---|
| Tip (pulp) pinch | 5.80 (2.16) kg | 0.60 kg (−2.41), the CMC at its flexion stop | **0.24 kg (−2.58)**, at `goislard2014`'s posture, the CMC at 14.4°, held without restraint (2.32 N unrestrained) | fail (honest) |
| Palmar pinch (not like for like) | 7.50 (2.29) kg | 1.07 (−2.80), abduction yielding 22.6° | **0.80 (−2.92)**, the CMC's flexion yielding −5.1° | fail |
| Key pinch | 8.45 (2.35) kg | 0.71 (−3.29) | **0.71 (−3.29)** | fail |
| T-P3 within 1 SD (`valerocuevas2003`) | 10 | 0 | **0 counted** (key distal 52.4 N, −0.45 SD, at the 30-round cap) | fail |
| T-P4 (`li2004block`) | 20,628 (7,747) N² | 7,793 (−1.66) | **7,218 (−1.73)**; flexion 41.9, abduction 59.4, extension 62.2, adduction 41.9 N | fail |
| T-P5 | 10,700 (4,474) N² | 3,517 (−1.61), 45.1 % | **3,274 (−1.66), 45.4 %** (paper 51.9) | fail |
| `valerio2024` F / Ab / Ad / E | 0.10 / 0.20 / 0.12 / 0.24 rad | 0.439 / 0.469 / 0.784 / 0.515 | unchanged (passive only) | fail |
| T-F2 (`valerocuevas1998`) palmar / distal / medial / lateral / dorsal | 27.9 / 24.3 / 22.9 / 14.7 / 7.5 N | 37.7 / 30.0 / 2.2 / 11.6 / 4.1 | 37.7 / **24.3** / 2.2 / 11.6 / 4.1 | fail (palmar +2.4, medial −2.7, dorsal −2.2) |

**The pulp pinch at the measured posture** (from the test's print):
- **Limits.** ED index 32 of 32 N and EI 35 of 35 N are at their ceilings, with EPL at 64 of 64 N. FPL carries 33 of 158 N.
- **Holding one coordinate (a diagnosis).** Holding any index coordinate lifts the pinch to 4.1 N. Holding the CMC's rotation plus the index's MCP flexion, PIP or DIP lifts it to 9.0 N. Holding any thumb coordinate leaves 2.3 N. **The index binds first** (T-F2's extensor shortfall).
- **The thumb at the norm's 56.9 N:**
  - CMC flexion asks +4.26 N·m and the muscles give +4.71 (enough);
  - MCP abduction asks +2.29 and they give +0.91, **2.5× short** (4.3× at the old posture);
  - MCP flexion asks +1.67 of +4.33;
  - IP asks +0.70 of +1.71.
- **Per newton, against Goislard's own net muscle moments at about 66 N** (derived: their N·cm ÷ 66 N):

  | Coordinate | Model, mm/N | Goislard, mm/N |
  |---|---|---|
  | CMC flexion | 74.9 | 73.5 |
  | MCP flexion | 29.3 | 37.0 |
  | MCP abduction | 40.3 | 25.7 |
  | IP | 12.3 | 9.7 |

  Their muscles held 1.70 N·m of MCP abduction at 66 N, where the model's can give 0.91 N·m at most. Their moments come from their own model (Chao's levers), so this is a comparison of derived values, not a measurement.
- **Fibre lengths in the posture.** FPB deep 0.64, FPB superficial 0.80, APB 0.86, OP 0.86, AdP 1.02–1.05 of l₀. H2n's "implausibly short deep head" (0.34–0.43) was the old posture's.

**The collapse analysis** (`pinch_collapse.py` on the re-exported balances, seg-env's Python):
- **Tip:** **no collapse motion**. 2.32 N is held with no restraint and the same with the CMC's moment posed. The CMC's passive moments in the posture are −0.147 / +0.042 / −0.136 N·m, far from the 1 N·m ends.
- **Palmar and key:** unchanged from H2n. There is a collapse motion (palmar: CMC flexion +0.62, MCP flexion −0.53, MCP abduction −1, IP +0.26; key: +0.56, −0.46, −1, +0.28), and they are held only at the CMC's flexion stop (8.6 and 7.0 N with the CMC's moment posed).

**Reading.**
- The measured whole-hand posture removes H2m's and H2n's posture fault for the pulp pinch: the pads no longer meet only at the ranges' ends, and the thumb's base needs no stop.
- The pinch is lower (0.24 kg), and it now fails for reasons the model can be tested on:
  - the index's extensors (the forearm lane's T-F2 shortfall);
  - the thumb MCP's sideways capacity, half what Goislard's men's net moment implies;
  - the contact place on the pads, which no source gives.
- Under the fault-pass rule the old 0.60–0.72 kg was not a pass to keep, and the new posture is adopted.

## 4. For the owner and the lead

1. **The palmar test compares unlike pinches.** The norm is a three-digit chuck. Replacing it needs the middle finger in the pinch LP and a measured chuck posture (data request). It stays failing and is marked. Should the palmar comparison be retired from the assertion until then, or kept failing as now? (Kept: nothing is loosened.)
2. **H1's lumped interossei** are cadaver PCSAs on 2.2 µm, unscaled (6.71 cm²). On H2's rule they would be 9.20 cm². Raising them would strengthen the default grip and move chapter quotes. This is a lead decision; not changed.
3. **The thumb MCP's measured sideways angle in the pinch, 13.5 (12.1)°, exceeds the chosen ±10° range**, and Cooney's in-vivo arc is 19 (8.8)°. The range is chosen; a measured sideways range would replace it. The LP leaves the MCP's passive moment out, so the clamp passes no force.
4. **FDM** keeps the donor's fibre (section 1.4).
5. **Next for the pinches:**
   - the index's extensors (T-F2);
   - the thumb MCP's sideways capacity (APB and FPB levers against angle, `wu2009thumb`; H2n's item);
   - the jaws' centres of pressure from Goislard's group, to place the contacts;
   - a whole-hand key pinch and a three-jaw chuck.

## 5. Checks

Measure profile only, 45 W.

**Workspace** (`cargo test --profile measure --workspace --no-fail-fast`, the final model before the hand-back merge): **1,501 passed, 33 failed, 128 ignored**, the same counts as H2n. The 33 failures are H2n's 33 by name and cause:
- `atlas_arm` ×3 (Frey-Law; Pinter ×2);
- `atlas_forearm` ×7; `atlas_shoulder` ×1;
- `carpus_round4` (ECU); `carpus_round5` (FCU at 20°); `carpus_round6` ×2;
- `flexor_sharing` ×4;
- `grasp` ×2;
- `hand_h2` (T-F2);
- `hand_h2_grip` ×5 (the pinches, T-P3, T-P4, T-P5, `valerio2024`, with H2o's numbers in section 3);
- `joint_round20` ×2; `nerves` ×2;
- `biomech_labs::arm_catchup` (the bent-wrist grip);
- `kenoma_desktop::headless::every_lab_renders_as_a_whole_window` (environmental).

No test is new, none was loosened and none was re-pinned.

**Other checks:**
- `cargo clippy --profile measure -p biomech_arm -p arm_builder --all-targets -- -D warnings`: clean. `cargo fmt --check`: clean.
- `arm_builder --check`: passes. `--volume --check`: not run (the volume does not read the hand).
- `python3 -I tools/research/h2o/intrinsic_architecture.py --check models/arm/spec.toml`: 0 differences. `python3 -I tools/research/h2n/thenar_fibres.py --check models/arm/spec.toml`: 0 differences.
- `pinch_collapse.py` on the final model's exported balances (section 3).
- `python3 tools/book/sources.py check`: 2,510 sources ok.
- `./book/build.sh`: built. `node tools/labcheck/labcheck.mjs`: 113 laboratories, 0 failed.
- Proofs: not touched.

## Sources

**New** (`reference/sources/hand-h2o.toml`):
- `goislard2014` (citation and DOI checked by the helper against Crossref; read through the thesis);
- `shimawaki2020` (CC BY 4.0);
- `vigouroux2011width`.

**Updated notes:** `nataraj2015` (Table 1 is fitted intercepts) and `massywestropp2023` (the protocol; "3-point" is three digits).

**Used, already registered:** `jacobson1992`, `mirakhorlo2016`, `hsu2009thesis`, `naarding2021`, `nishikawa2024`, `holzbaur2005`, `cooney1981`, `chao1989`, `valerocuevas2003`, `valerocuevas1998`, `li2004block`, `valerio2024`, `kalshoven2024`, `nataraj2013a`, `nataraj2013b`, `halilaj2014`.

**Read by the helper, not registered (leads):**
- Domalain et al. 2011 (J Hand Surg Am 36:1944, PMC3226898);
- Shen et al. 2012 (Gait Posture 36:643, the calibration block);
- Goislard de Monsabert et al. 2023 (Ann Biomed Eng 51:2453, abstract);
- Gryson et al. 2023 (J Hand Surg Eur 48:1229, abstract);
- Kuo et al. 2009 and 2014; Yokogawa and Hara 2004; Lee and Jung 2016; Cooney and Chao 1977.

**After merging the base** (`60b180d5`: neurovascular round 4): conflicts arose only in the append-only ledger and book-pass files, and both sides were kept. `arm_builder --check` passes. The hand tests (`grasp`, `hand_h2`, `hand_h2k`, `hand_h2_curl`, `hand_h2_grip`) give 29 passed, 8 failed and 3 ignored, the same 8 as before the merge. Sources: 2,510 ok. The book builds. The full workspace was not re-run after the merge.
