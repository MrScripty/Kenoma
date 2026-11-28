# R40a: elbow cartilage at stated loading times, and the vein tube law

Research lane R40a, 2026-11-28, on branch `worktree-agent-a21ecd00667d05a47` (from `main`, fast-forwarded to `feature/accurate-arm-baseline` at `d20fc846`). One research helper searched the cartilage literature (topic A). The lane re-read the one secondary text that gives the elbow's numbers. No cargo, build, test or simulation was run (low-resource mode); the Python used was a few lines of arithmetic. The full book build and labcheck were not run.

**Labels.**
- *Measured*: a number printed by a source, with its registry id. New ids are in `reference/sources/r40a.toml`.
- *Second-hand*: a number a later text quotes from a source we could not open.
- *Derived*: our arithmetic, with how it was done.
- **(judgement)**: a reading that no single number states.
- *Model*: a number from the code or a Kenoma report, named.

**Words.**
- **Biphasic**: cartilage modelled as a porous solid matrix filled with water. Squeezed quickly, the water cannot escape and the tissue keeps its volume. Held, the water seeps out and the matrix alone carries the load.
- **Aggregate modulus (H_A)**: the stiffness of the drained matrix in **confined compression**, where a plug in a tight well can only shorten. It is an equilibrium (long-time) value.
- **Equilibrium (drained) and instantaneous (undrained) moduli**: the stiffness after the water has stopped moving, and at the first moment of loading, before it has moved.
- **Permeability (k)**: how easily water moves through the matrix, in m⁴/(N·s).
- **Gel diffusion time**: how long the water takes to redistribute, about h²/(H_A k) for a layer of thickness h.
- **Tube law**: a vein's lumen area as a function of its **transmural pressure** (the blood pressure inside less the tissue pressure outside).
- **Site A′**: the brachial veins 5 cm above the epicondylar line, where `shima1992` measured their lumen in cadavers.

## Summary

**A. Elbow cartilage.**
1. **One elbow tissue test exists: `schenck1994`.** Its full text is closed. Its numbers are quoted second-hand by `sverrisdottir2019` (read in full):
   - biphasic creep indentation of the capitellum and radial head;
   - average aggregate modulus 0.8 MPa and Poisson's ratio 0.07, both equilibrium values;
   - thickness 1.14 ± 0.29 mm;
   - the capitellum and radial head differ significantly.

   n, ages, permeability and the per-site values were not found in any open text. Nothing has been published for the trochlea or the ulna, and no short-time or dynamic elbow modulus was found.
2. **The equilibrium value is not like for like with the model.** The model's contact is quasi-static, and its tests load the joint for seconds. A 1 mm elbow layer drains with a first-mode time of about 18 minutes through its thickness (*derived*, with an analogue permeability), and far longer by lateral flow out of a contact. Loads lasting seconds are therefore in the short-time regime. There, the measured moduli are 4.4–27 MPa (knee, `shepherd1997`, abstract) and the elbow's joint-level fit is 6 MPa (`kahmann2023`). The model's 6 MPa with ν = 0.4 belongs to that regime. `schenck1994`'s 0.8 MPa belongs to holds of an hour or more.
3. **Ranked plan** (section A.5): get `schenck1994` in full; register it as the elbow's own equilibrium value in place of the shoulder analogue; keep 6 MPa and 0.4. No change to a default is proposed.

**B. The vein tube law.**
1. **No measured human arm-vein tube law through collapse was found open.**
   - Closed: `bassez2001` (leg veins), `drzewiecki1997` (canine jugular) and `shapiro1977` (theory), with no open copy.
   - `oue2017` gives its curves only as figures (mean ± SE), with no supplement, so its numbers must come from the authors.
   - `shoemaker1999` and `halliwill1999` are closed (APS, HTTP 403; Unpaywall closed).
   - New open evidence was found:
     - `ryder1944` (read in full): arm veins are freely collapsible; a shut vein's pressure is the tissue pressure (forearm about 2.0 mmHg, *derived*); a dependent arm vein carries the full blood column.
     - `mcintire1935` (read in full): the hand-vein pressure at heart level did not fall on tilting to 75° (7.2 → 7.0 cmH₂O in 7 women). This conflicts with `shoemaker1999`'s fall from 11.3 to 4.55 mmHg.
     - `tomoeda2020` and `holmlund2017`: compression end points and a collapsed neck vein, used as analogues.
2. **The discrepancy is explained, and it is the pressure input.** The 36.6 % of `book/src/arm/vessels.md` and the 30.9 % of `neurovascular-volume-2.md` use the same law, the same reference pressure and the same ratio. The free lumen is not restrained by the tissue in either. They differ only in the height of the blood column:
   - **36.6 %**: the law alone at +23.0 mmHg. That is `cappelletti2022`'s column from the shoulder to the elbow in its own subjects, whose upper arms are 30 ± 2 cm long.
   - **30.9 %**: the arm model at site A′. That station is 0.211–0.212 m below the humeral head's centre in the atlas arm, a column of 16.3–16.4 mmHg (*derived*, recomputed: +31.0 % for both veins at their atlas positions).
3. **Neither number is strictly like for like with `cappelletti2022`.** Cappelletti imaged "above the elbow" at an unstated distance, but computed the column to the elbow. The like-for-like figure is the law at the column at the probe's site in Cappelletti's subjects: **33–37 %** for a probe 0–6 cm above the elbow, and 33.5 % at site A′ scaled to a 30 cm arm (*derived*). All of these, and both quoted numbers, lie inside the measured 27.2–41.8 %, so the verdict "pass" stands. Section B.4 says which number answers which question.

---

## A. Elbow cartilage material

### A.1 What the model uses

- `cartilage-spec.toml` (solid layers, an option) and `elbow-spec.toml` `contact.material` (the elastic foundation, the default) both use **E = 6 MPa, ν = 0.4** (`kahmann2023`: a joint-level fit of subject-specific FE models to eight cadaveric elbows, 4 donors, 78 y, loaded axially to 1000 N; *model input*).
- The layers are a **neo-Hookean** (large-strain) solid with the same small-strain moduli: shear modulus μ = E/2(1+ν) = 2.14 MPa and bulk modulus K = E/3(1−2ν) = 10 MPa (*derived*, as in the spec).
- The foundation's pressure per depth is the **confined modulus** over the combined thickness: (1−ν)E/((1+ν)(1−2ν)) = 12.86 MPa (*derived*; `joints/contact.md`).
- Neither is time-dependent. The model has one stiffness for every loading time.
- Thicknesses are `miyamura2019`'s laser-scan medians, 0.67–1.23 mm by zone (20 embalmed elbows, 86 y). They are not in question here.

### A.2 What has been measured

| Source | Site | n, age, sex | Method and loading time | Values | Read |
|---|---|---|---|---|---|
| `schenck1994` via `sverrisdottir2019` | capitellum and radial head | fresh cadaveric radiocapitellar specimens; n, age and sex not found | creep indentation, linear biphasic fit (equilibrium) | H_A 0.8 MPa, ν 0.07 (averages); thickness 1.14 ± 0.29 mm; the sites differ significantly; the medial radial head is softest and stiffness falls medial to lateral across the capitellum (abstract ranking) | *second-hand* (thesis read in full); original closed |
| `willing2013` via `sverrisdottir2019` | (model input) | one cadaveric elbow | neo-Hookean constants converted from `schenck1994` | G 0.37 MPa, K 0.31 MPa | *second-hand* |
| `nishitani2008` | capitellum, radial head, living | 10 young male athletes with capitellar osteochondritis dissecans | intraoperative ultrasound signal | relative signal intensity only, no modulus | abstract |
| `springer1998`, `graichen2000` (registered) | whole elbow | 10 normal elbows, 20–69 y (`graichen2000`) | MRI thickness and volume | mean thickness about 0.9 mm (ulna) to 1.4 mm (capitellum) (`springer1998`) | abstract (helper) |
| Nearest analogues (registered) | glenohumeral | 10 joints, 60 y (`loy2018`); 5 donors, 57 y (`huang2005`) | confined compression at equilibrium | H_A 0.32 ± 0.12 MPa; 0.145 MPa | as registered |
| | knee femoral condyle | 5 young donors, 26.2 ± 5.6 y (`salinas2023`) | creep indentation ≥ 1800 s; relaxation at 10 % strain | H_A 379–777 kPa by site; instantaneous 691–1357 kPa | as registered |
| | knee | (`shepherd1997`, abstract) | indentation at 20 ms | 4.4–27 MPa | as registered |

**What is not there.** No open source gives a test of the trochlea or the ulna (notch, coronoid or olecranon). None gives an elbow permeability, or an elbow modulus at a stated short loading time. Arthroscopic or ultrasound indentation of the elbow with moduli was not found. The helper checked Kempson's and Swann and Seedhom's multi-joint indentation papers for elbow data and found none.

**Checks on the second-hand numbers** (*derived*):
- E_s = H_A(1+ν)(1−2ν)/(1−ν) = 0.79 MPa;
- μ_s = 0.37 MPa and K = 0.31 MPa, matching `willing2013`'s constants;
- the instantaneous unconfined modulus of a linear biphasic disc is 3μ_s = 1.11 MPa (`argatov2012`, after Armstrong, Lai and Mow 1984).

### A.3 Like for like with a quasi-static contact

- **At the first moment** of a load a biphasic layer behaves as an **incompressible** elastic solid with the matrix's shear modulus (`ateshian2007`, read in full). With `schenck1994`'s constants that is μ = 0.37 MPa and ν → 0.5.
- **After the water has redistributed** it behaves as the drained matrix: H_A 0.8 MPa, ν 0.07.
- **How long redistribution takes.** The first-mode time is τ₀ = 4h²/(π² H_A k) (`cutcliffe2020`).
  - No elbow permeability is known. From `cutcliffe2020`'s porcine means (h 0.75 mm, H_A 0.71 MPa, τ₀ 11.6 min) the analogue is k = 4.6 × 10⁻¹⁶ m⁴/(N·s) (*derived*).
  - With H_A 0.8 MPa and that k, τ₀ is **18 min** for a 1 mm layer and **24 min** for 1.14 mm (*derived*).
  - In a joint, water also leaves sideways out of the contact, over its half-width of a few millimetres rather than the layer's 1 mm. That is slower by (a/h)², about 25 times for a = 5 mm (*derived*, judgement on a).
- **The model's tests** load the elbow for seconds (`kahmann2023`'s validation; the laxity and load-share tests are quasi-static at that time scale; judgement as recorded in finding `cartilage-two-moduli`). That is **three orders of magnitude shorter** than τ₀. Like for like with them is the **short-time** response, not the equilibrium one.
- **Why the model's short-time modulus is not schenck's 0.37 MPa shear.** Measured short-time moduli of cartilage (4.4–27 MPa at 20 ms, `shepherd1997`; 6.0–11.8 MPa, `peters2018`) are far above what a linear isotropic biphasic fit of the equilibrium constants predicts (1.1 MPa). The collagen fibrils resist the sideways bulge in tension, and `ateshian2007` warns that such tension-only terms do not carry over between the two forms (judgement).
  - The model's E = 6 MPa and ν = 0.4 are compressible and isotropic. They stand for that fibre-reinforced short-time response at the joint level (`kahmann2023` fitted them to joints, not to tissue).
  - That remains a calibration, labelled so in the register.

**Verdict.**
- Like for like with the model's quasi-static (seconds) contact: the **short-time** values. The elbow's own is `kahmann2023`'s 6 MPa joint fit; tissue tests exist only for the knee (`shepherd1997`, `peters2018`).
- Like for like with a **held** load (an hour or more): `schenck1994`'s equilibrium 0.8 MPa and 0.07. It is the elbow's own and should replace `loy2018`'s 0.32 MPa (shoulder) as the recorded equilibrium value.
- `rahman2018mcl`'s former 0.7 MPa with ν 0.495 mixes the two regimes: an equilibrium-sized modulus with an undrained Poisson's ratio (judgement). `schenck1994`'s 0.8 MPa makes 0.7 MPa plausible as an equilibrium magnitude, and `athanasiou1991`'s knee range of 0.5–0.9 MPa agrees as quoted by the helper's textbook source (not registered).

### A.4 The model's law against the measurements

| Quantity | Model | Elbow measurement | Regime match |
|---|---|---|---|
| Shear modulus | 2.14 MPa (neo-Hookean) | 0.37 MPa (`schenck1994`, second-hand, equilibrium matrix) | no: model short-time, measurement drained |
| Confined modulus | 12.86 MPa | H_A 0.8 MPa (equilibrium) | no |
| Poisson's ratio | 0.4 | 0.07 drained; 0.5 at t = 0+ (`ateshian2007`) | neither: 0.4 is a calibration partner of 6 MPa |
| Thickness | 0.67–1.23 mm by zone (`miyamura2019`) | 1.14 ± 0.29 mm (`schenck1994`, second-hand) | yes; agrees |

No test compares the cartilage's modulus with a tissue measurement, and none should be added against `schenck1994`: the regimes differ. The joint-level tests stay against the joint-level data.

### A.5 Ranked plan (topic A)

1. **Obtain `schenck1994` in full** (library; data-requests.md 1.R40a). It gives n, ages, the per-site H_A, ν and k of the capitellum and radial head, and the creep loading. Then it can be read as an input or target, not as second-hand.
2. **Register `schenck1994` as a candidate** for `cartilage-spec.toml:material.youngs_modulus_mpa` and `poisson_ratio` (the parameter register, `models/arm/register/cartilage.toml`): H_A 0.8 MPa, ν 0.07, *equilibrium*, second-hand. Record it as the equilibrium value of elbow cartilage in place of `loy2018`'s shoulder value. This changes nothing in the model. It is left for the lead because this lane only notes the gap.
3. **Keep E = 6 MPa, ν = 0.4.** The short-time regime is the like-for-like one for seconds-long tests, and nothing measured at the elbow displaces the joint-level fit.
4. **When the CPU allows (not now): a drained bracket.** Run the passive and load-share tests once with E_s 0.79 MPa, ν 0.07 (`schenck1994`'s drained matrix). That bounds how much a held posture of an hour could change laxity and the radial share. It is a sensitivity run, not a new default.
5. **A new study** (data-requests.md section 5): indentation of the trochlea, trochlear notch, capitellum and radial head of fresh adult elbows at 0.1 s, 1 s and to equilibrium, with permeability and thickness at each site. It would give the elbow a tissue-level short-time modulus and a time scale.
6. **Later, a time-dependent cartilage law** (biphasic or viscoelastic) only if a task with long holds needs it. The model's quasi-static tests do not.

---

## B. The vein tube law

### B.1 A measured human arm-vein tube law through collapse

- **None is open.**
  - `bassez2001`, J Biomech Eng: a six-parameter law fitted to living human leg veins. ASME, Unpaywall closed, not in Europe PMC.
  - `drzewiecki1997`, Am J Physiol: excised canine jugular veins. APS, closed to our tools (HTTP 403, Unpaywall closed).
  - `shapiro1977`, J Biomech Eng: the theory whose −3/2 collapse exponent the model uses. A theory paper, not a human arm measurement. ASME, closed.
  - A web search for an in vivo human pressure–area curve of the brachial, cephalic or basilic vein through collapse found none.
- **What open sources do give about collapse.**
  - **`ryder1944`** (read in full; supine subjects of mixed health, direct manometry):
    - An arm vein raised to collapse transmits added cuff pressure "exactly" to its lumen. A shut vein's pressure is then the tissue pressure about it.
    - In one subject, the vein raised from 27 cm below the atrium stayed distended, with its pressure constant referred to the atrium, until it was 4 cm above the atrium (Fig. 7).
    - The forearm's tissue pressure measured this way is 27.6 ± 4.0 (SE) mmH₂O, or 2.0 mmHg (*derived*), over 36 readings (our count of Table I). Burch and Sodeman's method gives 23.6 ± 3.1 mmH₂O (1.7 mmHg) over 10 readings.
    - This is measured support for the module's premises: a vein offers almost nothing against being shut (`thalhammer2007`'s small K_p), and the full blood column fills a dependent arm vein.
    - It also suggests that the model's interstitial 0 mmHg (`wiig1983`, abstract) may sit about 2 mmHg low for the forearm. That is a lead, not an input: the subjects' health was mixed and the method is from 1944.
  - **`tomoeda2020`** (CC BY-NC-SA; numbers only): 3 volunteers, cephalic vein at the wrist. The probe pressure that fully compresses the vein equals the cannula pressure, with a bias of −0.29 ± 7.83 mmHg. That supports `thalhammer2007`'s end point, with a wider spread. No partial-collapse curve is given.
  - **`holmlund2017`** (CC BY; abstract and methods read): 17 adults, 45 ± 9 y. A sitting subject's internal jugular vein shrinks from 94.5 mm² (supine) to 6.5 ± 5.1 mm², as predicted for a collapsed segment at zero transmural pressure. That is about 7 % of the open area (*derived*), in a neck vein: a shape analogue for the branch near p = 0, not an arm law.
- **One caution about the distension branch** (judgement, from the code and `oue2017`'s methods):
  - The law's pressure axis is `oue2017`'s **cuff pressure**, taken as the venous pressure. `halliwill1999` (abstract) gives the intravenous pressure as 0.95 × cuff − 0.3 mmHg.
  - Converting would lower the hanging rises: 36.6 → 34.5 % and 31.0 → 29.4 % (*derived*).
  - The fitted range starts at 10 mmHg cuff. Supine, that is just below the free resting venous pressure (11.3 mmHg, `shoemaker1999`). So the area at zero (A₀ = 3.61 mm²) and the upright point at heart level (4.55 mmHg) are **extrapolations** of the fit.

### B.2 `oue2017`'s figure data

- `oue2017`'s full text (Physiol Rep, CC BY 4.0) was re-read through Europe PMC's XML. Its curves are given **only in figures**, as mean ± SE.
- There is no supplementary file and no data table. The CSA was traced every 4 s (4 mmHg), and the compliance is the numerical derivative of successive points.
- The committed digitisation (`reference/measurements/k_oue2017_brachial_vein_pressure_area.csv`) remains the only numeric form. Per-subject data must come from the authors (data-requests.md section 4).

### B.3 Arm venous pressure, supine and upright

| Source | Read | Subjects | Site and method | Supine, at heart level | Upright, at heart level |
|---|---|---|---|---|---|
| `shoemaker1999` | abstract (full text closed to us) | 6 | antecubital vein; 70° head-up tilt | 11.3 ± 1.9 mmHg | 4.55 ± 1.3 mmHg |
| `mcintire1935` | full | 7 women, 18–22 y | superficial hand vein, capsule (indirect); tilting table | 7.2 cmH₂O (6.0–8.4), 5.3 mmHg | 75°: 7.0 cmH₂O (5.0–9.0), 5.1 mmHg; 45°: 7.9 |
| `ryder1944` | full | supine, mixed health | antecubital, direct | — | a vein 27 cm below the atrium is distended and keeps the atrial-referred pressure (the column is the full height) |

- **A conflict about the upright pressure at heart level.** `shoemaker1999` reports a fall of 6.75 mmHg on tilting; `mcintire1935` reports none. The two differ in vein, method, era and subjects.
- The model takes `shoemaker1999`. The upright resting lumen test passes either way: the law gives 2.42 mm at 4.55 mmHg and 2.45 mm at 5.1 mmHg (*derived*), both inside 2.7 ± 0.75 mm.
- This is recorded in gaps.toml rank 22. `shoemaker1999` and `halliwill1999` in full remain library requests.

### B.4 The +30.9 % against the 36.6 %

**Where each number comes from.**
- **36.6 %.** `book/src/arm/vessels.md` (worked example; the table "Area gained when the arm, lying, is hung off the table") and `vessels-round3.md` section 2. The source is the test `hanging_the_arm_distends_a_vein_as_the_arm_veins_measured` in `crates/biomech/src/vessel/tube_law.rs`: `area_ratio(p_ref + 23 mmHg) − 1`, with p_ref = 11.3 mmHg.
- **+30.9 %.** `neurovascular-volume-2.md` section 3.3 and the chapter's "How far it is checked". The source is `measure_the_deep_veins_on_their_channel_walls` in `crates/biomech_arm/tests/veins.rs`.
  - At the brachial pair's stations nearest site A′ (epicondylar height + 0.05 m) it computes `lumen(heart) = A_ref · ratio(11.3)` and `lumen(hanging) = A_ref · ratio(11.3 + ρg·(heart_height − y))`.
  - Each is capped by the channel's room, and the result is their ratio.
  - `heart_height` is the humeral head's centre (`VeinSet::atlas`).

**The candidates, checked.**

| Candidate | Finding |
|---|---|
| Different reference lumens | **No.** Both are ratios of the same law at the same reference, 11.3 mmHg. The station's own area cancels. |
| Tissue restraint | **No.** The medial vein at site A′ has no wall. The lateral vein's room is 12.18 mm² against a free lumen of about 6.2 mm² supine and 8.2 mm² hanging (*derived* from the 2.82 mm lumen and +31 %). All rooms are 1.21–3.12 times the free lumen (`neurovascular-volume-2.md` 3.3), so the cap never acts. |
| Different vein segments | **Yes, through the column.** The station is 5 cm above the epicondylar line, not at the elbow. |
| Different pressure inputs | **Yes, the cause.** The column at site A′ is the atlas arm's, not `cappelletti2022`'s 23 mmHg. |

**The recomputation** (*derived*; `landmarks.json` and `centrelines.json` read with Python; the law's constants from `tube_law.rs`; ρ = 1050.6 kg/m³, g = 9.80665 m/s²):

| Place | Depth below the humeral head's centre | Column | Area rise |
|---|---|---|---|
| Medial brachial vein, station 28 (site A′) | 0.2121 m | 16.38 mmHg | +31.0 % |
| Lateral brachial vein, station 29 (site A′) | 0.2124 m | 16.39 mmHg | +31.0 % |
| The atlas arm's epicondylar line | 0.2629 m | 20.32 mmHg | +34.6 % |
| `cappelletti2022`'s 23 mmHg at the model's ρ | 0.2976 m | 23.00 mmHg | +36.6 % |

- The report's +30.9 % (+31.0, +30.9) is this computation at the stations' positions after the tissue solve at 12° of flexion. A rise of 30.9 % needs 16.29 mmHg, or 0.2108 m: the stations sit within about 1 mm of their atlas heights.
- The atlas humerus is 26.3 cm from the head's centre to the epicondyles. `cappelletti2022`'s subjects measured 30 ± 2 cm from "shoulder" to "elbow" by ruler, with unstated landmarks.
- `cappelletti2022` computed its column as ρgl with ρ = 1060 kg/m³ and l the shoulder-to-elbow length: 23.4 mmHg at 30 cm (*derived*), reported as 23 ± 2 (re-read this round).

**Which number is like for like with which measurement.**

| Number | What it answers | Like for like with |
|---|---|---|
| **36.6 %** (law at +23 mmHg) | The law's rise for a column to the elbow of a 30 cm arm | Cappelletti only if the probe were at the elbow. It was "above the elbow", so this slightly overstates their column (by 0.78 mmHg per cm above the elbow). |
| **33–37 %** (law at 18.7–23.4 mmHg; *derived*) | The law at the column at Cappelletti's probe, for a probe 0–6 cm above the elbow in a 30 cm arm | **`cappelletti2022`'s 27.2 % (basilic) and 41.8 % (cephalic)**: the like-for-like test of the law, still a transfer from superficial to deep veins and with the probe's distance unstated |
| 33.5 % (law at 18.9 mmHg; *derived*) | Site A′ scaled from the atlas arm to a 30 cm arm | Cappelletti, if their probe sat at site A′'s fraction of the arm |
| **30.9 %** (arm model, site A′) | The atlas subject's own deep vein, 5 cm above his epicondyles, at his own column | A deep-vein measurement at site A′ in a person of the atlas subject's arm length (22 y, 172.8 cm). None exists. Against Cappelletti it is a transfer of both vein and arm length. |

**Verdict.**
- Every candidate lies inside 27.2–41.8 %, so both tests' "pass" stands, and no tolerance needs to change.
- The chapter's two sentences are each true but read as one quantity. The 36.6 % is the law with Cappelletti's column. The 30.9 % is the arm model at its own shorter column, because the atlas arm is shorter (26.3 cm against 30 cm) and site A′ lies 5 cm above the elbow.
- The like-for-like statement of the law against `cappelletti2022` is **33–37 %**, with the probe distance as the open term.

### B.5 Ranked plan (topic B)

1. **Book text** (the lead or a book lane): in `book/src/arm/vessels.md`, say beside the 30.9 % that it is the arm model's site A′, 21.2 cm below the shoulder's centre (16.4 mmHg). Say beside the 36.6 % that it is Cappelletti's 23 mmHg to the elbow. Give the like-for-like 33–37 %. The numbers are in this report; add them to `book-pass-numbers.md` when that pass runs.
2. **Ask `cappelletti2022`'s authors** for the probe's distance above the elbow and Table S1's spreads (data-requests.md section 4). That fixes the like-for-like column. The test should then evaluate the law at that column, not at 23 mmHg. That is a sharper comparison, not a looser one.
3. **Library: `shoemaker1999` and `halliwill1999` in full.** These settle the reference and upright pressures and whether the law's axis should be the intravenous pressure (0.95 × cuff − 0.3). Converting would lower both rises by about 1.6–2 points. Decide after reading.
4. **Resolve the upright-pressure conflict** (`shoemaker1999` 4.55 mmHg against `mcintire1935` 5.1 mmHg with no fall on tilting). Once both are in full, record the antecubital (deep-adjacent) value as the input and keep `mcintire1935` as the superficial hand vein's.
5. **Library: `bassez2001` and `drzewiecki1997`** for a measured law through collapse (human leg and canine jugular). Fit the collapse branch's shape near p = 0 against them; `holmlund2017` gives a shape check. The arm branch will stay a transfer until a study exists.
6. **Ask `oue2017`'s authors** for per-subject pressure–area points (mean ± SD, both resting groups). These would replace the digitisation.
7. **A new study** (data-requests.md section 5): the brachial veins' area by ultrasound at site A′ and at the elbow, supine arm at heart level and hanging. Measure the probe's height below the acromion and the humeral head, and the antecubital pressure by cannula, in 15–20 adults of both sexes. This is the like-for-like target for the arm model's 30.9 %, and also measures the deep veins' calibre during handgrip (the gap's last item).
8. **Interstitial pressure.** `ryder1944`'s forearm tissue pressure of about 2 mmHg is a lead against `wiig1983`'s 0 mmHg. With 2 mmHg outside in both postures, the free rise at site A′ would go from 31.0 % to 36.9 % (*derived* with the law alone): the reference transmural pressure falls to 9.3 mmHg, on the steeper part of the curve. So the outside pressure matters more to the hanging rise than the column's last few centimetres do. Keep 0 until a modern full text is read.

## Files

- `reference/sources/r40a.toml`: 10 new sources (`sverrisdottir2019`, `ateshian2007`, `cutcliffe2020`, `argatov2012`, `nishitani2008`, `shapiro1977`, `ryder1944`, `mcintire1935`, `holmlund2017`, `tomoeda2020`). The existing `schenck1994` entry (`joints.toml`) now carries the second-hand numbers.
- `models/arm/register/gaps.toml`: notes on ranks 9 and 22.
- `docs/plans/accurate-arm-baseline/data-requests.md`: section 1.R40a, and rows in sections 4 and 5.
- Downloads (not committed, nothing run): `local/research-data/r40a/` (`oue2017` XML, `holmlund2017` XML, `ryder1944`, `jci100650` and `sverrisdottir2019` PDFs).
