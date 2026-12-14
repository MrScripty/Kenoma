# R55: measured elbow-flexor activation in movement and holds; electromechanical delay; the ECRL tendon

Research lane R55, 2026-12-14, on branch `worktree-agent-adca0e6a6e9043a15` (from `feature/accurate-arm-baseline` at `8058ec98`). No Rust, no build of the workspace, no simulation. One research helper read the electromechanical-delay, twitch, brachioradialis and ECRL literature; its read depths are recorded per source. Downloads are in git-ignored `local/r55-downloads/`, and the scripts that wrote the tables are in `local/r55-scripts/`.

**Why this was asked.** T28 has to judge the curl's controller.
- The default curl (T27) holds at 110° with brachialis at activation 0.592 and brachioradialis at 0.416.
- Held still at 90° under Naito's 7.2 N·m, the same bodies need brachialis at only 0.396.
- T28 needs measured activations for moving arms and for holds at other angles, compared like for like.

**Labels.**
- *Measured*: a number printed by a source, with its registry id. New sources are in `reference/sources/r55.toml`.
- *Read off*: read from a figure by this lane, with the accuracy stated.
- *Derived*: our arithmetic, with how it was done.
- **(judgement)**: a reading that no single number states.
- *Abstract*: from an abstract only. Such values are leads, not acceptance targets.

**Words.**
- **%MVC**: an EMG amplitude as a percentage of the same muscle's EMG in a maximal voluntary contraction. Read 0.30 activation as 30 %MVC; that is the usual simplification, and it is not exact.
- **Concentric**: the muscle shortens while it pulls (lifting). **Eccentric**: it lengthens while it pulls (lowering).
- **Isotonic**: moving against a constant load.
- **Electromechanical delay (EMD)**: the time from the muscle's electrical signal to measurable force. It has two parts:
  - an *electrochemical* part, up to the first movement of the fibres;
  - a *mechanical* part, while slack in the tendon and the other tissues in series is taken up.
- **Twitch**: the force response to one electrical pulse.
- **Fine-wire EMG**: recorded by thin wires inserted into the muscle. **Surface EMG**: recorded from the skin.
- **BL, BS, BA, BR, TRI**: biceps long head, biceps short head, brachialis, brachioradialis, triceps.

## Summary

1. **A dynamic curl's brachialis has now been measured** (`date2024`, full text). The study recorded 20 men making supinated, isotonic elbow flexions with the upper arm by the side, at 30 and 60°/s, with and without a load.
   - Brachialis EMG was taken from the surface at a site placed by ultrasound; the same group validated the method against fine wire (`date2021`).
   - Brachialis rises through the range. At 60°/s with load it reads 25.6 ± 7.6 %MVC over 84–112° and 34.4 ± 11.5 over 112–140°.
   - The long head of biceps levels off: 23.1 ± 9.2 and 24.1 ± 10.6 %MVC over the same two ranges.
   - Triceps stays low: the lateral head at 7.0 ± 3.2 and 9.7 ± 4.4 %MVC, the long head under 4 %MVC.
2. **Holds at angles other than 90°** (section 2).
   - **(judgement)** No other source matches Naito 1998's design (fine wire, known moments, several angles).
   - Naito's own regressions at 30° and 60° are already in `c_naito1998_fig4_fig5_elbow_flexor_emg.csv`. At the curl's 6.6–7.0 N·m with the palm up, they give brachialis 0.32–0.36 at every angle measured (*derived*).
   - Praagman 2010 measured 50–110°, but only its abstract has been read (data request).
   - A 2025 study (`chen2025bmc`) held a 1 kg dumbbell with the upper arm by the side at 30–120°. Its EMG is not normalised, so only within-muscle angle profiles are usable (*derived*): from 90° to 120° with the palm up, biceps falls to 0.80 of its 90° value and brachioradialis rises to 1.12.
3. **Every measured brachialis value at loads of the curl's size lies between 0.22 and 0.36 with the palm up** (0.42 with the palm down). Model 0.592 lies above that range. Brachioradialis in supinated holds is 0.10–0.15 by fine wire. The model's 0.416 is above every fine-wire value.
   - Surface EMG in heavy (10-RM) dumbbell curls gives brachioradialis 0.32–0.39 (`zambrano2023`). That is at roughly three to four times the curl's relative load, and surface brachioradialis EMG picks up some signal from neighbouring muscles.
4. **Moving against holding.**
   - Motor-unit studies find that in slow movements biceps takes more of the moment and brachialis and brachioradialis less: biceps 36 → 48 %, brachialis plus brachioradialis 57 → 45 % (`tax1990`, *abstract*). MRI finds biceps favoured in fast curls and brachialis in slow ones (`kulig2001`, *abstract*).
   - Concentric activation exceeds eccentric activation at the same load: by about 20 % (`welter2000`, *abstract*), and by about 2× in dumbbell curls (`zambrano2023`).
   - **(judgement)** The measured effect of motion is to shift the load toward biceps. The model's curl does the opposite: it raises brachialis.
5. **Electromechanical delay (helper)** (section 4).
   - Evoked biceps EMD to force is 11.1 ± 1.7 ms at 90°, 15.0 ± 3.1 ms at 110° and 16.9 ± 3.1 ms at 120° (`lacourpaille2013`, full text). The fibres themselves start to move about 3.9 ms after the stimulus.
   - EMD measured from voluntary EMG is longer, 41–56 ms, and depends on the method.
   - Biceps twitch time to peak is 41–59 ms, and half-relaxation 42–86 ms.
6. **ECRL tendon** (section 5). The insertion tendon measures 14.2 ± 0.5 (SE) mm² (`loren1995` Table 1, re-read) and 12.5 ± 1.8 mm² (`blaker2026`). The model's thinnest section there is 2.26 mm², about 6× thinner.

## 1. The table for T28: condition → measured activation (mean ± SD, %MVC ≈ activation × 100)

The curl's task is a 2 kg weight with the upper arm vertical and the palm up (about 78° of supination). The elbow moves from 20° to 110° in 1.0 s on a minimum-jerk path, then holds at 110° for 0.5 s. The hold needs about 6.6–7.0 N·m (T26 section 8).
- **Relative load (*derived*).** 6.8 N·m is 12 % of the men's isometric flexion maximum at 110° in `freylaw2012` (56.4 N·m). It is about 21 % of the women's, using their 65° value (32.0 N·m), because 110° is not printed for women. With the sexes weighted equally, the load is roughly 15–20 % of maximum.
- **Speed (*derived*).** The curl's peak speed is about 170°/s (1.875 × 90°/1 s). Every dynamic study below is slower.

| # | Condition (forearm, angle, load, speed) | BL | BS | BA | BR | TRI | Source, depth, subjects |
|---|---|---|---|---|---|---|---|
| 1 | Hold, palm up, 90°, 7.2 N·m, fine wire | 48 ± 22 | 27 ± 14 | **36 ± 14** | 15 ± 11 | lat. silent | `naito1998` Fig. 4, full; 9 (6 M, 3 F) |
| 2 | Hold, palm up, 90°, 6.6–7.0 N·m (regression) | 38–40 | 22–23 | **32–34** | 10–11 | — | `naito1998` Fig. 5 regressions, *derived* |
| 3 | Hold, palm up, 60°, 6.6–7.0 N·m (regression) | 37–39 | 24–25 | 34–35 | 11–12 | — | as 2 |
| 4 | Hold, palm up, 30°, 6.6–7.0 N·m (regression) | 39–41 | 32–34 | 35–36 | 11–12 | — | as 2 |
| 5 | Hold, palm down, 90°, 7.2 N·m, fine wire | 7.8 ± 6.0 | 5.1 ± 6.7 | 42.4 ± 15.5 | 22 ± 9 | lat. silent | `naito1998` Fig. 4, full |
| 6 | Concentric, palm up, 84–112°, 60°/s, loaded | 23.1 ± 9.2 | — | **25.6 ± 7.6** | — | lat. 7.0 ± 3.2 | `date2024` Table 2–3, full; 20 M |
| 7 | Concentric, palm up, 112–140°, 60°/s, loaded | 24.1 ± 10.6 | — | **34.4 ± 11.5** | — | lat. 9.7 ± 4.4; long < 3.9 | as 6 |
| 8 | Concentric, palm up, 84–112°, 30°/s, loaded | 20.7 ± 8.1 | — | 22.3 ± 7.2 | — | lat. 6.4 ± 3.4 | as 6 |
| 9 | Concentric, palm up, 112–140°, 30°/s, loaded | 20.9 ± 9.2 | — | 31.0 ± 10.3 | — | lat. 9.2 ± 5.2 | as 6 |
| 10 | Concentric, palm up, 84–112°, 60°/s, no load | 18.4 ± 7.9 | — | 20.1 ± 6.0 | — | lat. 5.7 ± 2.5 | as 6 |
| 11 | Dumbbell curl, palm up, 90°, concentric, 10-RM | 41 (biceps) | | — | 39 | — | `zambrano2023` Figs. 2–3, read off ±1; 16 (10 M, 6 F); SE ≈ 1, no SD |
| 12 | as 11, 110°, concentric | 38 (biceps) | | — | 32 | — | as 11 |
| 13 | as 11, 110°, eccentric | 22 (biceps) | | — | 19 | — | as 11 |
| 14 | Standing dumbbell curl, 40 % MVC load, last third (≈100–140°), concentric | 97 ± 32 | — | — | — | — | `oliveira2009` Fig. 2, read off ±3; 22 M |
| 15 | as 14, first third of lowering (≈140–100°), eccentric | 57 ± 22 | — | — | — | — | `oliveira2009` Fig. 3 |
| 16 | Loaded flexion (0–67 N), any forearm posture, fine wire | — | — | — | conc. 23 ± 5; ecc. 11 ± 5 | — | `boland2008`, *abstract*; 10 (9 M, 1 F) |

How to read it:
- **Ratios (*derived*).**
  - Naito's 90° hold with the palm up gives BA/BL 0.75 from the bars and 0.85 from the regression.
  - Date's 60°/s loaded curl gives BA/BL 1.11 over 84–112° and 1.43 over 112–140°.
  - The tissue curl before T27 gave BA/BL 1.49 and BR/BL 1.07 (roadmap). T27's ratios were not read by R55.
- **Rows like the curl's hold.** Rows 1–2 are the curl's moment at the nearest measured angle. Rows 6–9 are the closest dynamic task: palm up, upper arm by the side, ending at about 110–140°.
- **(judgement)** At about 110° the measured brachialis lies at 0.22–0.36 when moving and at 0.32–0.36 when holding. The model's 0.592 is 1.6 SD above Naito's hold (row 1) and 2.2–4.4 SD above Date's moving values (rows 6–9).
- **Limits.** These are not acceptance targets yet. Each differs from the curl in at least one condition, so no window built on them should be tighter than the differences:
  - Naito: shoulder flexed and the arm supported.
  - Date: a dynamometer handle, 30–60°/s, and a load whose moment is unclear (below).
  - Zambrano: 10-RM sets to failure.
  - Oliveira: 40 % MVC.
- **Sex weighting.** Date and Oliveira tested men only; Naito and Zambrano pool both sexes by n. None of these tables can be weighted by sex as the owner asks; each is used as printed and flagged.

**Load in `date2024`.** The load is printed as 30 % of the 90° isometric maximum, yet the torques in Table 4 are only 1.7–6.3 N·m with load. The paper does not reconcile the two. **(judgement)** The added moment at 84–140° was probably small, a few N·m, so rows 6–9 are of the curl's size or smaller.

**What the dynamic data say about the hold.**
- **(judgement)** No study records activation during a hold that follows a fast lift, as the curl's does. Date's 112–140° phase is the deceleration into the end of the range: −167°/s² at 60°/s. It is the closest measured stand-in: brachialis 0.31–0.34, biceps 0.21–0.24.

## 2. Holds at angles other than 90°

- **Naito 1998, already held.** It has per-muscle regressions of %Max on torque at 30, 60 and 90°, palm up and palm down (`c_naito1998_fig4_fig5_elbow_flexor_emg.csv`).
  - Evaluated at the curl's 6.6–7.0 N·m they give rows 2–4. Palm up, brachialis is nearly the same at every angle (32–36 %). The short head of biceps rises from Naito's 90° to 30° (22 → 34 %).
  - Palm down, brachialis and brachioradialis rise from Naito's 90° to 30°: brachialis 40 → 53 %, brachioradialis 16 → 27 % at 6.6–7.0 N·m. Biceps falls nearly silent at 90° palm down.
  - The regressions pool all subjects and print r = 0.44–0.81 with no SD. Use row 1's SDs as the spread.
  - The CSV records Naito's angles as printed. R55 did not re-check whether Naito's 30° is measured from full extension.
- **The design is not repeated elsewhere (judgement).** No other source found has fine-wire brachialis, known held moments and several angles. Praagman et al. 2010 recorded every flexor, including brachialis, at 50, 70, 90 and 110°, at three force levels with combined moments (`praagman2010`). It is the only one with 110°, but only its abstract has been read. Lawful copies were looked for and not found:
  - the TU Delft repository file returns 'not found';
  - the VU and Aberdeen portals refuse automated fetches.
  It stays a data request (1.R35a, repeated below).
- **Chen 2025, 1 kg dumbbell, upper arm by the side** (`chen2025bmc`, full).
  - Subjects: 36 men holding 1 kg at 30, 45, 60, 90 and 120°, in three forearm postures.
  - Surface EMG of biceps and brachioradialis in raw microvolts, so muscles cannot be compared with each other.
  - **Licence: CC BY-NC-ND 4.0** (the article's own statement), not CC BY 4.0 as `r35a.toml` records it. So only ratios computed by us are committed (`d_r55_flexor_activation.csv`): each angle's median over the same muscle's 90° median in the same posture.
  - Palm up: biceps 0.90, 1.13, 1.24, 1.00 and 0.80 across the five angles; brachioradialis 0.63, 0.75, 0.80, 1.00 and 1.12.
  - The load's moment about the elbow falls by sin 120° / sin 90° = 0.87 between 90° and 120°, which biceps follows. Brachioradialis rises regardless.
- **Normalising across angles (`doheny2008`, abstract).** Biceps and brachioradialis EMG against force follows the same curve at every angle, once force is taken as a share of the maximum at that angle. A hold at 110° should therefore be compared through the flexors' maximum at 110°, not at 90°. `leedham1995` (abstract, held) agrees: MVC EMG of biceps does not change with angle.

## 3. Movement against hold, concentric against eccentric, speed

- **Moving shifts the load toward biceps.** In slow movements (3°/s), biceps motor units are recruited earlier and brachialis and brachioradialis units later than in isometric holds (`tax1989`, `tax1990`, abstracts). The estimated torque shares move from biceps 36 % and brachialis plus brachioradialis 57 % in holds to about 48 % and 45 % in movement. `vanbolhuis1997` (abstract, held) agrees: the two-joint muscles' share rises in isotonic tasks.
- **Speed.** At 60°/s, flexor activation was higher than at 30°/s at every phase, and biceps was raised most in the first phase (`date2024`). By MRI, fast curls favour biceps and slow curls favour brachialis (`kulig2001`, abstract).
- **Concentric against eccentric.** Measured activation is about 20 % higher in concentric than eccentric actions, far more than force-velocity alone predicts (`welter2000`, abstract). In dumbbell curls eccentric activation is about half of concentric (`zambrano2023`; `boland2008` brachioradialis 23 against 11 %MVIC, abstract). The relative share of brachioradialis is higher in concentric than eccentric actions at 0–60° (`nakazawa1993`, abstract).
- **Co-activation.** Naito found the lateral head of triceps silent in holds. In Date's curl it ran at 3–10 %MVC, rising toward the flexed end, and the long head stayed below 4 %MVC. **(judgement)** A measured antagonist level for the curl is therefore about 0.05–0.10 lateral triceps near 110°, and close to nil for the long head.

## 4. Electromechanical delay and activation dynamics (R55 helper; `d_r55_electromechanical_delay.csv`)

| Quantity | Value (mean ± SD) | Conditions | Source, depth, subjects |
|---|---|---|---|
| Evoked biceps EMD to force | 16.9 ± 3.1 / 15.0 ± 3.1 / 12.7 ± 2.5 / 11.1 ± 1.7 / 10.2 ± 1.4 ms at 120 / 110 / 100 / 90 / 50° | stimulation at the motor point; shoulder abducted 90° | `lacourpaille2013`, full (checked by R55 in the PLOS XML); 10 M |
| Stimulus to fascicle motion; to tendon-junction motion | 3.9 ± 0.2; 3.7 ± 0.3 ms, no angle effect | as above | as above |
| Electrochemical part (to skin acceleration) | 3.1–3.6 ms, no angle effect; mechanical part longer when flexed | evoked, 40–130° | `sasaki2011`, abstract; 10 M |
| Voluntary EMD, biceps EMG to torque, isometric MVC | men 47.6 ± 17.5; women 51.9 ± 25.6 ms | elbow 90°, supinated | `falk2009m`, `falk2009w`, full; 16 M, 15 F |
| Voluntary EMD, elbow flexors | eccentric 49.5, isometric 53.9, concentric 55.5 ms (no SD) | maximal, passive cycle | `cavanagh1979`, abstract; 14 |
| Voluntary EMD to forearm acceleration | biceps concentric 41 ± 13; eccentric 38 ± 13 (slow), 28 ± 10 (fast); triceps 26 ± 11 ms | horizontal movements | `norman1979`, abstract; 10 |
| Brachioradialis, nerve-evoked, to tissue motion | 6.25 ± 2.7 ms | supine | `wolk2026`, full; young controls (16 M, 9 F as printed) |
| Relaxation delay, EMG end to force end | 366 ± 10 ms | after a biceps MVC | `ce2015`, abstract |
| Resting twitch time to peak | 41.3 ± 6.6 / 46.2 ± 13.6 / 59.4 ± 12.8 ms (supinated / neutral / pronated) | elbow 110° | `kohn2018`, full; 11 M |
| Resting twitch half-relaxation | 42.2 ± 23.0 / 50.9 ± 13.4 / 55.4 ± 12.0 ms | as above | as above |
| Potentiated twitch time to peak; half-relaxation | 57 ± 11; 86 ± 23 ms | elbow 90°, supinated | `todd2005`, full; 7 (2 M, 5 F) |

- **(judgement)** The model's activation constants (15 ms on, 63 ms off; `book/src/muscle/activation.md`) are of the same order as these timings. The evoked EMD's growth from 11 to 17 ms between 90° and 120° is the slack of the series tissue at short lengths, since the fibres themselves start in about 4 ms at every angle. In Kenoma that delay belongs to the tendon and tissue model, not to the activation constants.
- **No measured second-order EMG-to-force constants were found for elbow flexors in any text that could be read.** Coggshall 1970, Gottlieb 1971 and Bobet 1990 are records or abstracts only.
- **Sex balance.** Most EMD subjects are men. Only `falk2009w`, `todd2005` and `wolk2026` include women.

## 5. Smaller items

- **ECRL insertion tendon** (`d_r55_ecrl_tendon_section.csv`).
  - `loren1995` Table 1 (re-read by R55 from the local copy) gives the external tendon, a 40 mm segment from 10 mm above the insertion, as **14.2 ± 0.5 mm²** (SE, n = 5; SD about 1.1, *derived*); ECRB is 14.6 ± 0.7.
  - Area there was calculated as π × the major and minor radii measured with calipers; the paper reports saline displacement and histology as comparable.
  - With `blaker2026` (12.5 ± 1.8 mm², 2.62 × 6.14 mm, n = 8), two cadaver series put the ECRL insertion tendon at 12.5–14.2 mm². T26's brick 235 has 2.26 mm², about **6× thinner**.
  - `christiaanse2014` (abstract) measured the stacked thickness of ECRL with APL, and ECRB with EPB, where they cross: 3.0–4.0 mm in women and 3.6–4.8 mm in men (95 % CI). Not ECRL alone.
- **Brachioradialis activation against moment.**
  - Naito's regressions are the only printed slopes, already held: palm up 1.69–1.93 %/N·m, palm down 2.85–4.34 %/N·m.
  - `boland2008` (abstract): fine-wire brachioradialis is 23 ± 5 %MVIC concentric and 11 ± 5 eccentric with loads of 0–67 N, with no effect of forearm posture. That conflicts with Naito's palm-down rise; the full text would settle it.
  - `doheny2008` (abstract): the EMG–force curve of brachioradialis does not change with angle once force is normalised per angle.
  - `jamison1993` (held): brachioradialis EMG falls with a supination demand and rises with pronation.
  - `hallock2020` (held) gives shear-wave elastography against force.

## 6. Data requests (added to `data-requests.md`, 1.R55; nothing sent)

- `praagman2010` full text: flexor %MVC at 110° (repeated from 1.R35a).
- `doheny2008` full text: per-angle EMG–force slopes.
- `boland2008` full text: brachioradialis per load and posture.
- `tax1990` and `vanbolhuis1997` full texts: per-muscle shares while moving.
- `nakazawa1993` full text.
- `date2024`: authors' long-head triceps rows at 84–140° and the load's moment in N·m.
- `cavanagh1979`, `norman1979`, `sasaki2011` full texts.
- Coggshall 1970 and Gottlieb 1971: EMG-to-force dynamics.
- `christiaanse2014` full text.
- A new measurement: fine-wire flexor EMG through a fast supinated dumbbell curl and the hold after it, upper arm by the side, both sexes.

## 7. Files, checks, and notes for the lead

- **New files.**
  - `reference/sources/r55.toml`: 22 sources.
  - `reference/measurements/d_r55_flexor_activation.csv`: 82 rows.
  - `reference/measurements/d_r55_electromechanical_delay.csv`: 32 rows.
  - `reference/measurements/d_r55_ecrl_tendon_section.csv`: 2 rows.
  - `reference/measurements/subjects/r55.toml`: 17 records.
  - `book/src/muscle/measured-activation.md`, a new short page, with one line in `book/src/SUMMARY.md`.
- **Licences.**
  - `date2024` is the author's accepted manuscript of a copyrighted paper. Only its 84–140° rows are committed, as cited facts; the full transcription is in `local/r55-downloads/date/`.
  - `chen2025bmc`: ratios only (see section 2).
  - **For the lead:** `reference/sources/r35a.toml` registers `chen2025bmc` as CC BY 4.0 / open. The article states CC BY-NC-ND 4.0; that entry should be corrected (not R55's file).
- **Checks.**
  - `python3 tools/book/sources.py check`: ok.
  - Book build under the lock: see the hand-back.
  - No cargo, no tests (research lane).
- **Not edited (outside R55's files).** Execution ledger, book-pass and roadmap. Suggested roadmap line: "R55: measured flexor activation in curls and holds; brachialis 0.22–0.36 near 110° at the curl's load; moving shifts load to biceps (`tax1990`); model's hold BA 0.592 / BR 0.416 above every measured value at the curl's load (fine wire for BR)".
