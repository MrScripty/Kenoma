# R45a: the finger flexors' operating lengths, their wrist levers and the grip's fall with the wrist flexed

Written 2026-11-30 by research lane R45a on `worktree-agent-aabc447e3960ceabe`, from `feature/accurate-arm-baseline` at `e81fab03`.

**The brief.** With the wrist flexed the model's grip hardly falls:
- held by its own muscles, it loses 12.3 % at 45°, against `mogk2003`'s 43.6 %;
- braced, it loses 5.7 % at 30°, against `bhardwaj2011`'s 46.3 %.

H2m traced the loss to FDS and FDP shortening from 0.98–1.03 to 0.72–0.78 of optimal length. Their operating range comes from the chosen `[operating.middle]` rule. This lane asks five questions:
1. What measures the FDS, FDP and FPL sarcomere or fascicle lengths against posture?
2. What are their wrist levers and excursions?
3. What other mechanisms are there, and how much could each contribute?
4. Are the two targets like for like?
5. How could the operating lengths be set from measurement?

**How it was done.**
- One research helper read the levers, excursions and EMG studies (questions 2 and 3). Its readings are marked "(helper)", and its downloads are in `local/research-data/r45a-helper/`.
- The lane re-read the decisive passages itself:
  - `rolecki1978` Table 4.5 and Table 3.1;
  - `mogk2003`'s Discussion and Table 2;
  - the methods and results text of `didomizio2008`.
- The lane's own downloads are in `local/research-data/r45a/`: `hauraix2018`, `goislard2020` and `goislard2023forcelength` (HAL author copies), `caumes2019` and `bhardwaj2011` (Europe PMC).
- Nothing in either download directory was run, and nothing from them is committed.
- The arithmetic is in `tools/research/r45a/r45a_grip_lengths.py` (`python3 -I`, 5 of 5 checks). Its output is in `out_r45a_grip_lengths.txt`.
- Low-resource mode: no cargo and no simulation was run. No model value, test or default was changed.

**Labels.**
- *Measured*: a printed value, with its registry id.
- *Derived*: our arithmetic, with how it was done.
- *Judged*: a reading that no number states.

**Words.**
- **l**: fibre length over optimal fibre length (L0).
- **Lever** (moment arm): tendon excursion per radian of joint turn.
- **Anchor**: the posture and state in which a muscle's operating length is fixed. The model fixes it with the tendon slack length.
- **Braced**: the wrist held by a splint or a device. **Held**: the wrist held by the subject's own muscles.
- **MVC**: maximal voluntary contraction.
- **Belly length**: the ultrasound distance from the muscle's origin to its myotendinous junction (the junction of muscle and tendon).

## Summary

| Question | Answer | Label |
|---|---|---|
| 1. FDS, FDP and FPL sarcomere or fascicle lengths against posture | **No intraoperative or microendoscopic sarcomere length of FDS, FDP or FPL exists in any posture** (PubMed and Europe PMC searches; every human series found covers ECRB, ECRL, FCU, FCR, PL, BR or extensor digitorum).<br>**The one in-vivo length–force measurement is `hauraix2018`.** It used 11 men and ultrasound of FDS's index belly. The optimum lies at 0.947 (SD 0.017) of the resting belly length with the wrist and MCP at 0 and the fingers straight. The belly at maximal effort in that posture is 0.949 of rest. **So FDS works at its optimum at MVC with the wrist neutral and the fingers straight.**<br>Cadaver sarcomere lengths in a stated posture are not printed per muscle (`lieber1992`) or come from fixed, pinned muscles (`mirakhorlo2016`). One 104-year-old embalmed donor is unusable (`ruggiero2016`, FDS 1.62–1.86 µm). | measured (absence searched); anchor derived |
| What the anchor means for the model | The model now has FDS 0.97, FDS radial 1.00 and FDP 0.99 with the fingers straight at wrist 0 (derived from H1's closure). **The anchor itself is already close.** The gap is elsewhere (next two rows). | derived |
| The finger posture in the grip | **H1's lumped grasp leaves out the PIP and DIP excursion.** In the measured grip posture on the 48 mm handle (`shimawaki2019` via H2c: MCP 45.9°, PIP 61.8°, DIP 38.3°), FDS shortens 19.7 mm and FDP 25.9 mm from straight. H1's 61° knuckle turn gives 13.2 and 12.2 mm. **H1 misses 6.5 mm of FDS (0.077 L0) and 13.7 mm of FDP (0.162 L0).** In the grip with the wrist neutral, FDS and FDP should sit at about 0.77 and 0.69, not 0.81 and 0.85. That is the steep part of the ascending limb. | derived |
| 2. Wrist levers | **The model's levers are short.** The only full-text measurement against wrist angle is `rolecki1978`: 4 unembalmed hands (3 F, 1 M), from 0 to 40° of flexion. It gives FDS 14.9 and FDP 14.8 mm by n, and **16.4 and 16.4 mm with the sexes weighted equally**. The model's effective levers are 10.8 and 8.5 mm (derived from H2m's fibre lengths). `gonzalez1997`'s model (from cadaver data): FDS 14 → 22, FDP 12 → 18 mm from 0 to 40°. In vivo (`wehbe1985`, abstract) the wrist adds 25 mm of FDS excursion and 18 of FDP over an unstated range. No in-vivo wrist lever was found. | measured (thin: n 4, 1 kp); derived |
| What the two gaps do | Braced loss on the model's own force–length curve (derived):<br>- now: 5.9 % at 30° and 9.8 % at 45°;<br>- with the measured levers only: 9.9–11.3 % and 18.6–22.2 %;<br>- with the full-finger excursion only: 20.6 % and 34.5 %;<br>- **with both, and the `hauraix2018` anchor: 33–37 % at 30° and 52–57 % at 45°**. The anchor's ±1 SD gives 18–54 % and 34–69 %.<br>Measured: 46.3 % at 30° (braced) and 43.6 % at 45° (held). **The measured losses lie inside the band.** | derived |
| 3. Other mechanisms | See section 3. Tendon compliance: −1 to −3 points (it reduces the loss). The extensors' passive pull: +1 to +5 points (judged). Carpal-tunnel friction: about +1 point. Neural drive: FDS EMG at maximal grip is 18–24 % lower with the wrist flexed (`mogk2003` Fig. 4, graph read; `didomizio2008` Table 1). It cannot be separated from the length's effect on surface EMG, so it is a lead and nothing to adopt. Holding the wrist: braced and free losses are alike in the measurements (0 to +11 points). | measured EMG; derived; judged |
| Counter-evidence | `caumes2019` (8 M, 8 F) and `goislard2023forcelength` (9 M, 9 F) use the `hauraix2018` relationship in a model. They find FDS near its optimum in every wrist posture and put the loss on the wrist extensors. Their conclusion rests on their own FDS levers, which are not printed. It is a model inference, not a measured length. | judged |
| 4. Like for like? | **Neither target is fully like for like with the model's grip.**<br>- The handle: both studies used a two-bar dynamometer at about 5 cm, the model a 48 mm cylinder.<br>- The fingers: the main gap. The model has no PIP or DIP, where the subjects close every finger joint.<br>- `bhardwaj2011` is a braced setup and matches the lab's elbow (90°) and forearm (neutral). It has weaknesses: single attempts in a fixed order, the splint itself costing 19–25 %, no SD of the loss, and the sexes not split.<br>- `mogk2003` is a held setup with 5 M and 5 F and its elbow at 105°. Its flexion angle as attained is not printed (extension reached 42.4°).<br>`didomizio2008` (5 F, 5 M; braced and free at 30°) is a candidate second target once its figure is digitised. | measured; judged |
| 5. Proposal | Section 5: the anchor from `hauraix2018` at MVC (derived from measured); FDP and FPL on the same rule (judged); H1's lumped tendons given H2's measured-posture excursion (derived); the wrist levers checked against `rolecki1978` (measured). Each step is run and reported separately, with no window loosened. | |

## 1. Measured lengths of the finger flexors against posture

### 1.1 Searched and not found

The searches were:
- PubMed: `"flexor digitorum superficialis|profundus" OR "finger flexor(s)" OR "flexor pollicis longus"` with `"sarcomere length(s)"` (3 hits: `lieber1992`, Lieber 2005 BR, Murray 2006 BR);
- PubMed: the same muscles with fascicle, fibre or muscle length and wrist, finger or posture (15 hits);
- PubMed: sarcomere with intraoperative, laser diffraction, microendoscopy or second harmonic, and forearm, wrist, hand, finger, thumb or tendon transfer (15 hits);
- Europe PMC full-text queries of the same kind;
- web searches.

What they found:
- **Intraoperative laser diffraction** covers ECRB and ECRL (`lieber1994`, `lieber1997jeb`, `ljung1999`, `lieber1998`), FCU (`lieber1996fcu`, `lieber1997fcu`, `ponten2007`), BR (`lieber2005br`, Murray 2006) and FCU, PL and FCR in tendon transfers (`fleeter1985`, `friden1998`, `friden2004`). **None measured FDS, FDP or FPL.**
- **Microendoscopy** covers extensor digitorum (`llewellyn2008`) and ECRB (`cromie2013`), and biceps and FCU elsewhere. It does not cover the finger flexors.
- **Ultrasound fascicle lengths** cover FPL at rest (`benoit2025`: 6.5 (0.8) cm, 10 M, 8 F; `rakauskas2023`: 6.2 (0.5) cm, 4 M, 4 F). Neither is normalised to sarcomere length, so neither gives l. No FDS or FDP fascicle length against wrist angle was found.
- **MRI tractography** of the forearm muscles (Li et al. 2024, 12 subjects, abstract) is in one posture. It is not registered.

### 1.2 `hauraix2018`: FDS's optimum in vivo (full text, HAL author copy; registered by R26b)

- **Subjects:** 11 healthy men, 25.5 (2.1) y, 177.5 (5.2) cm, 73.2 (5.1) kg, hand length 20.1 (0.7) cm. No women.
- **Posture:** standing, forearm horizontal, elbow at 120° (180° straight, so 60° of flexion), forearm rotation not stated.
- **Task:** MCP flexion against a plate touching the whole finger, from the base of the proximal phalanx to the tip, with the IP joints straight. Wrist/MCP angles −30/0, 0/0, 0/20, 0/40 and 20/40° (flexion positive), with isometric ramps to maximum.
- **Measurement:** ultrasound (10 MHz) of the index FDS's myotendinous junction, tracked by markers. EMG of FDS, FCR, ECRL and EDC.
- **Force:** each muscle's force came from a hand model and optimisation; it is not measured directly.
- **Table 1, FDS (index):**

  | Quantity | Value |
  |---|---|
  | Muscle–tendon unit length | 44.3 (1.9) cm |
  | Belly length at rest, neutral | 27.3 (2.0) cm |
  | L0 | 26.0 (2.1) cm, **0.947 (0.017)** of rest |
  | Tendon length | 17.0 (0.7) cm |
  | Tendon stretch at the maximum | 1.4 (0.4) cm, 8.1 (2.5) % |
  | Fmax | 129.6 (32.8) N |
  | Architecture index | 0.19 (0.10) at the maximum |

- The optimum falls from 0.98 to 0.95 of rest as activation rises to 20 %, then stays level.
- **Derived (R45a, check 3).** At maximal effort in the neutral, straight-finger posture the belly is (27.3 − 1.4)/27.3 = 0.949 of rest. That is the optimum to within 0.5 mm. So **FDS's fibres are at their optimum at MVC with the wrist at 0 and the fingers straight**, taking a fibre to shorten as its belly does (judged: no aponeurosis strain is measured).
- **Its spread.** 1 SD of the optimum is 4.6 mm of belly, which is 0.055 of the model's FDS L0 (84.5 mm). That is wide on the steep ascending limb (section 4).
- **Two cautions.**
  - (a) The curve is steeper than the model's per millimetre. The authors give 50 % force lost for 5 % of belly shortening (13.6 mm). The model's curve loses 12 % over the same 0.16 L0. If the living curve is that narrow, the loss is larger still (lead).
  - (b) The measured tendon stretch (8.1 %) is far above `ward2006`'s isolated-tendon 1.2 % at 22.5 N/cm², and above the model's 3 % at F0. The authors note this. With the anchor taken at maximal effort, the stretch is built into it.

### 1.3 Cadaver series in a stated posture

| Source | Donors (sex) | Posture at fixation | FDS / FDP / FPL sarcomere length | Use |
|---|---|---|---|---|
| `lieber1992` | 18 specimens, sex not given | elbow 90°, wrist neutral, forearm supinated, fingers free | measured but **not printed per muscle** (R30a, R37a re-reads) | data request |
| `mirakhorlo2016` | 1 F, 87 y | muscles dissected, pinned to a board, then fixed | measured, but not in a joint posture | none |
| `ruggiero2016` | 1 F, 104 y, embalmed | not stated | FDS 1.62–1.86, FDP 2.39–2.58, FPL 2.47 µm (slides, 400×) | none: one very old donor; FDS implausibly short |
| `fleeter1985` | 6 cadaver forearms, 2 patients | "position of function" | "forearm muscles" 2.4 µm (abstract; which muscles is not stated) | none |

## 2. Wrist levers and excursions

| Source (read) | Subjects (sex) | Method | Values | Label |
|---|---|---|---|---|
| `rolecki1978` (full; R45a re-read Tables 3.1 and 4.5) | 4 unembalmed hands: F, F, M, F (wrist thickness 36.0, 38.0, 46.0, 31.5 mm) | fingers splinted, 1 kp per tendon; excursion at 50/40/20° extension and 20/40° flexion; r from x = rθ | Flexion FDS / FDP, mm: 12.9/14.1, 17.4/15.9, **19.4/19.5 (M)**, 10.0/9.8. Extension: 10.2/9.0, 10.4/8.8, 11.0/9.9, 9.5/9.6. Thumb column, read as FPL (helper), flexion: 13.6, 15.3, 22.9, 9.6 | measured |
| Derived from it (R45a, check 5) | | | Flexion, by n: FDS 14.9, FDP 14.8 mm. **Sexes weighted equally: FDS 16.4, FDP 16.4, FPL 17.9 mm** (women 13.4, 13.3, 12.8; the man 19.4, 19.5, 22.9). The man's wrist is the thickest; Eq. 4.1 makes r grow with thickness | derived |
| `armstrong1978` (not accessed) | cadavers | as above | only Eq. 4.1 via Rolecki: r = 1.507 + 2.89 W − 0.55 W·[FDP] + 6.07·[flexion] mm (W in cm) | second-hand |
| `gonzalez1997` (full, registered) | a SIMM model | dl/dθ | FDS 14 at 0° → 22 mm at 40°; FDP 12 → 18; FPL 14 → 21 | model |
| `keir1999` (abstract; helper) | 3 men, MRI, splinted at 20° extension to 45° flexion | tendon path in the tunnel | the tendons move volarly in flexion; their turn is 50–65 % of the wrist angle | measured, no lever |
| `wehbe1985` (abstract; helper) | 36 hands in vivo, sex not given | wire markers at surgery, radiographs | excursion with the wrist neutral FDS 24, FDP 32, FPL 27 mm; with wrist motion 49, 50, 35 mm (wrist range not stated) | measured, no lever |
| `kline1992`, `kiritsis1995` (abstracts, registered) | cadavers | retinaculum cut | the excursion taken up by wrist motion rises 20–25 % (FDS 20, FDP 25 %), with 5.4–5.5 mm of bowstringing; the rise begins after 20–30° of flexion | measured |
| `kociolek2011` (abstract; helper) | model against a regression | | no measured lever in the abstract | lead |

**The model** (derived, script section 2): the fibre change between wrist 0 and 40° of flexion in H2m's trace gives effective levers of FDS 10.8, FDS radial 11.0 and FDP 8.5 mm. Against `rolecki1978`, those are 66 % (FDS) and 52 % (FDP) of the sex-weighted means. FDS lies inside the four hands' range (10.0–19.4 mm); FDP lies below the smallest (9.8 mm). The window is judged: four hands give no usable SD.

**Bowstringing** is in these levers in so far as the cadavers' retinacula were intact. `rolecki1978` dissected the limbs; whether it kept the retinaculum is not stated (data request: `armstrong1978`).

## 3. Other mechanisms and what each could contribute

Contributions are given in percentage points of the neutral grip, at 30–45° of flexion.

| # | Mechanism | Evidence | Estimate | Label |
|---|---|---|---|---|
| 1 | The finger extensors' passive pull (tenodesis) | `keir1996passive` (abstract): the largest passive forces of 24 forearm muscles are in the digital extensors with the wrist and fingers flexed. `knutson2000` (abstract, 8 subjects): the extrinsic tissues' share of the passive MCP moment near full flexion is 40 % with the wrist extended 60° and 88 % with it flexed 60°. `llewellyn2008`: ED at l 1.21 with the fingers flexed. In the model on `persad2021`'s curve the extensors give 0.7 N at 40° (H2m) | 20–60 N on a lever of about 9 mm is 0.18–0.54 N·m, which is 2–5 % of a 10 N·m grip moment. Less the neutral share: **+1 to +5 points** | judged (helper; abstracts only) |
| 2 | FDS and FDP tendon compliance | `ward2006`: 1.2 (0.38) % at 22.5 N/cm²; the model has 3 % at F0; `hauraix2018` reports 8.1 % in vivo | At lower force in flexion the tendon stretches less, so the fibres sit longer. This **reduces** the loss: **−1 to −3 points** on `ward2006`, more on Hauraix's stretch | derived (helper) |
| 3a | Carpal-tunnel friction | μ 0.02–0.03 (the model's sheath composite; helper: canine A2 0.016, `uchiyama2008`); a turn of 0.39–0.51 rad at 45° (`keir1999`'s 50–65 %) | 1 − e^(−0.03 × 0.51) = 1.5 % of tendon force; **about +1 point** | derived |
| 3b | Bowstringing and the larger flexion lever | section 2 | **+4 to +12 points** with H1's lengths (script section 8, row A); more on the steeper limb (rows B and C) | derived |
| 4 | Neural drive | **`mogk2003` Fig. 4** (helper's graph read, neutral forearm, 100 % Gripmax): FDS about 55 → 42 % MVE (−24 %). The authors' text says the flexors were often more active with flexion "except in the 70 and 100 % trials" (p. 972, R45a re-read).<br>**`didomizio2008` Table 1:** FDS 38.4 → 31.2 % MVE free (−19 %), 46.1 → 37.9 splinted (−18 %). | If real, up to about 20 points. But a shorter muscle changes surface EMG amplitude, and crosstalk is not excluded. **A lead, not a value.** Correction: H2m's "flexor EMG stayed high in flexion (`mogk2003`)" holds below 70 % Gripmax, not at the maximum | measured EMG; split judged |
| 5 | Holding the wrist (co-activation) | Braced against free:<br>- `bhardwaj2011`: braced 46.3 % at 30°;<br>- `didomizio2008`: braced about 24 % against free about 35 % at 30° (graph read; the splint's effect on grip was not significant);<br>- `popp2023wrist` (precision grip, abstract): a robot holding the wrist raised force 20 % at every posture, so the shape is unchanged;<br>- `mogk2003`: free 43.6 % at 45°.<br>`goislard2020` (10 men): ECR loses about 60 % of its capacity near 50° of flexion | **0 to +11 points** in vivo. The model adds about 6.6 points (12.3 held at 45° against 5.7 braced at 30°; the angles differ) | measured; derived |

**Reconciliation** (derived, judged weights):
- The measured levers and the full-finger excursion on the `hauraix2018` anchor give 33–37 % braced at 30° and 52–57 % at 45°.
- Compliance takes off 1–3 points, and the extensors and friction add 2–6.
- Before any change in drive, that is **about 34–40 % at 30° and 53–60 % at 45°**. Measured: 46.3 % braced at 30° and 43.6 % held at 45°.
- The force–length explanation can therefore carry the whole measured loss once the two modelling gaps are closed. It may overshoot at 45°, but the anchor's SD band (34–69 %) is wide.
- A drop in neural drive is not needed to explain the loss, and may still contribute.

## 4. Are the targets like for like? (question 4)

| | Model, braced lab (`arm_catchup`) | Model, held wrist (`grasp.rs`) | `bhardwaj2011` (full; R45a re-read) | `mogk2003` (full; R45a re-read Table 2, Discussion) |
|---|---|---|---|---|
| Wrist control | fixed coordinate (a splint) | balanced by the muscles | thermoplastic splint with a dorsal aluminium strip | held by the subject, checked on video |
| Flexion angle | 30° | 45° | 30° (splint) | target 45°; the attained flexion angle is not printed (extension attained 42.4° with the forearm neutral) |
| Elbow, forearm | 90°, neutral | as the lab | standing, 90°, neutral | seated, 105°, neutral |
| Handle | 48 mm cylinder | same | Jamar, two bars; handle position not stated | MIE dynamometer, two bars, 5.0 cm span |
| Fingers | MCP 61° only (lumped); **no PIP or DIP** | same | all joints closed on the bar | same |
| Subjects | | | 100: 60 M, 40 F, not split | 5 M, 5 F; loss 45.8 % (M), 41.4 % (F); **43.6 % sexes equal** (H2m) |
| Protocol | | | one attempt per posture, unsplinted first, splints in sequence (order not randomised); the splint costs 19–25 % | maximal grip per posture |

**Reading (judged).**
- The wrist control matches each test as H2m set them.
- The main unlike part is the fingers. H1 closes only the knuckle, and every subject closes the PIP and DIP. That alone removes 0.08 L0 of FDS and 0.16 L0 of FDP excursion (section 1). So **H1 cannot be like for like with any grip target until its tendons carry the measured finger excursion**, or the tests run on H2's fingers (`shimawaki2019` posture, H2c).
- The bar and the cylinder differ in shape. No measured finger angles on a Jamar or MIE bar were found (Lee & Rim 1991 on cylinders, unregistered, and `shimawaki2019` are the nearest; data request).
- `bhardwaj2011`'s fixed order and single attempts could inflate the 30° loss (fatigue, judged), and it has no SD.
- `didomizio2008` (5 F, 5 M, both conditions at 30°) would give a sex-balanced, braced-and-free pair. Its figure has to be digitised first (data request; helper's graph values only).

## 5. Proposal for a build lane: operating lengths like for like from measurement

Steps in order. Each is run and reported on its own; no measured window is loosened. Model-own pins may be re-pinned with comments.

1. **Diagnose first** (derived; cheap). Print FDS (both heads), FDP and FPL fibre lengths in four places:
   - (a) at `hauraix2018`'s posture (wrist 0, MCP, PIP and DIP 0, elbow 60°, forearm mid-rotation, judged), rigid and at maximal activation with the tendons in balance;
   - (b) in H2's measured grip posture at wrist 0, 30° and 45°;
   - (c) in H1 at closure at the same angles;
   - (d) each tendon's wrist excursion from 0 to 40° of flexion, as an effective lever against `rolecki1978`.

   Also print H2's atlas reference finger angles: H1's reference is 15.6° at the knuckle (arm.json, `grasp.reference_angle` 0.273 rad). Step 1 tells whether H2's slips already sit near 0.77 and 0.69 in the grip. H2's T-G1 sweep falls only 12 % from 0 to 40° (H2f), so they may not.
2. **Wrist levers (measured).** If the effective levers fall short of `rolecki1978`'s sex-weighted 16.4 mm (FDS, FDP) and 17.9 mm (FPL), adjust the carpal-tunnel path (the retinaculum's via level and the wrist wrap's radius), not the tendon. Add a test: the effective lever between 0 and 40° within the range of the four hands (FDS 10.0–19.4, FDP 9.8–19.5 mm; window judged, as n is 4). Report extension (9.5–11.0 mm) too.
3. **The anchor (derived from measured).** Add an operating entry for FDS (both heads), for example `[operating.finger_flexors_mvc]`:
   - pose: wrist 0, MCP, PIP and DIP 0, elbow 60°, forearm 0;
   - `norm_fibre_length = 1.00` at maximal activation;
   - source `hauraix2018`, kind "measured" (the anchor is derived, 0.947 against 0.949).

   The builder sets slack = (path − l · L0 · cos α) / (1 + tendon strain at F0 · f_active(l)). That is a new builder rule (the existing rule is rigid). The sex rule cannot be met (men only); flag it. Report runs at ±1 SD (±0.055 l).
4. **FDP and FPL (judged).** They take FDS's rule; no in-vivo length exists. Label them judged, with a data request (section 6).
5. **H1's lumped tendons (derived from H2).** Set the knuckle tendons' slack so that H1's fibre length at wrist 0 and closure equals H2's in the measured grip posture at the same state. Equivalently, shorten H1's path by the missing IP excursion: FDS 6.5 mm, FDP 13.7 mm (script section 4), keeping H1's knuckle levers for the moments. The alternative is to move the flexed-wrist tests to H2. Both should agree once step 1 is read.
6. **Re-run and report:**
   - both flexed-wrist tests (`mogk2003` held; `bhardwaj2011` braced);
   - the strongest grip (`odriscoll1992grip`) and the held-wrist neutral grip (−0.14 → expect about −14 % of the neutral moment, derived);
   - the squeeze test (R18e's band);
   - the curls and H2's T-G1;
   - the per-muscle trace of H2m 1.1.

   If the neutral grip falls below 1 SD, report it as an honest failure.
7. **Later (data):** a `didomizio2008` braced-and-free test at 30° once digitised; the extensors' passive force when `keir1996passive` is read.

**What not to do.** Do not tune the anchor to hit 43.6 %. The band 34–69 % at 45° covers it, and the anchor's spread, not the target, should decide.

## 6. Data requests (listed in `data-requests.md` 1.R45a, not sent)

- New measurement: FDS, FDP and FPL sarcomere lengths in vivo against wrist and finger angles, in women and men. This would be intraoperative laser diffraction during FDS or FDP procedures, or microendoscopy.
- `hauraix2018`: per-participant L0, rest length and the FDS levers its hand model used; the forearm rotation.
- `lieber1992`: per-muscle sarcomere lengths at fixation (elbow 90°, wrist neutral, supinated, fingers free).
- `armstrong1978`: full text (levers by tendon and wrist side, specimen sex, whether the retinaculum was intact).
- `didomizio2008`: Fig. 1's grip values with SDs by condition; `mogk2003`: the attained flexion angles and Fig. 4's values.
- `caumes2019` and `goislard2023forcelength`: the FDS lengths and levers their model used per posture.
- `wehbe1985`: the wrist range and per-subject excursions.
- Finger joint angles on a Jamar or MIE dynamometer bar at a 4.8–5 cm span, by sex.

## 7. Checks

- `python3 tools/book/sources.py check`: 2,541 sources ok (7 new in `reference/sources/r45a.toml`).
- `tools/research/r45a/r45a_grip_lengths.py`: 5 of 5 checks (it reproduces H2m's 40° moments within 0.02 N·m, H2m's 8.7 % fall from neutral within 1 point, and H2p's 5.7 % at 30°).
- No cargo, test, clippy, book build, labcheck or proofs were run. Nothing in the model, the tests or the book changed (low-resource research lane).

## Sources

**New** (`reference/sources/r45a.toml`; Crossref checked): `rolecki1978`, `armstrong1978`, `didomizio2008`, `wehbe1985`, `kociolek2011`, `rakauskas2023`, `ponten2007`.

**Read in full here, already registered:**
- `hauraix2018` and `goislard2020` (HAL author copies; `goislard2020` is registered as abstract-read by R43a);
- `goislard2023forcelength` (HAL);
- `caumes2019`, `bhardwaj2011` and `mogk2003` (author PDF, helper).

**Used, already registered:** `lieber1992`, `mirakhorlo2016`, `ruggiero2016`, `fleeter1985`, `benoit2025`, `llewellyn2008`, `cromie2013`, `lieber1994`, `lieber1997jeb`, `ljung1999`, `lieber1998`, `lieber1996fcu`, `lieber1997fcu`, `lieber2005br`, `friden1998`, `friden2004`, `gonzalez1997`, `keir1999`, `kline1992`, `kiritsis1995`, `keir1996passive`, `knutson2000`, `ward2006`, `uchiyama2008`, `popp2023wrist`, `shimawaki2019`, `persad2021`, `odriscoll1992grip`.

**Leads, not registered:** Li et al. 2024 (IEEE TBME 71:3370, forearm MR tractography, 12 subjects); Lee & Rim 1991 (J Biomed Eng 13:152, finger angles on cylinders, 4 subjects); Gülke et al. 2016 (simulated wrist fusion at 20° flexion, 23–42 % loss, helper abstract); Duque 1995, Kattel 1996 and Claudon 1998 (via `mogk2003` Table 2).
