# Reproducibility of the R13 and R14 "computed here" results

Written on 2026-11-17 by one delegated task, for the owner's rule that a public reader must be able
to rerun every step from the raw sources to the results.

**What was done.**
- Every result that the R13 and R14 reports mark "computed here" now has a script in the
  repository: `tools/research/r13/` (3 scripts) and `tools/research/r14/` (26 scripts and 5 shared
  helpers). Each folder's `README.md` gives the inputs (repository files with sha256, or open data
  sets with URL, licence and checksum), the command and the expected output.
- Where the round's scratch script survived (`local/scratch-archive-2026-11-17/r14-1329/`,
  git-ignored), it was cleaned, documented and rerun, and its output compared with the scratch
  output and with the report. Where none survived, the script is a reconstruction from the
  formulas and printed inputs the report states; its docstring says which choices are ours.
- Each script prints the recomputed value beside the printed one (`ok` or `MISMATCH`, to half a
  unit of the printed last digit) and exits with status 1 when anything differs.
- No report, chapter, solver, registry or specification file was changed. No cargo was run: this
  task touched no Rust.

**Tools.** Standard-library `python3 -I` throughout, as `tools/data/` does. One exception: the R14k
atlas census needs numpy and runs in the repository's pinned environment (`.tools/opensim-env`,
numpy 2.4.6, recipe in `tools/oracles/README.md`). The other numpy scratch scripts (R14d's
`calc2.py`, R14j's integrator scripts, R14m's Kolz and notch scripts) were ported to the standard
library; the ports print the same digits.

## 1. Data

| Input | Used by | Licence | Committed? | How to get it, checksum |
|---|---|---|---|---|
| BodyParts3D release 4.0 OBJ meshes, `models/atlas/bodyparts3d/original/release4.0_isa_obj99/` | R14f, R14g2, R14k, R14m | CC BY 4.0 | yes | `atlas_obj.py` checks every file against the manifest's sha256 |
| `models/arm/elbow.json`, `models/atlas/bodyparts3d/landmarks.json` | R14m | ours | yes | sha256 in the R14 README; `elbow.json` is a builder output, so the R14m notch numbers move if the builder changes |
| Kolz et al. 2020 shoulder kinematics, Zenodo 10.5281/zenodo.4289456 | R14m | CC BY 4.0 | no: `local/research-data/kolz2021/` | `r14m_kolz_fetch.py` reads 120 CSVs (1.1 MB) out of the 151 MB zip (md5 `4742ea57…`) by range requests; manifest sha256 `00f51a6b…cfea0`. Fetched again on 2026-11-17: byte-identical to the round's copy |
| MULTIS in vivo thickness XMLs and `TestingNotes.txt`, <http://archive.simtk.org/multis/> | R14h | CC BY 4.0 | no: `local/research-data/` | `tools/data/fat/multis_fetch.py`, then `multis_parse.py`; the parse of the archived downloads reproduces the round's `trials.csv` and `subjects.csv` byte for byte (sha256 in the R14 README); the live `TestingNotes.txt` has the round's hash |
| Committed measurement tables (`a_murray2000_table2…`, `a_ettema1998_table2…`, `f_openarm2_biceps_load_change.csv`) | R13a, R13c, R14a, R14b | as registered (`ettema1998` is a closed source kept as cited fact, R14n N64) | yes | sha256 in the READMEs |
| The repository tree at `5f0b1479` (registry, tables, texts) | R14n | ours | yes (git objects) | read with `git cat-file`; nothing checked out |
| Printed values quoted in the reports (moduli, hysteresis, Prony constants, Gennisson 2010 Table 1, …) | all | cited facts | in the scripts, named by source id | — |

Nothing share-alike, non-commercial or closed was downloaded or committed.

## 2. Results by report

| Report | Script(s) | From | Checks | Result |
|---|---|---|---|---|
| R13a | `r13/r13a_arithmetic.py` | reconstruction (no R13 scratch survived) | 10 of 11 | 1 mismatch |
| R13b | `r13/r13b_damping.py` | reconstruction | 68 of 69 | 1 rounding |
| R13c | `r13/r13c_sliding.py` | reconstruction | 42 of 46 | 1 mismatch (both ends of a range), 2 rounding |
| R14a | `r14a_arithmetic.py` | reconstruction | 51 of 52 | 1 rounding |
| R14b | `r14b_arithmetic.py`, `r14b_openarm_load.py` | reconstruction | 38 of 39; 23 of 25 | 3 mismatches |
| R14c | `r14c_rate_dependence.py` | reconstruction (`calc.py`, `prony.py` lost); the Prony fit reproduces the printed weights to 1 Pa | 150 of 156 | 1 mismatch (both ends of a range), 4 rounding; 1 value with no stated method |
| R14d | `r14d_tendon_viscoelasticity.py` | scratch `calc2.py`, ported, plus hand arithmetic | 96 of 105 | 3 mismatches, 6 rounding |
| R14e | `r14e_arithmetic.py` | reconstruction | 28 of 28 | — |
| R14f | `r14f_atlas_void.py`, `r14f_arithmetic.py` | scratch `slice2.py`; reconstruction | 14 levels identical; 44 of 46 | 1 mismatch, 1 rounding |
| R14g, R14g2 | `r14g_prestrain.py`, `r14g_septum_width.py`, `r14g_arithmetic.py` | scratch `prestrain.py`, `septum_width.py` (outputs identical); reconstruction | 52 of 53, plus the ratios `r14g_prestrain.py` prints | 2 mismatches, 1 rounding |
| R14h | `r14h_skin_regression.py`, `r14h_arithmetic.py` | scratch `skin_reg2.py` (all ten rows identical); reconstruction | 29 of 30 | 2 mismatches, 1 rounding |
| R14i | `r14i_arithmetic.py` | reconstruction | 61 of 61 | 1 reconstruction choice |
| R14j | `r14j_integrator_spectrum.py` | scratch `spec.py`, `damped.py`, `rates.py`, ported | 128 of 130 | 2 small (third decimal) |
| R14k | `r14k_atlas_census.py` (pinned numpy) | scratch `atlas_shape.py` (census byte-identical) | 44 of 45 | 1 rounding |
| R14l | `r14l_arithmetic.py` | reconstruction | 34 of 38 | 2 mismatches, 2 rounding |
| R14m | `r14m_kolz_fetch.py`, `r14m_kolz_rhythm.py`, `r14m_notch_dish.py`, `r14m_axis.py`, `r14m_arithmetic.py` | scratch `kolz*.py`, `notch.py`, `dish.py`, ported; section 1.5 reconstructed | all printed values | 2 mismatches, 1 not unique |
| R14n | `r14n_closed_sources.py` | scratch `closed.py`, `summ.py`, `rows.py`, `plan.py`, merged | 55 of 58 (about 10 min; reads the tree at `5f0b1479`) | 3 mismatches; the port reproduces the round's archived `items.csv` and `rows.csv` exactly |

## 3. Failures: values that do not reproduce

These are the report values a rerun does not give, with the corrected value. The reports were not
changed; an owner or a later report pass should correct them.

| Report, place | Printed | Recomputed | Effect on the conclusion |
|---|---|---|---|
| R13a §2.1, triceps lateral head fibre at 2.7 µm | 9.6 cm | **9.0 cm** (9.3 × 2.7/2.8; the inverse ratio was used) | none: Holzbaur's 11.4 cm still matches neither |
| R13c summary 4, linear-spring shear over 28 mm at 10⁶–10⁷ Pa/m | 26–260 kPa | **28–280 kPa** | none |
| R14b, group cross-section change | "+7 % to 0" | **0 to +9 %** (+9.1 % at 2 cm) | sign of the range's ends |
| R14b, OpenArm pooled load change | 6 subjects; p5 thickness SD 5.5 | **7 subjects** (3, 4, 5, 6, 7, 9, 10); SD 5.4 | none |
| R14c §3.2, Klatt 2009 α 0.24–0.29 as tan δ | 0.39–0.47 | **0.40–0.49** | the thigh-MRE η range 24–29 Pa·s uses 0.39–0.47; with 0.40–0.49 it is 25–31 |
| R14d §9.1, tendon slow relaxation "37–53 % (Huang at 37 and 22 °C)" | 37–53 % lost | **53–63 % lost** (37 % is the stress *left* at 37 °C) | the "about 45 %" composite is low against Huang; Johnson's 46 ± 9 % stands |
| R14d §4, `brum2014` tan δ at 500 Hz | 0.008–0.027 (summary 0.01–0.03) | **0.003–0.027** (η 1.7 Pa·s with μ 1537 kPa was left out) | none: still below 0.045 |
| R14d §3.2, a 4 ms channel delay between 0.1 and 1 Hz | 1.4° | **1.3°** (1.4° needs 4.3 ms) | none |
| R14f §1.3, atlas void against the real fillers | "two to three times" | **1.8–3.5 times** | none |
| R14g2 summary 2, ±37° against the hoop family | 1.5–3.5 times the hoop strain | **1.4–2.7 times** at 6–12 mmHg with the same C₄ | strengthens "the choice matters less" |
| R14g2 §2.2, biceps pressure per % MVC | 3–5 mmHg per % | 3–5 at 10 % MVC, but **2.1** at 20 % | "rises linearly" is not supported by the 20 % point |
| R14h §7.2, anterior elbow skin, Green −0.34 to −0.49 | stretch 0.45–0.57 | **0.14–0.57** (the CSV row has it right) | the compression is much larger; folding conclusion unchanged |
| R14h §7.2, wrinkle wavelength formula | λ = 2πh(E_f/3E_s)^⅓ | **λ = 2πh(E_s/3E_f)^⅓**; the printed 9–50 mm come from this form | formula typo only |
| R14l, LUCL strain at 130° | −3.6 % | **−3.5 %** (46.8/48.5) | none |
| R14l, the 90° derived medial stiffness | low end 17 N/mm | **14 N/mm** (35 N·m/rad at r = 50 mm, the rule the 30° range uses) | widens the range |
| R14m §3.2, "upward rotation + glenohumeral = humeral elevation within 1° in every bin" | within 1° | **within 2.1°** (largest at 80°) | none |
| R14m §3.2, end-to-end upward-rotation slope | −8 → 42° over 14 → 160° (0.34 °/°) | **−8.1 → 46.8° over 16.2 → 160.6° = 0.38 °/°** | "ours is the steeper" against Kolz's 0.30 is stronger, not weaker |
| R14n §4, "keep as cited fact (transcribed, depended on)": rows read by a test | 426 | **381** (the archived scratch output agrees) | none on the treatment; the row total 742 is right |
| R14n §4, same group: register/spec/book matches | 316 | **361** | as above |
| R14n, `ettema1998` rows | 414 | **415** (90 read by the test and 297 moved local are right) | none |

**Rounding only** (the third significant digit or the last printed digit; listed in the READMEs):
R13b 0.38 (0.3855); R13c 1.07 (1.065), 6.3 (6.24); R14a 0.62 (0.61); R14c tan(0.1π) 0.33 (0.325),
ζ 0.167 (0.168), tan δ 0.334 (0.335), 0.271 (0.270); R14d 0.107 (0.106), 1.19 (1.195), summary
weights 0.066 and 0.028 (0.065, 0.027), 11 % (11.5), 1.087 (1.088); R14f muscle 37.8 cm² (37.9);
R14g 131 N/mm (130.5); R14h 0.14 mm (0.15); R14j 0.985 and 0.997 (0.986, 0.996 at 10.4 Hz);
R14k sliver share 0.25 (0.245, so the range is 24–57 %); R14l 12.2° (12.1), 0.087 (0.086 N·m/°).

## 4. Not reproducible as a number, or reproduced only by a choice of ours

- **R13 has no surviving scratch.** All three R13 scripts are reconstructions. R13b's four-term
  Prony series can only be evaluated as printed (the fit was not recorded); Van Loocke's 0.002
  needs an equal split of the five terms; R13c assumes water at 0.692 mPa·s at 37 °C.
- **R14c's scripts are lost.** The Prony fit is reproduced (41 frequencies, 8 a decade, 0.01–1000
  Hz, relative errors: weights to 1 Pa), but the grid is our choice. The "plateau of 0.45–0.65 kPa"
  (summary 3) and "0.5–0.7 kPa" (6.1) have no stated method: the Prony law gives 0.49–0.58 kPa
  over 20–100 s and G∞ = 0.45 kPa.
- **R14d** T4's relaxation (4.5, 9.1, 10.2 %) reproduces with times counted from the ramp's start;
  "7 times too lossy" assumes a 5 ms rise is about 100 Hz.
- **R14h**'s fibre tangents (printed 78, 1,560 MPa) reproduce to 1–2 % as dσ/dλ of the Cauchy fibre stress;
  the report did not define the tangent. R25b corrected them to 76 and 1,532 MPa (dσ/dλ with the
  default k₁ 0.13 MPa, found by R25a), and R14e's squeeze-film 18 N to 17.45 N.
- **R14i**'s geometric mean 2.7 × 10⁶ Pa/m uses the low ends of both ranges; the ranges' centres
  give 3.3 × 10⁶.
- **R14j**'s bulk-mode ζ (0.009, 0.09) reproduces as (4/3)ηω/(2(κ + 4μ/3)).
- **R14m's seated notch is not unique.** Turning the ulna about the trochlear axis leaves every
  space unchanged, so the six-parameter fit has a line of equal solutions: turn and shift depend on
  where the solver stops (7.55° in the scratch run, 7.7° in the port; 6.2° and 2.4 mm with turns
  about the axis removed). Mean 2.87 mm and RMS 0.56 mm are unique and reproduce. The scratch
  centre-path script interpolated frames in time order (undefined for non-monotone input); the port
  sorts by elevation, which moves the path by under 0.4 mm. Summary item 2's "5 to 8 mm from the
  capitellum's bone" is measured to the cartilage sphere, as section 1.3 says.
- **Judgement items** ("about", "of order", readings) were not turned into checks.

## 5. For the owner

1. **Correct the reports, or leave them as records?** The failures in section 3 are small and none
   reverses a recommendation. The ones a reader is most likely to reuse are R14d's relaxation
   range, R14h's anterior stretch, R14c's thigh-MRE tan δ and R14m's end-to-end slope.
2. **Scratch discipline for later rounds.** Two rounds lost their scripts (R13 entirely, R14c's
   `calc.py` and `prony.py`, overwritten by R14d's file of the same name). A rule that research
   tasks write scripts straight into `tools/research/<round>/`, named by report, would remove the
   reconstruction step.
3. **numpy.** One script (the R14k census) uses the pinned OpenSim environment. Porting it is
   possible (about a day's work and a slower run); say if the standard-library rule should be strict.

## Sources

No new sources. Every source used is already cited by id in the R13 and R14 reports; the data
sets are `kolz2021data` (R14m's proposed id), `neumann2018` (MULTIS) and `bodyparts3d-2009`.
