# Tissue round 25: the forearm's moment body by body, against the lines and `ettema1998`

Lane T, 2026-12-02 to 2026-12-03. A diagnostic round: **nothing in the default changed.** Base
`feature/accurate-arm-baseline` at `5a612ca8` (tissue round 23 merged), merged during the round with `a630a095`
(SOLVE1's `predict-carry` default, research round R55a). Own-mesh stage 11 had not merged when this report was
written, so every number here is for the default at `a630a095`: T23's recorded curl, SOLVE1's solver path.

The lead's decisions:

1. print each body's moment about the forearm's rotation against `ettema1998`'s measured forearm moment arms, like
   for like with elbow round E3's line tests, with the line beside each body;
2. find which bodies disagree with their lines, and why (shape, attachment, wrap, or the body's internal path);
3. compare the curl's flexor shares with LS1's measured direction, and say what drives the difference;
4. leave the controller's forearm stiffness alone (R55a found no measurement to set it);
5. propose fixes, labelled; build only clearly measured corrections, staged off.

**Labels.** *Measured* is a number this round's runs printed (logs in the worktree's `target/t25/`, not
committed). *Source* is a value a registered source prints, with its id. *Derived* says how it was got.
**(judgement)** marks a choice no measurement decides.

**Terms.** *BL, BS, BA, BR, PT, ECRL, ECRB*: the long and short heads of biceps, brachialis, brachioradialis,
pronator teres, extensor carpi radialis longus and brevis. *Pronation* is positive (`forearm_pronation`); the curl
holds the forearm at **−78.2°, 78° of supination** (palm forward), its reference. *Body*: the muscle as a 3-D
tissue solid. *Line*: the same muscle as the line model's path, the controller's picture of it. *Lever about the
forearm*: moment about the rotation per newton of pull, in millimetres.

**Power and load.** 45 W. A shared machine: load 9–29 on 24 threads; GPU5's runs shared the GPU for most of the
lever run; the machine suspended overnight in the middle of it. The runs that count used the CUDA back end
(`biomech/cuda`, `KENOMA_SOLVER=cuda`, 2.5 GB of device memory), cargo `-j 2`, `nice -n 10`, one build or run at a
time. Costs are given as counts. Two earlier CPU attempts were stopped by their recorded PIDs before they printed:
one was superseded by the merge of SOLVE1's path, the other ran with no progress line. Their results are not used.

## Summary

| Decision | Outcome |
|---|---|
| 1. The bodies against `ettema1998` | **Done.** At 85° of elbow flexion and 30° of pronation, mid-prone and 30° of supination: **BL, BR and PT bodies lie within or within 2.5 mm of Ettema's three arms, as their lines do**. The BR body is inside the range at all three angles (0.2 mm outside at 30° of pronation), the PT body 1.4–2.5 mm below (the line 0.5–1.4 mm below). The ECRL body **supinates** (−3.2 mm) where its line (+2.5) and Ettema's two arms (+1.6) pronate. |
| 2. Which bodies, and why | **Brachioradialis, at the curl's 78° of supination.** There the BR body pronates with **+6.7 mm against its line's +10.2 mm** (no measurement exists there). At the curl's end its body pronates **+0.42 N·m against its line's +0.86 N·m**: **−0.44 N·m, all of the forearm's −0.41 N·m error**. ECRL adds −0.15 N·m and PT −0.06 N·m. The two biceps heads (the short head pulls through the long head) supinate 0.27 N·m less than their lines. **Why:** for BR, the body's path at its insertion: its pull leaves the radius 10–13° off the straight course between its ends, along its 15 mm bound patch. ECRL lacks the line's hold at the wrist (the retinaculum). PT and biceps wrap the radius, as anatomy has them (section 3.2). |
| 3. The shares | **Brachioradialis's disagreement drives the change.** The controller in the curl's end state with the corrections the balance gives: BA/BL 1.48, BR/BL 1.06 (T23's recording: 1.49, 1.07). **With BR's forearm error taken out: 1.30 and 0.75**, which is ST8's held-forearm 1.31 and 0.76. With no correction at all: 1.23 and 0.68. LS1's measured direction (`naito1998`, supine, 7.2 N·m: BA/BL 0.30–1.20, BR/BL 0.04–0.58) is lower than all three. The rest of the distance is brachialis's capacity (LS1) and the bodies' elbow shortfall (the elbow correction alone takes 1.23 to 1.31). |
| 4. The forearm's stiffness | Not touched (R55a: no measurement of the active stiffness, or of a curling subject's forearm turn). |
| 5. Fixes | **None built**: no measured correction exists for what was found. Proposed, labelled, in section 5. The deciding measurement is BR's forearm lever in full supination (data request 1.T25). |
| Code | `BodyLoad::link_forces` (each body's own spatial forces on the links, summed to `TissueLoad::link_forces`: diagnostic, no solve changes). New ignored measurement `tissue_lift::measure_the_forearm_moment_body_by_body`. |
| Checks | Workspace 1,610 / 83 / 159 (T23's 1,610 / 83 / 158; the one change is the new ignored measurement); both builder checks, `sources.py check`, clippy, the book and labcheck (113, 0 failed) pass. Section 7. |

## 1. What was built (no default changed)

- **`biomech::tissue::coupled::BodyLoad::link_forces`.** Each body's total spatial force on each link: through its
  attachments, its contact with the bones and the tendons that run on from it as lines. It is collected in the same
  loop that sums `TissueLoad::link_forces`. Through `Multibody::generalized_force` it gives the body's own share of
  the tissue's joint forces about every coordinate. The measurement checks that the shares sum to
  `TissueLoad::joint_forces` to 10⁻⁹ in every balance it reads; they did. Before this, the per-body moment could be
  read only about the elbow (`volume_moment.rs`) and without the tendon lines.
- **`tissue_lift::measure_the_forearm_moment_body_by_body`** (ignored; about two hours on the GPU). It builds the
  default curl's elbow (`build(2.0)`, so the same model and settings as the curl) and has two parts.
  - *The curl's end*: the committed recording's last frame (elbow 110.02°, forearm −78.06°, the activations) is
    balanced by hand. It prints:
    - each body's moment about the elbow and the forearm beside its line's, split into attachment, contact and tendon;
    - the controller's wanted activations in that state, with each body's forearm error taken out in turn.
  - *The levers*: at 85° of flexion and at −78°, −30°, 0° and +30° of pronation, each body alone is brought from
    rest to activation 0.3. Its lever is the change of its moment over the change of its pull, beside:
    - the whole tissue's change over the same pull (neighbours included);
    - its line's moment arm;
    - `ettema1998`'s three arms (the table's angle is supination: its +30° is −30° here, as in
      `atlas_forearm::forearm_rotation_moment_arms_compared_with_measurements`);
    - for biceps and PT, `haugstvedt2001` Fig. 3.
  - Prints; asserts only the sum.
- **Like for like with E3.** E3's line tests and the line forearm test hold the model to the range of Ettema's three
  arms (widened 3 mm in the forearm test) at Ettema's forearm angles. Ettema's forearm arms come from a fit with no
  elbow–forearm cross-term over 60–110° of flexion. So one elbow angle, 85° (E3's middle angle), stands for that
  range **(judgement, to keep the run to two hours; `T25_ELBOWS` runs others)**. Bodies are compared by lever (moment
  per pull), the quantity Ettema's strings measure. Brachialis and the triceps do not cross the radioulnar joints,
  and Ettema did not string them for rotation. Their bodies' moments about the rotation are printed (zero to 0.07 mm).

## 2. The levers against `ettema1998` (decision 1)

*Measured* (GPU run, 340 solves, 16,711 Newton iterations). Elbow 85°. Lever in mm, pronation positive. Ettema's
range is the three embalmed arms' (sex and age not reported). For brachioradialis it is both strings, six values.

| Body | 30° of supination (−30°): body; line; Ettema | mid-prone (0°): body; line; Ettema | 30° of pronation (+30°): body; line; Ettema | curl's 78° of supination: body; line; measured |
|---|---|---|---|---|
| BL | **−9.7**; −7.2; −10.0 to −6.2 | **−8.7**; −8.6; −12.1 to −7.3 | **−6.0**; −9.3; −8.7 to −6.6 | **−6.0**; −4.6; `haugstvedt2001` −0.7 at 90°, `schmidt2019` −5.5 ± 1.4 at 60° |
| BS (through BL) | **−9.3**; −6.9; −8.9 to −6.2 | **−9.1**; −8.4; −10.3 to −7.1 | **−6.2**; −9.3; −11.0 to −7.4 | **−5.2**; −4.4; as BL |
| BR | **+2.9**; +5.9; +0.3 to +5.8 | **−1.0**; +0.7; −4.6 to +0.8 | **−4.8**; −4.7; −9.0 to −5.0 | **+6.7**; +10.2; none |
| PT | **+5.7**; +6.8; +8.2 to +9.0 | **+6.7**; +7.7; +8.1 to +9.0 (`haugstvedt2001` +6.6) | **+6.4**; +7.0; +6.0 to +8.7 | **+2.1**; +3.3; `haugstvedt2001` +4.4 at 90° |
| ECRL | **−3.2**; +2.5; +1.6, +1.6 (two arms) | **−4.0**; +1.1; none | **−4.2**; −0.6; none | **−0.7**; +3.2; none |
| ECRB | −0.7; −0.2; none | −1.2; −0.9; none | −1.6; −1.3; none | −0.4; +0.9; none |

- **Biceps.**
  - The bodies agree with Ettema as well as the lines do: inside at mid-prone; 0.4–1.2 mm outside at one angle each.
    The body is outside at 30° of pronation (−6.0 and −6.2 against −6.6 and −7.4), the line nowhere for BL.
  - The body's supination falls off into pronation faster than the line's: −9.7 → −6.0 from 30° of supination to
    30° of pronation, against the line's −7.2 → −9.3. Ettema's arms fall too (means −7.7 → −8.0 for BL; Ettema's
    peak lies near mid-prone in arm 2), so neither shape is ruled out.
  - At 78° of supination both supinate more than `haugstvedt2001`'s 0.7 mm at 90° (figure reading, eight arms).
    Both lie within about 1 SD of `schmidt2019`'s 5.5 ± 1.4 mm at 60° (eight men).
- **Brachioradialis.**
  - The body is inside Ettema's range at all three angles but one (0.2 mm outside at 30° of pronation). The line is
    0.06 mm above it at 30° of supination and 0.3 mm outside at 30° of pronation.
  - At 30° of supination the body's +2.9 mm is nearer Ettema's six-string mean (+2.1 mm, *derived*, sexes not
    reported) than the line's +5.9.
  - The body's lever is 1.7–3.5 mm less pronating than the line's wherever the forearm is supinated. At 30° of
    pronation the two are the same.
- **Pronator teres.**
  - Both are below Ettema at 30° of supination and mid-prone: the body by 2.5 and 1.4 mm, the line by 1.4 and
    0.5 mm. Both are inside at 30° of pronation.
  - At mid-prone the body matches `haugstvedt2001` (+6.7 against +6.6). At 78° of supination both are below its
    +4.4 at 90°.
  - With the 3 mm widening of the line forearm test, the body would pass at every angle.
- **ECRL.**
  - The body supinates at every angle. The line pronates except at 30° of pronation. Ettema printed ECRL's
    rotation arms only where they were significant, 1.6 mm in two arms at 30° of supination, and calls them "small
    and inconsistent".
  - The body's sign is against the only measurement (4.8 mm from it).
- **Not a test.** These are printed, not asserted. A test of the bodies' levers would need the run's two hours in
  the workspace. It is proposed as an ignored measured test once a fix is built (section 5).

## 3. Which bodies disagree with their lines, and why (decision 2)

### 3.1 At the curl's end

*Measured*: the recording's last frame balanced by hand (elbow 110.02°, forearm −78.06°, the recorded activations;
the moment moved 0.00025 N·m over the last solve). The static balance gives the tissue +7.70 N·m about the elbow
and −0.052 N·m about the forearm. The recording has +6.59 and −0.079 N·m: the static state is near the dynamic one,
but not equal to it (inertia, the Prony branches' history).

| Body | a | pull N (recorded) | elbow: body; line N·m | forearm: body (through attachments, contact); line N·m | body − line, forearm N·m |
|---|---|---|---|---|---|
| BL | 0.385 | 71.3 (73.9) | +2.05; +5.36 | **−0.474** (−0.474, 0); −0.544 | +0.070 |
| BS | 0.239 | 14.0 (14.0) | 0 (tied into BL); +2.04 | 0 (through BL); −0.196 | +0.196 |
| BA | 0.572 | 166.9 (174.6) | +3.72; +11.74 | 0; 0 | 0 |
| **BR** | 0.410 | 66.0 (65.6) | +3.09; +5.87 | **+0.423** (+0.423, 0); **+0.864** | **−0.441** |
| PT | 0.124 | 24.5 (26.9) | −0.12; +0.50 | +0.031 (+0.054, −0.022); +0.096 | −0.065 |
| ECRL | 0.175 | 17.8 (28.3) | −0.16; +0.95 | −0.022 (−0.042, +0.020); +0.131 | −0.153 |
| ECRB | 0.046 | 11.8 (8.9) | −0.10; +0.04 | −0.010 (contact +0.007, tendon −0.017); +0.007 | −0.017 |
| triceps (three) | 0.010 | 14.2, 19.6, 15.4 | −0.36, −0.41, −0.01; −0.10, −0.17, −0.11 | 0 (on the ulna); 0 | 0 |
| **Sum** | | | **+7.70; +26.12** | **−0.052; +0.358** | **−0.411** |

- **Brachioradialis alone accounts for the forearm's error.** Its body delivers −0.44 N·m less pronation than its
  line; the sum is −0.41 N·m (T23's curl estimate: −0.44). ECRL (−0.15) and PT (−0.06) add to it. The two biceps
  heads offset it by +0.27: their bodies supinate less than their lines. The short head's pull reaches bone only
  through the long head it is tied into, so its own moment is zero and its line's −0.20 N·m is carried in BL's body.
- **Which is right at 78° of supination is unmeasured for BR.** Ettema stops at 30°. `haugstvedt2001` and
  `schmidt2019` did not measure BR. The line's +10.2 mm there extrapolates the atlas path that LS1 already flagged
  (its +10.6 mm at −78°, "extrapolations of the atlas paths"). Within Ettema's range the body is as close to the
  measurement as the line, and closer at 30° of supination (section 2). **So the forearm error is not clearly the
  bodies' fault: on the one measured posture nearest the curl's, the line overstates BR's pronation more than the
  body does (judgement, from three arms).**
- **The elbow.** The bodies deliver 7.7 of their lines' 26.1 N·m in this static state: BR 3.1 of 5.9, BA 3.7 of
  11.7, BL 2.0 of 5.4; PT and ECRL nothing or slightly extending. That is T22–T23's known elbow shortfall (the
  estimate −19.5 N·m in T23's curl; −18.4 N·m here). It is not traced further in this round (`volume_moment.rs`'s
  question), but it enters the shares (section 4). In the lever run the elbow levers show the same: BR body 45–48
  against line 69–72 mm; PT −5.7 to +0.9 against 17–19 mm; ECRL −4.8 to −2.3 against 23–24 mm; BL 32–36 against
  44–48 mm.

### 3.2 Why

*Measured* (a second GPU run: the four bodies at 85°, −78° and −30°, 99 solves, 3,391 iterations; it turned in
2° steps where the first run turned in 1° steps). It repeated the first run's BR levers exactly (+6.73, +2.87 mm)
and the others within 0.5 mm (PT +1.92 against +2.14 at −78°; ECRL −1.17 against −0.68 and −2.89 against −3.20):
that is the levers' dependence on the path of the solves.

For each body bound at both ends, the run finds where the pull on its insertion acts and where the pull on its
origin acts (the line of action of each end's resultant). It then gives the lever about the rotation of a unit
force along the insertion's own pull, and of a unit force along a straight string from that point to the origin's.
If the string's lever matches the line's, the ends are right and the difference lies in the body's path between
them. If the string's matches the body's, the ends are where the difference lies.

| Body, pronation | body's lever (own pull) mm | a string between where the ends' pulls act mm | line's arm mm | angle between pull and string |
|---|---|---|---|---|
| BR, −78° | +6.7 (+6.5) | **+13.9** | +10.2 | 10° |
| BR, −30° | +2.9 (+2.7) | **+12.4** | +5.9 | 13° |
| ECRL, −78° | −1.2 (−1.8) | −1.0 | +3.2 | 4° |
| ECRL, −30° | −2.9 (−3.3) | −2.5 | +2.5 | 2° |
| PT, −78° | +1.9 (+1.8) | −10.5 | +3.3 | 145° |
| PT, −30° | +5.9 (+5.7) | −14.0 | +6.8 | 152° |
| BL, −78° | −6.1 (−5.9) | −0.4 | −4.6 | 51° |
| BL, −30° | −9.7 (−9.9) | −3.2 | −7.2 | 54° |

- **Brachioradialis: the body's path at its insertion (the internal path), not its ends.**
  - A straight string between where its two ends' pulls act would pronate more than the line (+13.9 against
    +10.2 mm at the curl's posture). So the ends are not what shortens the body's lever.
  - The body's pull on the radius leaves 10–13° off that string, toward the radius's shaft. That is the resultant
    over its insertion: a 15 mm patch of bound corners along the radius (17–32 mm above the styloid's tip; `koh2006`,
    chosen from an abstract). With that direction the lever is +6.5 mm.
  - No contact with the bone takes part (the contact share is zero). The bend is carried by the binding along the
    patch: the body's distal tendon is held along the bone over 15 mm. A tendon inserting at the base of the
    styloid would instead leave the bone along its own course.
  - The line has a wrap too (it gives less than the string). It bends less.
  - Which bend is right in full supination is the unmeasured question of section 3.1. The tendon's course along the
    radius in supination is a data request.
- **ECRL: the line's hold at the wrist, which the body lacks (a wrap).**
  - The body's pull lies within 2–4° of the string between its ends. The body runs straight from the humerus to the
    base of the second metacarpal, and both supinate.
  - The line is held to the back of the radius's lower end by a point and a held cylinder (the retinaculum's hold,
    `atlas_forearm::tendons_held_by_the_retinacula_keep_their_wrist_moment_arms`), which makes it pronate. The
    measured sign is the line's.
  - The body has no extensor retinaculum. Building one is the lane's soft-tissue work, not a measured correction
    (F3).
- **Pronator teres and biceps: wraps around the radius, as anatomy has them.**
  - Their insertion pulls stand 145–152° (PT) and 51–54° (BL) off a straight string through the bone. Both bodies
    wrap the radius: PT round its lateral side, biceps's tendon round to the tuberosity. So a string says nothing
    about them.
  - Their levers come from the wrap's shape: PT's 1.0–1.4 mm below its line, BL's 1.4–2.5 mm more supinating in
    supination.
  - Both are inside or near Ettema's arms (section 2). Their contributions at the curl's end are small (PT −0.06,
    both biceps heads +0.27 N·m).
- **So, for the error that moves the shares: brachioradialis's insertion.** Its body takes the pull off the radius
  along the bone over a 15 mm patch. That cuts its pronation lever in full supination by a third against the line's (+6.7 against +10.2 mm), and by half against a straight string (+13.9)
  (judgement, from these levers; the measured insertion is a length on the bone, not a direction of pull).

## 4. The flexor shares against LS1's measured direction (decision 3)

*Derived* with the model: the controller's wanted activations (`Model::track_ahead`, Σa²) in the curl's end state
(110.02°, forearm −78.06°, held still, the recorded activations as the state), with the corrections the static
balance gives. The curl's estimates are these differences, followed with a 60 ms lag. The table puts back each
correction, and then takes each body's forearm error out in turn.

| The controller's corrections (elbow; forearm) N·m | BL | BA | BR | PT | BA/BL | BR/BL |
|---|---|---|---|---|---|---|
| none | 0.121 | 0.149 | 0.082 | 0.028 | 1.23 | 0.68 |
| the elbow's alone (−18.42; 0) | 0.428 | 0.560 | 0.327 | 0.093 | 1.31 | 0.76 |
| **both (−18.42; −0.411)**, as in the curl | 0.371 | 0.550 | 0.394 | 0.119 | **1.48** | **1.06** |
| both, **BR's** forearm error out (−18.42; +0.031) | 0.432 | 0.561 | 0.322 | 0.092 | **1.30** | **0.75** |
| both, ECRL's out (−0.258) | 0.393 | 0.554 | 0.368 | 0.109 | 1.41 | 0.93 |
| both, PT's out (−0.346) | 0.381 | 0.552 | 0.382 | 0.114 | 1.45 | 1.00 |
| both, ECRB's out (−0.393) | 0.374 | 0.551 | 0.390 | 0.117 | 1.47 | 1.04 |
| both, BL's out (−0.481) | 0.360 | 0.548 | 0.408 | 0.124 | 1.53 | 1.13 |
| both, BS's out (−0.607) | 0.339 | 0.544 | 0.432 | 0.133 | 1.61 | 1.27 |

- **The static state reproduces the curl.** "Both" gives 1.48 and 1.06; T23's recording ends at 1.49 and 1.07.
- **Brachioradialis's disagreement is the cause of T23's shift.** Taking it out returns the shares to 1.30 and
  0.75, the held-forearm recording's 1.31 and 0.76 (ST8). The controller pays for the missing pronation with BR
  itself and PT, and drops BL (a supinator). BR's pronation in its line picture is what it buys, and in the tissue
  BR then pronates only half of that.
- **LS1's measured direction is lower on both ratios.** LS1 compared Naito's supine 7.2 N·m windows: BA/BL
  0.30–1.20, BR/BL 0.04–0.58 (`naito1998`, LS1's T1). That is a different task: an isometric hold at 90°, forearm
  supinated, 7.2 N·m. So this is a direction, not a test **(judgement)**. Even with no forearm error the curl sits
  above it (1.30 and 0.75). With no correction at all it is 1.23 and 0.68, close to LS1's line controller at the
  curl's end posture (1.29 and 0.62).
- **What drives the rest of the distance.**
  - The elbow's model error (the bodies' elbow shortfall, −18.4 N·m) raises every flexor's activation. It moves
    BA/BL from 1.23 to 1.31, because brachialis's capacity is the largest (LS1: 44 % of the four flexors').
  - The cost function (Σa², which LS1 found no measured reason to replace) sets the base 1.23.
  - The forearm error then moves the shares further away from the measured direction, by about a fifth on BA/BL
    and two fifths on BR/BL.
- So the free forearm did not move the shares toward LS1's direction, because the bodies and the lines disagree
  about BR in full supination. Whichever is right there, the controller should not be buying pronation from BR's
  line that the BR body does not give (section 5, F1–F2).

## 5. Fixes, labelled (decision 5)

None is built. None is a clearly measured correction: the posture that decides (78° of supination) has no
brachioradialis measurement, and within Ettema's range the bodies are as near the measurements as the lines.

- **F1 (measurement first): BR's forearm lever in full supination.**
  - `bremer2006` (abstract only) measured the forearm rotators over the whole range at three elbow angles. Its
    abstract says BR "brings the pronated or supinated forearm to neutral" but prints no value.
  - Its table would decide whether the line's +10.2 mm or the body's +6.7 mm is right at 78° (data request 1.T25).
  - If the body is right, the line's path past the radius in supination is the fix (a measured wrap): the
    controller would then stop buying pronation the BR body cannot give. If the line is right, the body's
    insertion or path is the fix (section 3.2).
- **F2 (judgement; not proposed for the default): let the controller learn the forearm error per muscle.** Not
  built. It would hide the disagreement rather than fix it, and the estimate is already the total.
- **F3 (measurement first): ECRL's sign.**
  - The body supinates (−3 to −4 mm) where Ettema's two significant arms pronate (+1.6 mm). Section 3.2 says why.
  - A measured ECRL rotation lever with the subjects' sex (data request) would make it a test. Until then it is a
    disagreement with "small and inconsistent" measurements, worth −0.15 N·m in the curl.
- **F4 (none): pronator teres.** The body is 1.4–2.5 mm below Ettema's arms but matches Haugstvedt's mid-prone 6.6.
  The two measured sets differ by more than the body does from either. No change.
- **F5 (test, once F1 is decided): an ignored measured test.** Each body's lever within Ettema's range (widened 3 mm,
  as the line test) at Ettema's three angles. On today's model:
  - fails ECRL;
  - passes BL, BS, BR and PT.

## 6. Data requests

Listed in `data-requests.md` 1.T25, not sent:
- `bremer2006`'s full text (BR's rotation lever over the whole range at three elbow angles);
- a measured ECRL rotation lever by sex;
- BR's tendon course along the radius in full supination (MRI or CT), by sex;
- `haugstvedt2001`'s per-specimen values with sex (its figure is a mean of five men and three others).

## 7. Checks

- **Workspace** (`cargo test --profile measure --features biomech/parallel --workspace --no-fail-fast --
  --test-threads=4`, `-j 2`, on `7adf01f0` with the rustfmt and clippy fixes): **1,610 passed, 83 failed, 159
  ignored**. T23's final run on `134ba18b` gave 1,610 / 83 / 158; SOLVE1's on the same models gave 1,609 / 83 / 158.
  - **This round's one verdict change:** the new ignored measurement `measure_the_forearm_moment_body_by_body`
    (+1 ignored). `BodyLoad::link_forces` changes no solve; T23's free-forearm test passes.
  - **The 83 failures, by binary:** ackland_parts 18, atlas_forearm 10, hand_h2_grip 9, shoulder_capsule 5,
    atlas_arm 5, flexor_sharing 4 (LS1's), atlas_shoulder 4, real_elbow_seating 3, tissue_belly 2, real_elbow 2,
    nerves 2, joints 2, joint_round20 2, grasp 2, carpus_round6 2, and one each in tissue_muscles (the held long
    head), soft_tissue_probe, shoulder_sites, real_elbow_round9 and one unit test. These are the binaries of T23's
    and SOLVE1's lists. They were not compared name by name with a run on `a630a095` (none was made: the machine's
    time went to the measurements). None reads `BodyLoad`'s new field.
- **`arm_builder --check` and `--volume --check`**: pass (no tissue file changed).
- **`sources.py check`**: 2,677 sources ok.
- **clippy** (`biomech`, `biomech_arm`, `arm_builder`, `biomech_labs`, `kenoma_desktop`, all targets,
  `-D warnings`): clean, after one fix (a `type` for the pull-and-point pair). rustfmt clean on this round's
  lines.
- **Book build and labcheck**: the book built; labcheck 113 laboratories, 0 failed.
- **Proofs**: not touched.
- **Runs** (45 W, contended, GPU shared with GPU5; counts first):
  - the measurement on the GPU: 340 solves, 16,711 Newton iterations, 6,845 s of run time over a night's suspend;
  - the why run: 99 solves, 3,391 iterations, 2,238 s;
  - two earlier CPU attempts stopped by their recorded PIDs, unused.
- **Not run:**
  - the levers at 60° and 110° of elbow flexion (one elbow angle, 85°, stands for Ettema's fit; section 1);
  - the why columns at mid-prone and 30° of pronation (the second run took −78° and −30° only);
  - the curl's end on own-mesh stage 11's default (not merged when the round ended).

## Sources

Registry ids used: `ettema1998`, `haugstvedt2001`, `schmidt2019`, `bremer2006` (abstract), `naito1998` (through
LS1), `koh2006` (the BR insertion's chosen footprint). New sources: none.
