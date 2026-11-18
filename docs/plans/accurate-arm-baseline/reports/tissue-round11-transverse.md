# Tissue round 11: how the elbow flexors change shape across their fibres

Round of 2026-11-17, built from R14b (`r14b-transverse-deformation.md`, section 7) in its order, with R14g's and R14g2's membrane values. Base `190c19fe` (feature/accurate-arm-baseline). Owner's decisions of the same day: the biceps test becomes "thickens at least 4× more than it widens, with its width changing by −20 % to +5 %" (R14b section 1.2); brachialis's 24.7° active pennation may stay out of reach until same-subject data exist.

**Marks.** *(constructed)* a choice made here without a source; *(our arithmetic)* a number computed here; **derived** as R14b defines it. Runs on 8 mm cubes, `measure` profile, 8 threads, load average 2–17 on 24 threads (other agents), so wall times are indicative; iteration counts are not affected.

## Summary

1. **Measured like the experiments** (`tests/transverse_shape.rs`, new). The four bodies Akagi outlined together (both heads of biceps, brachialis, brachioradialis) are built together, kept out of the bones and of each other, lying supine with their own weight toward the back of the arm. Brachialis pennation is read against the humerus in the sagittal plane through its mid-belly (Herbert's ultrasound plane). On the committed model this changes the picture of round 10:
   - **Pennation against the humerus is wrong relaxed, not only active.** In the atlas pose it is 8.5° (herbert1995: 9.0 ± 2.0°), but relaxed at 80–90° it is 17.2–17.4°: the slack body bunches as the elbow bends, where Herbert found no effect of angle. Activation adds only 0.7–2.0° (17.9° at 80°, 19.4° fully active at 90°; measured 24.7 ± 2.4°). Round 10's angle to the tendon (9.5 → 11.1°) hid this: tendon and fibres turn together.
   - **The biceps already passes the owner's test**: relaxed → 0.3 at 80°, thickness +6.4 %, width −0.4 % (with weight; +7.7 % and 0.0 % without). Round 10's widening (+10 %) was read along the world axes at 11.9°; here width is across the humerus.
   - **Brachialis thins** on contraction (−5.0 % at 0.3, 30.6 → 27.9 mm fully active) and widens slightly (+2.0 %): herbert1995 saw it thicken.
   - **The group narrows** (−1 to −17 % at the six sites; akagi2011 −9 to −21 %) **but does not thicken** (−2 to +3 %; measured +34 to +41 %), and its **cross-section falls** by 0–27 % where Akagi's rose 0–9 %.
   - **Tissue weight does almost nothing** to the relaxed outline (thickness within 0.13 cm, width within 0.05 cm of the weightless run): Akagi's "sag" of the relaxed supine muscle is not reproduced by the bodies' own weight, with no skin, fat or fascia to hang from.
2. **The slab is not a slab.** Brachialis's committed aponeurosis is 13 cubes holding 1.0 cm³ of tissue (on 8 mm cubes a cube holds 0.51 cm³): mostly cut cubes at the surface, one or two cubes wide, whose outer corners follow the whole cubes beside them. R14b's 8–16 mm thickness was the band's depth rule, not what it selects. Cut to one layer (`aponeurosis-layer`: 12 cubes, 0.6 cm³, soft across) nothing moves beyond the run-to-run size of the differences: relaxed → 0.3 brachialis thins 7.3 %, pennation 17.2 → 18.4°. **Step 2's first test fails.**
3. **A membrane aponeurosis** (`biomech::tissue::embedded_sheet`, new: 0.5 mm, 200 MPa along, 1 MPa across, embedded in the band's surface triangles, the band's cubes made fibreless ground substance) **also fails**: 34 triangles, 6.7 cm²; brachialis thins 4.7 %, pennation 17.3 → 17.9° (80°) and 20.1° fully active at 90°. Widened to the outer half of each cross-section (`aponeurosis-wide`, 24 cubes, 12.5 cm², constructed), brachialis thins more (−11.1 %). The aponeurosis is not what keeps brachialis from thickening.
4. **The brachial fascia does what the aponeurosis did not** (`fascia`: R14g's fascia-lata analogue, 0.60 mm, C₁ 0.30 MPa, fibres 80 MPa at ±38°, longitudinal and circumferential within 6 cm of the elbow, bonded over each flexor's free surface, 444 cm² in all):
   - relaxed pennation against the humerus **9.3–9.4° at 80–90°** (Herbert 9.0 ± 2.0°, any angle): the passive bunching is gone;
   - fully active at 90°: **17.1°** (24.7 ± 2.4°; three spreads short, within the owner's accepted gap);
   - brachialis **thickens** +6.3 % at 0.3 (27.6 → 28.2 mm fully active at 90° against 25.0 relaxed: +13 %);
   - biceps +13.0 % thickness, +0.5 % width (ratio 24): **passes**;
   - the group: relaxed outline 3.03–3.42 cm thick and 5.87–7.22 cm wide (Akagi 3.00–3.45 and 6.62–7.15); at 0.3 it thickens +10 to +23 % (Akagi +34 to +41 %) and narrows −2 to −25 % (−9 to −21 %); its cross-section still falls (−6 to −34 %).
   - **It costs force**: fully active at 90°, brachialis pulls 228 N (322 committed), biceps long 224 N (274), brachioradialis 112 N (210). A bonded sleeve compressed along the muscle as it shortens resists the shortening; the real fascia slides. See section 5.
5. **The fascia's fibres and matrix do different things** (`fascia-fibres`, the matrix 30 times softer): the fibres alone keep the relaxed pennation at 8.9–10.2° and let brachialis thicken; the matrix makes the group thicken and narrow, and costs most of the force. With the fibres alone the biceps fails the owner's test (ratio 2.6).
6. **Step 4 (a derived cross-fibre reinforcement) was not built.** The anisotropy it is for is met by the biceps test and the group's narrowing once the fascia is on; what still fails (the group thickens half as much as measured, its cross-section falls, the force is lost) is not what a stiffer width would mend, and every in-plane stiffness added so far has cost force. No active cross-fibre stress was added.
7. **The 2 kg curl.** `aponeurosis-membrane` **meets** the claim as the committed model does: peak 110.1°, ends 0.12° off, largest stray 1.91° (committed, tissue round 12's rerun: 1.82°), 5,188 iterations (9.6 a solve; committed 5,357, 10.0), folds 446 (266 near the origins; committed 430, 256). `fascia` **fails**: the elbow peaks at 104.1° and ends 10.9° short with all six flexors at full activation, pulling 41–53 % of their line muscles in the same state; largest stray 12.75°; 5,891 iterations (9.9 a solve); folds 519 (278) to the 104° frame. The bonded fascia stored 12.5 J of the 22.3 J the fibres delivered (membrane: 3.4 of 14.6 J).

Nothing committed changes: with no option on, the committed `tissue.json`, `arm.json` and reports rebuild byte for byte (`arm_builder --check` passes), and the code paths added are empty on the committed definition.

## 1. What was built

- **`biomech::tissue::embedded_sheet`** (new). A sheet of surface triangles whose corners are points embedded in a lattice body's cubes; per unit reference area it stores `t₀ [C₁ (tr C + 1/det C − 3) + Σ ½ wᵢ E_f ⟨λᵢ − 1⟩²]`, the plane-stress incompressible membrane of R14g section 3.1 without toe, coupling or Prony, with up to two tension-only fibre families at stated angles and shares. In-plane shear is resisted by the matrix (no principal-axis assumption, unlike `membrane::SheetLaw`). Energy, exact gradient and Hessian (checked against central differences); the positive stiffness clips the 9 × 9 corner Hessian's negative eigenvalues. Unit tests: rest is stress-free and balanced; uniaxial stretch along the fibres costs `½ (E_f + 6 C₁) ε² t₀`; derivatives.
- **`CoupledTissue::add_sheet` / `sheets`**: a body's sheets join its group's system as energy terms; the diagnostic node forces count them with the solid. Nothing else changes when none is given.
- **Definition** (`tissue_definition.rs`): `InternalTendonDefinition::aponeurosis` (`AponeurosisDefinition`: band depth in cubes, optional half angle, thickness, along and across moduli, `membrane`) and `TissueMuscleDefinition::fascia` (`FasciaDefinition`: triangles, thickness, C₁, fibre modulus, crossed angle, distal reach and shares). Both are skipped when absent, so the committed `tissue.json` is unchanged.
- **Builder** (`arm_builder`): `tissue-spec.toml` gains `[[aponeuroses]]` (options `aponeurosis_layer`, `aponeurosis_membrane`, `aponeurosis_membrane_wide`) and `[[fascia]]` (options `brachial_fascia`, `brachial_fascia_fibres`). The fascia's triangles are those of each named muscle further than 2 mm (the attachments' contact reach) from every other muscle and bone in the shapes as written: biceps long 940 of 1416 triangles (129 cm²), short head 1282 of 1842 (136 cm²), brachialis 884 of 1738 (114 cm²), brachioradialis 3742 of 4874 (166 cm²). Over tendon cubes it is dropped at build time (the body keeps 97, 105, 104 and 137 cm²). Its continuity from one muscle to the next and its sliding are **not built**: it is bonded to each muscle.
- **Body** (`tissue_arm.rs`): the band's depth and half angle from the definition; `aponeurosis_layer` gives the band's cubes the ground substance `E_across t / 3h` (20.8 kPa on 8 mm cubes, against 50 kPa) and keeps the line tendon curve along; `membrane` makes them muscle ground substance without fibres and embeds the sheet in the surface triangles with two or more corners in band cubes, fibres along the field from origin to insertion.
- **Variants** (`models/arm/variants.toml`): `aponeurosis-layer`, `aponeurosis-membrane`, `aponeurosis-wide`, `fascia`, `fascia-fibres`, `aponeurosis-membrane-fascia`, `aponeurosis-wide-fascia`. Register entries for the 12 new numbers (`register/tissue.toml`).
- **Measurement** `tests/transverse_shape.rs` (ignored; 6–10 min): see section 2. `TRANSVERSE_GRAVITY=supine|off|arm`; `TRANSVERSE_PROFILE` prints each body's section area from 30 % to 95 % of the upper arm.
- **The biceps test** in `tissue_muscles.rs`'s pennation measurement now states the owner's rule, and the group measurement prints pass or fail against it.

No `TISSUE_PATH` option was added: these change the model, so they are variants, as tissue round 12's were.

## 2. The measurement (R14b rank 1)

- **Frame.** Humerus axis from the shoulder's to the elbow's centre; forward from the axis to the long head's centroid; lateral toward brachioradialis. Upper arm length from the top of the humeral head to the lateral epicondyle (the humerus's most lateral point in its last fifth): 291.8 mm *(constructed: the atlas's scapula is not among the bones kept, so the acromion is not used; Akagi measured from it, which would move the sites about 1 cm distally)*. Sites 175–225 mm below the head's top.
- **Outline.** The four deformed surfaces cut by the plane square to the axis; thickness from the top of the flexors to the top of the humerus's section, forward; width side to side; cross-section the sum of each body's section area (½ ∮ r·n ds).
- **Pennation.** Brachialis muscle cubes of the middle 40 % of its belly within one cube of the sagittal plane through their centroid: the mean by tissue of the angle between the humerus's axis and each fibre (F a at the cube's centre) projected into that plane; beside it the same over the whole middle belly unprojected, and round 10's angle to the tendon in the same cube.
- **Posture and loading.** Elbow from the atlas pose to 80° (Akagi) relaxed, then all four to 0.3 (30 % MVC) and to 1; relaxed; to 90° (Herbert), relaxed and fully active. Supine weight: the bodies' mass (1060 kg/m³) under 9.81 m/s² toward the back of the arm.

## 3. Results

### 3.1 Brachialis pennation against the humerus (sagittal), and thickness

| Variant | atlas pose | 80° relaxed | 80° at 0.3 | 80° at 1 | 90° relaxed | 90° at 1 | brachialis thickness 90°, relaxed → 1 |
|---|---|---|---|---|---|---|---|
| herbert1995 | 9.0 ± 2.0° | 9.0 ± 2.0° | — | — | 9.0 ± 2.0° | 24.7 ± 2.4° (22–30) | thickens |
| committed (weightless) | 8.5° | 17.2° | 17.5° | 17.8° | 16.8° | 19.3° | 30.8 → 28.4 mm |
| committed | 8.5° | 17.2° | 17.5° | 17.9° | 17.4° | 19.4° | 31.6 → 28.5 mm |
| aponeurosis-layer | 8.8° | 17.2° | 18.4° | 19.0° | 18.0° | 20.4° | 32.3 → 26.3 mm |
| aponeurosis-membrane | 8.8° | 17.3° | 18.3° | 17.9° | 17.3° | 20.1° | 30.5 → 26.6 mm |
| aponeurosis-wide | 8.5° | 17.2° | 17.4° | 17.6° | 17.6° | 18.9° | 30.7 → 26.9 mm |
| fascia | 8.5° | **9.4°** | 14.8° | 16.8° | **9.3°** | 17.1° | **25.0 → 28.2 mm** |
| aponeurosis-membrane-fascia | 8.8° | 10.2° | 14.9° | 16.5° | 9.3° | 17.1° | 25.3 → 28.2 mm |
| aponeurosis-wide-fascia | 8.5° | 9.0° | 14.0° | 15.8° | 8.6° | 16.5° | 24.9 → 29.0 mm |
| fascia-fibres (C₁ 0.01 MPa) | 8.5° | 10.2° | 15.2° | 16.8° | 8.9° | 17.3° | 26.1 → 29.8 mm |

Round 10's angle to the tendon in the same cube, committed: 8.2° atlas, 9.5° relaxed, 11.1° fully active at 90°, as round 10 found. The unprojected mid-belly angle runs 2–6° above the sagittal one throughout.

### 3.2 Biceps long head, relaxed → 0.3 at 80° (owner's test: thickening ≥ 4 × widening, width −20 % to +5 %)

| Variant | thickness | width | ratio | test |
|---|---|---|---|---|
| committed (weightless) | +7.7 % | 0.0 % | — (no widening) | passes |
| committed | +6.4 % | −0.4 % | — | passes |
| aponeurosis-layer | +6.0 % | −0.3 % | — | passes |
| aponeurosis-membrane | +10.1 % | 0.0 % | — | passes |
| aponeurosis-wide | +8.0 % | −0.5 % | — | passes |
| fascia | +13.0 % | +0.5 % | 24 | passes |
| aponeurosis-membrane-fascia | +13.3 % | +1.5 % | 8.7 | passes |
| aponeurosis-wide-fascia | +12.7 % | +1.6 % | 7.9 | passes |
| fascia-fibres | +5.4 % | +2.1 % | 2.6 | **fails** |

Measured (zhong2008, computed in R14b): thickening about 6 × the widening, width about +5 %; OpenArm −10 to +10 %.

### 3.3 The flexor group at Akagi's sites, relaxed → 0.3 at 80°

Changes at 0, 1, 2, 3, 4, 5 cm distal to 60 % of the upper arm; akagi2011 (read by eye ± 0.1 cm; 11 men, supine, 80°).

| | thickness | width | cross-section |
|---|---|---|---|
| akagi2011 | +34, +41, +40, +41, +40, +38 % | −9, −12, −15, −17, −19, −21 % | +7, +9, +9, +7, +4, −1 % |
| committed | +2, −1, −2, −1, +1, +3 % | −13, −17, −16, −1, −2, −2 % | −18, −25, −27, −20, −11, +1 % |
| committed (weightless) | −1, −4, −5, −4, −1, −2 % | −14, −18, −16, −1, −2, −2 % | −17, −24, −26, −19, −11, +1 % |
| aponeurosis-layer | +1, −2, −3, −1, +1, +3 % | −13, −18, −16, +2, −2, −2 % | −19, −26, −26, −19, −12, 0 % |
| aponeurosis-membrane | +2, −1, −2, 0, −1, +2 % | −14, −18, −16, +2, −2, −2 % | −19, −26, −27, −19, −12, −2 % |
| aponeurosis-wide | +3, 0, −1, +1, +1, +3 % | −13, −18, −14, +1, −1, −2 % | −19, −25, −26, −19, −11, −2 % |
| fascia | +15, +11, +10, +13, +18, +23 % | −8, −16, −25, −21, −10, −2 % | −6, −21, −33, −34, −26, −14 % |
| aponeurosis-membrane-fascia | +15, +11, +9, +12, +16, +21 % | −8, −17, −25, −21, −10, −2 % | −6, −22, −34, −34, −27, −15 % |
| aponeurosis-wide-fascia | +14, +10, +9, +11, +15, +19 % | −9, −17, −25, −21, −11, −2 % | −5, −21, −33, −33, −26, −14 % |
| fascia-fibres | +3, +1, +1, +2, +5, +6 % | −7, −13, −15, −2, +1, 0 % | −12, −22, −25, −20, −12, 0 % |

Absolute, relaxed (thickness / width, cm; Akagi 3.00–3.45 / 6.62–7.15): committed 3.56–3.78 / 5.14–6.63; fascia 3.03–3.42 / 5.87–7.22. At 0.3 (Akagi 4.03–4.77 / 5.25–6.37): committed 3.56–3.83 / 4.74–5.80; fascia 3.68–3.91 / 5.29–6.63. The relaxed cross-section is 10–19 cm² against 18.7–20.9 cm²: the atlas's flexors are thinner distally than Akagi's young men, and three of the six sites lie where biceps and brachialis already taper.

**The cross-section that falls: the biceps slides toward its origin.** Each body's section area along the upper arm (committed, `TRANSVERSE_PROFILE`, 80°; long head / short head / brachialis / brachioradialis, cm²), relaxed → 0.3:

| level (share of the upper arm) | 40 % | 45 % | 50 % | 55 % | 60 % | 65 % | 70 % | 75 % |
|---|---|---|---|---|---|---|---|---|
| biceps long | 6.6 → 7.8 | 9.2 → 11.1 | 10.2 → 11.6 | 10.4 → 11.3 | 9.3 → 8.6 | 6.7 → 4.8 | 3.6 → 2.2 | 1.7 → 0.9 |
| biceps short | 6.8 → 9.4 | 9.3 → 13.5 | 9.7 → 12.1 | 8.4 → 6.5 | 5.5 → 2.7 | 3.0 → 1.1 | 1.3 → 0.4 | 0.4 → 0.0 |
| brachialis | 0 | 0.3 → 0.3 | 0.9 → 1.0 | 2.3 → 2.7 | 3.7 → 3.9 | 4.7 → 4.7 | 5.7 → 5.8 | 7.6 → 8.2 |

Both heads of biceps gather toward their origin as they shorten, their peaks rising 15–40 % at 40–50 % of the arm and their sections at Akagi's sites (60–77 %) falling by up to two thirds; brachialis barely changes. In the model the biceps bellies end just above the sites; in Akagi's men the sites lie on the biceps' belly. Two things may cause it: the atlas's biceps bellies end higher than theirs, and the model's sites are about 1 cm higher than Akagi's (head top, not acromion). Akagi's group cross-section rising 0–9 % is a statement about the belly, which the model's sites miss **(judgement)**. The group's thickness and width changes are affected in the same way, which is why the group's changes should be read with the bodies' own.

## 4. Pulls and solver effort (the group alone)

| Variant | fully active at 90°: biceps long, brachialis, brachioradialis | relaxed at 90° | Newton iterations (whole measurement) | wall |
|---|---|---|---|---|
| aponeurosis-layer | 275, 313, 199 N | 6.1, 8.3, 12.4 N | 4,628 | 301 s |
| committed | 274, 322, 210 N | 6.1, 7.7, 12.4 N | 3,941 | 317 s |
| aponeurosis-membrane | 274, 316, 209 N | 6.3, 6.6, 12.4 N | 4,104 | 329 s |
| aponeurosis-wide | 275, 306, 210 N | 6.3, 6.2, 12.4 N | 3,820 | 311 s |
| fascia | 224, 228, 112 N | 0.3, 12.3, 2.9 N | 3,221 | 573 s |
| aponeurosis-membrane-fascia | 220, 229, 112 N | 0.3, 14.0, 3.1 N | 2,983 | 478 s |
| aponeurosis-wide-fascia | 223, 210, 115 N | 0.3, 14.1, 3.0 N | 3,352 | 528 s |
| fascia-fibres | 265, 241, 134 N | 3.2, 5.6, 3.2 N | 3,229 | 599 s |

The short head is tied into the long head and pulls on no bone of its own (0 N in every row). The fascia costs 18–47 % of the active pulls and changes the relaxed ones (the long head 6.1 → 0.3 N, brachialis 7.7 → 12.3 N). Iterations fall with the fascia (it stiffens the soft surface), but each costs more (5,000–8,000 more triangles of sheet).

## 5. Why the fascia costs force (judgement), and what it would need

The sheet is bonded to each muscle over its free surface. As a muscle shortens by 10–20 % its surface shortens with it: the crossed fibres (±38°) go slack, but the matrix (C₁ 0.30 MPa over 0.6 mm, 180 N/m) is compressed along the muscle and pushes back, and the circumferential family near the elbow is stretched as the bellies bunch. In the arm the deep fascia slides over the epimysium on loose tissue (R10a, R13c, R14i), so it resists the bellies' bulging (hoop tension, pressure) without resisting their shortening.

`fascia-fibres` (the matrix 30 times softer, C₁ 0.01 MPa) separates the two parts:

- **The fibres alone hold the relaxed shape**: brachialis pennation 8.9–10.2° relaxed at 80–90° (committed 17°), brachialis thickens (+3.5 % at 0.3; 26.1 → 29.8 mm fully active at 90°).
- **The matrix makes the group thicken and narrow**: with the fibres alone the group thickens only +1 to +6 % and narrows −15 % to 0 %, and the biceps fails the owner's test (+5.4 % against +2.1 %, ratio 2.6).
- **The matrix costs most of the force**: fully active at 90° the biceps pulls 265 N (fascia 224, committed 274), brachialis 241 N (228, 322), brachioradialis 134 N (112, 210). Brachialis and brachioradialis still lose a quarter to a third with the fibres alone.

So what shapes the group is a sheet that is stiff in compression and shear in its own plane, bonded to the muscle; that is also what costs the force. A sliding sleeve would keep the hoop restraint (tension round the group) and lose the bond along the muscle; whether the shape survives that is the test the next build must run.

What would be faithful: the fascia as one sleeve round the group (P10's sleeve-and-core), sliding over the bellies through R13c's interface law, with R14g2's ~8 mmHg resting pressure as its prestress. That is the next build, not done here.

## 6. The 2 kg curl

`tissue_lift.rs`, `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, solver defaults of the base; recordings in the session's scratch directory (not committed). The committed model was not rerun this round: its row is tissue round 12's rerun on the same solver path (P14's and P16's toggles off, which their rounds show bit-exact).

| | committed (round 12 rerun) | aponeurosis-membrane | fascia |
|---|---|---|---|
| claim | met | **met** | **NOT MET** |
| peak; end | 110.1°; 0.09° off | 110.1°; 0.12° off, turning at −0.020 rad/s | 104.1°; 10.94° short, turning at −0.083 rad/s |
| largest stray from the target | 1.82° | 1.91° (0.93° in the lead-in) | 12.75° (1.21° in the lead-in) |
| Newton iterations (a solve) | 5,357 (10.0) | 5,188 (9.6), 384 solves | 5,891 (9.9), 444 solves |
| into bone; between paired muscles | 0.40; 0.39 mm | 0.40; 0.40 mm | 0.39; 0.40 mm |
| deepest overlap of any two surfaces | — | 3.58 mm (biceps long in brachioradialis, not a kept pair) | 1.58 mm |
| folds (I44; all, near the origins) | 430 (256) | 446 (266); brachialis 56 | 519 (278), to the 104° frame |
| fibre work; into passive structures and contacts | — | 14.6 J; 3.4 J | 22.3 J; 12.5 J |
| flexor activations at the end | — | 0.42–0.55 | 1.00 (all six) |
| wall (load 10–17) | — | 873 s | 1,499 s |

With the fascia, brachialis pulls 180 N at the end against its line muscle's 425 N in the same state, the biceps long head 175 against 329 N, brachioradialis 84 against 233 N.

## 7. Owner's decisions

1. **The aponeurosis is not the cause.** Neither a single layer nor a membrane of the measured stiffness, nor a wider one, lets brachialis thicken; R14b's rank 2 can be closed. Keep the committed band (the variants stay as evidence), or adopt `aponeurosis-membrane` for its realism? It meets the curl as the committed model does (stray 1.91° against 1.82°, 3 % fewer iterations, 16 more folds) and changes no shape measure.
2. **The fascia matters most, but bonded it costs 18–47 % of the active pull and the curl fails (104.1°, 10.9° short).** It cannot be adopted as built. Recommended next build: one sleeve round the group that slides over the bellies (section 5), with the fibres' hoop restraint and without the bond along the muscle.
3. **Relaxed brachialis pennation** grows 9° with elbow flexion in the committed model (Herbert: none); the fascia removes it. This is a new failure of the committed model, found by measuring in Herbert's plane.
4. **The group's cross-section falls** on contraction at Akagi's sites in every variant (section 3.3). Akagi's rise of 0–9 % is not reproduced; the thickening is about half of Akagi's with the fascia.
5. **Step 4** (derived cross-fibre reinforcement in the sheet's plane): not built, for the reasons in the summary. Build it only if the sliding sleeve leaves the anisotropy short.

## Sources

No source was added to the registry. Used by id: `herbert1995`, `akagi2011`, `zhong2008`, `shan2019`, `grega2020`, `bonaldi2023`, `pirri2021`, `blemker2005`; proposed ids named in notes (from R14g, R14g2): `szotek2024`, `benetazzo2011`, `macchi2014`.
