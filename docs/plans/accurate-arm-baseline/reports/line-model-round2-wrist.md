# Line-model round 2, wrist: ulnar deviation strength, the forearm's soft tissue, tendon friction in motion

Lane W, 2026-11-18. Base `feature/accurate-arm-baseline` at `7f60d8cf`. The owner approved the three items on 2026-11-18. Items 3 and 2 were built, one commit each (`46c85f0d`, `09d42707`). Item 1 changed no model value: the evidence does not support a change that would make the check pass, for the reasons in section 1.

Labels as in R18: **derived** is a value no source gives, obtained from sourced values and a stated assumption; **chosen** is a modelling choice; "as quoted" means read in one paper and attributed by it to another.

## Summary

| Item | Result | Default |
|---|---|---|
| 1. Ulnar deviation strength (+3.8 SD) | **Not corrected; reported.** FCU's measured architecture and moment arm do not explain the excess. With FCU at the pooled in-vivo volume, the pooled fibre length and the pooled tendon-excursion moment arm *together*, the peak would fall from 17.9 to 15.4 N·m (+2.7 SD). FCU (at those values) and ECU alone would give 9.4 N·m, on the measured mean. The remaining excess, about 4.6 N·m at neutral, comes from the finger muscles, which the test's strength rule makes fully active. | — |
| 2. Forearm soft tissue split | Built. Each atlas muscle goes to the bone it turns with; a muscle that crosses the radio-ulnar joints is split by a uniform twist. Skin, fat and the rest twist as a sleeve. Radius body 0.474 → 0.325 kg (0.45 → 0.308 of the segment). Body centres 6.1 → 72.6 mm apart. The radius body's moment about the pronation axis is 4.59 → 2.92 kg·cm². The segment's totals are unchanged. | on (replaces the bone-volume split) |
| 3. Tendon friction in the dynamics | Built: `Model::with_sheath_friction`. The model's evaluation is bit for bit unchanged when the option is off. The 2 kg curl is unchanged when it is on. In wrist motions with 2 kg held, friction takes 0.002–0.023 J. Fibre work changes by −0.8 % to +6 %. The controller does not know about friction, so the motion strays 1.4–3× as far. | off |

## 1. Ulnar deviation strength

### Where the moment comes from

The model's moment about the deviation axis, by muscle, at the neutral wrist (elbow 90°, forearm neutral, every muscle with an ulnar moment arm fully active, as `common::strength` does). Computed here with a scratch diagnostic that was not committed.

| Muscle | Peak force (N) | Deviation moment arm (mm) | Moment (N·m) |
|---|---|---|---|
| FCU, humeral + ulnar heads | 259.5 + 202.4 | 18.6 | 3.91 + 3.12 = **7.03** |
| ECU, humeral + ulnar heads | 127.4 + 78.4 | 24.0 / 23.0 | 3.12 + 1.84 = **4.96** |
| FDS (both parts), FDP | 433.5, 348.8 | 4.0, 3.8 | 1.65 + 1.31 = **2.96** |
| ED, EDM | 218.5, 50.1 | 3.9, 16.7 | 0.80 + 0.83 = **1.63** |
| PL | 125.0 | 2.1 | 0.23 |
| Sum (active) | | | **16.8** (measured at neutral 9.1, `delp1996` Table 1) |

The peak is 17.9 N·m at 15° of ulnar deviation, against 9.5 (2.2) N·m (`delp1996`), +3.8 SD. Against every registered isometric study of men, weighted by number, it is +5.5 SD (`napper2023`: La Delfa 5.86 (0.77) pronated and 7.77 (2.02) supinated, n 12; Plewa 7.52 (2.67), n 14).

### FCU: what is measured

| Quantity | Model | Measured | Subjects, method | Source, depth |
|---|---|---|---|---|
| Volume, both heads | 46.4 cm³ (atlas) | 37.1 (13.6) cm³ | 10 young adults (5 M, 5 F), MRI | `holzbaur2007vol`, full |
| | | 31.0 (11.5) mL | 10 subjects, MRI | `smeulders2010` (new), abstract |
| | | 45.8 cm³ | 1 man, 27 y, MRI | `greybe2013` (new), full |
| Share of the two heads | humeral 56 %, ulnar 44 % | humeral 34 %, ulnar 66 % (10.82 and 20.68 g) | 10 formalin-fixed limbs, 5 donors (3 M, 2 F) | `liu2014` (new), full |
| Optimal fibre length | 5.1 cm (`holzbaur2005` after Lieber 1990) | Lieber 1990: 41.5 mm raw, pennation 12.1° (as quoted in `greybe2013`); 5.1 cm renormalised (`holzbaur2005`) | 5 fixed cadavers | `lieber1990`, not read |
| | | humeral 5.39 (0.44), ulnar 4.47 (0.26) cm, sarcomere-normalised; mass-weighted 4.78 cm | 10 limbs | `liu2014`, full |
| | | 63.1 (4.0) mm, normalised | 10 cadavers | `friden2004` (new), abstract |
| | | 4.23 cm (Lim 1999, n 3) | as quoted in `liu2014` | not registered |
| Pennation | 12° | humeral 13.5°, ulnar 16.75° | 10 limbs | `liu2014` |
| Deviation moment arm (tendon excursion) | 18.6 mm at neutral (sweep mean 18.7) | 11.7 (4.2) mm | 10 fresh-frozen, mid-prone | `garland2018`, full |
| | | about 14 mm | 7 fresh-frozen | `horii1993`, read off `garland2018` Fig. 2 (±1 mm) |
| | | about 16.5 mm | 11 specimens | Brand and Hollister 1993 (`brand1993`, new), read off `gonzalez1997` Fig. 3 |
| | | about 23.5 mm | 5 specimens | `loren1996`, read off `gonzalez1997` Fig. 3 |
| Deviation moment arm (MRI, geometric) | — | 19.8 (6.6) mm, supinated | 10 | `garland2018` |

Pooled values, weighted by number (computed here):
- **In-vivo volume:** (37.1 × 10 + 31.0 × 10 + 45.8 × 1)/21 = **34.6 cm³**, or 0.75 of the atlas's.
- **Fibre length:**
  - with every series: (5.1 × 5 + 4.78 × 10 + 6.31 × 10 + 4.23 × 3)/28 = **5.32 cm**;
  - without `friden2004`, which was read only in its abstract (abstract values are leads, not model inputs): (5.1 × 5 + 4.78 × 10 + 4.23 × 3)/18 = **4.78 cm**.
  - The evidence does not say which way to move from 5.1 cm. Shorter fibres would make FCU stronger.
- **Tendon-excursion moment arm:** (11.7 × 10 + 14 × 7 + 16.5 × 11 + 23.5 × 5)/33 = **15.5 mm**. Three of the four values are read off figures. The model's 18.6 mm is +0.7 of `garland2018`'s SD from that pooled mean, and +1.7 SD from `garland2018` alone.
- `garland2018` loaded FCU at its musculotendinous junction, so its excursion includes the pisiform's own motion and the pisohamate and pisometacarpal ligaments. The model inserts FCU on a pisiform fixed to the rigid hand. It has no proximal row to take part of the deviation, and the midcarpal joint takes 60–86 % of deviation (R18d section 4.2). A rigid hand is therefore expected to overstate FCU's deviation moment arm a little **(judgement)**.

### ECU: what is measured

| Quantity | Model | Measured | Source |
|---|---|---|---|
| Volume | 16.6 cm³ | 17.0 (7.4) (`holzbaur2007vol`); 16.4 (7.7) (`smeulders2010`, abstract); 18.9 (`greybe2013`, 1 man) | |
| Optimal fibre length | 4.10 cm (`benoit2025` pooled, register finding `ecu-fibre-length`) | In-vivo ultrasound: men 47 (3) mm at the neutral wrist, 30.2 (2.4) mm with the wrist extended 40° and ulnar-deviated 30° (`adkins2017`, new, full; raw fascicle lengths). `liu2014`: radial part 3.56, ulnar part 4.35 cm. Lieber 1990 as quoted: 50.7 mm, 3.5° | |
| Deviation moment arm | 24.2 mm (sweep mean) | 23.7 (3.3) (`garland2018`); about 17 (`horii1993`, 14 supinated to 17 pronated); about 25 (Brand); about 27.5 (`loren1996`) | |

The model's ECU agrees with every measurement: volume, in-vivo fibre length and moment arm. It is not a cause of the excess.

### What each evidence-based change would do (computed here, by scaling FCU's moment)

| Change to FCU | Peak (N·m), at | SD vs `delp1996` |
|---|---|---|
| None | 17.9, 15° ulnar | +3.8 |
| Fibre length 5.1 → 5.32 cm (force × 0.96) | 17.6, 15° | +3.7 |
| Volume 46.4 → 34.6 cm³ (force × 0.75) | 16.3, 20° | +3.1 |
| Moment arm 18.6 → 15.5 mm (× 0.83) | 16.8, 15° | +3.3 |
| All three together | 15.4, 20° | +2.7 |
| FCU and ECU alone, as built (no finger or palmaris moment) | 12.0, 0° | +1.1 |
| FCU at 34.6 cm³ and 15.5 mm, with ECU, alone | 9.4, 5° | −0.1 |

(Computed here: each muscle's active moment over the deviation range in 5° steps, FCU's scaled; a scratch diagnostic, not committed.)

The test's window for ulnar deviation is +1.5 to +3.0 SD. All three changes together would bring the peak inside it, at +2.7 SD, but not within 1 SD. None of them is justified by the rules of this model:
- **Volume.** The model takes every peak force from the atlas subject's own muscle volume. That is the specification's rule ("Peak forces come from the volumes of the atlas subject's own muscles"), and the one man measured in vivo has 45.8 cm³, the same as the atlas.
  - Against the measured shares, though, the atlas's FCU is large. The atlas's other forearm muscles together are 0.80 of `holzbaur2007vol`'s means, and FCU is 1.25 (computed here). Its share of the forearm group is about +2.5 SD of `holzbaur2007vol`'s volume-fraction spread.
  - Its two heads are drawn in the opposite proportion to `liu2014`'s dissection.
  - Replacing one muscle's atlas volume is a change of rule: **owner decision**.
- **Fibre length.** The measured direction depends on whether an abstract-only value is admitted (above).
- **Moment arm.** The model is within the spread of the four excursion series. A correction would need the proximal row or the pisiform as a separate body (R18d section 8), which is not in this round.

### Why the check cannot pass on the merits by FCU alone

- **The finger muscles add 4.6 N·m** (27 % of the moment at neutral), because `common::strength` fully activates every muscle with an ulnar moment arm, finger flexors and extensors included. The men of `delp1996` pushed with the hand against a handle; whether they also activated FDS, FDP and ED fully is not measured. The test's rule is not changed: changing it would loosen the test.
- **With FCU and ECU alone at their measured values** (FCU 34.6 cm³ and 15.5 mm), the model gives 9.4 N·m, −0.1 SD from `delp1996`; with FCU as built, 12.0 N·m (+1.1 SD). So the measured anatomy of the two ulnar deviators is consistent with the measured strength; the model's excess lies in the *activation* the strength rule assumes, and in the atlas's large FCU.
- **The same rule gives flexion +1.9 SD at its peak and radial deviation +3.6 SD** against every registered study. A shared cause is more likely than a muscle-by-muscle error **(judgement)**.

**For the owner:**
1. Admit an atlas-volume override for FCU (34.6 cm³ pooled in vivo, or 37.1 `holzbaur2007vol`)? The peak moves to +3.1 SD (34.6 cm³), just outside the window.
2. A strength rule for the comparisons that activates the finger muscles only as far as measured co-activation allows. This needs EMG data during maximal wrist efforts; `buchanan1993` (abstract) is a lead.
3. A proximal-row or pisiform body (R18d section 8) to test FCU's moment arm against `garland2018`'s excursion value.

`wrist_strength_compared_with_measurements` still fails on ulnar deviation (+3.8 SD), unchanged.

## 2. The forearm's soft tissue split between radius and ulna

### What was built (`crates/arm_builder/src/forearm_soft.rs`)

The forearm segment is de Leva's (`deleva1996`; 1.053 kg, centre at the pooled 42.9 %). Less both bones (R18f), it is 0.938 kg of soft tissue. That tissue is divided as follows:

1. **Muscle.**
   - Each atlas muscle's surface is filled with 1.5 mm cubes (scanline winding fill). The filled volume is within 1.5 % of the surface's enclosed volume for every muscle.
   - The cubes between the planes through the elbow's and the wrist's joint centres (de Leva's segment ends, square to the line between them) are weighed at 1060 kg/m³. That is fresh muscle's 1.0597 g/cm³ (`ward2005-density`, abstract, after Mendez and Keys); `mirakhorlo2016` used 1.0567.
   - Total: **0.447 kg**.
2. **Which body each muscle goes to.**
   - Both ends on bones that stay with the ulna (humerus, ulna, the girdle): the ulna. Example: anconeus.
   - Both ends on bones that turn with the radius (radius, hand): the radius. Examples: APL, EPB, FPL, the radial head of FDS.
   - **Crossing the radio-ulnar joints** (one end on each): the muscle twists as the forearm turns. It is taken as a uniform twist from the fixed attachment to the turning one. A cube at fraction f of the way turns through f of the radius's angle, so its kinetic energy in pronation is f² of what it would be on the radius. The radius therefore takes f² of the cube's mass (**derived**; no source measures how a forearm muscle twists along its length).
   - The attachments are placed at the centre of the muscle's surface where it lies on the bone (within the 2 mm contact reach). A hand insertion is placed at the wrist's joint centre, beyond which the tendon turns with the hand.
   - This rule handles pronator quadratus too: its twist runs across the forearm, from the ulna to the radius (0.44 to the radius).
3. **Skin, subcutaneous fat and the rest** (tendons outside the atlas surfaces, fascia, vessels, nerves, the interosseous membrane).
   - This tissue is the soft tissue less the muscles in mass, first moment and inertia: **0.491 kg**.
   - At the Brussels cadavers' shares (`marfelljones1984`, read in full; six cadavers, both forearms; skin 8.4 %, adipose 23.6 %), that is skin 0.088 kg, fat 0.249 kg and other tissue 0.154 kg.
   - It sleeves the forearm and is taken to twist from none at the elbow to all at the wrist. The radius takes ξ² of the tissue at fraction ξ of the segment. The tissue's mass per length is taken as linear, so that its centre lies where the subtraction puts it (0.471 of the segment from the elbow). The radius takes 0.305 of it (**derived**).
   - Its inertia about its own centre is shared in proportion. The two parts' centres are placed along the segment so that their sum is exact.
4. **Bodies.** Each body is its bone, plus its muscles' parts, plus its share of the sleeve.
   - The two bodies together equal the segment in mass, first moment and second moment (unit tests `the_two_bodies_together_are_the_segment` and `the_bones_and_the_soft_tissue_together_are_the_segment`).
   - Both inertias are checked positive definite.

The derivation, with every muscle's mass within the segment and its share to the radius, is written to `models/arm/build-report.md` (Skeleton notes, "Segment 1.053 kg: …").

### Results

| Quantity | Before (bone-volume split) | After |
|---|---|---|
| Ulna body mass | 0.579 kg | 0.728 kg |
| Radius body mass | 0.474 kg (0.45) | 0.325 kg (0.308 of the segment) |
| Distance between the bodies' centres | 6.1 mm | 72.6 mm (radius body centre 7.1 cm nearer the wrist) |
| Radius body centre off the pronation axis | 1.87 mm | 8.47 mm |
| Radius body's moment about the pronation axis | 4.59 kg·cm² | 2.92 kg·cm² |
| Segment mass, centre, inertia | de Leva | unchanged (exact) |

Muscles going mostly to the ulna (crossing muscles whose bellies lie near their fixed end): FCU's ulnar head 0.04, FDP 0.07, ECU's ulnar head 0.06. Muscles with more to the radius: brachioradialis 0.21, supinator 0.37, pronator teres 0.32. R18f found that neither the bone-volume split nor any other registered number is the true pronation inertia. This derivation is the first from the anatomy, but it rests on two assumptions that no source measures: the uniform twist and the sleeve's twist.

### Spec and register

- `spec.toml [segments]`: `radius_share_of_forearm` and its note are replaced by:
  - `muscle_density_kg_m3` (1060);
  - `forearm_skin_share` (0.084) and `forearm_fat_share` (0.236), which are reported but do not change the split, since skin and fat follow the same rule as the rest;
  - `forearm_soft_note`.
- `register/arm.toml`: three new parameter entries. The `radius-share-bone-volume` finding is marked as superseded.

### Tests that hold a weight

See "Tests" below: the whole-arm runs' quoted energies and strays moved with the pronation coordinate's inertia.

## 3. Tendon friction in the dynamics

### What was built

- `biomech::sheath_friction::SheathFriction { coefficients, sliding_speed }`.
  - Each muscle's wrap coefficients are taken from the definition by `TendonFriction::in_motion(&arm)`.
  - It is given to `Model::with_sheath_friction(Option<…>)`, which validates it (one list per muscle, μ ≥ 0, ε > 0).
- **In `Model::evaluate`:**
  - For a muscle with a sheathed wrap, the joint forces of its tension are the capstan forces of `MusclePath::unit_tension_forces_sliding`, with the direction of sliding s = u/√(u² + ε²). Here u is the unit's shortening speed (−dL/dt, from its kinematic moment arms) and ε = 1 mm/s.
  - ε is **chosen**: gliding resistance does not depend on speed from 2 to 12 mm/s (`moriya2011`), and at 10 mm/s friction is 99.5 % developed. R18g L2 asked for this regularisation; no source gives ε.
  - The tension the fibres produce is the tension at the muscle's end. Friction lowers the joint forces beyond the sheath while the muscle shortens and raises them while it lengthens.
- **Energy.** `Evaluation::friction_dissipation` = Σ T (r − r_f)·q̇ is the heat in the sheaths. The energy account then closes, gained = fibre work − damping − sheath heat, to 1e-4 in every run below.
- **Off:**
  - `None`, the default, takes the frictionless code path, so the evaluation is unchanged bit for bit.
  - On, with every tendon still, the evaluation is also bit-exact, because s = 0 multiplies the tension by exactly 1.
  - Test `off_the_evaluation_is_unchanged_bit_for_bit`.
- **Not changed:** the controllers (`track`, `track_ahead`) and `Model::energy` reckon without friction, so the plant has friction the controller does not know of. The static option of the first round (`TendonFriction::moment_arms`) is kept.
- **Toggle:** `TENDON_FRICTION=on` or `on:SCALE` (or `off`) in `tests/tendon_friction_motion.rs`. Off by default in the library.

### Measured (`crates/biomech_arm/tests/tendon_friction_motion.rs`; rigid tendons, μ 0.03 synovial and 0.1 paratenon, joint damping 0.2 N·m·s/rad, tr_bdf2 at 1e-8)

| Motion | Stray off → on | Fibre work off → on | Sheath heat | Steps, time off → on |
|---|---|---|---|---|
| The 2 kg curl, elbow 20° → 110° in 1 s, other joints held | 0.0171° → 0.0171° | 8.6865 → 8.6865 J | 0 (< 1e-9 J) | 714 in 3.6 s → 714 in 3.8 s |
| Wrist flexion, 40° extension → 40° flexion in 0.6 s, 2 kg at the grip, elbow tracked at 90° | 0.75° → 2.21° | 1.929 → 1.958 J (+1.5 %) | 0.023 J | 787 in 4.1 s → 773 in 4.4 s |
| Wrist extension, 40° flexion → 40° extension, same | 0.35° → 1.71° | −0.106 → −0.113 J (+6.0 %) | 0.014 J | 778 in 4.2 s → 777 in 5.2 s |
| Wrist deviation, 15° radial → 25° ulnar, same | 0.14° → 0.20° | −0.229 → −0.227 J (−0.8 %) | 0.0016 J | 605 in 3.4 s → 599 in 3.3 s |

- **The curl is unchanged** because no sheathed surface lies before the elbow on any path. With the wrist held, the tension lost in a sheath acts between the forearm and the hand, which move as one.
- **In wrist motions** friction takes 1–2 % of the fibres' work as heat. It also makes the tracking stray 1.4–4.9 times as far, because the controller asks for the frictionless joint forces. A friction-aware controller (adding the capstan factor to the load-sharing moment arms for the predicted sliding direction) is the next step if friction is to be used in motion; it is outside biomech's evaluation and this lane.
- **Cost:** one extra path pass per sheathed muscle per evaluation, about +7 % time in the wrist motions (one run each; the machine was shared).

## Tests

- New: `biomech::sheath_friction` (2 unit tests); `arm_builder::forearm_soft` (5 unit tests); `crates/biomech_arm/tests/tendon_friction_motion.rs` (3 tests). `forearm_mass`'s split test renamed and adapted.
- Workspace, after merging the base at `3dc05ea7`: 1,212 passed and 13 failed. Ten of the failures are the base's. Two were the whole-arm quotes, which are now updated and pass (after merging grasp round 2 (`6c0d1dd7`), the grasped stretching run's stray 0.25° → 0.26°; after tissue round 14 (`24657581`): rigid, middle deltoid's activation 0.74 → 0.73; stretching, stray 0.32° → 0.36°, work 10.81 → 10.80 J, front deltoid 0.61 → 0.60. Against `3dc05ea7` they had been: rigid work 9.91 → 9.90 J; stretching stray 1.69° → 1.66°, work 10.52 → 10.51 J, gained 9.65 → 9.64 J).
- **One new failure, left for the bone lane or the owner:** `bone_strain.rs::the_section_loads_balance_the_skeletons_inverse_dynamics`, 0.0098 N·m unaccounted of 8.0 N·m (its limit is 0.1 %).
  - Bone round 1's post-processor spreads each body's mass along its bone line, leaving out its spread across the bone.
  - With the anatomical split, the radius body's centre lies 8.5 mm off the pronation axis and 72.6 mm from the ulna body's. Before, the two bodies shared nearly one centre.
  - The tolerance was not changed.
- Clippy clean; `arm_builder --check` and `--variants --check` pass; `sources.py check` passes; `./book/build.sh` built; labcheck 100/100.

## New sources (not added to the registry; proposed ids)

| Proposed id | Citation | Depth | Used for |
|---|---|---|---|
| `liu2014` | Liu A.T., Liu B.L., Lu L.X., Chen G., Yu D.Z., Zhu L., Guo R., Dang R.S., Jiang L. (2014). Architectural properties of the neuromuscular compartments in selected forearm skeletal muscles. *J Anat* 225:12–18. doi:10.1111/joa.12193 (PMC4089342; a 2015 erratum exists, not checked) | full (Table 1) | FCU and ECU compartments: mass, normalised fibre length, pennation, PCSA |
| `friden2004` | Fridén J., Lovering R.M., Lieber R.L. (2004). Fiber length variability within the flexor carpi ulnaris and flexor carpi radialis muscles: implications for surgical tendon transfer. *J Hand Surg Am* 29:909–914. doi:10.1016/j.jhsa.2004.04.028 | abstract | FCU normalised fibre length 63.1 (4.0) mm, n 10 (lead) |
| `smeulders2010` | Smeulders M.J., van den Berg S., Oudeman J., Nederveen A.J., Kreulen M., Maas M. (2010). Reliability of in vivo determination of forearm muscle volume using 3.0 T magnetic resonance imaging. *J Magn Reson Imaging* 31:1252–1255. doi:10.1002/jmri.22153 | abstract | FCU 31.0 (11.5), ECU 16.4 (7.7) mL |
| `greybe2013` | Greybe D., Boland M., Mithraratne K. (2013). ISB congress abstract, upper-limb session (media.isbweb.org/images/conferences/isb-congresses/2013/oral/cb-upper-limb.03.pdf) | full | FCU 45.8, ECU 18.9 cm³ in one man; Lieber 1990 raw fibre lengths as quoted |
| `adkins2017` | Adkins A.N., Franks P.W., Murray W.M. (2017). Demonstration of extended field-of-view ultrasound's potential to increase the pool of muscles for which in vivo fascicle length is measured. *J Biomech* 63:179–185. doi:10.1016/j.jbiomech.2017.08.012 (PMC5648603) | full | ECU fascicle length in vivo |
| `eng2007` | Eng C.M. et al. (2007). *J Biomech* 40:3261 (PMC2083633) | full | MRI against dissection for FCU (ICC 0.91, 9.8 % error); no volumes |
| `brand1993` | Brand P.W., Hollister A.M. (1993). *Clinical Mechanics of the Hand*, 2nd ed. Mosby (book) | not read; values read off `gonzalez1997` Fig. 3 and `garland2018` Fig. 2 | moment-arm comparison only |
| `buchanan1993` | Buchanan T.S., Moniz M.J., Dewald J.P., Rymer W.Z. (1993). Estimation of muscle forces about the wrist joint during isometric tasks using an EMG coefficient method. *J Biomech* 26:547–560. doi:10.1016/0021-9290(93)90016-8 | abstract | lead for owner item 2 (co-activation in maximal wrist efforts) |

Read through the round's research helper (one subagent). Values from `liu2014`, `adkins2017` and `greybe2013` were read from full texts by that helper and not re-read here.
