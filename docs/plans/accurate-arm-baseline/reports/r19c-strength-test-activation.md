# R19c: muscle activation during wrist and elbow strength tests

Research round R19, topic c, 2026-11-19. Base `feature/accurate-arm-baseline` at `9b941036`. No model value, test, registry or book file was changed. Every "computed here" number comes from `tools/research/r19c/r19c_activation.py` (27 of 27 values match; see that folder's README).

Labels follow `reports/r10a-connective-tissue.md` and R18:
- read depth is given per source (full, abstract, figure);
- "computed here" is arithmetic in the script;
- **derived** means obtained from sourced values plus a stated assumption;
- **(judgement)** marks an opinion.

Abstract-only numbers are leads, not inputs.

## Summary

**The question.** How hard real people drive each muscle in a maximal wrist or elbow strength test, so that the model's strength checks compare like with like.

The model's strength rule, `common::strength` in `crates/biomech_arm/tests/common/mod.rs`, sets:
- **activation 1.0** (fully switched on) for every muscle with a moment arm in the tested direction, the finger muscles included;
- **activation 0.01** (at rest) for every muscle pulling the other way, the **antagonists**.

EMG (electromyography: the electrical activity of a muscle, recorded from the skin) shows how hard each muscle was driven. It is given as a percentage of that muscle's largest recorded activity, written "% MVC" (maximal voluntary contraction).

**Findings.**

1. **The finger muscles' activity depends on what the hand was doing in each study.**
   - **`delp1996`** is the study the failing ulnar deviation check uses. In its flexion and extension trials the men were told to include their finger flexors and extensors, because in pilot trials they could not make a maximal wrist effort with their fingers limp. Their fingers were held flexed by rubber bands. Full activation of the finger muscles on the working side is therefore like for like in flexion and extension.
   - In `delp1996`'s radial and ulnar deviation trials the fingers were left free and no finger EMG was recorded. Full activation is therefore an assumption the study does not support.
2. **Grip changes wrist strength (`seo2008`, full read; 6 men and 6 women).**
   - Gripping harder raised maximal wrist flexion 34 % and lowered extension 9 %.
   - During maximal flexion with the subjects' own preferred grip, FDS (flexor digitorum superficialis) was at 57 % and FDP (flexor digitorum profundus) at 76 % of their maximal EMG.
   - During maximal extension the same finger flexors, now pulling against the movement, were at 19 % and 17 %.
3. **In ulnar deviation with a gripped handle** (`rezende2023`, read off a figure), the finger extensor EDC was at about 15 % (quartiles 10–36 %). In radial deviation it was at about 63 %. No study found measures FDS or FDP during maximal radial or ulnar deviation.
4. **Antagonists are active in maximal efforts.**
   - Wrist: during maximal flexion, `delp1996` measured wrist-extensor co-contraction (the muscles on the other side working at the same time) above 20 % in 7 of 10 men, with a mean of 25 % at the neutral wrist.
   - Elbow: during maximal elbow flexion, triceps was at 26 % (SD 19) of its maximal EMG (`bazzucchi2006`, abstract). During maximal extension, biceps was at 6 %.
   - Surface EMG of antagonists is inflated by crosstalk, the pick-up of a neighbouring muscle's signal, so these are upper values **(judgement)**.
5. **Prime movers are not quite fully driven.**
   - Elbow flexors: voluntary activation is 96 % in young men (`arney2025`) and 93 % with the forearm supinated (`kohn2018`).
   - Wrist: `delp1996` found the activation of the working muscles constant over the middle of the range. It fell to about 40 % of its peak at the end of the range where those muscles are longest (flexors with the wrist fully extended, extensors with it fully flexed). That bears directly on the failing wrist-flexion-peak check (section 4).

**Effect on the ulnar deviation check** (computed here, at the neutral wrist, with line-model round 2's moments by muscle):

| Finger-muscle activations | Moment (N·m) | SD from `delp1996`'s 9.1 |
|---|---|---|
| As now (1.0) | 16.81 | +3.5 |
| At rest | 12.22 | +1.4 |
| Proposed central (flexors 0.30, extensors 0.15) | 13.35 | +1.9 |
| Proposed high (0.65, 0.36) | 14.73 | +2.6 |

Antagonist radial deviators would lower each figure further, by an amount not computed here (section 3.3).

**Recommendation.**
- Give each strength comparison an activation rule matched to its study's conditions (table in section 5):
  - prime movers at their measured voluntary activation;
  - finger muscles at the level the hand's task implies;
  - antagonists at their measured co-activation.
- Re-fit the specific tension under the new rule. It was fitted under the present one; an illustrative estimate is a factor of about 1.11 (section 3.4).
- At the elbow, a measured rule makes the near-extension shortfall worse: 15° flexion moves from 1.99 to about 2.35 SD low before the re-fit. That is consistent with R19d's finding that the model is weak near extension.

**Open questions for the owner.**
1. Adopt per-study activation rules, with the specific tension re-fitted?
2. Accept the judgement-based finger activations (0.30 and 0.15) for the deviation trials, where no measurement exists?
3. Use `seo2008`'s grip-level table, which gives wrist strength with FCR, ECR, FDS and FDP EMG at five grip levels, as a new like-for-like check?

## 1. What the model does now

`common::strength(arm, coordinate, q)` returns, for each direction:
- the sum over muscles with a moment arm that way, at activation 1.0;
- plus the sum over all others at activation 0.01, which is passive only.

The rule therefore assumes three things:
1. voluntary activation of 100 % in every agonist;
2. finger muscles fully active whenever their tendons have leverage in the tested direction;
3. no antagonist co-activation.

Wrist tests:
- `wrist_strength_compared_with_measurements` uses `delp1996`.
- `..._each_man_of_holzbaur_2007` uses `holzbaur2007mom`.
- `..._every_isometric_study_of_men` uses `yoshii2015`, `seo2008`, `ikeda2025`, `ladelfa2015` and `plewa2016` via `napper2023`, and `decostre2015`.

Elbow tests:
- `atlas_arm.rs` uses `freylaw2012` and `holzbaur2007mom`.
- `muscle_dynamics.rs` fits the specific tension to `holzbaur2007mom`'s men with this same rule.

## 2. The conditions of each measured study

Read from each source. "Hand" is what the hand did, which sets how much the finger muscles were asked for.

| Study (depth) | Subjects | Posture | Hand | Finger EMG | Antagonist EMG |
|---|---|---|---|---|---|
| `delp1996` (full, rendered scan pp. 1371–1374) | 10 healthy men, 23–33 y; height and mass not given | Seated, shoulder abducted 90°, elbow 90°. Flexion–extension with the forearm 90° supinated; deviation with it neutral | Fibreglass cast 1.5 cm wide at the distal metacarpals, fixed to a 6-DOF load cell; thumb and fingers free. **Flexion–extension:** interphalangeal joints held flexed by stiff rubber bands, and subjects told to include the digital flexors and extensors. **Deviation:** fingers unconstrained. | none | FCR and ECRL/ECRB surface EMG. Extensors co-contracted > 20 % in 7 of 10 men during flexion (mean peak 25 % at the neutral wrist, mid-range 40° extension to 20° flexion). Only 3 men co-contracted during extension. |
| `seo2008` (full, author manuscript, numbers only) | 6 M + 6 F, 18–35 y (27.1, SD 5.4) | Seated, elbow about 90°, forearm semi-prone on a table, wrist neutral | Power grip on a grip dynamometer, at 5 grip levels | FDS, FDP (Table 1) | FCR, ECR (Table 1) |
| `yoshii2015` (registered, full) | 10 men, 22–31 y, both wrists | Elbow 45°, forearm strapped, three forearm rotations | Handle held, palm parallel to it | none | none |
| `ikeda2025` (registered, full; CC BY-NC-ND) | 20 men, 29.2 y, 1.723 m | Elbow 90°, forearm neutral, wrist 20° extension | Handle gripped | EMG at 75 % of maximum only | — |
| `decostre2015` (registered, full) | 345, ages 5–80; the model uses men of 20–29 | Elbow 60°, shoulder 30° abducted and 30° flexed, forearm neutral | Metacarpals held in a padded U-shaped support (hand fixed; fingers not described, so presumably free and not gripping) | none | none |
| `holzbaur2007mom` (registered, full) | 5 M + 5 F, young | Wrist neutral, forearm pronated, elbow 90° (Biodex) | Not recorded in the registry's transcription | none | none |
| `ladelfa2015`, `plewa2016` (second-hand via `napper2023`) | 12 / 14 men | Not stated | Plewa: instrumented handle | — | — |
| `freylaw2012` (registered, full) | 30 men, 24.2 y, 1.801 m, 81.5 kg | Seated, shoulder about 25° flexed, forearm supinated (Biodex) | Not stated in the registry | — | — |
| `holzbaur2007mom`, elbow | as above | Elbow 90°, forearm supinated, wrist braced neutral | Wrist braced | — | — |

## 3. What EMG shows

### 3.1 Finger muscles in wrist flexion and extension

**`delp1996`'s own statement** (p. 1374, read in full):
- "The fingers were observed to tense during the maximum contractions. In preliminary trials, subjects were unable to perform maximum wrist contractions while leaving the fingers flail."
- The subjects were therefore instructed to include the digital flexors and extensors.
- The authors estimate that FDS and FDP could roughly double the flexion capacity of FCR and FCU at neutral. For extension, ED provides "roughly 30 %" of the extensors' capacity.
- Full activation of the working-side finger muscles is therefore like for like for `delp1996`'s flexion and extension **(judgement, on the authors' own description)**.

**`seo2008` Table 1** (6 men and 6 women pooled; EMG as % of the highest value of that muscle over all the session's maximal exertions; mean ± SD):

| Task, grip level | Grip force (N) | Wrist moment (N·m) | FCR | ECR | FDS | FDP |
|---|---|---|---|---|---|---|
| Max flexion, minimum grip | 56 ± 54 | 9.1 ± 4.2 | 68 | 11 | 32 | 64 |
| Max flexion, preferred grip | 165 ± 115 | 10.6 ± 4.9 | 76 | 12 | 57 | 76 |
| Max flexion, maximum grip | 289 ± 125 | 12.2 ± 5.5 | 84 | 13 | 85 | 90 |
| Max extension, minimum grip | 38 ± 38 | 6.6 ± 3.3 | 10 | 75 | 11 | 12 |
| Max extension, preferred grip | 102 ± 65 | 6.4 ± 3.2 | 11 | 79 | 19 | 17 |
| Max extension, maximum grip | 181 ± 72 | 6.0 ± 2.8 | 23 | 85 | 30 | 28 |

(30 % and 60 % grip rows omitted; they lie between. Grip strength 462 ± 61 N in men and 211 ± 58 N in women.)

What the table shows:
- **Flexion:** max over min grip is 1.34; preferred over min is 1.16 (computed here).
- **Extension:** max over min grip is 0.91 (computed here).
- The subjects could not grip fully while extending: grip force reached 0.54 of grip strength with maximal grip effort (0.86 in flexion; computed here).
- Seo's own model, with these EMG values, predicted the normalised strengths. In absolute terms its predictions were 19 % low.
- Even the prime movers sat at 68–85 % of their session maxima. Part of that is normalisation to the strongest of many tasks **(judgement)**.

### 3.2 Finger muscles in radial and ulnar deviation

**No study found records FDS or FDP during a maximal radial or ulnar deviation effort.** Searches covered PubMed, Europe PMC and general web search.

`buchanan1993` (abstract) is the lead the line-model round named:
- It recorded only two flexors and three extensors of the wrist, with no finger muscles.
- `gonzalez1997` (full, author-hosted scan, p. 705–706) confirms this, and itself modelled 15 muscles, finger muscles included, for flexion–extension only.

**`rezende2023`** (bioRxiv preprint, CC BY-ND 4.0; Fig. 3 read off box plots, about ±3 % of MVC):
- 22 adults (14 F, 8 M), 24.5 (SD 5.0) y; vertical handle, elbows on the table.
- EDC median about 15 % (quartiles about 10–36 %) in the **ulnar pull** and about 63 % (42–87 %) in the **radial pull**.
- EDC reached 95 % in grip.
- FCR median about 26 % (14–51 %) in the ulnar pull.
- Fig. 2 shows which task gave each muscle its maximum. FDS: mostly pronation and grip. ECU: mostly the ulnar pull. FCU: grip (half the subjects) and pull.
- These were gripping tasks. `delp1996`'s deviation trials had the fingers free, so finger activity there is if anything lower **(judgement)**.

### 3.3 Antagonists

| Joint, task | Antagonist | Activity | Subjects | Source (depth) |
|---|---|---|---|---|
| Wrist, max flexion | wrist extensors (ECRL/ECRB) | > 20 % in 7 of 10; mean peak 25 % at neutral, mid-range only | 10 men, 23–33 y | `delp1996` (full) |
| Wrist, max flexion | ECR | 11–13 % | 6 M + 6 F | `seo2008` (full) |
| Wrist, max extension | FCR | 10–23 % (rising with grip) | as above | `seo2008` |
| Wrist, max extension | FDS, FDP | 11–30 %, 12–28 % | as above | `seo2008` |
| Wrist, ulnar pull | FCR (a radial deviator) | about 26 % (14–51) | 22 adults | `rezende2023` (figure) |
| Wrist, radial pull | EDC (an ulnar deviator in the model) | about 63 % (42–87) | 22 adults | `rezende2023` (figure) |
| Elbow, max flexion | triceps | 26.0 % (SD 19.0), surface RMS normalised to triceps MVC | 12 men | `bazzucchi2006` (abstract) |
| Elbow, max flexion | triceps | 18.9 (SD 12.1) % of the biceps' EMG (not normalised to triceps) | 10 resistance-trained men, 25.5 y, 1.831 m, 92.5 kg | `cadigan2017` (full, CC BY) |
| Elbow, max extension | biceps | 5.7 % (SD 5.2) | 12 men | `bazzucchi2006` (abstract) |
| Elbow, max flexion and extension | co-activation, young against old men | old 5 % higher; values in the full text | 20 young (23 y), 13 old men | `klein2001` (registered, abstract) |

Radial deviation is +3.6 SD too strong in the model. `rezende2023`'s EDC at about 63 % during radial pulls suggests real antagonist activity there that the rule leaves out. EDC's deviation arm is ulnar in the model (3.9 mm; EDM 16.7 mm). So the same rule change that weakens ulnar deviation (fewer finger muscles helping) also weakens radial deviation (finger extensors opposing) **(judgement)**. Neither antagonist moment is computed here: the per-muscle radial moments are not in any committed report.

### 3.4 Prime movers' voluntary activation

| Muscle group, posture | Voluntary activation | Method | Subjects | Source (depth) |
|---|---|---|---|---|
| Elbow flexors, 90°, supinated | 96.0 (SD 3.7) % | TMS twitch interpolation | 14 young men, 24.0 y, 1.79 m, 81.9 kg | `arney2025` (full) |
| Elbow flexors, 110° included angle, supinated | 93.0 (SD 5.2) % | biceps motor-point stimulation | 11 men, 23 y | `kohn2018` (full, CC BY) |
| Elbow flexors, pronated | 70.9 (SD 20.4) % | as above | as above | `kohn2018` |
| Wrist flexors and extensors | EMG constant over mid-range; about 40 % of peak at the end of range where the agonists are longest | surface EMG, FCR and ECR | 10 men | `delp1996` (full) |

**Illustrative effect at the elbow** (computed here, at `freylaw2012`'s size, with the model's moments from `models/arm/build-report.md`):
- Flexion = 0.96 × the flexors' maximum − 0.10 × the extension moment, taken as the triceps' active moment.
- At 15°: 24.7 N·m, 2.35 SD low (as now 1.99 SD low).
- At 90°: 61.2 N·m, +0.07 SD (as now +0.63 SD).
- 0.10 is a central value below `bazzucchi2006`'s 26 %, allowing for crosstalk **(judgement)**.
- The specific tension (50.8 N/cm²) was fitted to `holzbaur2007mom`'s men under the present rule. Re-fitted under this rule it would rise by about 1.11 (the factor that restores 68.2 N·m at 90°; computed here, illustrative). The shape of the curve, weak near extension, would remain (R19d).

## 4. What it means for each failing check

- **Ulnar deviation (+3.8 SD at the peak).**
  - With the finger muscles at rest the moment at neutral is 12.22 N·m, +1.4 SD. With the proposed central activations it is 13.35 N·m (+1.9 SD), and its peak, if the model's peak-to-neutral ratio of 1.07 holds, 14.2 N·m (+2.1 SD from 9.5).
  - Antagonist radial deviators would lower it further. FCR at about 26 % in ulnar pulls is the only measured one.
  - The check's present window (+1.5 to +3.0 SD) was set to record the excess. A rule change would need the window re-set to "within 1 SD" or similar, an **owner decision**.
- **Wrist flexion peak (19.3 N·m at 50° extension, +1.9 SD; measured peak at 40° flexion).**
  - `delp1996` themselves attribute part of the fall in the measured flexion moment with the wrist extended to lower agonist activation: about 40 % of peak with the wrist fully extended.
  - An activation that falls with wrist extension, from 1.0 at mid-range to 0.4 at the end of range, would lower the model's moment at 50° extension and move its peak toward neutral.
  - How far is not computed here (the per-muscle flexion moments by angle are not committed). This is the most direct measured explanation found for that check **(judgement)**.
- **Holzbaur wrist extension (0.45–0.7 of the five men).** A lower rule makes it lower. That shortfall is the triceps-like size question, not activation.
- **Elbow** (`freylaw2012`; A3 criterion < 2 SD everywhere). A measured rule would push 15° flexion past 2 SD before the specific tension is re-fitted (section 3.4). R19d shows the near-extension weakness is a model property, mainly leverage, not an artefact of the rule.

## 5. Proposed activation rule for the strength comparisons

Each comparison gets the activation its study's conditions imply. Values are activations (0–1). "Central (range)". Each value below is measured unless marked **(judgement)**.

| Comparison (test) | Prime movers | Finger muscles, working side | Finger muscles, opposite side | Wrist antagonists | Basis |
|---|---|---|---|---|---|
| `delp1996` flexion / extension | 1.0 mid-range (40° ext to 40° flex), falling linearly to 0.4 at the end of range where the agonists are longest | 1.0 (0.85–1.0): subjects told to include them | 0.12 (0.11–0.19): fingers held flexed by bands, not gripping | flexion: 0.25 mid-range (0–0.25), 0 beyond; extension: 0.05 (0–0.1) | `delp1996`; `seo2008` max-grip FDS 0.85, FDP 0.90; min-grip antagonist finger flexors |
| `delp1996` radial / ulnar deviation | 1.0 | flexors 0.30 (0–0.65), extensors 0.15 (0.10–0.36) **(judgement; no deviation-task finger flexor EMG exists)** | — | ulnar: radial deviators 0.26 (0.14–0.51); radial: ulnar-side finger extensors 0.63 (0.42–0.87) | `rezende2023` (figure); `seo2008` min-grip FDP 0.64 as the upper bound |
| Handle gripped, flexion (`yoshii2015`, `ikeda2025`, `plewa2016`, `holzbaur2007mom` if a handle) | 1.0 | FDS 0.57, FDP 0.76 (preferred grip; 0.32–0.85, 0.64–0.90) | ED 0.1 **(judgement; not recorded)** | extensors 0.12 (0.11–0.13) | `seo2008` |
| Handle gripped, extension | 1.0 | ED 1.0 **(judgement)** | FDS 0.19, FDP 0.17 (0.11–0.30) | flexors 0.11 (0.10–0.23) | `seo2008` |
| `seo2008` itself | as its Table 1, row by row (FCR, ECR, FDS, FDP measured; FCU and PL as FCR, ECU as ECR, as Seo did) | | | | `seo2008` |
| `decostre2015` (metacarpals in a support, fingers not gripping) | 1.0 | flexion: FDS 0.32, FDP 0.64 (min grip) | extension: FDS 0.11, FDP 0.12 | as `seo2008` min grip | `seo2008` min-grip rows |
| Elbow flexion (`freylaw2012`, `holzbaur2007mom`) | 0.96 (0.93–0.99) | wrist and finger muscles crossing the elbow: 0.3 **(judgement; not recorded)** | — | triceps 0.10 (0.05–0.26) | `arney2025`, `kohn2018`, `bazzucchi2006`, `cadigan2017` |
| Elbow extension | 0.96 **(judgement: no triceps VA source read)** | — | — | biceps, brachialis, brachioradialis 0.05 (0–0.11) | `bazzucchi2006` |

**Subject metadata to carry with the rule:**
- sex and age band (young men for every row above except `seo2008`'s pooled table and `rezende2023`'s mixed group);
- whether the hand gripped;
- forearm rotation (voluntary activation falls to 0.71 pronated, `kohn2018`);
- the wrist's place in its range.

Older men co-activate about 5 % more (`klein2001`). This is for the later personalisation, which is not built.

**How to build it (proposed, not done):**
1. Give `common::strength` an `Activation` argument: per-muscle activation by role (prime mover, working-side finger, opposite-side finger, antagonist), with the role from the sign of each moment arm and a finger flag on the muscle definition.
2. One constant table per study, as above, with its source ids.
3. Compute the per-muscle moments in each posture as a committed diagnostic, and record the before and after in each test's printout.
4. Re-fit the specific tension (`the_specific_tension_is_the_best_fit_to_the_strength_of_holzbaurs_men`) under the new rule. Then re-set each check's window from the evidence, never to fit the model (owner decision).

## 6. Validation targets

- **`seo2008` Table 1** (above): wrist flexion and extension strength at five grip levels, with FCR, ECR, FDS and FDP EMG.
  - The model, driven with these activations, should reproduce the 1.34 and 0.91 ratios.
  - It is the only like-for-like test of finger involvement found.
- **`delp1996`:** co-contraction 25 % and the 40 % end-of-range activation, as inputs, should move the model's flexion peak toward 40° flexion.
- **`rezende2023`:** EDC about 15 % in ulnar pulls and 63 % in radial pulls, FCR about 26 % in ulnar pulls. These are inputs, not outputs.

## Proposed CSV rows

Columns as `reference/measurements/c_*` and `e_multi_*`. Read depth in `read_depth`; values are as printed or read off a figure.

```
quantity,group,value,unit,spread,spread_type,n,condition,locator,read_depth,source_id
FDS EMG during max wrist flexion,6 M + 6 F 18-35 y pooled,57,% of session max EMG,25,SD,12,preferred grip; seated; elbow ~90 deg; forearm semi-prone; wrist neutral,Table 1,full,seo2008
FDP EMG during max wrist flexion,6 M + 6 F 18-35 y pooled,76,% of session max EMG,16,SD,12,preferred grip,Table 1,full,seo2008
FDS EMG during max wrist extension,6 M + 6 F 18-35 y pooled,19,% of session max EMG,9,SD,12,preferred grip,Table 1,full,seo2008
FDP EMG during max wrist extension,6 M + 6 F 18-35 y pooled,17,% of session max EMG,11,SD,12,preferred grip,Table 1,full,seo2008
ECR EMG during max wrist flexion (antagonist),6 M + 6 F 18-35 y pooled,12,% of session max EMG,6,SD,12,preferred grip,Table 1,full,seo2008
FCR EMG during max wrist extension (antagonist),6 M + 6 F 18-35 y pooled,11,% of session max EMG,8,SD,12,preferred grip,Table 1,full,seo2008
max wrist flexion moment at max grip over min grip,6 M + 6 F pooled,1.34,ratio,,,12,from Table 1 means (computed),Table 1,full,seo2008
wrist extensor co-contraction during max flexion,10 men 23-33 y,25,% (Perotto method),,,10,peak mean at neutral wrist; >20% in 7 of 10; mid-range 40 ext to 20 flex,p. 1373-1374,full,delp1996
wrist agonist EMG at end of range,10 men 23-33 y,40,% of peak activation,,,10,flexors at full extension; extensors at full flexion,p. 1373,full,delp1996
EDC EMG in max ulnar pull,22 adults (14 F 8 M) 24.5 y,15,% MVC (median; IQR ~10-36),,,22,vertical handle gripped; elbow on table,Fig. 3B (read off),figure,rezende2023
EDC EMG in max radial pull,22 adults (14 F 8 M) 24.5 y,63,% MVC (median; IQR ~42-87),,,22,vertical handle gripped,Fig. 3B (read off),figure,rezende2023
FCR EMG in max ulnar pull,22 adults (14 F 8 M) 24.5 y,26,% MVC (median; IQR ~14-51),,,22,vertical handle gripped,Fig. 3A (read off),figure,rezende2023
triceps antagonist EMG during max elbow flexion,12 men,26.0,% of triceps MVC RMS,19.0,SD,12,isometric MVC,Abstract,abstract,bazzucchi2006
biceps antagonist EMG during max elbow extension,12 men,5.7,% of biceps MVC RMS,5.2,SD,12,isometric MVC,Abstract,abstract,bazzucchi2006
triceps EMG during max elbow flexion,10 resistance-trained men 25.5 y,18.9,% of biceps EMG,12.1,SD,10,pre-fatigue MVC,Results,full,cadigan2017
elbow flexor voluntary activation,11 men 23 y,93.0,%,5.2,SD,11,supinated; elbow 110 deg included; motor-point stimulation,Abstract,full,kohn2018
elbow flexor voluntary activation,11 men 23 y,70.9,%,20.4,SD,11,pronated,Abstract,full,kohn2018
```

## Proposed book sections

1. **"How hard does a person push?"** (muscle chapter, after the strength-rule section of `whole-arm-1d.md`).
   - Principle: a measured joint moment is net. It counts agonists below full drive, antagonists working against them, and helpers such as the finger muscles whose drive depends on the hand's task.
   - Prerequisites already in the book: activation, moment arms, the strength rule.
2. **"Grip changes wrist strength"** (wrist chapter).
   - Principle: tendons that cross two joints couple them. `seo2008`'s 34 % gain and 9 % loss follow from the finger flexors' place in front of the wrist axis.
   - Prerequisites: wrist moment arms, the carpal tunnel.

## Proposed labs

1. **"Who is pushing?"**
   - The reader sets the finger flexors', finger extensors' and antagonists' activations for a wrist deviation or flexion test, and sees the moment and its SD against `delp1996`, `seo2008` and others.
   - It shows how much of a "strength" comparison is an assumption about activation.
   - Compute: one static evaluation of about 25 muscles per change, under 1 ms in WASM.
2. **"Grip while you push."**
   - A slider for grip level drives FDS and FDP from `seo2008`'s table. The plot shows wrist flexion and extension strength against grip force, with Seo's means.
   - Compute: static, trivial.

## Proposed Lean statements

- **Provable:** for fixed moment arms and forces, the net moment is monotone non-decreasing in each agonist's activation and non-increasing in each antagonist's. So the present rule (agonists 1, antagonists at rest) is an upper bound on the net moment under any activation pattern in [0, 1]. This is a short lemma on sums over a finite set.
- **Provable:** with activations bounded as in the table, the net moment lies between the sums at the bounds. That is the interval the tests should compare.
- **Must be tested, not proved:** that the measured EMG levels map to activation linearly, and that crosstalk does not dominate antagonist EMG. These are empirical.

## Sources

| Proposed id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `delp1996` (registered) | Delp SL, Grierson AE, Buchanan TS (1996). Maximum isometric moments generated by the wrist muscles in flexion-extension and radial-ulnar deviation. J Biomech 29:1371–1375. | doi:10.1016/0021-9290(96)00029-2; author-hosted scan research.me.udel.edu/buchanan/PDF_Files/ | closed | full (pp. 1371–1374 re-read on the rendered scan for the hand and EMG conditions) |
| `gonzalez1997` (registered) | Gonzalez RV, Buchanan TS, Delp SL (1997). How muscle architecture and moment arms affect wrist flexion-extension moments. J Biomech 30:705–712. | doi:10.1016/S0021-9290(97)00015-8 | closed | pp. 705–706 (rendered scan) |
| `seo2008` (registered) | Seo NJ, Armstrong TJ, Ashton-Miller JA, Chaffin DB (2008). Wrist strength is dependent on simultaneous power grip intensity. Ergonomics 51:1594–1605. | doi:10.1080/00140130802216925; PMC6755327 | closed (author manuscript) | full |
| `buchanan1993` | Buchanan TS, Moniz MJ, Dewald JP, Rymer WZ (1993). Estimation of muscle forces about the wrist joint during isometric tasks using an EMG coefficient method. J Biomech 26:547–560. | doi:10.1016/0021-9290(93)90016-8 | closed | abstract (via an index); no finger muscles recorded, as confirmed by `seo2008` and `gonzalez1997` |
| `rezende2023` | Aramayo Gomes Rezende M, Akinnola OO, Kedgley AE (2023). Uniformity of performance during the collection of maximum voluntary contraction tasks for the muscles of the forearm. bioRxiv preprint. | doi:10.1101/2023.03.29.534788 | CC BY-ND 4.0 | text and Figs. 2–3 (values read off box plots) |
| `bazzucchi2006` | Bazzucchi I, Sbriccoli P, Marzattinocci G, Felici F (2006). Coactivation of the elbow antagonist muscles is not affected by the speed of movement in isokinetic exercise. Muscle Nerve 33:191–199. | doi:10.1002/mus.20462 | closed | abstract |
| `cadigan2017` | Cadigan EWJ, Collins BW, Philpott DTG, Kippenhuck G, Brenton M, Button DC (2017). Maximal voluntary activation of the elbow flexors is under predicted by transcranial magnetic stimulation compared to motor point stimulation prior to and following muscle fatigue. Front Physiol 8:707. | doi:10.3389/fphys.2017.00707; PMC5611415 | CC BY | full (EMG results paragraph) |
| `kohn2018` | Kohn S, Smart RR, Jakobi JM (2018). Voluntary activation and twitch potentiation of the elbow flexors across supinated, neutral, and pronated forearm orientations. Physiol Rep 6:e13560. | doi:10.14814/phy2.13560; PMC5789656 | CC BY | full |
| `klein2001` (registered) | Klein CS, Rice CL, Marsh GD (2001). J Appl Physiol 91:1341–1349. | doi:10.1152/jappl.2001.91.3.1341 | closed | abstract |
| `arney2025` (registered) | Arney BE et al. (2025). Physiol Rep 13:e70581. | doi:10.14814/phy2.70581 | CC BY | full |
| `finsen2005` | Finsen L, Søgaard K, Graven-Nielsen T, Christensen H (2005). Activity patterns of wrist extensor muscles during wrist extensions and deviations. Muscle Nerve 31:242–251. | doi:10.1002/mus.20237 | closed | abstract (low forces only; not used) |
| `forman2019` | Forman DA, Forman GN, Robathan J, Holmes MWR (2019). The influence of simultaneous handgrip and wrist force on forearm muscle activity. J Electromyogr Kinesiol 45:53–60. | PMID 30822679 | closed | abstract (0–40 % efforts only; not used) |
| `yoshii2015`, `ikeda2025`, `decostre2015`, `holzbaur2007mom`, `napper2023`, `freylaw2012` (registered) | as in the registry | | | as registered; conditions re-read for `decostre2015` (full) and `yoshii2015` (full) |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Buchanan et al. 1993, J Biomech 26:547 | 10.1016/0021-9290(93)90016-8 | FCR, FCU, ECRL, ECRB and ECU EMG in maximal deviation, the antagonist levels for the deviation rule | Library (Elsevier) |
| Bazzucchi et al. 2006, Muscle Nerve 33:191 | 10.1002/mus.20462 | full co-activation data and the torque correction | Library (Wiley) |
| Klein et al. 2001, J Appl Physiol 91:1341 | 10.1152/jappl.2001.91.3.1341 | young men's elbow co-activation (EMG and its moment) | Library (APS) |
| Forman et al. 2019, J Electromyogr Kinesiol 45:53 (or D. Forman's 2020 Guelph thesis) | PMID 30822679 | FDS and ED activity during combined grip and wrist efforts (submaximal) | Library; the thesis may be open at Guelph's repository |
| Rezende et al. 2023, underlying data | bioRxiv 10.1101/2023.03.29.534788 | per-task EMG of FDS, EDC, FCU, ECU as numbers, not figure reads | the authors (Kedgley, Imperial College London) |
| A study of FDS/FDP and ED EMG during maximal radial and ulnar deviation with the fingers free | none found | the one missing measurement behind the deviation rule | a new measurement: surface or fine-wire EMG of FDS, FDP, ED during `delp1996`-style deviation trials |
