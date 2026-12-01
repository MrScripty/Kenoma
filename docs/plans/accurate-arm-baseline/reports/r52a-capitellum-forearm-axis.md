# R52a: the capitellum's centre against the forearm's rotation axis, measured on MULTIS CT

Written on 2026-11-30 by research lane R52a, on branch `worktree-agent-aa0a05ab50fa80939`, fast-forwarded to `feature/accurate-arm-baseline` (J24 merged). This was a research and measurement lane: no Rust, book or proof file was changed. Cargo was used once, to build the mean-bones variant for section 3. The power limit was 45 W, with other lanes running; no wall times are compared.

**Helper.** One research helper read the literature and wrote no files. Its readings are marked "(helper)".

**Labels.**
- **Measured**: a published measurement with its registry id, or a reading made here on the MULTIS CT bones (`tools/research/r52a/`).
- **Derived**: arithmetic here.
- **Judged**: a reading that no number states.

**Words.**
- **C**: the capitellum's centre, the centre of a sphere fitted to the capitellum's bone surface.
- **Forearm axis**: the line the radius turns about. It is built here by the standard construction: from the radial head's centre to the ulnar head's centre or fovea (`hollister1994`, `vanloon2025`).
- **Offset**: C less its nearest point on the axis. Front to back is **+ anterior**, and side to side is **+ lateral**, in a frame fixed to the humerus and the ulna.
  - J24 said "C 1.5 mm behind the axis". Here that is −1.5.
  - The MRI studies say "the radius X mm behind C". Here that is roughly +X, though they draw a line along the radius, not the axis.
- **Sexes equal**: the mean of the women's mean and the men's mean (owner, 2026-11-29). The SD given is that of the equal mixture of the two groups.

## Summary

1. **Measured on nine donors.** The donors are the MULTIS in vitro arms (`multis-simtk`, `schimmoeller2020`): 4 F and 5 M, 39–65 y, cadavers, elbows straight, no muscle load. The measurements use our committed own-mesh stage 1 bones; no scan was read.
   - **C lies +0.33 ± 1.94 mm anterior and +0.68 ± 0.77 mm lateral of the forearm axis (sexes equal).**
     - Women: +1.59 ± 1.21 anterior, +1.17 ± 0.46 lateral (n 4).
     - Men: −0.93 ± 1.69 anterior, +0.20 ± 0.71 lateral (n 5).
   - **Distance from the axis.** C lies 1.83 mm from the axis on average (sexes equal; range 0.76–3.61 mm).
   - **With `oki2019`'s offset.** If the kinematic axis is taken 0.4 mm behind the radial head's centre (`oki2019`, abstract), the front-to-back reading becomes +0.73 mm (derived).
2. **The readings repeat well. The spread is between donors.**
   - **Two capitellum fits** (window and patch): front to back, the within-donor SD is 0.25 mm and the repeatability coefficient 0.70 mm. Side to side the within-donor SD is 0.73 mm.
   - **Two radial-head-centre readings** (slices square to the proximal radius, and slices square to the head's own axis): 0.21 mm front to back, 0.32 mm side to side.
   - **The distal point** (ulnar head against dome) changes the result by 0.10 mm or less.
   - **The side-to-side direction** (three choices) changes it by 0.15 mm or less.
   - **So the 1.9 mm SD between donors is anatomy or posture, not reading error.**
3. **The model's atlas placement is off, most of all side to side.**
   - **The seated atlas.** The model's own C and axis (`elbow-seated.json`) put C at **−1.61 anterior, +3.27 lateral** (J24's 1.5 mm behind). That is −1.0 SD front to back and **+3.4 SD** side to side from the donors. C lies 3.64 mm off the axis, against 1.83 mm measured.
     - By this lane's rules applied to the atlas bones, the atlas reads −2.31 / +2.16.
   - **The mean-bones variant.** Its own reading is **+0.12 / −0.33** (−0.1 SD / −1.3 SD), with C 0.35 mm off its axis. By this lane's rules it reads +0.98 / −1.09.
4. **The open literature has no measurement of the axis against C front to back** (helper; confirmed closed through OpenAlex).
   - `galik2007` (abstract only, 13 cadaver arms at 90°, tendon-driven) gives the axis 1.4 ± 1.9 mm medial of C, which is C lateral of the axis. That agrees with the +0.68 ± 0.77 mm measured here.
   - The radiological studies put the radius 0.4–1.8 mm behind C: `schamberger2024`, `vieider2026`, `sandman2016`, and `geyer2025` in pronation. They agree in sign with the donors' +0.33 / +0.73, but they read a line along the radius, not the axis.
   - The closed full texts (Galik, Oki, Hackl) are listed in `data-requests.md` 1.R52a. Nothing was sent.
5. **What a joints round should change** (section 4).
   - **(measured)** Seat the forearm axis so that C lies at the donors' mean against it.
   - **(derived)** That cuts C's distance from the axis from 3.6 to about 0.8 mm. The dish's 18.9° tilt then falls to about 4°.
   - **(judged)** The rim pre-load through rotation shrinks with that distance.
   - **The owner's neutral-fit rule (2026-11-17).**
     - The CT evidence does not contradict it.
     - It cannot say in which rotation the joint is most congruent: the cadavers carry no muscle load, and the trend with rotation is not resolved.
     - The pre-load comes from the atlas placement, not from the rule.
     - With the measured placement, the choice of fit rotation matters about half as much: the aim point moves 2.3 mm against 4.5 mm over ±77° (derived).
     - **Judged: keep the rule. Correct the placement first, then ask the owner whether the rule still matters.**
6. **A finding for the lead: the mean-bones variant no longer builds on the current branch.**
   - The builder stops with "`elbow-druj.json` was fitted on another seat of the elbow". J24 changed the seat, so own-mesh stage 4a's DRUJ fit is stale.
   - Its `elbow-seated.json` is written before that check, and was read here. The variant also keeps its own play offset of 0.60 mm, not J24's 0.4 mm.

## 1. The measurement on the MULTIS donors (task 1)

### 1.1 Method

Script: `tools/research/r52a/capitellum_axis.py`. It runs in about 2 minutes:

```
.tools/seg-env/bin/python -I tools/research/r52a/capitellum_axis.py <root> [--variant models/arm/variants/mean-bones] [--write]
```

Its outputs are `out_tables.txt` and `out_capitellum_axis.json`.

**Inputs.**
- The committed own-mesh stage 1 surfaces (`models/imaging/multis-invitro/bones/d<donor>_*.ply`: our segmentation, CT world frame, mm).
- Stage 1's per-donor JSON: sex, age, the humerus's ISB frame, the epicondyles, and the rotation proxy.
- The surfaces are sampled about 0.4 mm apart.
- No image or scan is read or committed.

Every rule is constructed here; no paper defines this measurement.

| Part | Rule |
|---|---|
| Radial head centre, **wall** (primary) | Slices 0.5 mm thick, 2.5–7.5 mm below the radius's top, square to the proximal radius's principal axis (the proximal 16 %: `oki2019`'s morphological axis). In each slice, a circle is fitted to the outermost points (6° bins, trimmed at 0.5 mm). The centre is the mean of the slices' centres. |
| Radial head centre, **wallh** (repeat) | The same, with slices square to the head's own axis (the normal of the dish rim's plane), 3–8 mm below the rim. |
| Dish centre (a different landmark) | The circle through the most proximal point beyond 70 % of the radius in each of 36 sectors (R24b's rim rule). On these heads that is the dish's edge, 7–10 mm in radius. |
| Distal point, **head** / **dome** | **Head**: circle fits to the ulnar head's outline 3–9 mm above its tip. **Dome**: joint round 13's central dome, standing for the fovea. |
| C, **window** (primary) | Sphere fit, refitted on the points within 1.5 mm, then 1.0 mm, of the last sphere. Points are restricted to −20° to +110° from distal towards anterior (R24b's window), and to ±0.75 head radii of the radial head's centre side to side. The fit starts 11 mm above the humerus point the radial head faces. |
| C, **patch** (repeat) | The same band fit, on the humerus within 14 mm of that point, with no angular window. |
| Side to side | **flexion**: R24a's surface-of-revolution flexion axis. **ct**: the line from C to the trochlear groove's centre. **tew**: the epicondyles. Each is made square to the axis. Front to back is the axis crossed with side to side, pointing anterior. |

### 1.2 Per donor (primary reading: window / wall / head, flexion frame)

| Donor | Sex | Age | Rotation proxy (0° = supinated, ~90° = neutral) | Capitellum r: window / patch / stage 1 (mm) | Head r (mm) | **Anterior** | **Lateral** | C above head centre along axis |
|---|---|---|---|---|---|---|---|---|
| 004 | F | 56 | 23.9° | 10.57 / 10.84 / 11.39 | 10.47 | +0.97 | +0.50 | 14.1 |
| 005 | M | 65 | 19.9° | 11.00 / 10.42 / 11.05 | 9.79 | +0.45 | +1.05 | 15.6 |
| 006 | M | 55 | 70.0° | 12.75 / 12.02 / 12.26 | 11.43 | −0.46 | +0.80 | 16.5 |
| 007 | F | 55 | 60.5° | 9.53 / 9.61 / 9.97 | 9.42 | +1.67 | +1.25 | 12.7 |
| 008 | F | 62 | 55.5° | 11.46 / 10.37 / 11.42 | 11.22 | +0.48 | +1.33 | 15.3 |
| 009 | M | 44 | 36.1° | 13.48 / 11.81 / 13.48 | 12.04 | −3.51 | +0.08 | 16.7 |
| 010 | F | 44 | 110.6° | 8.35 / 9.04 / 9.47 | 8.55 | +3.25 | +1.58 | 14.1 |
| 011 | M | 46 | 104.4° | 11.45 / 11.26 / 11.45 | 11.87 | +0.52 | −0.55 | 14.5 |
| 012 | M | 39 | 85.3° | 13.22 / 12.36 / 13.03 | 13.36 | −1.65 | −0.38 | 17.0 |

- **Fit quality.** The window sphere's rms is 0.23–0.37 mm.
- **Agreement with stage 1.** Its radius agrees with stage 1's voxel fit to within 1.1 mm (R24b's rule on the labels).

### 1.3 Pooled, sexes equal

| Reading | Anterior (mm) | Lateral (mm) |
|---|---|---|
| **Primary (window / wall / head, flexion)** | **+0.33 ± 1.94** (F +1.59 ± 1.21, M −0.93 ± 1.69) | **+0.68 ± 0.77** (F +1.17 ± 0.46, M +0.20 ± 0.71) |
| Patch fit | +0.41 ± 1.88 | +0.03 ± 1.29 |
| Head's own-axis slices (wallh) | +0.23 ± 2.15 | +0.95 ± 0.71 |
| Dome for the distal point | +0.38 ± 1.94 | +0.73 ± 0.77 |
| C–T or epicondylar side axis | +0.29 / +0.28 | +0.72 / +0.65 |
| Axis 0.4 mm behind the head's centre (`oki2019`, derived) | +0.73 ± 1.94 | +0.68 |
| *Dish centre in place of the head's centre (a different landmark)* | *+1.21 ± 1.76* | *−0.62 ± 0.82* |

- **The dish is off-centre.** The dish centre lies 0.9 mm behind and 1.3 mm lateral of the head's centre on average, but varies by up to 2.5 mm with each donor's rotation. It is not the construction's point; it is shown because a line through the dish reads C further forward.
- **Sex and size cannot be separated.** The front-to-back reading correlates with the radial head's size (r = −0.81, n 9). The women's arms are the smaller, so with nine donors sex and size cannot be told apart (judged). The owner's rule weights the sexes equally, as above.

### 1.4 Repeatability

| Pair (same donor) | Quantity | Mean difference | Within-donor SD | Repeatability coefficient | Largest |
|---|---|---|---|---|---|
| Capitellum: window − patch | anterior | −0.08 | 0.25 | 0.70 | 0.87 |
| | lateral | +0.71 | 0.73 | 2.01 | 2.37 |
| Head centre: wall − wallh | anterior | +0.10 | 0.21 | 0.57 | 0.76 |
| | lateral | −0.28 | 0.32 | 0.89 | 1.13 |
| Distal point: head − dome | anterior / lateral | −0.05 / −0.04 | 0.10 / 0.06 | 0.28 / 0.16 | 0.20 |
| Side axis: flexion − ct / tew | anterior | +0.04 | 0.05 / 0.09 | 0.14 / 0.25 | 0.24 |

**Reading (judged).**
- **Front to back is well determined.** The two fits of a sphere to a capitellum that is not a sphere agree best front to back, which is the quantity at issue.
- **Side to side is weaker.** The patch fit, without a window, reaches onto the capitellum's lateral slope and pulls C 0.7 mm medial.

### 1.5 Limits

- **Cadavers, not living arms.** The arms are cadaveric, aged 39–65, straight, and unloaded. Muscle tone and active rotation move the radial head 1–2 mm on the ulna (section 2), and none acts here.
- **Rotation.** The donors were scanned at 20–111° of the rotation proxy. The front-to-back reading rises by +1.7 mm per 90° (r = 0.32, n 9), which is not resolved and is confounded with size: the most pronated donor (010) is the smallest. The reading at about 90° (neutral) is +0.70 mm.
- **Flexion.** C lies 1.9–4.3 mm from R24a's fitted flexion axis (that fit's rms is 1.1–2.0 mm), and the C-to-groove line lies 3.5–12° from it.
  - If C is really off the flexion axis, the reading would change with flexion by up to about that distance times the change in angle.
  - These are straight elbows. The model holds C on its flexion axis by construction, so its reading does not change with flexion.
- **Bone, not cartilage.** The surfaces are bone, smoothed with a 0.5 mm Gaussian. The model's capitellum ball is centred where its bone ball is, so the comparison is like for like.
- **The ulnar head's circle radii (5.0–9.1 mm) are rough.** The distal point barely matters: C lies 13–17 mm above the head's centre, about 230 mm from the wrist, so a 1 mm error at the wrist moves the reading at C by about 0.06 mm (derived).

## 2. The open literature (task 2)

The helper's searches used Europe PMC, PubMed, PMC and OpenAlex; full texts were read where open.

| Source | Subjects; method | Reading | Read |
|---|---|---|---|
| `galik2007` | 13 cadaver arms, sex not given; 90° flexion, rotation driven by pronator teres and biceps tendons, video markers | The mean screw axis passed "1.4 ± 1.9 mm medial to the center of the capitellum and through the center of the ulnar head", unchanged when the annular ligament was cut. The head travelled 2.1 mm front to back and 1.6 mm side to side. Cutting the ligament raised the travel by 24 % front to back and 44 % side to side (J24's text had these the other way round). The direction is not in the abstract. | abstract; closed |
| `oki2019` | 10 living, sex not in abstract; 4-D CT | Axis 0.0 mm radial and 0.4 mm posterior of the head's centre; 2.0 mm radial and 1.2 mm volar of the fovea | abstract; closed |
| `matsuki2010` | 10 forearms of 5 men; fluoroscopy at about 45° flexion | Axis through the head's centre, and through the ulnar head 1.9 ± 0.7 mm posterior of its centroid (at C about 0.1 mm, derived) | abstract (helper) |
| `tay2010`, `hollister1994` | CT in 4 positions (5 volunteers); fresh cadavers | The axis runs from the radial head to the (dorsal) ulnar head, constant with flexion; no numbers | abstract |
| `vanloon2025` | 8 cadavers (7 F, 1 M), CT in 7 rotations | The landmark axis is within 0.51 mm and 0.38° of the helical axis; the capitellum is not reported (full text refused automated fetch this time) | J24 helper: full |
| `baeyens2006` | 3 F, in vivo CT, active, elbow straight | The head's centre moves 1.96 ± 0.24 mm, from posterior on the ulna in supination to anterior in pronation | abstract |
| `kim2011` | 12 elbows, static CT | 1.17 mm mean translation | abstract |
| `omori2016` | 12 elbows, in vivo CT, straight | From supination to pronation the head moves anteriorly, proximally and laterally against the humerus; contact area largest in pronation | abstract (helper) |
| `shiode2024` | 10 M, 20 limbs, biplane fluoroscopy | The radius moves 1.8 ± 0.8 mm along the axis; no front-to-back slide, no capitellum offset | full (helper) |
| `hackl2015rcl` (new) | 30 unstable, 30 stable elbows, MRI | Radiocapitellar line cut-offs 1.2 mm and > 2 mm. Stable 1.3 ± 1.0 mm (quoted in `geyer2025`); all scans in extension and supination | abstract (helper); closed |
| `geyer2025` | 10 M / 10 F per group; MRI | The line is drawn on the sagittal slice through the head's centre, along the head's midline and "the long axis of the proximal radius" to the capitellum's centre. Normal medians: extension 2.4 (supination) and 0.7 mm (pronation); 30° flexion 2.5 and 0.9 mm. Pronation is more congruent (P < .001); flexion makes no difference | full (helper) |
| `vieider2026` | 40 control elbows, 20 M; MRI in extension, 90° supination | 0.7 ± 1.2 mm (Hackl's construction) | full (helper) |
| `sandman2016` | 31 F / 20 M, radiographs | At 90° flexion: neutral −2 ± 5 %, supination +1 ± 6 %, pronation +1 ± 5 % of the capitellum's diameter (+ = head anterior) | J24 helper |

**Reading (judged).**
- **No study measures the axis against C front to back.** Galik's abstract measures side to side only. This lane's CT reading is the only front-to-back value found for the axis itself.
- **Side to side, two methods agree.** Galik's tendon-driven cadavers put C 1.4 ± 1.9 mm lateral of the axis, and the CT donors put it 0.68 ± 0.77 mm lateral. The model's 3.27 mm lies outside both.
- **Front to back, the line studies agree only in sign.**
  - The line studies put C 0.7–2.4 mm in front of a line along the proximal radius in supination, and 0.4–0.9 mm in pronation, in living arms.
  - The donors' +0.33 mm against the axis (+0.73 mm with Oki's offset) agrees in sign but is smaller.
  - The neck line is not the axis: J24's 7.2° cone. So no direct comparison is made.
- **The anterior slide under muscle load.**
  - The in vivo data (`baeyens2006`, `omori2016`, Nakamura 1999, abstract only) and Galik's tendon-driven cadavers all move the head about 2 mm on the ulna, forward in pronation where a direction is given.
  - This lane's unloaded cadavers cannot show that slide. Galik's direction under muscle load is in the closed full text.

## 3. Compared with the model (task 3)

| Arm | Anterior | Lateral | Distance from axis | Against the donors (sexes equal) |
|---|---|---|---|---|
| Donors (measured) | +0.33 ± 1.94 | +0.68 ± 0.77 | 1.83 | – |
| **Atlas, the model's own C and axis** (`elbow-seated.json`; play offset 0.40 mm) | **−1.61** | **+3.27** | 3.64 | −1.0 SD; **+3.4 SD** |
| Atlas, this lane's rules on the seated atlas bones | −2.31 | +2.16 | 3.16 | −1.4 SD; +1.9 SD |
| **Mean-bones variant, its own C and axis** (play offset 0.60 mm) | **+0.12** | **−0.33** | 0.35 | −0.1 SD; −1.3 SD |
| Mean-bones variant, this lane's rules | +0.98 | −1.09 | 1.47 | +0.3 SD; −2.3 SD |

**Reading (judged).**
- **The atlas is wrong in both directions, most of all side to side.**
  - Front to back it lies 1.9 mm behind the donors' mean, at the edge of one SD.
  - Side to side it lies 2.6 mm lateral, 3.4 SD out.
  - J24's "about 2.5 mm off" front to back came from the line studies. Against the axis itself the front-to-back error is smaller, but the side-to-side error, which J24 thought within 1 SD of Galik, is the larger.
- **The mean bones sit near the measured mean.** That is expected, since they are the same donors averaged. Their own seat puts C 0.35 mm from the axis, and their dish tilts 3.8°.
- **Why this lane's rules and the builder's differ by about 0.7–0.9 mm on the same bones.** The builder fits its capitellum ball on its own 85 points. Its axis also sits 0.4–0.6 mm off the head's centre (the play). That is the scale of a modelling choice, not of the anatomy's spread.

## 4. Proposal for a joints round (task 4)

1. **(measured) A like-for-like check.** C against the seated forearm axis, built from the model's own C, axis and flexion axis as `model_offset` does.
   - **Target**: the donors' mean, +0.33 mm anterior and +0.68 mm lateral (sexes equal; n 9; 4 F, 5 M).
   - **Band**: ±1 SD (±1.94 and ±0.77 mm) (judged).
   - **Results today**: the default atlas fails side to side. The mean-bones variant passes front to back and fails side to side by 0.24 mm.
2. **(derived) Re-seat the atlas forearm so C lies at that mean.** That means moving the axis 1.9 mm forward and 2.6 mm medial, relative to C.
   - **The radius cannot just be slid.** It sits in the ulna's radial notch, and the seat moves it only along the axis. So the change belongs in the ulna's seat on the trochlea, or in where the axis's proximal point is put on the radial head, or in both. Choosing between them is the round's job (judged).
   - **Two simpler routes.**
     - Adopt the mean-bones variant's placement (own-mesh stage 3), whose C is already within 0.35 mm of its axis.
     - Carry the donors' mean offset into the builder as a seat target.
3. **(derived) What follows from the re-seat.**
   - **The dish tilt.** It falls from 18.9° to about 3–4°. On the variant, C 0.82 mm off the head's line gives 3.8°. That is near the measured neck angle (5.1 ± 2.2°, `velasquezgarcia2026`) and the head-on-neck angle (4.2–9.8°).
   - **The aim point.** With C at the measured 1.83 mm from the axis, the dish's aim point moves 2.3 mm over ±77° of rotation, against 4.5 mm now (2·d·sin 38.5°).
   - **The pre-load (judged).** J24's rim pre-load in pronation, and with it Kahmann's invalid radial head and the backward head travel, should fall by about half. This needs a confirming run, which is not done here.
4. **(judged) The owner's neutral-fit rule (2026-11-17) stays.**
   - **The CT evidence does not bear on it directly.**
     - Cadavers without muscle cannot show in which rotation the joint is most congruent.
     - The trend with rotation is not resolved (r = 0.32).
     - `geyer2025` and `omori2016` (living) favour pronation; `sandman2016` at 90° shows no difference.
   - **What it does show.** The pre-load J24 traced comes from C's distance from the axis (atlas placement). With the measured placement, the fit rotation matters about half as much.
   - **Suggested question for the owner:** "Once the forearm axis is re-seated to the measured capitellum offset, do you want to keep fitting the dish at neutral rotation, or fit it least-squares over the measured arc? With the measured placement the difference is about half what J24 saw."
5. **(measured, lead) Rebuild the variant's fits.** Re-run own-mesh stage 4a's DRUJ fit (`tools/research/ownmesh4/README.md`) so the mean-bones variant builds again on J24's seat.

## 5. Checks

- **`python3 tools/book/sources.py check`**: 2,631 sources ok (one new).
- **The script** re-runs to the committed `out_tables.txt`.
- **Not run.** No Rust, book, laboratory or proof file changed, so the workspace tests, clippy, `book/build.sh`, labcheck and the proofs were not run.
- **Builder.** `arm_builder` was built once (measure profile, own `target/`) only to write the variant's files. It stopped at the stale DRUJ fit (summary item 6), and nothing it wrote is committed.

## Sources

| Id | Citation | Read | Used for |
|---|---|---|---|
| `hackl2015rcl` (new) | Hackl M et al. 2015, J Hand Surg Am 40(7):1428, doi 10.1016/j.jhsa.2015.04.029 | abstract (helper); closed | the radiocapitellar line's construction and cut-offs |
| `multis-simtk`, `schimmoeller2020` | MULTIS in vitro CT, CC BY 4.0 | data, via own-mesh stage 1 | the nine donors |
| Registered before | `galik2007`, `oki2019`, `vanloon2025`, `hollister1994`, `tay2010`, `matsuki2010`, `baeyens2006`, `kim2011`, `omori2016`, `shiode2024`, `geyer2025`, `vieider2026`, `schamberger2024`, `sandman2016`, `velasquezgarcia2026` | as registered; helper notes above | sections 2–4 |
| Lead (not registered) | Nakamura T et al. 1999, Clin Biomech (MRI, 20 volunteers: palmar translation of the radius in full pronation; no numbers) | abstract (helper) | – |
