# I51 and I50: why biceps and brachialis are weak as tissue bodies

24 December 2026. Follows T30. **The default model is unchanged.** The change for biceps is built as the variant `biceps-free-tendon`; making it the default changes the simulated arm and so would need the 2 kg curl recorded again, which is the owner's decision.

## Result

- **I51, biceps: cause found, fix built and staged.** The long head's free tendon was a few 8 mm cubes held over its footprint: a clamped beam, too stiff to bend. It ran along the radius to 28 mm from the elbow's axis and hooked out to its insertion at 47 mm. Carried as a line, which bends freely, over the 63.0 mm of free tendon that was measured (`walton2015`), the long head has the lever its line muscle and Murray's specimens have.
- **I50, brachialis: located further, not fixed.** The aponeurosis's constructed reach is supported by a measurement and is not the cause. Its cubes do not make a continuous sheet, and in the tendon the load is carried between the fibres, not along them. A continuous sheet recovers part of the loss.

## I51: the long head alone

Long head alone, activation 0.5916, exact fills, defaults of T30. The solid tendon is held by the anchor over its footprint.

| Elbow | Solid tendon, 8 mm: pull; lever; moment | Tendon as a line, 8 mm | Line muscle's lever | `murray2002`, ten specimens, read off Fig. 5 |
|---|---|---|---|---|
| 12° | 173.5 N; 16.5 mm; 2.87 N·m | 173.2 N; 13.5 mm; 2.35 N·m (*a*) | 15.5 mm | |
| 45° | 174.9 N; 30.7 mm; 5.38 N·m | 167.0 N; 32.8 mm; 5.47 N·m (*a*) | 33.5 mm | |
| 90° | 155.4 N; 35.5 mm; 5.51 N·m | 137.4 N; **48.5 mm**; 6.67 N·m | 48.6 mm | about 41–54 mm |
| 110° | 132.2 N; 28.7 mm; 3.79 N·m | 94.0 N; **47.2 mm**; 4.43 N·m | 47.0 mm | about 37–49 mm |
| 130° | 110.2 N; 15.4 mm; 1.70 N·m | 50.8 N; 37.2 mm; 1.89 N·m (*a*) | 38.8 mm | |

(*a*) From a first cut made by hand, whose line ended 1 mm short of the insertion; at 90° and 110° it gave 47.6 and 46.1 mm.

- **Cube size.** On 6 mm cubes the lever is the same (48.5 and 47.2 mm). The pull is 7 % and 9 % higher (147.5 and 102.1 N), against 11 % for the solid tendon in T30. So the lever has converged and the pull has not (I53).
- **The tendon's length.** Cut at 50 mm in place of 63 the lever is 47.6 and 45.9 mm (first cut), so it does not rest on the exact length.
- **The fall from 90° to 110° is not mended.** The moment at 110° is 0.67 of that at 90° (0.69 before). With its proper lever the muscle shortens more as the elbow bends, and its fibres are shorter than its line's.
- **Not like for like.** Murray's forearms were neutral; the model's is supinated.

## I51: in the arm

The arm held still with the hold activations of the committed curl, 12 settling steps, on the card.

| | Solid tendon | Tendon as a line |
|---|---|---|
| 90°: long head's pull; lever; moment | 113.2 N; 35.1 mm; 3.98 N·m | 106.1 N; 48.5 mm; 5.15 N·m |
| 90°: brachialis's moment | 4.98 N·m | 4.89 N·m |
| 90°: long head presses on brachialis | 18.0 N | 7.4 N |
| 90°: all bodies' moment | 12.25 N·m | 13.30 N·m |
| 110°: long head's pull; lever; moment | 97.3 N; 27.7 mm; 2.69 N·m | 72.5 N; 47.3 mm; 3.43 N·m |
| 110°: brachialis's moment | 3.05 N·m | 2.90 N·m |
| 110°: long head presses on brachialis | 24.8 N | 7.1 N |
| 110°: all bodies' moment | 8.28 N·m | 8.90 N·m |
| All bodies, 110° ÷ 90° | 0.68 | 0.67 |

Biceps gives 29 % more at 90° and 27 % more at 110°, all the bodies together 9 % and 7 % more. The fall from 90° to 110° stays. The line muscles in the same states give 28.3 and 26.1 N·m, so the bodies remain at less than half of their lines, mostly for brachialis (I50). The four holds took 4,744 and 4,012 iterations at 90° and 6,171 and 6,232 at 110° (solid, line).

## How the variant is built

- `tissue-spec.toml` `[[free_tendons]]`, option `biceps_free_tendon`; `cargo run --release -p arm_builder -- --variants` (`KENOMA_VARIANTS=biceps-free-tendon` for this one alone).
- The surface is cut last, square to the line muscle's path, so overlaps, sizes and attachments are those of the whole surface: one loop, a face of 40.3 mm², 69.14 of 70.89 cm³ kept. The peak force stays that of the whole volume. The internal tendon keeps its place.
- The short head is tied to the long head 72 to 87 mm above the insertion, so the line carries both heads. The builder refuses a cut that would reach that tie.
- **Limits.** The line has no thickness and touches nothing. It leaves out the line muscle's wraps between the cut and the insertion. In the atlas pose that is worth 0.10 mm, but at 12° the lever is 2 mm shorter than the line's. With the palm turned down the tendon winds round the radius, which this line would not do, so the variant is for the supinated forearm only.
- With the long head alone, relaxed and bent to 130°, the slack belly fell sideways. Nothing is beside it in that test. It has not been checked in the arm.

## I50: brachialis

- **The aponeurosis's reach.** `nwoko2013` (abstract; 24 unmatched fresh-frozen limbs, sexes and spread not given) raised the superficial head's tendon from its ulnar insertion as a graft, 81 mm long on average. The model's constructed reach is 75 mm. A raised graft is not a measurement of where the sheet ends, but it leaves no room for the reach to be far wrong.
- **Tendon's sideways stiffness is not the cause.** It is assumed (50 kPa, `blemker2005`). Ten times that raises brachialis's moment by 4 % at 90° and 3 % at 110°.
- **What gives way.** When brachialis is activated at 90° its fibres shorten from 0.96 to 0.71 of optimal, where its line's go from 0.922 to 0.915. In its tendon the cubes' fibres keep nearly their length (0.90 to 1.05) while the cubes stretch about twofold in some other direction.
- **The aponeurosis is broken.** Of the rows of cubes it should fill, one is empty, and the part above it is joined to the tendon only through muscle: it moves 33 to 35 mm when the muscle is activated. Several of its cubes hold under 10 % tissue. Measuring its depth from the outermost cube within its angle, not of the whole section, did not close the gap and gave less moment (4.48 against 5.34 N·m); that change was not kept.
- **A continuous sheet helps on 8 mm cubes, but not on 4 mm cubes** (next section). Two variants of tissue round 11 embed the aponeurosis as a membrane:

| Brachialis alone, 0.59 active | 90° | 110° | 110° ÷ 90° | Median fibre length, 90°; 110° |
|---|---|---|---|---|
| Default | 5.34 N·m | 3.54 N·m | 0.66 | 0.71; 0.67 |
| `aponeurosis-membrane` | 5.79 N·m | 4.05 N·m | 0.70 | 0.69; 0.65 |
| `aponeurosis-wide` (width constructed) | 6.44 N·m | 4.94 N·m | 0.77 | 0.69; 0.65 |
| Line muscle | 12.99 N·m | 12.04 N·m | 0.93 | 0.915; 0.804 |

- **What is left.** The fibres still shorten to about 0.69. No default was changed: the wide sheet's width is not measured.

### Brachialis on finer cubes

The same muscle alone, 0.59 active, solved on the GPU:

| Cubes | 90°: pull; moment | 110°: pull; moment | 110° ÷ 90° | With `aponeurosis-membrane`, 90°; 110° |
|---|---|---|---|---|
| 8 mm | 214.7 N; 5.32 N·m | 3.54 N·m (table above) | 0.66 | 5.79; 4.05 N·m (above) |
| 6 mm | 253.6 N; 6.52 N·m | not run | – | not run |
| 5 mm | 262.2 N; 6.78 N·m | 178.8 N; 4.75 N·m | 0.70 | 6.96; 5.21 N·m |
| 4 mm | 300.9 N; 7.75 N·m | 213.3 N; 5.61 N·m | 0.72 | 7.35; 5.49 N·m |
| 3 mm | 301.6 N; 7.57 N·m | not run | – | not run |
| Line muscle | 12.99 N·m | 12.04 N·m | 0.93 | |

- **The 8 mm cubes lose about 30 % of brachialis's moment at 90° and 37 % at 110°.** From 4 to 3 mm the pull changes by 0.2 % and the moment by 2.3 % at 90°. Convergence at 110° was not tested below 4 mm.
- **The continuous sheet's gain was mostly the cubes'.** At 4 mm the membrane gives 5 % less than the default at 90° and 2 % less at 110°.
- **About 40 % of the line's moment at 90° is still missing on fine cubes,** and more than half at 110°. The lever is steady (24.8 to 25.9 mm at 90°), so the loss is in pull. At 4 mm the median fibre is at 0.74 of its optimal length (line 0.915).
- **The tendon shears rather than stretches.** At 4 mm the median cube of the internal tendon is 1.07 times its length along its fibres but 2.19 times in its direction of greatest stretch, which lies 64° from the fibres (median).
- **Bounds on 8 mm cubes, 90°, not proposals:** a tendon shear modulus 100 times the assumed 50 kPa gave 4.93 N·m, a muscle shear modulus 10 times the measured one 4.60 N·m, and a sheet reaching 110 mm 4.84 to 5.27 N·m. None recovers the loss.

**In the whole arm** (variant `biceps-free-tendon`, the other bodies unchanged, 0.6 s of settling):

| Brachialis's cubes | 90°: brachialis; all bodies | 110°: brachialis; all bodies |
|---|---|---|
| 8 mm (12 settling steps of 0.05 s) | 4.89; 13.30 N·m | 2.90; 8.90 N·m |
| 6 mm (60 settling steps of 0.01 s) | 6.23; 14.50 N·m | 3.76; 9.54 N·m |
| Line muscles, all | 28.31 N·m | 26.14 N·m |

- Brachialis gives 27 % more at 90° and 30 % more at 110°. The bodies together stay at about half of their lines at 90° and 0.36 of them at 110°, and still fall by about a third between the two.
- The settling steps differ between the rows, so part of the difference could be theirs; the 8 mm holds were not repeated with the short steps.
- **Finer cubes are harder to solve.** With 0.05 s settling steps the 6 mm arm did not balance at 90° (143 N left after 400 iterations). With 4 mm cubes it did not balance during the move to 90° (0.98 N left after 400), and the 110° run was stopped before it finished. 5 mm was not run in the arm. The successful 6 mm moves took 1.3 times as long at 90° and 1.2 times at 110° as the 8 mm ones; other work was running on the machine.

### Brachialis against living muscle, not its line

The comparisons above take the line muscle as the standard. It is not one: in the unaffected arms of seven people after a stroke, brachialis's fascicles shortened (P < 0.01) and steepened as effort rose at an elbow held at 90° (`li2007-brachialis`, abstract; it gives no lengths). Some of the shortening in the body is therefore real, and how much is not known here.

**The angle of the fibres to the humerus, seen from the side.** The project's measure (`pennation`) averages the size of each cube's angle, so cubes tilted forward and back add up; the new `mean_fibre_angle` (`tests/common/shape.rs`) takes the direction of the mean fibre. The whole arm, 8 mm cubes, variant `biceps-free-tendon`:

| Brachialis | Model | Measured |
|---|---|---|
| Built shape | 15.0° | see below |
| 90°, relaxed | 24.5° | 9.0 ± 2.0°, elbow angles together (`herbert1995`, 8 people) |
| 90°, at the curl's activation (0.59) | 33.1° | 24.7 ± 2.4° at full effort (`herbert1995`) |
| Thickness, relaxed → active | 35.4 → 33.7 mm | thickens (`herbert1995`) |

**What the measurements do and do not say about the relaxed muscle.**

- `herbert1995` reported no effect of elbow angle on the relaxed angle and took the relaxed muscle to be slack. **The claim is withdrawn.** Herbert and colleagues wrote in 2017 that it "was incorrect": the true change "was small and could not be resolved with the methods available at the time", and the relaxed brachialis is not slack over most or all of its range (`thom2017`, read in full). `li2007-brachialis` (abstract) also found that the relaxed angle depends on the elbow's, in both arms. No source read gives the size of the change.
- In 50 people after a stroke, the unaffected brachialis lay at 10.5 ± 2.2° to the front of the humerus, relaxed with the elbow straight, 1 cm above the elbow crease (`kong2022-brachialis`, read in full).
- **The line the angle is taken from matters, and `herbert1995`'s is not recorded here.** Under the middle of the belly the front of the humerus slopes back by 3 to 11° against the axis used above, so against the bone's surface the model's angles would be larger by that much. Against the tendon in the same cube they are 8 to 10° (tissue round 10).

**How much the relaxed fibres shorten.** `thom2017` measured it in 15 people: as the relaxed elbow turns, brachialis's fascicles take 0.65 of the muscle's change of length (middle half of the people 0.49 to 0.90). Brachialis alone, relaxed, solved at 20, 40, 60, 80 and 90° (`tools/research/i60/`), over which its line shortens by 24.1 mm:

| Cubes | Share, every muscle cube (mean stretch × the median built fibre, 105.2 mm) | Share, traced fibres, end to end | Share of the tissue traced | Fibre angle, 20° → 90° |
|---|---|---|---|---|
| 8 mm | 0.57 | 0.71 | 21 % | 13.5 → 20.3° |
| 6 mm | 0.60 | 0.81 | 7 % | 13.7 → 21.9° |

- **The shortening is right:** both estimates lie within the middle half of the people. `thom2017` reports the greatest slope over a moving window, and the shares here are over the whole bend, so the two are close to alike but not the same.
- **The tilt is probably not.** The angle rises by 6.8 to 8.2°. A flat muscle of constant thickness whose 105 mm fibres took the measured share would go from 9.0° to between 10.1 and 11.4° *(our arithmetic)*, a change that fits "small". That is a model's estimate, not a measurement.
- The fascia's sleeve, on by default since tissue round 18, does not hold the angle down; a fascia bonded to the muscles did (tissue round 11), at a cost in force. The case for bonding it was to hold 9° at every elbow angle, and that finding is withdrawn.
- Contraction adds 8.6° in the whole arm (measured about 16° at full effort).
- The angle costs little force: cos 33.1° is 0.84 against 0.91 at the measured angle, about 8 % of the pull. The whole arm's brachialis pulls 202 N at 90° where its line pulls 488 N.
- No recent change alone explains the steep built shape. By the mean size of the mid-belly angle in space, 28.7° today, undoing one at a time gives no smaller angle: 31.9° with the atlas's own sizes, 39.6° without the fleshy origin's reach. Seen from the side, though, the mean direction in the middle plane is 4.6° with the atlas's sizes and 12.0° today, so the resizing to measured volumes may have tilted it.
- Recorded as issue I60.

### Where brachialis's pull goes: three causes ruled out

Brachialis alone, 0.59 active, elbow held. Relaxed, its median fibre lies at 0.96 to 0.97 of its optimal length at 90°, near its line's 0.92; activated, it falls to 0.71 (8 mm cubes) and 0.74 (4 mm).

**1. The origin.** The body is bound to the humerus only from 79 mm above the elbow's axis up, by the fibre-span rule, where Gray has it arise to about 29 mm; about 60 % of its flesh lies below its lowest bound point. Binding it to Gray's limit (variant `sizes-origin`) failed in tissue rounds 9, 10 and 16. Run again on today's defaults, and for the first time with each fibre at its own resting length too (8 mm cubes):

| Origin; resting length of the fibres | Pull, 20° | 90° | 110° |
|---|---|---|---|
| Default; the measured length | 370 N | 215 N | 141 N |
| Default; each fibre's own path | 373 N | 190 N | 119 N |
| To Gray's limit; the measured length | 311 N | 87 N | 28 N |
| To Gray's limit; each fibre's own path | 313 N | 68 N | 15 N |
| Line muscle | 418 N | 484 N | 427 N |

The anatomical origin makes the single body weaker, with either length. The idea that wrong resting lengths were why it failed is **refuted**.

**2. The sheet and 3. the tendon's softness.** Activated, the aponeurosis slides 25 to 38 mm up the arm on 8 mm cubes, and 22 mm on 4 mm, while the tendon below it moves about 4 mm. On 8 mm cubes its larger piece holds only 12 % tissue; on 4 mm the larger piece (28 of 31 cubes) shares no more than an edge with the tendon. The tendon's shear modulus, 50 kPa, is assumed (`blemker2005`); human knee ligament sheared along its fibres reaches 1.72 ± 0.49 MPa at its largest strains (`weiss2002`, abstract; a ligament, so an upper guide only). Both repairs, apart and together:

| Aponeurosis; tendon's shear modulus | 8 mm: 90° | 110° | 4 mm: 90° | 110° |
|---|---|---|---|---|
| Cubes; 50 kPa (default) | 215 N; 5.32 N·m | 140 N; 3.53 | 301 N; 7.75 N·m | 213 N; 5.61 |
| Cubes; 0.5 MPa | 237 N; 5.62 | 163 N; 3.65 | 306 N; 7.57 | 215 N; 5.13 |
| Cubes; 1.72 MPa | 248 N; 5.54 | 173 N; 3.22 | 309 N; 7.25 | 217 N; 4.63 |
| Membrane; 50 kPa | 234 N; 5.79 | 161 N; 4.05 | 288 N; 7.35 | 210 N; 5.49 |
| Membrane; 0.5 MPa | 259 N; 6.13 | 185 N; 4.23 | 287 N; 7.03 | 207 N; 4.92 |
| Membrane; 1.72 MPa | 266 N; 5.96 | 192 N; 3.74 | 289 N; 6.75 | 206 N; 4.40 |

On 4 mm cubes neither repair matters: the pull at 90° stays within 287 to 309 N and the moment falls. **Both are ruled out as the cause.** On 8 mm cubes they make up for part of what the cubes lose. The tendon's assumed modulus is left as it is.

**What does shorten the fibres.** Taking the change of shape from relaxed to active through the belly (4 mm cubes, 10 to 140 mm above the axis), the belly does not shorten along the arm (1.02 times) and grows deeper (1.14) and narrower (0.89). The fibres shorten because the belly **shears**: its front slides up the arm past the layers on the bone, which accounts for more than the whole of the mean fibre's shortening, the other changes lengthening it.

**What is left** *(judgement)*: the muscle's plan. In 82 limbs brachialis has two heads (`mistry2021`): a deep one bonded to the lower humerus, whose fibres fan into an aponeurosis on the coronoid, and a superficial one with long fibres, loose on the bone, ending in a tendon of its own on the ulnar tuberosity. One body with one field of fibres must join the low origin to the front sheet by short steep fibres, which is what fails above. R13a proposed the two heads (its rank 4); they have not been built. Scripts: `tools/research/i50/`.

## Checks

- New test `biceps_without_its_free_tendon_pulls_the_radius_by_a_line` (`arm_builder`).
- Fixed on the way: a variant's tissue left out extensor carpi radialis brevis, which has been part of the default since tissue round 24 (`tests/common/variant.rs`), so a whole-arm run of a tissue variant would have compared nine bodies with ten.
- `measure_how_a_body_turns_the_elbow` writes each state as JSON when `TISSUE_DUMP` names a directory.
