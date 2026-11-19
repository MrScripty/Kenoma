# R21c: the grip's floor and its slip reflex, against measurement

Research round R21, topic c, 2026-11-19. Base `feature/accurate-arm-baseline` at `d8021c61`. No model value, test, registry or book file was changed. Every "computed here" number comes from `tools/research/r21/r21c_grip_details.py` (25 of 25 match; see that folder's README). It extends `r19b-grip-force-control.md` (R19b) and `grasp-round3-grip-control.md` (grasp round 3) and does not repeat them.

Labels as in R18–R20: **derived** is computed from sourced values plus a stated assumption; **(judgement)** is an opinion; read depth is given per source, and abstract-only numbers are leads, not inputs.

## Summary

**The question.** Grasp round 3 chose three grip values with no source:
- the **floor N_min**, the least squeeze the hand keeps however small the load across the squeeze becomes. It is set at half the static need: 14.9 N for 2 kg, 0.84 of the slip need (computed here).
- the slip reflex's **step size**: the raise in squeeze after a slip.
- the reflex's **50 ms rise**: the time the raise takes to come in.

The reflex's **70 ms latency**, the delay before the raise starts, is sourced (`johansson1987`). This report looks for measured values of all three. It also asks whether `white2015`'s pinch-grip offset (the grip added for fast movement) carries over to a whole-hand grip.

**Findings.**
1. **Floor.**
   - **No power-grip measurement exists** in what could be read: none of the grip kept when the load across a handle becomes small.
   - Precision-grip data show **no floor tied to the object's weight**. Grip falls with the load and keeps a small absolute margin (the force above the slip limit).
   - `hiramatsu2015` (full, CC BY; 17 adults): static grip falls to 0.13–0.18 N on a 6 g object. The margin falls with mass towards about 0.1 N at zero mass (0.09–0.12 N, computed here). The relative margin (margin over grip) rises from 0.44 at 200 g to 0.83–0.85 at 6 g (computed here).
   - `johansson1992a` (abstract): held grip is linear in load, "with an intercept close to the grip force used prior to the loading". That is, the floor is the grip held before the load came.
   - So the measured behaviour is a margin law down to almost zero load, with a small absolute margin. The model's 14.9 N floor has no such support **(judgement)**.
   - It never binds today: the least squeeze wanted in the curl is 17.2 N, 1.15 times the floor (computed here).
2. **Step size.**
   - There is **no number for a power grip.** For a precision grip:
     - after an unexpected load, the fast "catch-up" response makes "the grip force adequately [match] the current load demands by the end of the catch-up response" (`johansson1992a`, abstract). Its size is scaled by the load's rate (`johansson1992b`, abstract);
     - Cole & Abbs found the response "proportional to the size or velocity of the load force increment", not to the grip already held (`cole1988`, abstract);
     - after a frictional slip, the grip-to-load ratio is raised "to a higher, stable value" and kept (`johansson1987`, abstract).
   - The model's rule raises the squeeze by the ratio of load felt to load planned and keeps the raise. That matches the first and third statements qualitatively.
   - The extra raise beyond the restored ratio after a true slip is **unmeasured** in what was read.
3. **Rise.**
   - The triggered responses last **100–200 ms** (`cole1988`, abstract; precision grip; 60–90 ms latency). The catch-up's time course is "similar for all load rates" (`johansson1992b`). The model's 50 ms rise is 2–4 times shorter than measured.
   - A constant-load estimate puts V7's recovery at 90 ms with the 50 ms rise. It rises to 110, 130 and 150 ms with 100, 150 and 200 ms rises, all inside V7's 70–200 ms band (computed here; the run's own figure is 81 ms because its load varies).
4. **Latency.**
   - It depends on what triggers the reflex: 74 ± 9 ms after a slip (`johansson1987`).
   - After a load ramp it is 80 ± 9, 108 ± 13, 138 ± 27 and 174 ± 39 ms at 32, 8, 4 and 2 N/s (`johansson1992b`, abstract). Muscle activity (EMG) starts at 59.8 ± 0.9 ms (SE; 13 adults, `macefield2003`, abstract).
   - The model triggers on a slip (margin below 1), so 70 ms is right for its trigger.
   - `willemet2025` (full) found a slower median, 192 ms, for an unexpected 0.5 N load step on a 293 g pinch.
5. **White 2015's offset on a power grip.**
   - **Qualitatively yes; quantitatively unknown.** Grip and load stay coupled in every grip tested, whole-hand and two-handed included (`flanagan1994`, abstract). The coordination indices are the same across grasps (`defreitas2009b`, abstract), and power-grip fluctuation rises with movement speed (`gao2012`, abstract, no numbers).
   - No study gives the offset's size for a whole hand.
   - The model uses White's surface 2.7 times beyond its heaviest mass, and its gain is 1.79 times White's (computed here). Both are flagged.

**Recommendation.**
1. Relabel N_min as a numerical guard, not physiology. Better, replace it with the measured shape: the margin law applied to the instantaneous load, plus a small absolute margin. Its power-grip size is unknown, so keep the absolute margin **chosen** and flagged.
2. Set the reflex rise to **150 ms** (the middle of 100–200 ms, judgement), sourced to `cole1988`. Rerun V7.
3. Keep the ratio step and the 70 ms slip latency. Add the load-rate dependent latency only if a load-ramp test is added.
4. Keep White's offset flagged as a pinch-grip extrapolation.

**Open questions for the owner.**
- Is a "guard" floor acceptable while the power-grip value is unknown?
- Should the 150 ms rise be adopted now?
- Is it worth asking for `kinoshita1996b` and `gao2012` (closed), the nearest power-grip data?

## 1. The floor (N_min)

**The model.** N = clamp(S·L⊥/(2wμ) + |L∥|/2 + N₀, N_min, N_max), with N_min = 0.5·S·W/(2wμ), S 1.67, w 1.22 and μ 0.45 (`crates/biomech_arm/src/grasp/grip.rs`).
- For 2 kg the floor is 14.9 N against a static slip need of 17.9 N (computed here).
- So the floor alone, with the whole weight across the squeeze, would sit below slipping. It acts only when L⊥ is small, for example when the weight lies along the squeeze direction.

**Measured.**

| Measurement | Value | Subjects, method | Source, read |
|---|---|---|---|
| Static grip on the lightest object | 0.18 N (rayon), 0.13 N (sandpaper) at 6 g; GF/LF 3.1 and 2.2 (computed here) | 17 adults (8 F, 9 M, 18–30 y); precision grip; 6–200 g in 14 steps; 10 s holds | `hiramatsu2015`, full |
| Absolute margin | 0.15 / 0.11 N at 6 g; 1.19 / 0.61 N at 200 g; linear in mass, extrapolated to 0.12 / 0.09 N at zero mass (computed here) | as above | `hiramatsu2015`, full |
| Relative margin | 0.83–0.85 at 6 g; 0.44–0.45 at 200 g (computed here); significantly raised below 14 g (rayon) and 22 g (sandpaper) | as above | `hiramatsu2015`, full |
| Hold grip against load | linear, "with an intercept close to the grip force used prior to the loading" (values in the paper's body) | precision grip restraining a pulled manipulandum, 1–4 N | `johansson1992a`, abstract |
| Grip before the load comes | scales with the inverse of friction (sandpaper < suede < rayon) | precision grip, 4 N/s ramps | `cole1993`, abstract |
| Absolute against relative margin | the absolute margin is "the variable of choice"; margins are lower in static than in free holding | review of the authors' studies | `jaric2013`, full |

**Power grip.** No measurement of the residual grip on a handle at small load was found. The nearest studies:
- `kinoshita1996b` (closed, abstract): five-finger grips on 0.5–2 kg cylinders.
- `gao2012` (closed, abstract): power-grip fluctuation in elbow movement.
- `defreitas2009b` (abstract): palm grasps against fixed handles. Grip relative to skin friction was highest in the palm grasp, which suggests a larger relative margin for palm contact.

**What follows (judgement).**
- A floor set by the weight is not what the precision-grip data show. They show the margin law followed down to almost zero load, with a margin of the order of 0.1 N for the fingertips.
- Scaling 0.1 N to a whole hand would need the contact areas and an assumption that the margin scales with them. That is a guess, so it is not done here.
- The defensible model is N_min ≈ 0 plus a chosen absolute margin, flagged. Or keep the present floor but call it a numerical guard. Either leaves today's runs unchanged, since the floor does not bind.

## 2. The slip reflex: step, rise and latency

| Measurement | Value | Subjects, method | Source, read |
|---|---|---|---|
| Latency, slip to ratio change | 74 ± 9 ms; the raised ratio is kept | precision grip lifts; microneurography | `johansson1987`, abstract (registered) |
| Latency, imposed load increase | 60–90 ms; responses 100–200 ms long, not adapting; size proportional to the load increment or its rate, not to the grip already held | thumb–finger grip, brief load pulses | `cole1988`, abstract |
| Latency against load rate | 80 ± 9, 108 ± 13, 138 ± 27, 174 ± 39 ms at 32, 8, 4, 2 N/s; catch-up size scaled by rate, its time course the same for all rates; updating within 45–50 ms | precision grip, 2 N trapezoids | `johansson1992b`, abstract |
| Catch-up end state | grip matches "current load demands by the end of the catch-up"; a tracking response follows for longer ramps | 1, 2, 4 N at 4 N/s; 0.7 N at 32 N/s | `johansson1992a`, abstract |
| EMG onset | 59.8 ± 0.9 ms (SE) at 32 N/s; 58.9 ± 1.7 ms at 64 N/s; a short-latency burst at 34.6–34.9 ms in 54–100 % of subjects; background grip 2.5 and 4.9 N | 13 adults, index finger on a rayon plate | `macefield2003`, abstract |
| Grip response to an unexpected load step | median 192 ms (quartiles 72–408) at a threshold of 0.8 N/s; grip +16 ± 21 % when a +0.5 N step (17.4 % of the object's weight, computed here) came with a friction drop | 20 adults; pinch on a 293 g object; 10 N/s steps of ±0.5 N | `willemet2025`, full (CC BY) |
| Afferents | tactile FA I and SA units trigger and scale the response; muscle and joint afferents do not respond before it | microneurography, 0.5–2 N ramps at 2–32 N/s | `macefield1996a`, `macefield1996b`, abstracts |

**The model** (`GripReflex`): when the weaker contact's margin first falls below 1, it waits 70 ms, then raises the squeeze by load felt / load planned over a 50 ms minimum-jerk ramp, and keeps it.

- **Latency.** 70 ms is within 0.44 SD of `johansson1987`'s 74 ms, and 10.2 ms after the EMG onset of `macefield2003` (computed here). That is consistent with the delay between EMG and force **(judgement)**. Keep it.
- **Step.**
  - The ratio rule restores the planned margin for the load felt, which is what the catch-up achieves (`johansson1992a`).
  - After a true slip people go further, to "a higher, stable value" (`johansson1987`). The excess is not printed in the abstract, so the model's rule may under-raise after a frictional slip.
  - No power-grip value was found.
- **Rise.** The measured response lasts 100–200 ms (`cole1988`), 2–4 times the model's 50 ms (computed here). Under a constant load from V7's start (margin 0.76, step ×2.00), the margin regains 1 at 40 % of the rise. Recovery would then be 90, 110, 130 and 150 ms for 50, 100, 150 and 200 ms rises (computed here). The run printed 81 ms for 50 ms because its load varies, so the new value must be run.
- **Proposed:** rise 150 ms **(judgement, sourced range 100–200 ms)**. It keeps V7 inside 70–200 ms by the estimate.

## 3. Does White 2015's offset apply to a power grip?

- **What White measured.** `white2015` (full) measured 6 adults (5 F; 25.3 y) moving a 0.235–0.733 kg cylinder held in a **precision grip**. Grip followed GF = α·LF + β, with β rising with frequency and mass (grasp round 3 digitised Figure 3).
- **Coupling is general.** It is in phase for 1- and 2-handed and inverted grips (`flanagan1994`, abstract). The force-coordination indices are the same for precision, palm, fist and wrist grasps on fixed handles (`defreitas2009b`, abstract). It also holds in 0, 1 and 1.8 g (`white2005`, abstract).
- **The offset's size is not general.**
  - Friction raises gain and offset together (`flanagan1995`, abstract). The palm grasp uses more grip relative to friction (`defreitas2009b`).
  - Power-grip fluctuation rises with movement speed and grip level (`gao2012`, abstract), but no gain or offset is printed.
- **The model's transfer.** It turns β into a load-equivalent (β/α) and multiplies it by its own gain of 1.52, 1.79 times White's 0.85 (computed here). That assumes the offset scales with the gain, which Flanagan & Wing's friction result supports for a pinch.
- **Verdict.** The offset's form (rising with frequency and mass, zero below about 0.57 Hz) is reasonable for a whole hand. Its size is an extrapolation in grip type and in mass (2.7 times White's heaviest object, computed here). It stays flagged. It does not matter for today's curls, where N₀ = 0.

## Proposed CSV rows

For a grip-control measurements file (columns as `reference/measurements/*.csv`: quantity, value, unit, spread, n, population, method, locator, source_id, read_depth, notes):

```csv
precision grip static grip force at 6 g; rayon; sandpaper,0.18; 0.13,N,,17,"17 adults (8 F, 9 M; 18-30 y)","instrumented apparatus 6-200 g in 14 steps; 10 s hold; precision grip",Results Fig 3A,hiramatsu2015,full,"absolute margin 0.15 / 0.11 N at 6 g and 1.19 / 0.61 N at 200 g; zero-mass extrapolation 0.12 / 0.09 N computed in tools/research/r21/r21c_grip_details.py"
grip response to imposed load increase: latency; duration,60-90; 100-200,ms,,not in abstract,adults,"brief vertical load pulses on an object held between thumb and finger",Abstract,cole1988,abstract,"size proportional to load increment or its rate, not to pre-existing grip; responses did not adapt"
grip response latency at load rate 32; 8; 4; 2 N/s,80; 108; 138; 174,ms,SD 9; 13; 27; 39,not in abstract,adults,"precision grip restraining a manipulandum; 2 N trapezoidal pulls",Abstract,johansson1992b,abstract,"catch-up amplitude scaled by load rate; time course similar for all rates"
first dorsal interosseous EMG onset to a 1 N pull at 32 N/s,59.8,ms,SE 0.9,13,adults,"index finger restraining a rayon plate; 128 trials averaged",Abstract,macefield2003,abstract,"64 N/s: 58.9 +/- 1.7 ms; short-latency burst 34.6-34.9 ms in 54-100 % of subjects"
grip response to an unexpected +0.5 N load step: median latency,192,ms,quartiles 72-408,20,adults,"pinch grip on a 293 g object; 10 N/s load steps; 0.8 N/s threshold",Results,willemet2025,full,"with simultaneous friction decrease grip rose 16 +/- 21 %"
```

## Proposed book sections

| Title | Principle | Prerequisites in the book |
|---|---|---|
| What the hand does when the load vanishes | A margin law followed to zero, with an absolute margin, against a floor; why a model needs a guard when the law gives zero | the grip law chapter (grasp round 3) |
| Reflexes have a shape, not just a delay | latency, catch-up and tracking; how a 100–200 ms rise changes recovery after a slip | Coulomb friction; minimum-jerk profiles |

## Proposed labs

| Lab | What the reader does | What it shows | Size |
|---|---|---|---|
| Slip and catch-up | sets the latency, the rise (50–200 ms) and the step rule, then adds an unplanned load | margin against time; the recovery time inside or outside 70–200 ms | 1-D, trivial |
| The floor | turns a held weight from across to along the squeeze, with a floor, an absolute margin or neither | the squeeze and margin as L⊥ goes to zero | 1-D, trivial |

## Proposed Lean statements

- **Provable:**
  - With a minimum-jerk step of size k − 1 from a margin m₀ < 1, the margin regains 1 at the fraction s* of the rise solving p(s*) = (1/m₀ − 1)/(k − 1). It exists if and only if m₀·k ≥ 1.
  - The recovery time is latency + s*·rise, increasing in the rise.
  - A margin law N = S·L/(2wμ) + a with a > 0 never slips for S ≥ 1. A floor that is a fraction of the static need can sit below the slip need when that fraction is below 1/S.
- **Must be tested:** the run's recovery time with a varying load (V7), and any physiological value.

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `hiramatsu2015` (registered) | Hiramatsu Y et al. (2015). Control of precision grip force in lifting and holding of low-mass objects. PLoS ONE 10:e0138506 | 10.1371/journal.pone.0138506; PMC4574045 | CC BY 4.0 | full (Results re-read here) |
| `johansson1987` (registered) | Johansson RS, Westling G (1987). Exp Brain Res 66:141–154 | 10.1007/BF00236210 | closed | abstract |
| `willemet2025` (registered) | Willemet L et al. (2025). Grip force control under sudden change of friction. J Physiol 603:411–422 | 10.1113/JP286486; PMC11737538 | CC BY 4.0 | full |
| `jaric2013` (registered) | Jaric S, Uygur M (2013). J Hum Kinet 36:5–15 | 10.2478/hukin-2013-0001; PMC3661894 | CC BY 3.0 | full (as registered) |
| `flanagan1994`, `flanagan1995`, `gao2012`, `kinoshita1996b`, `white2015` (registered) | as registered | as registered | as registered | as registered |
| `cole1988` (new) | Cole KJ, Abbs JH (1988). Grip force adjustments evoked by load force perturbations of a grasped object. J Neurophysiol 60:1513–1522 | 10.1152/jn.1988.60.4.1513 | publisher (free-to-read archive; blocked to automated access) | abstract |
| `johansson1992a` (new) | Johansson RS, Riso R, Häger C, Bäckström L (1992). Somatosensory control of precision grip during unpredictable pulling loads. I. Changes in load force amplitude. Exp Brain Res 89:181–191 | 10.1007/BF00229015 | closed | abstract |
| `johansson1992b` (new) | Johansson RS, Häger C, Riso R (1992). … II. Changes in load force rate. Exp Brain Res 89:192–203 | 10.1007/BF00229016 | closed | abstract |
| `cole1993` (new) | Cole KJ, Johansson RS (1993). Friction at the digit-object interface scales the sensorimotor transformation for grip responses to pulling loads. Exp Brain Res 95:523–532 | 10.1007/BF00227146 | closed | abstract |
| `macefield1996a` (new) | Macefield VG, Häger-Ross C, Johansson RS (1996). Control of grip force during restraint of an object held between finger and thumb: responses of cutaneous afferents from the digits. Exp Brain Res 108:155–171 | 10.1007/BF00242913 | closed | abstract |
| `macefield1996b` (new) | Macefield VG, Johansson RS (1996). … responses of muscle and joint afferents from the digits. Exp Brain Res 108:172–184 | 10.1007/BF00242914 | closed | abstract |
| `macefield2003` (new) | Macefield VG, Johansson RS (2003). Loads applied tangential to a fingertip during an object restraint task can trigger short-latency as well as long-latency EMG responses in hand muscles. Exp Brain Res 152:143–149 | 10.1007/s00221-003-1421-9 | closed | abstract |
| `defreitas2009b` (new; `defreitas2009` is a different paper) | de Freitas PB, Jaric S (2009). Force coordination in static manipulation tasks performed using standard and non-standard grasping techniques. Exp Brain Res 194:605–618 | 10.1007/s00221-009-1738-0 | closed | abstract |
| `white2005` (new) | White O, McIntyre J, Augurelle AS, Thonnard JL (2005). Do novel gravitational environments alter the grip-force/load-force coupling at the fingertips? Exp Brain Res 163:324–334 | 10.1007/s00221-004-2175-8 | closed | abstract |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Cole & Abbs 1988 (full) | 10.1152/jn.1988.60.4.1513 | response amplitude per newton of load and its time course: the step and rise directly | J Neurophysiol archive is free to read; a manual download |
| Johansson et al. 1992 I and II (full) | 10.1007/BF00229015; 10.1007/BF00229016 | catch-up amplitude and duration; the intercept (pre-load grip) of the hold relation | library |
| Johansson & Westling 1987 (full) | 10.1007/BF00236210 | the size of the ratio upgrade after a slip | library (already listed by R19b) |
| Kinoshita, Murase & Bandou 1996 | 10.1080/00140139608964536 | power-grip total force on 0.5–2 kg cylinders: a power-grip margin and floor | library |
| Gao 2012 | 10.1080/00140139.2011.646320 | power-grip force traces during elbow movement: the offset's size for a whole hand | library |
| Any power-grip load-step or slip study | none found | whole-hand reflex latency and size | a literature round, or a measurement request |
