# R18h: elbow follow-ups from P20 and joint round 4 (passive extension near full flexion, the trochlea beyond its crests, the posterior bundle's lever, radial-head travel under load, Solitro's rig)

Collected on 2026-11-18 by one delegated research task (round R18h). Base `feature/accurate-arm-baseline` at `307b154a`. It takes up the open questions of `p20-real-elbow-139.md` (P20) and `joint-round4-r17.md` (JR4). It extends R7, R14l, R14m, R16 and R17 and does not repeat them: values they hold are cited by registry id or report.

No code, spec, register, book, plan, issue, ledger or registry file was changed, and no cargo was run. Every "computed here" number comes from a script in `tools/research/r18h/` (`python3 -I`, standard library; see its README):

- `r18h_passive_triceps.py`: 19 of 19 values match;
- `r18h_trochlea_profile.py`: 34 of 34;
- `r18h_pb_lever.py`: 37 of 37;
- `r18h_arithmetic.py`: 9 of 9.

**Labels**, as in R16 and R17:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the indexed abstract was read. Its numbers are leads, not model inputs.
- "Computed here": this report's arithmetic, in the scripts above.
- **Derived**: a value no source gives, obtained from sourced values plus a stated assumption.
- **Constructed**: a shape or direction chosen because no source gives it.
- **(judgement)**: a reading of the evidence that no single source states.

The four sub-agents planned for this round could not be started (the session's limit on concurrent agents was reached), so every search and reading below was done in this one task. The searches were narrower than planned. The Access needed table lists what is still missing.

## Summary

1. **The passive medial head at 139° is not the outlier; the lateral head is.** In the model, relaxed muscle pulls on the extensors as their fibres stretch past optimal length.
   - **The model's numbers (computed here, on the arm's hinge).** At 139° the extensors give **2.86 N·m** of passive extension moment: the lateral head 1.76, the medial head 0.55 (19 %), the long head 0.49 and anconeus 0.06. The medial head pulls 30.6 N here, where P20's lab gives 33.5 N.
   - **The measurements.** No healthy passive moment–angle curve near full flexion could be read. Hayes and Hatze 1977 is closed, and Wiegner 1986's scans are behind a browser check.
   - **Bounds from leads.**
     - Wiegner's stiffness (0.40–1.8 N·m/rad, abstract), taken as linear about the 107° rest angle, gives 0.22–1.0 N·m at 139°. That is a lower bound, because passive moments rise steeply near the end of the range.
     - Children need a mean 2.7 N·m to reach the passive end of the range (`eastman2022`, abstract).
   - **Reading.** The model's 2.9 N·m is plausible at the end of the range but high for 139°. No measurement splits the moment between the heads.
2. **The trochlea beyond its crests: no paper measures it.**
   - **Laterally**, cartilage runs on without a break over the lateral ridge and the groove between the trochlea and the capitellum (the capitulotrochlear groove) into the capitellum (`misir2021`, `miyamura2019`).
   - **The fitted profile's ends are not crests.** The lateral apex lies 0.21 mm inside the end; beyond the end the surface curves down at −376 m⁻¹. The medial end is still rising.
   - **A smooth continuation.** If the curvature falls linearly to zero over 1–2 mm, the surface at P20's contact point moves by only 2 µm (computed here). The kink would be gone with almost no change to the model's numbers.
3. **The posterior bundle cannot be the 31–37 mm tie R17 asked for.**
   - **Why.** Its origin lies about 4 mm from the flexion axis, and its insertion is on the olecranon. At 90° of flexion it therefore runs 41° from the humerus's long axis. That axis is the axis of Solitro's valgus moment.
   - **Its lever.** About the radiocapitellar contact the lever is −8 mm (single bundle) or −18 to +1 mm (fan). The AOL's lever is +29 mm.
   - **What the bundle can give.** At its 52.2 N/mm stiffness, 18 mm gives at most 0.30 N·m/°, 23 % of the 1.26 N·m/° Solitro measured (computed here).
   - **What must carry the rest.** The rest must come from keeping the humeroulnar joint seated. A rigid notch lets the ulna turn less than 1° about the radiocapitellar contact before it touches the trochlea (computed here).
4. **Radial-head travel under load.** No test of the annular ligament's own stiffness or of the head's travel under graded muscle load was found.
   - **Kim's 1.17 mm** was measured in held, almost unloaded CT positions.
   - **`galik2007`'s 2.1 mm** (abstract; tendons pulled) falls at about 55 N per muscle in the model.
   - **Recommendation.** Make the unloaded or 10 N test the deciding one, and treat 40–80 N as untested.
5. **Solitro's rig.** The humerus hung from the rotary actuator in a pot pivoted about a medio-lateral axis. The forearm sat on a stage that slides in the horizontal plane and turns about the forearm's own axis (Fig. 1, inspected).
   - **What held flexion.** Nothing held flexion directly; the closed chain and gravity restrained it **(judgement)**.
   - **The humerus's own twist.** The shaft's torsional compliance adds a derived 0.3–0.8 N·m/° of compliance in series. So the joint itself is probably stiffer than the measured slope.

Terms:

- **Passive moment:** the torque relaxed muscles and tissues exert at a joint.
- **Normalised fibre length:** fibre length divided by optimal length.
- **Lever (moment arm):** the perpendicular distance from a rotation axis to a force's line.
- **Series compliance:** extra give in the test chain (bone, pot, fixture) that a measured stiffness includes.
- **Curvature ramp:** a curve whose curvature changes linearly with length, so it has no step.

**Questions for the owner:**

- Request Hayes 1977 and Wiegner 1986 through a library.
- Approve replacing the trochlea's straight continuation with the curvature ramp.
- Retarget the valgus failure from the posterior bundle to joint seating.
- Model Solitro's rig as a closed chain.

## 1. Passive elbow moment near full flexion, and the triceps' share

### 1.1 What the model does (computed here, `r18h_passive_triceps.py`)

Line muscles of `arm.json` on the arm definition's elbow hinge. Tendons are rigid, as in the real-elbow lab. The passive curve is De Groote 2016's (60 % strain at peak force). The shoulder is in the reference pose.

| Elbow | Long head | Lateral head | Medial head (85 mm) | Anconeus | Extensors' passive moment |
|---|---|---|---|---|---|
| 90° | 9.0 N, l/l₀ 0.999 | 21.7 N, 1.074 | 9.2 N, 1.042 | 1.5 N | **0.84 N·m** |
| 110° | 13.0 N, 1.055 | 37.5 N, 1.156 | 15.0 N, 1.116 | 2.6 N | **1.38 N·m** |
| 139° | 22.4 N, 1.135 | 82.9 N, 1.274 | 30.6 N, 1.222 | 5.8 N | **2.86 N·m** |

- **Moment arms.** They are 21.8 / 21.3 / 18.1 / 10.4 mm, the wrap cylinders' radii, since each path stays on its cylinder.
- **The heads' shares at 139°.**
  - Lateral head: 62 % (1.76 N·m).
  - Medial head: 19 % (0.55 N·m).
  - Medial head with the pre-P17 114 mm fibres: 10.2 N here, against P20's lab value of 14.9 N (0.18 N·m).
- **The hinge against the lab.** The hinge gives 0.91 of the lab's medial force at 139°. The lab's five loose freedoms and its own fitted axis lengthen the path slightly.
- **The flexors.** They are not included. The biceps is slack beyond about 95° (`lacourpaille2013`, registry), so the net relaxed moment at 139° is about the extensors' **(judgement)**.

### 1.2 What is measured

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Passive elastic stiffness at the elbow | 0.40–1.8 N·m/rad; scales with arm volume (r = 0.85) | 19 normal adults; torque motor | `wiegner1986` (abstract; the scanned full text is behind a browser check) |
| Relaxed rest angle, no external torque | 107 ± 10° | as above | `wiegner1986` (abstract) |
| Linear extrapolation to 139° | **0.22–1.0 N·m**; 1.3 N·m with the rest angle at −1 SD | derived (computed here); a lower bound, since passive moments rise exponentially near the end of the range | derived |
| Passive elbow moments in the sagittal plane, robot-imposed slow motion, EMG-silent | largest SD of the elbow passive moment 0.4–1.1 N·m at five shoulder angles (Table 1). The moment depends strongly on the shoulder angle. The elbow was not taken to the end of its range (the robot's workspace), so the exponential end-range rise is "not always evident". Values are in figures only | 6 healthy right-handed men, 25–39 y, 64–77 kg; ≤ 0.3 rad/s | `kodek2003` (full) |
| Mean least torque needed to reach the passive end of the range (flexion and extension) | 2.7 N·m | 25 children, 7.5 ± 1.6 y, after a unilateral distal humeral fracture, both arms | `eastman2022` (abstract) |
| Passive elastic and viscous torques "nonlinear functions" of angle over the full range | no numbers in the abstract | 3 adult men | `hayes1977` (registry: not read; closed) |
| Calibrated FE pre-stretch: relaxed triceps force | 16.5–35.8 N | model | `avci-rohrle-2024` (registry, as R7 reads it) |
| R7's inferred band: relaxed force of all triceps heads at 90–110° | 0–50 N; lateral head 0–20 N | inferred from leads | R7 |

**What is not measured (searched: Europe PMC and the web for passive elbow torque, healthy, end range, triceps share, shear-wave elastography of the triceps heads against elbow angle):**

- the moment near 139° in healthy adults;
- any division of it between the heads;
- a triceps sarcomere length at flexion;
- fascicle strain of the medial head beyond 80° (`nelson2016` measured only the lateral head, to 80°).

### 1.3 Reading (judgement)

- **The 33.5 N (30.6 N here) of the medial head is not implausible by itself.** Its 0.55 N·m lies inside Wiegner's linear range at 139°.
- **The model's total, 2.9 N·m, is 2.8 times Wiegner's linear upper end.** It is about the 2.7 N·m that children need at the very end of the range (`eastman2022`). Linear extrapolation underestimates, so the total may still be right. It may be high for 139°, which is 6° short of the CDC mean end of range (144.6°).
- **The lateral head carries 62 % of the passive moment.** At 90–110° it pulls 21.7–37.5 N, at or above R7's inferred 0–20 N. If anything is too stiff passively, the evidence points at the lateral head's fibres (90 mm, l/l₀ 1.27 at 139°), not the medial head's.
- **No validation target exists for the shares.** The deciding measurement would be the passive moment curve of `hayes1977`, or the Wiegner figures (Access needed), compared with the model's total.

### 1.4 Model and test (proposal)

- **Keep the medial head at 85 mm.** The passive moment is not a reason to change it.
- **Add a test:** the relaxed elbow without gravity. Print the net passive moment at 90, 110, 130 and 139°, and the rest angle.
  - Pass if the rest angle is 87–127° (`wiegner1986`, ±2 SD).
  - Pass if the moment at 139° is 0.2–3 N·m, with the upper end from `eastman2022` (derived).
- **Not included above.** Soft-tissue apposition (forearm against arm) and the posterior capsule near the end of the range are not in the line model. No source quantifies them.

## 2. The trochlea's cartilage beyond its crests

### 2.1 The model's profile at its ends (computed here, `r18h_trochlea_profile.py`)

The stored profile is the cartilage surface: bone plus 0.96 mm. It is fitted between −18.75 and +0.635 mm along the axis.

| | Medial end (u = −1) | Lateral end (u = +1) |
|---|---|---|
| Radius (cartilage) | 13.61 mm | 10.42 mm |
| dr/ds | −0.0555: still rising towards the medial side, so no apex in range | −0.0763: already falling |
| d²r/ds² | −92 m⁻¹ | −376 m⁻¹ (curvature −373 m⁻¹, a ridge rounded at about 2.7 mm) |
| Apex | outside the range | u = 0.978, **0.21 mm inside the end**, r = 10.43 mm |

- **The lateral "crest" is past the lateral ridge's apex**, on its downslope. The straight continuation then keeps a shallow 0.076 slope where the real surface keeps curving down into the capitulotrochlear groove.
- **The capitellum sphere does not meet the trochlea.** Its cartilage first reaches 10.42 mm about the axis 9.65 mm lateral of the trochlea's end. In the model, the groove between the two is a gap where nothing articulates.

### 2.2 The atlas beyond the ends

These are bone vertices of the articular half (not facing the fossae), in 1 mm bins along the axis (computed here).

- **Medially:**
  - s = −19 to −21 mm (up to 2.3 mm beyond the end): bone radius at most 13.0–13.1 mm, so the flange runs on flat;
  - s = −22 mm: at most 12.4 mm;
  - s = −23 mm: median 10.1 mm;
  - s ≤ −24 mm: 4–5 mm, the medial wall.

  The medial flange therefore keeps its radius for about 3 mm beyond the end, then rolls off over about 1–2 mm.
- **Laterally:**
  - s = +1 to +2 mm: median 9.5 and 8.7 mm, a dip (the capitulotrochlear groove);
  - s = +3 to +6 mm: the capitellum and the lateral wall.

  With vertices about 2 mm apart and 0.5 mm of noise (R14m), the atlas cannot give the groove's depth or the medial margin's radius.

### 2.3 What is measured

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Cartilage continuity laterally | Thickness at the lateral trochlear ridge apex 0.59 (axial) / 0.56 (coronal) mm; capitulotrochlear groove deepest point 0.66 / 0.54 mm; capitellum 0.51–0.59 mm. Cartilage is present at every point across the width | 180 adults without elbow disorder (90 M, 90 F; 18–79 y); 1.5 T MRI, 19 points | `misir2021` (full; already in `i_elbow_cartilage_thickness_in_vivo.csv`) |
| Thickest humeral cartilage | the "intermediate" zone between trochlea and capitellum, 1.36 (1.23–1.46) mm, against trochlea 0.79–1.08 mm | 20 elderly embalmed elbows, laser scan | `miyamura2019` (full; registered) |
| Posterior trochlea | 0.13–0.16 mm at the posterior groove and ridge levels | as `misir2021` | `misir2021` |
| Sagittal radii of fitted circles, bone (CT) | medial trochlear rim 11.94, groove 8.32, lateral trochlea 9.40, capitellum 10.55 mm (from diameters 23.87 ± 2.40, 16.63 ± 1.96, 18.79 ± 2.07, 21.10 ± 2.03 mm) | 80 adults, Northern China, CT, Mimics | `yang2024` (full; registry) |
| Same, other series | groove 8.5, medial flange 11.4 mm (SSM mean, 106 elbows, Chinese); `shiba1988` (as quoted there): capitellum 9.6–12, lateral flange 9.6–11.6, groove 8.4–9.0, medial flange 11.8–14.7 mm | CT SSM; cadavers | `zhao2022` (full); `shiba1988` (as quoted) |
| Capitulotrochlear groove depth | measured, but the value is not in the abstract | 66 humeri, 3D CT, axis-constrained frame | `vasileiou2026` (abstract; closed) |
| Model bone radii | medial end 12.65, groove 7.80, lateral apex 9.47, capitellum 10.34 mm | atlas fit | computed here |

**What is not measured (searched as for section 1, plus morphometry, statistical shape models and "zona conoidea"):**

- the coronal (across-the-axis) profile beyond either crest;
- the medial margin's rounding;
- the groove's depth in any paper read;
- an open 3-D distal-humerus dataset with cartilage. `zhao2022`'s SSM mean shape is not released.

### 2.4 Reading and recommendation (judgement)

- **The lateral side.** Beyond the lateral end, the true surface is a ridge rounding into a cartilage-covered groove and then rising onto the capitellum. Neither a straight line nor the present gap is that shape.
- **The medial side.** The flange runs on nearly flat for about 3 mm, then turns sharply into the non-articular medial face. The edge of the cartilage there is unmeasured.
- **Recommended now (constructed, minimal).** Replace the straight continuation by a curvature ramp: d²r/ds² falls linearly from its end value to 0 over l, then the line continues straight.
  - With l = 1 mm, the surface at P20's u = 1.011 moves by −2.1 µm. With l = 2 mm it also moves by −2.1 µm.
  - The final outward slopes are −0.26 / −0.45 laterally and +0.009 / −0.036 medially.
  - The step in the contact force that stalled P20's search disappears. The model's numbers near the crests change by micrometres (computed here).
- **Recommended later (needs data).** Build one profile across the full width: medial margin, medial flange, groove, lateral ridge, capitulotrochlear groove, capitellum.
  - Take the radii from `yang2024`, `zhao2022` and `shiba1988`, and the cartilage from `misir2021` and `miyamura2019`.
  - Take the groove depth from `vasileiou2026` (Access needed).
  - Fit the atlas over the wider window with a smoothing spline rather than a degree-6 polynomial.
  - This would also give the radial head's rim a surface in the groove. That is relevant to JR4's T2 rim-loading in supination.

## 3. The posterior bundle at 90°: insertion, line and lever

### 3.1 Geometry (computed here, `r18h_pb_lever.py`)

The seated ulna is turned about the fitted flexion axis from its pose (12.7°) to 90°.

- **The valgus axis.** Solitro's moment acts about the humerus's long axis. The lever of a band about a pivot P is therefore |((I − P) × f) · e_prox|. Only force components square to the humerus count.
- **Sign.** Positive means the band's tension resists valgus, the sign of the AOL.

| Band at 90° | Direction: along the humerus / square to it | Lever about the radiocapitellar contact (12.4 mm anterior, 24 mm lateral) | About the capitellum centre | About the trochlea's middle |
|---|---|---|---|---|
| PB, single | 0.76 / 0.65 | **−8.1 mm** | 0.0 mm | −1.1 mm |
| PB fan, five sub-bands | 0.72–0.76 / 0.65–0.69 | −17.9 to +1.4 mm | −9.8 to +9.4 | −5.6 to +3.1 |
| AOL anterior band | 0.31 / 0.95 | **+29.3 mm** | +36.8 mm | +18.0 mm |
| Posterior capsule bands | 0.94–0.99 / ≤ 0.35 | +4.4 to +7.1 mm | | |

- **These match JR4's logged 8–19 mm**, which is a tension-weighted lever about the moving screw axis.
- **Why the PB's lever is short.** The PB's origin lies about 4 mm from the flexion axis, about 2.8 mm from the AOL's in the sagittal plane (R16, `saengsirinavin2022b` full). Its insertion lies on the medial olecranon margin, behind the axis with the elbow straight (`camp2018` full, `ikezu2020`).
  - Flexion carries the olecranon distally, so at 90° the bundle runs mostly along the humerus.
  - The fan's base along the olecranon margin (7–9 mm, R14l) only swings the line through a few millimetres about the contact.
  - The AOL inserts on the sublime tubercle, distal to the axis with the elbow straight. At 90° that point lies anterior, so the AOL runs square to the humerus at the medial side, on a 29–37 mm lever.
- **The posterior bundle therefore cannot be R17's 31–37 mm tie** without moving its footprints off every measured position **(judgement, from measured footprints)**.

### 3.2 What the bundle can contribute (computed here)

- **Its stiffness.** A 52.2 N/mm bundle on 18 mm (the largest PB lever above) gives k r² = 0.30 N·m/°, 23 % of `solitro2021`'s 1.26 N·m/°. On the single bundle's 8.1 mm it gives 0.06 N·m/°.
- **Its strength.** To carry 5 N·m alone on 18 mm it would need 278 N, against a failure load of 158.9 N (`vantrigt2021`).
- **What the literature says of its role.**
  - It restrains internal rotation and posteromedial rotatory subluxation more than pure valgus: `floris1998` (abstract): internal rotation only; `pollock2009` (abstract): +3.5° varus–valgus laxity in pronation only.
  - Cutting it dislocates an AB-cut elbow under combined external rotation and valgus (`shukla2016`, abstract). That fits a role in keeping the notch seated rather than a valgus tie **(judgement)**.

### 3.3 What carries Solitro's slope, then (judgement, with a computed check)

- **The AOL hardly matters for the slope.** In `solitro2021` cutting the whole AOL lowers the slope only from 1.52 to 1.26 N·m/° (17 %).
- **What remains.** The slope after the cut must come from the articulation and the structures that keep it seated: the PB, the capsule (whether kept is ambiguous, R16) and the lateral complex. `morrey1983` (abstract) gives the MCL about 55 % of valgus resistance at 90°; the rest falls to the articulation and capsule.
- **The computed check: the notch blocks yaw.** At 90° the ulna can turn about a vertical axis through the radiocapitellar contact by at most 0.52° (congruent notch) or 0.90° (the model's incongruity) before the notch meets the trochlea. About the trochlea's middle the limit is 1.60°. The first contact is in the olecranon sector (arc 153°).
  - The rigid geometry therefore resists valgus unless the notch distracts or slides.
  - The model's 56° opening (JR4) can only happen by the ulna leaving its seat. That is a failure to keep the joint compressed, not of a tie's lever.
- **A side finding.** The model's constructed incongruity is 1.0 mm at the coronoid tip and 0.68 mm at the olecranon tip, mid-width (2.45 mm at the corners). `eckstein1993` (full) reports under 0.3 mm at the front and back of the notch. The quadratic sectors keep growing past their edges (30° and 170°) up to the 1.0 mm cap.
  - It does not change the yaw limit, because the first contact is at the 150° sector.
  - It is a departure from the source. The formula should be capped at 0.3 mm beyond the sector edges.

### 3.4 Recommendation

- **Do not lengthen the PB's lever.** Its measured footprints forbid it.
- **Retarget the next joint round at seating.** Under Solitro loading, log:
  - the notch's distraction (gap at the coronoid and olecranon sectors);
  - the humeroulnar contact force;
  - the PB's and capsule's compressive contribution across the joint.
- **Check the capsule's and lateral complex's presence** in the model's rig against R16's two readings of Solitro.
- **Cap the incongruity** at 0.3 mm beyond the sector edges (`eckstein1993`).

## 4. T5: radial-head travel under muscle load

| Quantity | Value | Conditions | Source (read) |
|---|---|---|---|
| Head-centre translation at the PRUJ, three static positions | 1.17 mm (0.16–2.06) | 12 healthy adults, CT at full supination, neutral, full pronation (held, no applied load) | `kim2011` (abstract) |
| Head centre on the ulna | 1.96 ± 0.24 mm | 3 women, helical CT at the ends of active rotation (held), elbow extended | `baeyens2006` (abstract) |
| Radial head against the humerus, supination to pronation | translates anteriorly, proximally, laterally (0.5 ± 0.2 mm anterior, as a search snippet quotes; not in the abstract) | 12 normal elbows, CT, extended | `omori2016` (abstract) |
| Axial translation of the radius during active rotation | 1.8 ± 0.8 / 1.8 ± 0.9 mm (dominant / non-dominant), most distal near neutral | 10 healthy volunteers (20 forearms), biplane fluoroscopy with 2D–3D registration, unloaded active rotation | `shiode2024` (full, CC BY 4.0) |
| Cadaver, tendon-actuated rotation | 2.1 mm AP, 1.6 mm ML; +24 % / +44 % after annular section | 13 arms; pronator teres and biceps actuated (loads not in the abstract), 90° | `galik2007` (abstract) |
| DRUJ force under simulated muscle load | biceps 8–33 %, pronator teres 6–19 %, supinator 4–9 %, pronator quadratus 2–10 % of the applied load, roughly linear | 7 fresh-frozen, 10–80 N | `gordon2006` (abstract) |
| Annular ligament's own stiffness or failure | **none found**. Adult tests apply loads to the joint, not the ligament (R16, R17). The only "failure" value is a pediatric subluxation under axial traction: 31 and 26 N (4.6 mm), 20 N on retest | 2 elbows of one 3-year-old donor | `pediatric2024` (full, CC BY-NC-ND; numbers only) |
| FE models' annular ligament | generic ligament E = 366 MPa, not measured | FE | `xu2022` (full; registry); a warning, not a value |

**Against the model (computed here):**

- **The ring's load.** At 80 N per rotator the ring carries 121 N, 25 % of the 480 N total. That is the order of `gordon2006`'s DRUJ fractions (8–33 %; 26 N at 80 N of biceps).
- **The travel's slope.** The model travels 0.020 mm per newton per muscle.
- **Galik's travel.** `galik2007`'s 2.1 mm, under tendon actuation, falls at about 55 N per muscle in the model, between its 40 N (1.76 mm) and 80 N (2.64 mm) runs.

**Reading (judgement).**

- **The in vivo values are near-unloaded.** Every in vivo value (Kim, Baeyens, Omori, Geyer) was measured in held, nearly unloaded positions. The only loaded one is a cadaver with unstated tendon loads.
- **No stiffening is supported.** No source supports a ring that stiffens with load. `mingo2025` softens (R17).
- **Plausible, but untested.** The model's 1.8–2.6 mm at 40–80 N is plausible against Galik's 2.1 mm, but untested.
- **Recommendation:**
  - Make T5's deciding comparison the unloaded and 10 N runs, against `kim2011`.
  - Report 40–80 N beside `galik2007`, labelled a lead, until Galik's loads are read (Access needed).
  - Do not stiffen the ring.

## 5. Solitro's valgus rig: what held the humerus and the flexion

From `solitro2021` (full text, Methods and Figure 1, read today; CC BY-NC-ND, facts only). Figure 1 was viewed from the publisher's open figure file and not kept in the repository.

- **Machine.** Instron 8874 biaxial; the humerus was connected to the rotational actuator through a custom fixture (load cell "Dynacell" visible).
- **Humerus.**
  - It was potted in a steel pot with acrylic resin and hung vertically below the actuator.
  - In the photograph, the pot's block sits between the two side plates of a U-frame bolted under the actuator. The legend says the humerus was free "to rotate around a medio-lateral axis". The side-plate bolts look like that axis's pivot **(judgement from the photograph)**.
  - The internal-rotation torque was applied about the vertical axis, the humerus's long axis.
- **Forearm.**
  - Potted and clamped to a vertical plate on a carriage that turns about a horizontal axis: the radioulnar (forearm) axis, green arrow.
  - The carriage stands on two stacked linear slides, free in the horizontal plane.
  - Nothing lets the forearm rise, fall or pitch.
  - "Valgus constraints": the stage does not let the forearm turn about the vertical axis, so it takes the reaction.
- **What held 90° of flexion.**
  - No counterweight, flexion lock or stated axial control mode is described. The flexion angle is said to follow "a previously validated protocol" (`minata2008`, Lee laboratory). That paper's abstract only says the humerus was fixed for its 1.5 N·m valgus test. The frame is described in a conference abstract (Smidt et al., ORS 2020) that was not found.
  - With the forearm's height and pitch fixed, flexion can change only if the humerus swings about its pivot. That raises the elbow by L(1 − cos φ): 0.57 mm for 5° and 2.3 mm for 10° with the pivot 0.15 m above (computed here).
  - If the Instron's axial channel held position, the joint itself had to resist that rise, which restrains flexion strongly beyond a few degrees. If the axial channel was in load control, only the hanging pendulum of the humerus and pot (derived 0.013–0.13 N·m/°) held flexion.
  - The paper does not say which **(judgement)**.
- **Series compliance (derived).** Intact whole humeri twist at 1.64 ± 0.55 and 1.79 ± 0.76 N·m/° (`verbruggen2007`, full; 8 pairs, fresh-frozen, PMMA-potted ends, 0.5–6.5 N·m).
  - Scaled to Solitro's shorter free shaft (an assumed 0.07–0.10 m of an assumed 0.20–0.25 m), the shaft gives 4.3–6.1 N·m/°.
  - In series, the joint's own slope would be 2.0–2.4 N·m/° intact and 1.6–1.8 N·m/° with the AOL cut.
  - The distal metaphysis is stiffer than the shaft, the pots and fixture add compliance, and the lengths are assumptions, so this is a lead **(derived)**.
- **Recommendation for the model's rig:**
  - Pin the humerus to a hinge about the medio-lateral axis, 0.15–0.20 m above the elbow, with the humerus and pot weight hanging from it.
  - Hold the forearm's height, pitch and turn about the vertical axis. Leave the forearm free in the horizontal plane and about its own axis.
  - Run with the hinge's height held and free, to bracket the unknown axial mode.
  - Compare the slope against 1.26 N·m/° and against the series-corrected 1.6–1.8 N·m/°.

## 6. The brief's items, per tissue

| Tissue | Anatomy and geometry sources | Mechanics | Matters for muscle-driven motion? | Validation targets | Representation and build steps |
|---|---|---|---|---|---|
| Triceps heads (passive) | atlas paths (CC BY); fibre lengths R14a2 | De Groote passive curve; no measured per-head passive data | yes, near the ends of flexion: 0.8–2.9 N·m from 90° to 139° in the model | `wiegner1986` stiffness and rest angle; `eastman2022` end-range torque; `hayes1977` (to obtain) | line muscles (unchanged); add the relaxed-elbow test of 1.4 |
| Trochlear cartilage beyond the crests | atlas humerus (CC BY), noisy; `yang2024`, `zhao2022`, `misir2021`, `miyamura2019` | as the trochlea (R14m, cartilage rounds) | yes for numerics: a curvature step stalls the static search (P20). Mechanically, only for the notch edges and the radial-head rim | P20's 139° case converging with no second try; the radial-share tests | contact surface: a curvature ramp now; a full-width profile later |
| MCL posterior bundle | `camp2018`, `saengsirinavin2022b`, `ikezu2020` (R16) | 52.2 N/mm, failure 158.9 N (R14l, R16) | as a seat-keeper in flexion and rotation, not as a 90° valgus tie (≤ 0.3 N·m/°) | `shukla2016`, `pollock2009`, `floris1998` (abstracts) | tie (unchanged); log the notch's distraction |
| Annular ligament / PRUJ | R16 | joint secants 25.8 and 57.1 N/mm (derived, R16); nothing for the ligament itself | for forearm rotation: about 1–2 mm of travel | `kim2011` (unloaded); `galik2007` (loaded, a lead) | ring spring (unchanged) |

## 7. Proposed measurement rows

For a new `reference/measurements/i_multi_elbow_r18h.csv` (columns as R16 and R17):

```csv
structure,quantity,value_printed,unit_printed,spread_printed,si_value,si_spread,si_unit,n,population,method,locator,source_id,read_depth,notes
elbow (passive),largest SD of elbow passive moment at five shoulder fixations,0.7; 1.1; 1.0; 0.4; 1.1,N m,,0.7; 1.1; 1.0; 0.4; 1.1,,N m,6,"6 healthy right-handed men, 25-39 y, 64-77 kg","industrial robot, slow (<=0.3 rad/s) elbow motion, EMG-silent, sagittal plane; shoulder at -69/-40/-16/10/35 deg",Table 1,kodek2003,full,end of range not reached; moments in figures only
elbow (passive),mean minimum torque to reach passive end range (flexion and extension),2.7,N m,,2.7,,N m,25,"25 children 7.5 +/- 1.6 y after unilateral distal humerus fracture, both arms","force transducer pad, motion capture",Abstract,eastman2022,abstract,lead; children
elbow (passive),net passive moment at 139 deg from a linear spring about the rest angle,0.22-1.01,N m,,0.22-1.01,,N m,19,as wiegner1986,"k 0.40-1.8 N m/rad x (139-107) deg",section 1.2,derived:r18h,derived,lower bound; computed here
distal humerus,sagittal circle radius: medial trochlear rim; groove; lateral trochlea; capitellum,11.94; 8.32; 9.40; 10.55,mm,diameter SD 2.40; 1.96; 2.07; 2.03,0.01194; 0.00832; 0.00940; 0.01055,,m,80,80 adults Northern China,"CT, Mimics, circles fitted in sagittal planes",Results table,yang2024,full,radii = printed diameters / 2 (computed here)
distal humerus,mean radius: trochlear groove; medial trochlear flange (SSM mean),8.5; 11.4,mm,,0.0085; 0.0114,,m,106,106 nonpathologic elbows (Chinese),CT statistical shape model,Discussion,zhao2022,full,
humerus shaft,torsional stiffness of intact humeri: left; right,1.64; 1.79,N m/deg,SD 0.55; 0.76,,,N m/deg,16,8 pairs of fresh-frozen cadaveric humeri,"PMMA-potted ends, 4 sinusoidal cycles 0.5-6.5 N m at 0.1 Hz",Results,verbruggen2007,full,whole humeri; free length not read
forearm (PRUJ),axial translation of the radius during active rotation: dominant; non-dominant,1.8; 1.8,mm,SD 0.8; 0.9,0.0018; 0.0018,0.0008; 0.0009,m,20,"10 healthy volunteers, 20 forearms","biplane fluoroscopy, intensity-based 2D-3D registration",Results,shiode2024,full,most distal near neutral
radial head (pediatric),axial traction load to annular ligament subluxation: first; second; retest,31; 26; 20,N,,31; 26; 20,,N,2,"2 elbows of one 3-year-old male donor, fresh-frozen","Instron 5944, 10 mm/s, elbow extended",Results,pediatric2024,full,failure displacement 4.6; 4.6; 2.6 mm; pediatric only
MCL posterior bundle (model),lever about a humeral-axis valgus pivot at the radiocapitellar contact at 90 deg: single; fan range,-8.1; -17.9 to 1.4,mm,,,,m,,,"seated model geometry",section 3.1,derived:r18h,derived,computed here; AOL +29.3 mm
```

## 8. Proposed book sections

| Title | Principle taught | Prerequisites already in the book |
|---|---|---|
| Which axis counts | A moment about an axis counts only the force components square to it. A ligament far from the pivot can still have no lever if it runs along the axis | moments, levers |
| Seating, not ties | A congruent notch resists a twist only while compressed; ties that keep it seated matter more than ties with long levers | contact; couples (R17's section) |
| What a rig measures | The test chain (bone, pot, fixture) is in series with the joint; freedoms the rig leaves or holds change the answer | secant and tangent (R16) |
| Smooth to the second derivative | A surface whose curvature jumps gives a contact force that jumps; Newton searches stall on such kinks | contact, Newton's method |

## 9. Proposed labs

| Lab | What the reader does | What it shows | Compute (WASM) |
|---|---|---|---|
| Lever about the humerus | Turns a 2-D/3-D elbow from 0° to 140° and picks a ligament's two ends; reads its lever about a vertical axis through a chosen pivot | Why the AOL has 30 mm at 90° and the PB almost none | closed form, trivial |
| Curvature step | A cam profile continued by a straight line or by a curvature ramp; a follower pressed against it; a Newton solve for balance | The straight join stalls the solve near the join; the ramp does not | 1-D, trivial |
| Series springs in a rig | A joint spring in series with a bone spring; the reader sets the bone's length | The measured slope underestimates the joint's | trivial |

## 10. Proposed Lean statements

What can honestly be proved:

1. **The axial lever.** For a force f along a line through I and an axis through P with unit direction e, the moment about the axis is ((I − P) × f) · e. It is zero when f is parallel to e. It is bounded by |f_⊥| · d, where d is the distance from the axis to the line and f_⊥ the component square to e.
2. **Curvature ramp continuity.** The function r(d) = r₀ + s₀ d + k₀ (d²/2 − d³/(6l)) on [0, l], continued linearly, is C² at d = 0 and at d = l. Its second derivative is continuous and piecewise linear.
3. **Series springs.** 1/k_measured = 1/k_joint + 1/k_series, so k_joint > k_measured whenever k_series is finite.
4. **The cone's jump.** Continuing a C² profile by its tangent line gives a jump of −r''(end) in the second derivative at the join.

What must be tested instead:

- the passive moment's shares between the heads;
- the notch's distraction under valgus in the model's Solitro rig;
- the rig's axial control mode;
- the ring's stiffness under load.

## Sources

| Proposed registry id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `kodek2003` (new) | Kodek T, Munih M (2003). Quantification of shoulder and elbow passive moments in the sagittal plane as a function of adjacent angle fixations. Technology and Health Care 11:89–103. | https://robolab.si/wp-content/uploads/Publication/Pages/before_2010/03_Kodek_THC.pdf (author laboratory copy) | © IOS Press (numbers only) | full |
| `eastman2022` (new) | Eastman J, White H, Evans J, Augsburger S, Wallace J, Riley S, Iwinski H (2022). What is the minimum torque required to obtain passive elbow end range of motion? Gait & Posture (volume and pages not read). | 10.1016/j.gaitpost.2022.02.010; PMID 35190315 | closed | abstract |
| `verbruggen2007` (new) | Verbruggen JPAM, Sternstein W, Blum J, Rommens PM, Stapert JWJL (2007). Compression-locked nailing of the humerus: a mechanical analysis. Acta Orthopaedica 78(1):143–150. | 10.1080/17453670610013556 | © Taylor & Francis (numbers only; served openly by actaorthop.org) | full (Methods, Results) |
| `shiode2024` (new) | Shiode R, Miyamura S, Kazui A, Yamamoto M, Miyake J, et al. (2024). Reproduction of forearm rotation dynamic using intensity-based biplane 2D–3D registration matching method. Scientific Reports 14. | 10.1038/s41598-024-55956-z; PMC10918057 | CC BY 4.0 | full (translation results) |
| `zhao2022` (new) | Zhao W, Guo Y, Xu C, Pei G, Basnet S, Pei Y, Su X (2022). Distal humerus morphological analysis of Chinese individuals: a statistical shape modeling approach. Orthopaedic Surgery 14. | 10.1111/os.13492; PMC9531077 | open access (licence not read) | full (radii passages) |
| `vasileiou2026` (new) | Vasileiou PK, Samolis A, Kalogirou D, Koutserimpas C, et al. (2026). Three-dimensional distal humerus morphometry using an axis-constrained reference framework: sexual dimorphism and articular scaling. Annals of Anatomy 152882. | 10.1016/j.aanat.2026.152882; PMID 42413631 | closed | abstract |
| `minata2008` (new) | Minata T, Safran MR, McGarry MH, Abe M, Lee TQ (2008). Elbow valgus laxity may result in an overestimation of apparent shoulder external rotation during physical examination. Am J Sports Med 36(5):978–982. | 10.1177/0363546507313086; PMID 18272796 | closed | abstract |
| `gordon2006` (proposed in JR4) | Gordon KD, Kedgley AE, Ferreira LM, King GJ, Johnson JA (2006). Effect of simulated muscle activity on distal radioulnar joint loading in vitro. J Orthop Res 24(7):1395–1404. | 10.1002/jor.20138 | closed | abstract |
| `pediatric2024` (new; rename to first author once read) | Biomechanical simulation of radial head subluxation in cadaveric pediatric elbows (2024/2025). | PMC12088284 (also PMC8738879) | CC BY-NC-ND 4.0 | full (abstract-level summary and Results) |
| `galik2007`, `baeyens2006`, `kim2011`, `omori2016` (proposed in R16/R17) | see R16, R17 | see R16, R17 | closed | abstract (re-read today) |
| Existing, read today | `solitro2021` (full: Methods, Figure 1 and legend, references 27 and 39), `yang2024` (full: Table, sagittal radii), `misir2021` (as registered), `miyamura2019` (as registered), `xu2022` (full: material table), `wiegner1986` (abstract), `hayes1977` (not read) | registry | as registry | as stated |
| Existing, cited | `camp2018`, `saengsirinavin2022b`, `ikezu2020`, `shukla2016`, `pollock2009`, `floris1998`, `morrey1983`, `vantrigt2021`, `miguel2017`, `eckstein1993`, `mingo2025`, `biewener2019`, `lacourpaille2013`, `avci-rohrle-2024`, `nelson2016`, `cdc-normal-rom`, `shiba1988`, `bodyparts3d-2009` | registry | as registry | as registry |

Local copies: none kept in the repository. The Solitro XML and figure, the Kodek and Verbruggen PDFs, and the PMC XML of `shiode2024`, `zhao2022`, `yang2024`, `xu2022` and the pediatric study were read in the session scratchpad only. Only numbers were taken from closed and NC-ND texts.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Hayes KC, Hatze H 1977, Eur J Appl Physiol 37:265 | 10.1007/bf00430956 | A full-range passive elastic torque–angle curve of the elbow (3 men): the deciding check for section 1 | a library |
| Wiegner AW, Watts RL 1986, J Neurol Neurosurg Psychiatry 49:1171 | PMC1029052 (scans behind a browser check) | Per-subject stiffness and torque–angle traces | the owner: open the PMC page in a browser |
| Vasileiou PK et al. 2026, Ann Anat | 10.1016/j.aanat.2026.152882 | Capitulotrochlear groove depth and trochlear depths in a flexion-axis frame | a library |
| Galik K et al. 2007, J Hand Surg Am 32:1218 | 10.1016/j.jhsa.2007.06.008 | The tendon loads behind the 2.1 mm travel | a library |
| Smidt K et al. 2020, ORS abstract, and the Solitro laboratory | ORS 2020 Annual Meeting | The rig's axial control mode, pivot height and fixture compliance | the authors (Solitro GF, LSU Health Shreveport) |
| Minata T et al. 2008, Am J Sports Med 36:978 | 10.1177/0363546507313086 | The "validated" 90° protocol and how flexion was held | a library |
| Eastman J et al. 2022, Gait Posture | 10.1016/j.gaitpost.2022.02.010 | Torque–angle data at end range, uninvolved arms | a library |
| Hoshika S et al. 2019, Clin Anat 32:379 (in `/home/jeremy/Downloads/medical kenoma`) | DOI not checked | Read only for the posterior bundle; no quantitative PB line found | – |
