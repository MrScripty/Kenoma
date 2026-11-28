# Research round R14: reproducible "computed here" results

Every number the R14 reports mark "computed here", as a script a reader can rerun from the raw
sources. Each script prints the computed value beside the value the report printed. The reports
are in `docs/plans/accurate-arm-baseline/reports/r14*.md`; the cross-round summary, with every
mismatch, is `reports/reproducibility-r13-r14.md`.

**Where the scripts come from.** The round's scratch scripts were kept in the git-ignored
`local/scratch-archive-2026-11-17/r14-1329/`. Each script here is a cleaned, documented version of
the scratch script named in its docstring, rerun and compared with the scratch output and with the
report. Where no scratch script survived (R14c's `calc.py` and `prony.py`, most hand arithmetic,
R14m section 1.5), the script is our reconstruction from the formulas and inputs the report states,
and its docstring says which choices are ours. Helpers that only fetched or summarised papers are
not kept.

**How to run.** From the repository root, with the system Python and the standard library only:
`python3 -I tools/research/r14/<script>.py [arguments]`. One script needs numpy and runs in the
repository's pinned environment instead (`r14k_atlas_census.py`; `.tools/opensim-env`, numpy
2.4.6, recipe in `tools/oracles/README.md`). Every script runs in under a second except the census
(about 15 s).

**Reading the output.** Scripts built on `arith.py` print one line per value, `ok` or `MISMATCH`,
with the computed value and the report's. A value matches when it agrees to the precision the
report printed (half a unit of its last digit) unless the line sets a wider tolerance for a printed
"about". They end with a count and exit with status 1 if anything differs. The ports of whole
scratch scripts print the scratch script's listing first.

**Data.** The atlas meshes are committed (BodyParts3D release 4.0, CC BY 4.0); `atlas_obj.py`
checks each file's sha256 against `models/atlas/bodyparts3d/manifest.json` before reading it. Two
open data sets are downloaded, not committed, into the git-ignored `local/research-data/`: Kolz
2021 (CC BY 4.0, R14m) and MULTIS (CC BY 4.0, R14h). Their fetch commands and checksums are in the
sections below. Nothing share-alike, non-commercial or closed is read.

**Shared helpers:** `arith.py` (check, note, summary), `atlas_obj.py` (checked atlas reader),
`linalg.py` (elimination, least squares, NNLS by support sets), `r14m_lib.py` (R14m's vectors,
fits and builder-frame atlas reading).

## R14m: joint geometry (`reports/r14m-joint-geometry.md`)

Standard library only; run from the repository root with `python3 -I`. `r14m_lib.py` holds the shared
helpers (vectors, Gaussian elimination, normal-equation least squares, `polyfit`, `interp`,
Levenberg-Marquardt, atlas OBJ reading in the builder's world frame). The scratch scripts were numpy;
the ports print the same digits except where noted.

### Inputs

Committed repository files (sha256 at the time of the rerun, 2026-11-17):

| File | sha256 |
|---|---|
| `models/arm/elbow.json` | `0e0d2268fcfb603d1de2e5364ff3410e34efaa634b74a7ffed120d0eee1dbfbd` |
| `models/atlas/bodyparts3d/landmarks.json` | `16e1ad944abb2e34fcb1aa6262fe8b24ff8da9a7864099f621eea3dd9314fac9` |
| `models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3391.obj` (ulna) | `0aad73148e036c980ab24dfa675fcc1f109e5c60d82c12f3696420cf93cb4a98` |
| `models/atlas/bodyparts3d/original/release4.0_isa_obj99/FJ3349.obj` (radius) | `0f824e639b13ea02959734a0d9bd8d7ca67d0b51f531a138d769e1d3b22e0c98` |

`elbow.json` is a builder output: if the builder is rerun, the notch and dish numbers move with it.

Open data set, not committed (download to `local/research-data/kolz2021/`, git-ignored):

- Kolz CW, Sulkar HS, Aliaj K, et al. (2020), *Age-related humerothoracic, scapulothoracic, and
  glenohumeral kinematics during elevation and rotation motions*, Zenodo record 4289456,
  <https://zenodo.org/records/4289456>, doi 10.5281/zenodo.4289456, licence **CC BY 4.0**.
- The record is one zip, `Age_related_shoulder_kinematics.zip`, 151,440,652 bytes, md5
  `4742ea5714893894aa4ead388d3b437f`. The fetch script reads only 120 CSVs (1.1 MB) out of it by HTTP
  range requests: for each of the 20 subjects, the humerus and scapula landmark files and the SA and
  Static `*_biplane.csv` pose files.
- The script prints a sha256 for each file and a manifest hash over the sorted list. The manifest is
  `00f51a6b0769f02e969b0faf47649a760d997009106f49f151da0dd0d8cbfea0`. The files fetched on 2026-11-17
  are byte-identical to the round's copy in `local/scratch-archive-2026-11-17/r14-1329/kolzdata`.

### Scripts, commands and expected output

| Script | Report numbers | Command |
|---|---|---|
| `r14m_kolz_fetch.py` | data for 3.2 | `python3 -I tools/research/r14/r14m_kolz_fetch.py local/research-data/kolz2021` |
| `r14m_kolz_rhythm.py` | 3.2 (table, slopes, shape, static pose, centre path, ball joint); summary 5; test "Scapula at rest"; section 6 CSV rows | `python3 -I tools/research/r14/r14m_kolz_rhythm.py local/research-data/kolz2021` |
| `r14m_notch_dish.py` | 1.3 (notch bins, seating, dish); summary 1–2; section 6 CSV rows | `python3 -I tools/research/r14/r14m_notch_dish.py` |
| `r14m_axis.py` | 1.5 (axis angles, carrying angle, width); section 2 (81°) | `python3 -I tools/research/r14/r14m_axis.py` |
| `r14m_arithmetic.py` | 1.4 SE × √8; 1.0–1.7 mm; 1.6 SD; Kolz Table 1 slope 0.30 | `python3 -I tools/research/r14/r14m_arithmetic.py` |

Each script's docstring has its full expected output. The key lines are below.

- **`r14m_kolz_rhythm.py`** (under 1 s):
  - Ball-joint RMS is 0.37–1.10 mm and \|a\| 0.4–6.1 mm.
  - The bin table matches section 3.2 exactly. For example, upward rotation is −8.3 ± 7.5 at 20° and 45.5 ± 5.5 at 160°. The bin SDs are population SDs (ddof 0), as `np.std` gave them.
  - The 30–150° slope is 0.378 ± 0.053 (0.282–0.463). Under 35 it is 0.362 ± 0.045; over 45 it is 0.393 ± 0.057.
  - The GH slope is 0.624 ± 0.057, a ratio of 1.65. The 20–60° slope is 0.383. The pooled RMS is 3.31 for degrees 1, 2 and 3.
  - Static pose: elevation 14.2 ± 6.5, GH 17.2 ± 7.8, protraction 37.9 ± 11.3, upward rotation −6.3 ± 9.5, tilt −10.4 ± 7.4. Tilt is −13.3 over 45 and −7.5 under 35.
  - The script also prints two lines that disagree with the report:
    - upward rotation + GH falls short of humeral elevation by up to 2.1° (report: within 1°);
    - the end-to-end slope is 0.380 (report: 0.34).
  - Centre path at 30/60/90/120/150°: 7.8 ± 2.9, 29.6 ± 7.8, 47.3 ± 10.5, 63.4 ± 14.0, 80.0 ± 20.7 mm.
- **`r14m_notch_dish.py`** (under 1 s):
  - Notch: 77 points; the builder welds them to 59. Minimum space 0.13 mm.
  - Atlas-pose bins: 0.97, 1.28, 1.32, 1.43, 2.91, 3.96, 4.86, 4.73, 5.36, 5.16 mm.
  - Seated: mean 2.87 mm, RMS 0.56 mm, turn 7.7°, shift 2.0 mm. With turns about the axis removed: turn 6.2°, shift 2.4 mm, same mean and RMS.
  - Dish: 16 points, 4.09–8.28 mm (mean 5.80) from the 11.42 mm cartilage sphere. Its own sphere has radius 19.26 mm (RMS 0.33). The rigid fit runs away, as reported.
- **`r14m_axis.py`**:
  - Axis to the humeral long axis 90.10°; to the ulnar long axis 88.50°.
  - Axis to the epicondylar line 3.51° frontal and 0.79° transverse.
  - Carrying angle 1.32° (humerus) and 1.59° (ulna).
  - Epicondylar width 63.83 mm. The forearm line is at 81.00° to the axis.
- **`r14m_arithmetic.py`**: every line ends `ok`.

## R14a, triceps (`r14a-triceps.md`)

`r14a_arithmetic.py`: every "computed here" value of the report.
- Section 1.3: the ettema1998 mean extension moment arms per head and region at 70, 95 and 120 deg. They average all rows of each specimen, angle and segment with motion `elbow flexion-extension`. The script also gives the trapezoid-rule length change over 70-120 deg and the 1.6 mm spread.
- Sections 2.3-4.1: the fibre-length ratios, the operating range, the PCSA ratio, the articularis cubiti numbers and the radial groove band.
- Input: `reference/measurements/a_ettema1998_table2_elbow_forearm_moment_arms.csv`, sha256 `7fbb50b0b6e1a004e9578bceab19ea2fea3a145d49866a7cd2e7115f2c4763b4`. This is a closed source, kept as cited fact (R14n N64); it is already committed. The other inputs are printed values from the report.
- Command: `python3 -I tools/research/r14/r14a_arithmetic.py`.
- Expected: 51 of 52 match. One mismatch: the 0.62 low end of the 64.5 mm range is 0.61.

## R14b, transverse deformation (`r14b-transverse-deformation.md`)

`r14b_arithmetic.py` covers:
- zhong2008's implied out-of-plane stretch (λ3 1.050; 0.97 engineering);
- the planar bound tables of section 6.1;
- the model's s ≈ 0.14;
- akagi2011's percentage changes;
- the matrix share of fibre stress;
- azizi2017's percentages;
- the E h³/12 bending ratios.

Command: `python3 -I tools/research/r14/r14b_arithmetic.py`. Expected: 38 of 39 match. One mismatch: the group CSA change runs from 0 to +9 %, not the printed "+7 % to 0"; the largest rise is +9.1 % at 2 cm.

`r14b_openarm_load.py` pools the committed `reference/measurements/f_openarm2_biceps_load_change.csv` (sha256 `c4651ceea2f818d0743cc5b4d9cb2f875e891615ec58f0985af4c0b616d9b04d`):
- rows used: `subject value`, both scans usable;
- per load: mean and SD of the mid-belly width and thickness changes, and of the volume change.

That CSV is ours, made by `tools/data/openarm/biceps_shape.py` from OpenArm 2.0 (CC BY 4.0). Command: `python3 -I tools/research/r14/r14b_openarm_load.py`. Expected: 23 of 25 match. Two mismatches:
- the p5 thickness SD is 5.4, not 5.5;
- 7 subjects contribute (3, 4, 5, 6, 7, 9, 10), not 6.

## R14e, bursae (`r14e-bursae.md`)

`r14e_arithmetic.py` covers:
- the 4 ml lens (11 mm over 3.5 cm²);
- hyaluronan, 53 nmol × 401 g/mol = 21 µg (14-29);
- the capsule's secant compliance;
- the V/A gaps;
- the viscous and friction shear;
- the Reynolds squeeze-film table, F = 3πηR⁴ḣ/(2h³), against 100 kPa × area.

Command: `python3 -I tools/research/r14/r14e_arithmetic.py`. Expected: all 28 match.

## R14i, intermuscular sliding (`r14i-intermuscular-sliding.md`)

`r14i_arithmetic.py` covers:
- langevin2011's strain × 2 mm, which gives the slip;
- the SSCT spring G/h and the strength ratio;
- the hydrorelease falls against controls;
- the τ_max bounds of section 3.2;
- the MRE slip ratio table of section 3.3, from |Δu|/A = (Gκ/k_t)/√(1 + (Gκ/2k_t)²);
- the geometric mean, δ*, the tanh tail and the interface force table.

Command: `python3 -I tools/research/r14/r14i_arithmetic.py`. Expected: all 61 match.

One reconstruction is ours: the 2.7 × 10⁶ geometric mean is reproduced only when the low ends of the two ranges are used (1.6 × 10⁶ and 2 × 10⁶). The ranges' geometric centres would give 3.3 × 10⁶.

## R14l, elbow ligaments (`r14l-elbow-ligaments.md`)

`r14l_arithmetic.py` covers:
- the cross-sections;
- the kim2002 and noriego2023 strains;
- the strip stiffness (5.7 N/mm, 12× below structural);
- the 279° ring;
- camp2018's 7.4 mm;
- the posterior bundle's derived failure strain (ratio 1.08, 9.4 %, 13 %);
- the I19 target and missing stiffness;
- the model's 3.1° mean laxity (from `models/arm/ligament-solid-report.md` line 162).

Command: `python3 -I tools/research/r14/r14l_arithmetic.py`. It exits 1 while the mismatches stand. Expected: 34 of 38 match. Four mismatches:
- LUCL at 130° is −3.5 % (46.8/48.5), not −3.6;
- the target total is 4.76 + 7.37 = 12.1°, not 12.2;
- the missing stiffness is 0.086 N·m/°, not 0.087 (rounding);
- the 90° derived medial stiffness has a low end of 14 N/mm (35 N·m/rad at r = 50 mm), not 17. The report's 30° range uses that same rule.

## R14n, closed-licence sources (`r14n-closed-licence-sources.md`)

`r14n_closed_sources.py` merges the round's `closed.py`, `summ.py`, `rows.py` and `plan.py`; the rules are unchanged. `final.py` only formats the change list, so it is not needed.

The script reads the tree of commit `5f0b1479`, the commit the report was written at, straight from git objects (`git ls-tree`, `git cat-file --batch`): nothing is checked out or written. `--commit <rev>` reruns it on another tree.

Inputs at that commit:
- `reference/sources/*.toml`;
- the tracked CSVs in `reference/measurements` and `reference/joints`;
- the tracked texts in models/, crates/, book/src/, `reference/joints/attachments.md` and `reference/muscle-models/`.

Command: `python3 -I tools/research/r14/r14n_closed_sources.py`. It takes several minutes. It checks:
- the class counts and section 2's table;
- every cell of section 4's treatment table;
- the side counts: five sources left without rows, the 23 and 6 cited-fact rows, four header-only tables, ettema1998's 414/90/297 rows, freylaw2012's 120/10, murray2000 table 3's 46/1, and the 401 staging files.

The run takes about 10 minutes and reads 3,826 tracked files. Expected: 55 of 58 values match, and the script exits 1.

Three numbers in the report do not match. In each case the port reproduces the round's own archived scratch output (`items.csv`, `rows.csv`) exactly, so the report's printed numbers are the ones in error:
- Section 4, "keep as cited fact (transcribed, depended on)": 381 rows are read by a test, not 426. The register/spec/book matches are 361, not 316. The row total of 742 is right.
- ettema1998 has 415 rows, not 414. The 90 rows read by the test and the 297 moved local are right.

Every other count matches:
- classes: 255 open, 148 restricted, 314 closed, 616 unknown, 13 mixed;
- 943 entries, 527 of them with rows, 3,251 rows, 89 named with no rows, 327 not named, 243 named in staging;
- every other cell of section 4;
- the five sources that would be left without rows, the four header-only tables, and the 401 staging files.

## R14c: rate-dependent tissue (`reports/r14c-rate-dependent-tissue.md`)

The round's own `calc.py` and `prony.py` were not kept (the `calc.py` in the scratch archive is
R14d's), so `r14c_rate_dependence.py` is our reconstruction from the formulas and printed inputs
the report states. The Prony fit of section 6.3 (NNLS on G′ and G″, relative error) reproduces the
printed weights to 1 Pa with 41 frequencies, 8 a decade, from 0.01 to 1000 Hz; the report does not
state the grid. Gennisson et al. 2010's Table 1 (printed means, used for section 3.3) is written
into the script.

| Command | Runs in | Expected |
|---|---|---|
| `python3 -I tools/research/r14/r14c_rate_dependence.py` | under 1 s | 150 of 156 checks ok; fitted weights 448 4178 2021 1325 828 522 348 104 Pa; exit status 1 because of the six mismatches below |

Mismatches: Klatt 2009's α 0.24–0.29 gives tan δ 0.40–0.49, not 0.39–0.47; tan(0.1π) = 0.3249 is
printed 0.33 (elsewhere 0.325, correctly); the corrected Myoton upper bounds are 0.168 (ζ) and
0.335 (tan δ), printed 0.167 and 0.334; the Voigt tan δ at 13.4 Hz is 0.270, printed 0.271. The
"plateau of 0.45–0.65 kPa" (summary 3) and "0.5–0.7 kPa" (6.1) have no stated method; the Prony
law gives G(20 s)–G(100 s) = 0.49–0.58 kPa and G∞ = 0.45 kPa.

## R14d: tendon viscoelasticity (`reports/r14d-tendon-viscoelasticity.md`)

`r14d_tendon_viscoelasticity.py` is the scratch `calc2.py` ported to the standard library (same
NNLS by support sets, in `linalg.py`; same trapezoid for the QLV relaxation), with the report's
other hand arithmetic added.

| Command | Runs in | Expected |
|---|---|---|
| `python3 -I tools/research/r14/r14d_tendon_viscoelasticity.py` | under 1 s | the `calc2.py` listing (Prony g 0.0733 0.0655 0.0605 0.0610 0.0275, sum 0.2878); 96 of 105 checks ok; exit status 1 |

Mismatches: the 9.1 table's "37–53 % lost in 30 min (Huang at 37 and 22 °C)" mixes stress left
and stress lost; QLV loses 53 % (22 °C) and 63 % (37 °C). `brum2014`'s tan δ range at 500 Hz is
0.003–0.027 if η 1.7 Pa·s is paired with μ 1537 kPa (printed 0.008–0.027, summary 0.01–0.03). A
4 ms channel delay adds 1.3°, not 1.4°, between 0.1 and 1 Hz (1.4° needs 4.3 ms). Rounding only:
Huang 37 °C at 1 Hz 0.106 (printed 0.107); the 37/22 °C ratio 1.195 (1.19); summary weights 0.065
and 0.027 (printed 0.066 and 0.028; the table's 0.0655 and 0.0275 are right); 1 − 1/1.13 = 11.5 %
(11 %); T5 1.0875 (1.087). The T4 relaxation (4.5, 9.1, 10.2 %) reproduces with times counted from
the start of the ramp (our reading; the report does not say).

## R14f: filler tissues (`reports/r14f-filler-tissues.md`)

Inputs: 35 BodyParts3D release 4.0 OBJ files (committed; CC BY 4.0). `atlas_obj.py` checks each
file's sha256 against `models/atlas/bodyparts3d/manifest.json` before reading it and takes the
structure names from the manifest (the scratch script read a `names.txt` it had made from it).

| Script | Report numbers | Command | Expected |
|---|---|---|---|
| `r14f_atlas_void.py` (scratch `slice2.py`) | 1.2 table (14 levels), mid-humerus areas, section 7 CSV rows | `python3 -I tools/research/r14/r14f_atlas_void.py` (under 1 s) | identical to the table, e.g. `z=1183: hull 48.34 cm2 (perim 25.8 cm), union 41.10, muscle sum 38.12, bone 3.24, overlap 0.266, void in hull 7.25 cm2 = 15.0 %` |
| `r14f_arithmetic.py` | 1.1, 1.3 budget, 2 table (nerve, artery moduli), 3.3 energy bounds | `python3 -I tools/research/r14/r14f_arithmetic.py` | 44 of 46 ok; exit status 1 |

Mismatches: the muscle area in 1.3 is 37.9 cm² (union less bone, or muscle sum less overlap),
printed 37.8; the atlas void is 1.8–3.5 times the real fillers (printed "two to three times").

## R14g and R14g2: membranes (`reports/r14g-membranes.md`, `reports/r14g2-fascia-fibres-prestress.md`)

| Script | Report numbers | Command | Expected |
|---|---|---|---|
| `r14g_prestrain.py` (scratch `prestrain.py`) | R14g2 1.2 (cot⁴θ) and 2.3 table | `python3 -I tools/research/r14/r14g_prestrain.py` | identical to the scratch output; 8 mmHg: `pm37` 1.07/1.70/2.36 %, `hoop50` 0.40/0.82/1.49 %, `hoop20` 0.76/1.22/1.78 %, linear 0.76 %; cot⁴ 9.0, 4.16, 3.1, 2.33, 2.02, 1.0 |
| `r14g_septum_width.py` (scratch `septum_width.py`) | R14g2 4.2 table | `python3 -I tools/research/r14/r14g_septum_width.py` | humerus length 309.35 mm, epicondylar width 61.8 mm; widths as the table (0.5: medial 25.4, lateral 12.8) |
| `r14g_arithmetic.py` | R14g 1.1, 2.1–2.5, summary; R14g2 2.2, 4.2, 5.2 | `python3 -I tools/research/r14/r14g_arithmetic.py` | 52 of 53 ok; exit status 1 |

Mismatches: R14g2 summary 2's "1.5–3.5 times the hoop strain" is 1.4–2.7 at 6–12 mmHg with the
same C₄ (`r14g_prestrain.py` prints the ratios); `bonaldi2023`'s upper E·t is 130.5 N/mm (printed
131). R14g2's 42 mmHg at 20 % MVC is 2.1 mmHg per % MVC, below the printed 3–5 (which holds at
10 % MVC).

## R14h: skin (`reports/r14h-skin.md`)

The MULTIS in vivo data (`neumann2018`, CC BY 4.0, <http://archive.simtk.org/multis/>; licence
text at <http://archive.simtk.org/multis/license.txt>) are downloaded, not committed:

```sh
python3 -I tools/data/fat/multis_fetch.py local/research-data/multis
curl -o local/research-data/multis-TestingNotes.txt http://archive.simtk.org/multis/TestingNotes.txt
python3 -I tools/data/fat/multis_parse.py local/research-data/multis local/research-data/multis-TestingNotes.txt \
    local/research-data/multis-trials.csv local/research-data/multis-subjects.csv
python3 -I tools/research/r14/r14h_skin_regression.py local/research-data/multis-trials.csv local/research-data/multis-subjects.csv
```

sha256 of the round's files (the parse of the archived downloads reproduces both CSVs byte for
byte; the live `TestingNotes.txt` had the same hash on 2026-11-17):

| File | sha256 |
|---|---|
| `TestingNotes.txt` | `2036f31cf4d162101b4cf2f829bc1769ec6ea567687c16be50c875927a597480` |
| `trials.csv` | `d92d282381deac6021ea0075c3541dfee7e85df5856c519fb035ef39e0c32c7e` |
| `subjects.csv` | `2e7b6a2a9fa5f85685f8ac0df4629f244fbb050df06e71802f4652915a1bd17f` |

| Script | Report numbers | Expected |
|---|---|---|
| `r14h_skin_regression.py` (scratch `skin_reg2.py`) | 1.2 table, cohort, prediction for the model's man | the ten rows exactly (upper arm 12 sites: n 99, 1.338 (0.193), b₀ 1.2113 (0.0850), −0.0030, −0.1618, +0.0122, R² 0.297, residual SD 0.164); age 20–82 (40.74), BMI 17.3–45.0 (27.1); 1.41 and 1.33 mm |
| `r14h_arithmetic.py` | 3, 4, 7.2, 8.1, 9, 10.2 | 29 of 30 ok; exit status 1 |

Mismatches: Green strain −0.49 is a stretch of 0.14, so the anterior skin's range is 0.14–0.57
(the CSV row says so; the text says 0.45–0.57). The wrinkle wavelength's printed formula has the
moduli inverted: the printed 9–50 mm come from λ = 2πh(E_s/3E_f)^⅓. The 22 → 70 y thinning is
0.15 mm with the unrounded coefficient (printed 0.14). The fibre tangents (printed 78 and 1,560 MPa) are
reproduced to 1–2 % as dσ/dλ of the Cauchy fibre stress; R25b corrected them in R14h to 76 and
1,532 MPa (the default k₁ 0.13 MPa), and R14e's squeeze-film 18 N to 17.45 N (`r14e_arithmetic.py`).

## R14j: integrator and contact numerics (`reports/r14j-integrator-contact-numerics.md`)

`r14j_integrator_spectrum.py` merges the scratch `spec.py`, `damped.py` and `rates.py` and ports
them from numpy to the standard library (3 × 3 elimination; eigenvalues as the roots of the
characteristic cubic). Its printed values equal the numpy scripts' to the digits shown.

| Command | Expected |
|---|---|
| `python3 -I tools/research/r14/r14j_integrator_spectrum.py` (under 1 s) | 13 Hz, 5 ms: kept 0.302/0.299/0.298 against exact 0.286; all three error tables of 2.3; spectral radii of 2.4; steps 3.3/10.3/21.9/44.9; 128 of 130 checks ok; exit status 1 |

Mismatches: the undamped 10.4 Hz block at 5 ms keeps 0.986 (Bossak 0.5) and 0.996 (0.8) per
period, printed 0.985 and 0.997 (the scratch script printed 10 Hz only). The bulk-mode ζ of the
2.4 table (0.009, 0.09) is reproduced as (4/3)ηω / (2(κ + 4μ/3)); the report does not give the
formula.

## R14k: the remaining muscles (`reports/r14k-remaining-muscles.md`)

`r14k_atlas_census.py` is the scratch `r14k/atlas_shape.py` with the report's sums added. It
needs numpy, so it runs in the repository's pinned environment (`.tools/opensim-env`, numpy 2.4.6,
recipe and explicit package list in `tools/oracles/README.md`); porting the voxeliser to the
standard library was not worth its run time.

| Command | Expected |
|---|---|
| `.tools/opensim-env/bin/python -I tools/research/r14/r14k_atlas_census.py` (about 15 s) | the census table, byte-identical to the archived `census.csv` and `census_current.csv`; 44 of 45 checks ok; exit status 1 |
| `.tools/opensim-env/bin/python -I tools/research/r14/r14k_atlas_census.py --csv FJ1504 …` | the census rows of the named files only |

The checks cover summary items 2–4 (volume ratios, 23 and 15 thin surfaces, 2V/A 3.3–4.9 mm,
3,119 and 7,796 cells, 3.7–4.0 times), section 6's cells per round (382, 1,382, 1,305, 3,194,
1,533 and their percentages), section 2's statement that the local copy holds C3–T12 and ribs 1–12
only, and section 4's latissimus and FCU arithmetic. Mismatch: the smallest sliver share among the
35 is the supinator's 0.2447, printed 0.25 in the table (so "25–57 %" is 24–57 %).
