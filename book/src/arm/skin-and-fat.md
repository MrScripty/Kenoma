# Skin, fat and the bursae

**The question.** Under the skin of the arm lies a layer of fat a few millimetres thick, and round the elbow a few pads of fat and two small sacs, the bursae. What do they do when the elbow bends, and how does a simulator hold them?

They matter for three reasons. They are the arm's outside, so any comparison with the shape of a real arm, a tape measure round it or a camera looking at it, needs them. They carry load: skin is stiff in its own plane and is stretched round the arm, so it presses on what lies inside. And they let things slide: skin glides several centimetres over the bent elbow, which it could not do if it were glued to the muscles.

By the end you will be able to work out the tension in a stretched sheet of skin, say why skin that is pushed together wrinkles instead of pushing back, find how stiff fat is from a probe pressed on the arm, and read the model's skin and fat against the measurements that test them.

All of this is **staged**: built, tested and measured, but not yet part of the model's default arm (section 10 says why).

## 1. The layers

From outside in, a cross-section of the upper arm shows:

- **skin**, the epidermis and dermis, 1.0 to 1.95 mm thick; 1.41 mm on average over the upper arm and 1.30 mm over the forearm in 50 men, measured with ultrasound at 24 sites ([Neumann et al. 2018](../appendix/sources.md#neumann2018));
- **subcutaneous fat**, 5.46 mm on average over the upper arm and 2.59 mm over the forearm in the 13 men aged 18 to 35 with a body-mass index of 18.5 to 25 in the same study, the group the model's body is built for;
- the **deep fascia**, the sleeve of the chapter [Sheets that only pull](../interfaces/membranes.md);
- the muscles.

Round the elbow there is more. The **fat pads** fill the three hollows of the humerus that the forearm bones swing into: the olecranon fossa behind, and the coronoid and radial fossae in front. The **cubital fossa**, the hollow in front of the elbow, is filled with fat round the biceps tendon, the brachial artery and the median nerve. A **bursa** is a closed sac lined with a single layer of cells and wetted with fluid, which lets one tissue glide over another; behind the elbow one lies between the skin and the olecranon, and one between the triceps tendon and the bone.

## 2. Skin is a sheet that only pulls

Skin is about a millimetre thick and the arm is several centimetres across, so skin is a **membrane**, as the fascia is: it stores energy only by stretching in its own plane ([Sheets that only pull](../interfaces/membranes.md)). What sets it apart is its law. Skin's collagen fibres are wavy at rest. A little stretch straightens them and costs little (the **toe** of the curve), and further stretch pulls them taut and costs a great deal.

The model writes the energy of each unit of skin's area as

$$ W = t_0\left[\frac{\mu}{2}\left(I_1 - 3\right) + \frac{k_1}{2k_2}\left(e^{k_2 \langle E\rangle^2} - 1\right)\right], \qquad E = \kappa I_1 + (1 - 3\kappa)\,I_4 - 1 $$

In words: a soft matrix of shear modulus $\mu$, plus fibres that store nothing while $E \le 0$ and then stiffen exponentially. $I_1 = \lambda_1^2 + \lambda_2^2 + \lambda_3^2$ measures stretch in every direction, with the thickness stretch $\lambda_3 = 1/(\lambda_1\lambda_2)$ because skin keeps its volume; $I_4$ is the squared stretch along the fibres; $\langle E\rangle$ is $E$ when it is positive and zero otherwise. The **dispersion** $\kappa$ says how spread the fibres' directions are: 0 if they all point one way, 1/3 if they point every way alike. This is the law of [Gasser, Ogden and Holzapfel](../appendix/sources.md#gasser2006), written for a sheet.

**The numbers** (from research round R39a, each labelled):

| Constant | Value | Where it comes from |
|---|---|---|
| $\mu$ | 40 kPa | derived: three times it is the in-plane modulus across the stiff direction, about 130 kPa in two independent leads ([Khatyr et al. 2004](../appendix/sources.md#khatyr2004), 63 people; [Diridollou et al. 2000](../appendix/sources.md#diridollou2000), 10 men) |
| $k_1$ | 30 kPa | derived: $(E_1 - E_2)/4$ for the small-strain ratio 1.93 measured by surface waves ([Kirby et al. 2022](../appendix/sources.md#kirby2022)) |
| $k_2$ | 7.4 | derived: so that the fibres' tangent reaches 76 MPa at a stretch of 1.3, inside the 40–160 MPa of skin tested in the laboratory |
| $\kappa$ | 0.14 | measured on excised back skin of 12 donors ([Ní Annaidh et al. 2012](../appendix/sources.md#niannaidh2012b)) |

**A worked check.** Stretch a strip of skin along its fibres by a factor $\lambda$, holding its width, and let it thin freely. Its stress per unit thickness is $\sigma = \lambda\, dW/d\lambda / t_0$, and its stiffness is the slope $d\sigma/d\lambda$. With $\mu$ 43 kPa (the value R39a's comparison used) the slope at the start is 0.212 MPa along the fibres and 0.172 MPa across: a ratio of 1.23. At a stretch of 1.188 it is 0.470 and 0.155 MPa: 3.0. The model's law reproduces each of R39a's six printed values to the third decimal (`biomech::tissue::skin`'s test `the_strip_tangents_match_r39a_b4`). Skin is only mildly anisotropic at small stretch, and much more so once its fibres are drawn taut.

## 3. Skin wrinkles instead of pushing

Bend your elbow and look at its front: the skin folds. A membrane pushed together in its plane does not shorten; it buckles out of its plane into wrinkles, for almost nothing. A law that let skin push back when shortened would hold the front of the bent elbow open like a stiff rubber sheet.

The model uses the **relaxed energy** of tension-field theory ([Steigmann 1990](../appendix/sources.md#steigmann1990)): the energy of a sheet whose material is allowed to be longer than the surface it spans, in any direction, the extra length hidden in wrinkles. In symbols, with $C$ the surface's stretch tensor,

$$ W_\text{relaxed}(C) = \min_{P \succeq 0} \; W(C + P) $$

In words: of every way of adding hidden length (a positive semi-definite $P$), the material takes the one that stores least. Three cases follow.

- **Taut**: no direction is compressed, so adding length only costs; $P = 0$ and the law is as written.
- **Wrinkled**: one direction would be compressed. The material takes extra length along it until the stress along it is zero; tension remains along the other.
- **Slack**: the sheet is shorter than its natural size in every direction ($C \preceq I$); it stores nothing.

A worked check from the tests: a square of skin stretched by 1.25 along its fibres and squeezed to 0.6 across stores, relaxed, exactly the least energy it could have over every width from 0.6 up; the model's relaxed energy matches that least value to six figures. The stress that remains is never compressive, and the solver gets its slope from how the hidden length changes with the stretch, so that Newton's method keeps its fast convergence.

## 4. Skin in the body is already stretched

Cut a piece of skin out and it shrinks: by about 9 % along the lines of tension and 5 % across them in a classic study ([Ridge and Wright 1966](../appendix/sources.md#ridge1966), as quoted; the full text is requested). Skin in the body is **pre-stretched**. The model builds its skin stretched by 1.08 along the fibres and 1.05 across them: its unstressed shape is the built one shortened by those factors. The sizes are judged (R14h section 4); the direction is not. Skin shrinks more along Langer's lines than across them, and on the forearm Langer's lines follow the skin's stiff direction ([Lakhani et al. 2021](../appendix/sources.md#lakhani2021)), so the larger stretch lies along the fibres. An earlier build had it the other way round (1.05 along, 1.08 across).

**What tension does that hold?** With the constants above and skin 1.41 mm thick as built, the tension is about 28.8 N/m along the fibres and 18.8 N/m across them (`tools/research/r47a/r47a_checks.py` A; the test `the_prestretch_brackets_hold_r47a_tensions`). The measured leads disagree with each other far more than that. [Flynn et al. 2011](../appendix/sources.md#flynn2011) give 5.6–11.4 N/m from one fit of their data, and 28–92 kPa of stress (36–130 N/m over the skin's thickness) from another law ([Flynn et al. 2011b](../appendix/sources.md#flynn2011b)); [Diridollou et al. 2000](../appendix/sources.md#diridollou2000) give 17.6–19.0 N/m. Excised skin's shrinkage implies stretches of 1.05–1.22. Through the model's law the tension leads and the shrinkage cannot both hold. The model therefore keeps a judged middle and runs two brackets beside it: **low**, 1.021 every way (7.7 N/m, Flynn's mean), and **high**, 1.10 along and 1.05 across (35 and 21 N/m, Ridge and Wright's shrinkage). It does not tune the stretch to any test.

**Except over the olecranon.** In a straight arm the skin behind the elbow lies in loose folds. The model builds the skin over the olecranon (within 45° of straight behind, from 15 mm above the elbow's centre to 25 mm below it) without pre-stretch, so that it is free of stress with the arm straight. This rule was fixed before any run, so that the skin's strain over the elbow, measured in six people, is a test and not something the rule was set to match.

**Which way do the fibres run?** The skin's stiff direction on the front of the forearm has been measured, and the studies disagree, partly because the elbow's posture changes it ([Gahagnon et al. 2012](../appendix/sources.md#gahagnon2012)). The model pools the studies made at a posture like its own: 69.7° from the limb's axis in 12 men ([Lakhani et al. 2021](../appendix/sources.md#lakhani2021)), and 35.6° in 7 men and 21.7° in 23 women ([Elouneg et al. 2025](../appendix/sources.md#elouneg2025)). The men's two studies together give 57.1°; the women's 21.7°; **weighting the sexes equally, 39.4°**, the model's direction everywhere on the sleeve. [Kirby et al. 2022](../appendix/sources.md#kirby2022) (near 90° in two of five people, inclined in three) and [Khatyr et al. 2004](../appendix/sources.md#khatyr2004) (5°, an abstract) are checks at their own postures. Which way round the arm the fibres turn is not measured; the model's choice is a judgement.

## 5. Fat as a layer of wedges

The fat under the skin is 2.6 to 5.5 mm thick and thins to nothing over the bony points of the elbow. The model's bodies are built on cubes 8 mm across ([Cutting a body into bricks](../tissue/elements.md)), too coarse for such a layer. So the fat is built as one layer of **wedges** (six-cornered prisms, a triangle at each face) between the skin's triangles outside and an inner face set in by the fat's measured thickness. The law is the bricks' own: a nearly incompressible neo-Hookean solid whose shape-changing energy is sampled at six points and whose volume change is taken once per wedge, so that the layer does not lock ([Tissue keeps its volume](../tissue/volume.md)).

**A worked check.** Squeeze a block of such fat between two smooth plates. A neo-Hookean solid that keeps its volume carries a nominal stress $P = \mu(\lambda - \lambda^{-2})$ at a stretch $\lambda$ along the squeeze. A slab of 64 wedges pressed with $P = 0.1\mu$ settles at the stretch that solves this equation to within 0.2 % of its change, with its top flat (`a_slab_squeezed_on_a_smooth_floor_follows_the_closed_form`).

**How thick.** Away from the elbow the fat and the skin follow the same measured table as the model's volume (Neumann et al. 2018, by side and level). At the elbow no living measurement exists; nine donated arms measured on CT ([R25b](../appendix/sources.md#schimmoeller2020)) give the shape: over the olecranon the fat is 0.03 of each donor's upper-arm mean, over the medial epicondyle 0.48, in the cubital fossa 0.42, and the level's mean dips to 0.29 just below the elbow (sexes weighted equally). Scaled by the model's 5.46 mm, the fat is 0.17 mm over the olecranon, 2.6 mm over the epicondyles and 2.3 mm in the fossa. Because this profile is the model's geometry, comparing the model with it would test nothing; it is a build identity.

## 6. How stiff is fat? Ninety-five people and a probe

No one has measured the arm's fat directly in a stiffness tester. The MULTIS study pressed an ultrasound probe by hand into the upper arm and the forearm of 95 people (47 men, 48 women) and filmed each layer thinning as the force rose ([Neumann et al. 2018](../appendix/sources.md#neumann2018)). The fat's **compliance**, its thinning per unit of the probe's pressure, is measured in every trial, at four sites.

To turn compliance into a stiffness, the probe has to be modelled. A thin layer pressed by a probe wider than itself must flow sideways to thin, so its apparent stiffness is many times its own. R25b built a two-dimensional section through each trial's layers, linear and with the skin as a soft solid, and found **6.68 kPa**.

A section built of the model's own parts (the skin membrane with its pre-stretch and fibres, the fat as wedges, the muscle as wedges on bone, the probe flat and frictionless, every trial at its measured thicknesses and peak pressure) is stiffer than R25b's at the same moduli: **its compliance is 0.44 to 0.60 of R25b's.** Most of the difference is the skin: without it the section is 1.5 to 3.7 times more compliant, and the pre-stretch alone accounts for 12 to 23 %. A stretched membrane over a pressed hollow pushes back with its tension times its slope, which a linear model of a soft solid layer leaves out.

Fitting the moduli again inside the model's own section does not settle. Holding each trial's ratio of the two sections fixed and refitting moves the fat from 6.68 to 3.27 kPa, and refitting again at 3.27 moves it to 19.4: the fat's thinning in that section is set mostly by the skin, so it barely tells the fat's stiffness. The model's default is therefore R25b's section refitted with two changes: **each sex's trials weigh equally** (the model's rule for any average over people), and the skin is as stiff across the limb as the model's own skin law at small stretch (0.16 MPa, where R25b assumed 0.13). That gives **6.33 kPa** for 95 people (48 women, 47 men). Fitted on half the people and checked on the other half, R25b's section predicts every site's mean compliance within its measured spread. The subgroups, kept for fitting the model to a person later: women 5.87 kPa, men 8.76; 18–35 years 5.67, 56 and over 7.92; the young lean men the model's body is built for, 9.65 (only 11 of them).

**And with the probe modelled as it was used?** The model now presses a three-dimensional block of its own skin, two fat layers and muscle with the real probe face, 45 by 8 mm (or 45 by 15 mm on the back of the upper arm), long side along the limb (`crates/biomech_arm/tests/soft_tissue_probe.rs`). As in the trials, the probe first carries the force already on it when the films start (0.6 to 0.8 N), and each layer's thinning is read from there. The block has 35,000 to 103,000 nodes and takes 13 minutes to 2 hours a site.

Two things came out of it.
- **A flat section was not the cause.** The block thins within −10 to +8 % of its own flat section. So the skin drawing in from round the probe's ends does not explain why the model is stiffer than the people.
- **The test fails at every site, and the muscle carries most of the miss.** At the default moduli the fat alone lies within each site's measured spread, but fat and muscle together do not: 348 against 591 ± 208 mm/MPa on the front of the upper arm, 505 against 922 ± 391 behind, 182 against 315 ± 113 on the front of the forearm and 154 against 263 ± 102 behind.

Fitting both moduli again in the model's own law, against every trial with the sexes weighted equally, gives a fat of about 3.8 kPa. But almost any fat from 2.8 to 6.2 kPa fits nearly as well, so the trials barely fix it. None of this was safe enough to adopt. The fat keeps 6.33 kPa. Turning the skin's pre-stretch down to the low bracket lets the fat and muscle together thin 7 to 9 % more, and building the skin unstretched 11 to 14 % more; neither closes the gap.

**But that muscle was not the model's.** The block's muscle in those runs was a stand-in: one soft solid of the same stiffness in every direction, at a value fitted to the trials in another study's simpler model. The simulator's muscle is different in two ways ([Fibres in the ground substance](../tissue/fibres.md)). It is stiffer along its fibres than across them: across, its shear modulus is a fraction `r` of the 5.23 kPa it has along them (0.27 for brachialis, measured in one volunteer by [Gennisson et al. 2010](../appendix/sources.md#gennisson2010); 0.69 for biceps, worked out from the same volunteer's wave speeds; 0.27 for every other muscle, for want of its own measurement). And it softens with time: 5.23 kPa is a shear-wave value at about 300 Hz, and over a press of about a second the muscle gives way to roughly a quarter to a half of that. In the model's law a probe pressed across the limb loads exactly the cross-fibre modulus.

So the block now carries the simulator's own muscle: its bricks, its cross-fibre ratios, its relaxation run through each trial's own timing, its fibres at each muscle's length with the arm straight. The timing is the trials' own. The films show the probe already resting on the arm for 1.7 to 1.9 s before the first analysed frame, and the press to the peak took 1.0 to 1.1 s. Nothing is fitted.

| Site | Fat + muscle, model (mm/MPa) | Measured (mean ± SD, sexes equal) |
|---|---|---|
| Front of the upper arm | 562 | 591 ± 208 |
| Back of the upper arm | 1,079 | 922 ± 391 |
| Front of the forearm | 315 | 315 ± 113 |
| Back of the forearm | 398 | 263 ± 102 |

Three sites now lie within the people's spread, and the fat alone does at all four. The back of the forearm is too compliant, by 1.3 standard deviations (348 to 398 over four meshes: borderline, but outside on three of them). Its muscles' cross-fibre stiffness has never been measured; the model borrows brachialis's ratio.

**The forearm's own ratio, staged.** One forearm muscle has been measured across its fibres: the flexor carpi radialis of 20 adults, 10 men and 10 women, at 3.25 kPa ([Yin et al. 2018](../appendix/sources.md#yin2018swe); read only in abstract, so its posture and scanner are unknown). On the model's along-fibre 5.23 kPa that is a ratio of 0.61, not 0.27. No extensor has been measured across its fibres. The studies that compare the two groups put the extensors at or above the flexors ([Smith et al. 2023](../appendix/sources.md#smith2023mre); [Romano et al. 2021](../appendix/sources.md#romano2021)), so they take the same 0.61 by analogy. The value comes from outside the probe trials, so the back of the forearm stays a test of the model and not a fit. It is staged (`TISSUE_PATH` item `matrix-anisotropic:forearm`):

| Back of the forearm | Ratio 0.27 (default) | Ratio 0.61 (staged) | Measured |
|---|---|---|---|
| Flat block, five meshes (mm/MPa) | 348 to 398 | **310 to 325** | 263 ± 102 |
| The limb's section | 407 | **330** | |

With its own ratio the back of the forearm passes on every mesh. The biceps and brachialis, which the option leaves alone, still match their cross-fibre measurements. The staged ratio was to become the forearm's default only after the arm's curl had been run with it and broken no measured check. **It has been, and it is the default now.** The two-kilogram curl with it meets every check the default curl meets: it ends 0.10° from 110° (peak 110.1°), strays 1.19° from its path after the move starts, presses no contact deeper than 0.70 mm (into bone 0.40 mm), and balances its work to 0.0001 J; the flexors share the load as before (brachialis over the biceps's long head 1.31, brachioradialis over it 0.76). Its label stays: the flexors' value comes from one study read only in abstract, the extensors' by analogy.

Those numbers came from a solver whose tie between sliding layers was later found faulty (below). With the tie fixed and MULTIS's own probe face, the flat block reads 525, 1,003, 294 and 351 mm/MPa at the four sites, and the back of the forearm agrees at both ratios: 338 to 356 at the default and 290 to 299 at the staged, over four meshes. It no longer tells the two ratios apart; the front of the forearm's section does.

The front of the forearm's agreement is not counted. There the trials' "muscle" is 11 mm thick (8 to 17 in most people), while in the model's arm the fascia lies 31 mm from the bones and the membrane between them. The trials' deep boundary there is probably an echo inside the muscle, between the superficial and deep finger flexors, not bone. The block holds a rigid floor at 11 mm, which the arm does not have, and a check that passes because of a fault in the model does not pass.

**Does the limb's shape matter?** A flat block on a flat bone is not an arm. The model also lays the same layers round a section of its own arm, taken from its labelled volume. The bones are held, and in the forearm the membrane between them too. The deep fascia is built stretched to hold the compartments' resting pressure, and the septa tie it to the bone either side. The arm lies on a table on the far side.

At first the two front sections gave no reading at all. Their press runs deep (to 13 mm on the front of the forearm, over 31 mm of soft muscle), the skin slides millimetres across the probe's face, and the press reached its peak only after the superficial fat had passed straight through the deep fat. No tissue does that. Three faults of the solver were behind it.
- **The tie between the two fat layers assumed a small slide.** Each point of the superficial fat was held against a fixed plane through the nearest point of the deep fat, renewed once a step. Over a step the fat slid millimetres over a curved surface, the plane drifted up to a millimetre from it, and points that ended more than a millimetre away were let go. Renewing the planes again and again does not settle either: for a frictionless slide, the surface's curve is the only thing that holds a point in place, and a plane has none.
- **Searched afresh at every step of the solver,** the nearest point keeps the layers together, but the solver crawled. A surface built of triangles bends only at their edges, and the stiffness the solver was given left that bend out. With it (a point on an edge is held in both directions across the edge, a point at a corner in all three), each press reaches its peak in about thirty steps.
- **The tie held one way.** The superficial fat's nodes were held on the deep fat's surface, but nothing kept the deep fat's nodes out of the superficial fat, and its folds passed up between them by up to 1.5 mm, away from the probe's centre line where the earlier check looked. Each pair of sliding layers is now also kept apart the other way, by a contact that acts only once a node is 0.05 mm through, and the check reads the whole section.

**And the probe has no square edges.** MULTIS placed meshes of its two probes in its own models ([MULTIS's probe meshes](../appendix/sources.md#multis-probe-stl)). Across the limb neither face is flat: the narrow probe's lens rises 0.2 mm over its middle 7 mm, then its edges round over at a radius of 3 to 6 mm into flanks at 50 to 65°. The model's probe now has that face, fitted to within 0.1 mm. Its pressure is still the force over the nominal 45 by 8 mm, as the trials were read.

With all of that, every section reaches its peak, the layers never pass more than 0.06 mm into each other, and both front sections are counted:

| Site (the limb's section) | Fat + muscle, model (mm/MPa) | With the forearm's staged ratio | Measured |
|---|---|---|---|
| Front of the upper arm | **301** | 301 | 591 ± 208 |
| Back of the upper arm | 544 | 544 | 922 ± 391 |
| Front of the forearm | **197** | 238 | 315 ± 113 |
| Back of the forearm | 326 | 296 | 263 ± 102 |

- **The front of the upper arm fails, too stiff** (1.4 standard deviations), though the flat block agrees there (525). The section's tensed fascia, its septa and the bone it rests on carry the probe; each is a judgement of the model's, not a measurement.
- **The front of the forearm fails at the default ratio and agrees with the forearm's own** (238). Its fat thins too little under either (15 against 86 ± 66 mm/MPa).
- **The back of the forearm now agrees at both ratios**, on the flat block (351 and 294) and on its section. Part of its earlier miss was the tie's fault, not the borrowed ratio's.

**Why is the front of the upper arm's section so stiff?** Each part the section adds was taken out in turn. Building the fascia without its resting tension changes little (316). Taking out the septa, the sheets that run from the humerus's two borders to the fascia, brings it inside the people's spread (561); taking out the fascia too, 753. With the septa and the fascia, the front compartment is closed round its muscle: bone behind, septa at the sides, fascia in front. Muscle hardly changes its volume, and a two-dimensional section cannot let anything move along the limb, so a closed compartment can thin under the probe only by bulging somewhere else round the same section, against a fascia that barely stretches. In the arm the muscle under a probe 45 mm long can also flow along the limb into the rest of its compartment. The section's stiffness is therefore most likely the section's fault, not the tissue's. That stays a judgement: the same section built in three dimensions (44,520 nodes) had not reached its peak after four hours and was stopped. Nothing in the model was changed for it; the front of the upper arm stays a failure on its section.

**And the probe's side force?** MULTIS's probe was held by hand on a line drawn on the skin, with nothing else holding it ([MULTIS's in vivo specification](../appendix/sources.md#multis-wiki-invivo); [Neumann et al. 2018](../appendix/sources.md#neumann2018)). MULTIS's own models moved their probe along the path it took, without turning it ([Doherty et al. 2022](../appendix/sources.md#doherty2022)). Freed across the limb, the model's frictionless probe slides off the limb, even after it has pressed its own dimple: only the operator's hand kept the real one on its line. So the model's probe stays held on its line, and its side force is a reading to compare. MULTIS gives the force in the probe's own axes without naming them; its probe meshes and the trials' moments show that x runs across the limb. Across the limb the trials pushed sideways with about a tenth of the normal force on the upper arm and a quarter on the forearm. The model's probe pushes a quarter on the forearm, as the people did, and two to three times the people's on the front and back of the upper arm, another sign of the closed section.

**A check of the muscle itself.** The same cross-fibre modulus can be measured directly, by timing a shear wave with the ultrasound probe turned across the fibres. In the trials' posture (lying down, arm straight, palm up) the biceps gives 2.4 to 6.5 kPa (two scanners in 24 people, 18 women and 6 men, pooled, [Vuorenmaa et al. 2022](../appendix/sources.md#vuorenmaa2022); and one volunteer, [Gennisson et al. 2010](../appendix/sources.md#gennisson2010)), and brachialis 1.1 to 3.4 kPa (the one volunteer). The wave's mode measures the modulus across the fibres ([Ngo et al. 2022](../appendix/sources.md#ngo2022)). At the waves' frequency the model's biceps has 3.7 kPa and its brachialis 1.4 kPa, both inside.

## 7. The bursae: frictionless, with a bound

No friction of any bursa has ever been measured. The nearest measurements are synovium sliding on glass, 0.042 ± 0.024 ([Gangi et al. 2024](../appendix/sources.md#gangi2024)), and tendons in their sheaths, 0.02 to 0.06. The model's bursae are frictionless: the triceps tendon and the skin and fat meet the olecranon by contact that may slide and lift but not pass through. A friction coefficient of 0.03 could add at most 0.03 times the normal force on the bone times the olecranon's distance from the elbow's centre to the elbow's moment; the model's measurement of the arm prints that bound in every pose.

**In the dissection view.** The two bursae of the elbow that lie outside the joint are drawn as thin sheets to look at; they take no part in the calculation.

- **The bicipitoradial bursa**, between the biceps tendon and the radius, is drawn 18 by 25 mm, its size when filled until it leaked in eight dissected elbows ([Skaf et al. 1999](../appendix/sources.md#skaf1999), abstract). A healthy, collapsed one covers no more than that.
- **The olecranon bursa** covers the smooth triangle at the back of the olecranon, as Gray describes it. No study read has measured how far it spreads, so its size, 18 by 30 mm, is the bone's.
- **Both are drawn 0.5 mm thick** so that they can be seen. Real ones are too thin to see by ultrasound.

**The back and the armpit** are covered for the view as well, though the simulated arm ends at the shoulder. The fat is as thick as light reflected from the muscle under it showed in 32 men of the arm's own build who do no sport ([Kruschitz et al. 2013](../appendix/sources.md#kruschitz2013)); women's is thicker everywhere.

| Fat (mm, medians) | Men, drawn | Women |
| --- | --- | --- |
| Neck | 3.7 | 5.8 |
| Upper back | 3.6 | 4.9 |
| Lower back | 6.4 | 11.4 |
| Side of the chest | 4.2 | 6.3 |
| Front of the chest | 3.8 | 8.6 |
| Hip | 6.3 | 8.5 |

- **The back's skin is the body's thickest here:** 3.1 mm at its middle against 1.95 on the chest, by ultrasound in 85 men ([Wang et al. 2023](../appendix/sources.md#wang2023skin)) and 1.4 on the arm.
- **Where each place lies on this body is judged.** The study names its places; its figure of them could not be read.
- **The armpit is a space, not a hollow.** Its floor is skin and a sheet of fascia stretched from the lower border of pectoralis major to that of latissimus dorsi (Gray, page 585). Above the floor, fat fills what the muscles and the ribs leave free.

## 8. Two layers of fat, not one

Pull the skin of the forearm sideways under a sliding sheet and film it with ultrasound: the top of the cephalic vein, about 2 mm deep, moves almost as far as the skin (0.8 to 1.1 of it), and its bottom, 4 to 5 mm deep, barely moves (0.1 to 0.3) ([Yamada et al. 2024](../appendix/sources.md#yamada2024), five young men). A fat of one layer, sliding on the fascia through loose tissue that gives way after a fraction of a millimetre, moves as a block: 0.997 and 0.985 of the skin's slide. That fails. The slip happens inside the fat.

Subcutaneous fat has two layers, divided by a thin fibrous sheet, the **membranous layer** (the superficial fascia). The **superficial fat** above it is bound to the skin by short fibrous strands. The **deep fat** below it is loose, and lets the sheet and the deep fascia move apart. So the model splits its fat at the membranous layer. The superficial fat moves with the skin and slides on the deep fat through the same loose-tissue law as before. The deep fat is held to the muscles' fascia.

**How deep is the sheet?** No study measures the two layers' thicknesses on the arm directly. The MULTIS study filmed every indentation with ultrasound, and research rounds R48a and R48b read the films of all 95 people at the four central sites. Where one line shows inside the fat (about half the images on the front of the arm and forearm, a quarter at the back of the forearm), it lies at **0.49 of the fat's depth**, the sexes weighted equally: 0.44 in men and 0.53 in women (two readers agreed on 35 of 40 images). The model takes 0.5 (derived), with 0.3 to 0.7 as its range. Over the vein Yamada measured, the fat above the slip is thinner, about 0.13 of the fat, because the sheet splits round the vein. That value is kept only as a bracket at a vein. At the back of the forearm the films mostly show no sheet, so the probe model treats that site's fat as one layer (judged).

The slip test runs across the range:

| Superficial share | The vein's top (1.95 mm) | 4.5 mm deep |
|---|---|---|
| 0.13 (at a vein) | 0.998 | 0.118 |
| 0.3 | 0.998 | 0.131 |
| **0.5** | **0.998** | **0.133** |
| 0.7 | 0.998 | **0.989** |
| measured | 0.8–1.1 | 0.1–0.3 |

**The test passes from 0.13 to 0.5 and fails at 0.7.** At 0.7 the sheet lies 5.0 mm deep, below the point read at 4.5 mm, so that point moves with the skin. The model's share of 0.5 passes, but its range does not pass whole, so the result is judged and the failure stands. Each alternative design fails the test: one layer (0.985 at 4.5 mm), the deep fat also sliding on the fascia (0.79), or the membranous layer sliding freely (0.00, the deep fat left behind entirely).

## 9. In the arm

The skin and fat are built round the model's elbow as one **layer body**: a body made of nodes, like the fascia's sleeve, whose energy is its skin triangles and fat wedges. It runs from 0.30 of the humerus's length over the elbow to 0.30 of the ulna's below it, 32 nodes round each of 34 rings: 2,112 triangles of skin (617 cm²) over 4,224 wedges of fat in two layers (272 cm³), 0.17 to 8.65 mm thick, since soft-tissue round ST9 untwisted the band at the elbow (698 cm² and 4,162 wedges before; see the last section). The superficial half of the fat moves with the skin and slides on the deep half at the membranous layer (1,024 nodes paired there). The deep fat is held to the muscles it lies on, bound to the epicondyles, and kept out of the bones, which over the olecranon is the bursa.

The elbow's **fat pads** and the **cubital fossa's fat** are built from the model's labelled volume: each label's own voxels, gathered on cubes 2 mm across, each cube two wedges. The pads are bound to the humerus where they touch it and slide on the muscles round them; the fossa's fat is the label's part in front of the plane through the epicondyles, and slides on everything it meets.

**Checked like for like.** In nine donated arms the pads were contoured on CT by a fixed rule: fat under the muscles' envelope, within 10 mm of bone, from 10 mm below to 45 mm above the epicondyles. The same rule can be run on the model's own voxels (`tools/research/st4/m3_on_model.py`).
- The built pads hold 3.42 cm³, against the donors' 3.23 ± 0.65. But half of that, 1.70 cm³, lies more than 10 mm below the epicondyles, where no donor's pad was found. In the rule's levels the pads hold 1.72 cm³: **that fails** (−2.3 SD). The volume's rule for the pads (from 0.92 to 1.12 of the humerus's length) puts them too far down the arm.
- The fossa's fat, read by the same rule, is 5.2 cm³ with the rule's 4 mm envelope (donors 2.9 ± 1.3) and 11.9 cm³ with its 12 mm envelope (4.1 ± 1.5). **That fails too**: the volume fills the front of the elbow with about three times the donors' fat.

Both are faults of the volume's labels, not of the way the bodies are built from them.

**The two fat layers in the arm.** In the probe's block the superficial fat once passed through the deep fat because the tie between them held each point on a fixed plane (section 6). The arm's sleeve was built with that same tie. Read against the true surface, the sleeve's layers already cross at the arm's first balance, when the muscles are pushed out of the bones they overlap as built: the superficial fat slides 6 mm over the deep fat, the planes drift 1.9 mm from it, and the deep fat passes up through the superficial fat by 2.9 mm, by 3.8 mm once the elbow is straightened. The probe block's fix (the nearest point found afresh at every step, and a guard against the other side) holds the superficial fat on the deep fat in the arm too, but with the guard the arm's first balance is not found, and without it the deep fat still passes through. Until the two layers balance without crossing, the skin and fat cannot be part of the arm by default. These readings are soft-tissue round ST8's, on the sleeve before ST9 found it twisted at the elbow; the last section gives what ST9 changed: with the layers settled through the first balance, they stay together to the triangles' own error.

What the skin does to the arm's girth when the elbow bends (+6.6 ± 3.0 % at mid upper arm in ten young adults), to the skin's own strain over the elbow, and to the elbow's passive stiffness, the model is built to measure but has not yet been run for.

## 10. Why it is staged

The model's rule for a new part ([What the model leaves out](limits.md)) is that it becomes the default only when it meets every measured check it can be compared with and breaks none the model passed before. The skin and fat still fail checks. On the flat block the probe agrees at three sites (the fourth stands on a floor the arm does not have). On the limb's sections the front of the upper arm is too stiff; the front of the forearm agrees with the forearm's own ratio, now the default (it was too stiff at brachialis's). The slip through the fat passes at the model's share but fails at the top of its range. In the arm the two fat layers passed through each other from the first balance, and the probe block's guard cannot balance there; since soft-tissue round ST9 the staged pairing `membranous:settled` keeps them together to the triangles' own error, but the raw crossing of corners against triangles is still up to 0.9 mm against the 0.1 mm mark, the curl with the skin has not been run to its end, and none of the skin's own measured checks has been run on the corrected sleeve. The pads lie too far down the arm, and the fossa's fat is about three times the donors'. So they stay staged, switched on by `TISSUE_SOFT=skin` (or `pads`, or `all`) in the measurements.

## Summary

- Skin is a membrane whose fibres stiffen exponentially once drawn taut; under compression it wrinkles, and the model takes the least energy over every hidden wrinkle (tension-field theory).
- The model's skin is built stretched more along its fibres (1.08) than across them (1.05), as excised skin shrinks; it holds 29 and 19 N/m, inside the measured leads' wide 5.6 to 130.
- The skin's stiff direction, pooled over the studies at the model's posture with the sexes weighted equally, is 39.4° from the limb's axis.
- Fat is built in two layers split at the membranous layer, halfway through the fat as the ultrasound of 95 people shows; the superficial layer slides on the deep one, which is why living fat slips inside itself.
- The fat's stiffness, 6.33 kPa, comes from 95 people pressed with a probe; the trials barely fix it. With the simulator's own muscle (stiffer along its fibres than across, softening over the second the press takes) and MULTIS's own probe face, the flat block agrees at every site it can be read at, without any fitting. Laid round the limb's own sections, the front of the upper arm is too stiff, and the front of the forearm agrees only with its muscles' own measured cross-fibre ratio (0.61, from one forearm flexor in 20 people, read in abstract), which became the arm's default once the curl with it met every check.
- In the probe's block the two fat layers slide on each other but never pass through each other: the solver holds the superficial layer on the deep one's surface as it bends, and keeps the deep one from passing up through it. In the arm's sleeve, since soft-tissue round ST9 untwisted it and settled the layers through the first balance (staged, `membranous:settled`), they stay together to the triangles' own error; the corners still cross the triangles by up to 0.9 mm, and the skin is still not a default: its curl has not been run to its end and its own measured checks have not been run.
- The front of the upper arm's section is too stiff because its compartment is closed and a two-dimensional section lets nothing flow along the limb (judged; the three-dimensional section did not finish). The probe is held on its line, as the operator held it; a free probe slides off the limb.

## The sleeve untwisted, and the two fat layers in the arm (2 December 2026)

*Soft-tissue round ST9. Sections 9 and 10 above describe the sleeve before this round; where they differ, this section is the newer.*

**The sleeve was twisted at the elbow.** Each ring of the sleeve measures its angles from the front of the arm. The model took "the front" as the direction from the shoulder to the middle of biceps, squared to each ring's own axis. That direction runs mostly down the arm, so on the forearm's rings, which lean 13° away from the upper arm's, what was left of it pointed backward and to the side: the forearm's rings started about 125° round from the upper arm's. The band of skin and fat joining the two at the elbow was twisted through 125°: its nodes, 8 mm apart along the limb everywhere else, were 48 to 66 mm apart; 24 of its triangles faced into the arm and 64 of its wedges of fat were left out as inside out; and every angle below the elbow (the side whose measured fat thickness a node takes, the patch over the olecranon built without stretch) was read 125° off. The front is now taken square to the humerus first, then to each ring's axis, and the ring at the elbow lies square to the bisector of the two segments' axes (a judgement: each neighbour then closes toward the bend by half the angle). Nothing faces inward now and no wedge is left out; the skin's area is 617 cm² (it was 698 with the twisted band).

**Why a guard between the two fat layers cannot hold in the arm.** The superficial fat slides on the deep fat at the membranous layer. In the model each side of that layer is a surface of flat triangles 7 to 8 mm across, and the solver holds one side's corners on the other side's triangles. The held side's triangles then run as straight chords between those corners. Where the other surface bulges outward, its own corners stand above those chords. A corner on a smooth ring of 32 at the arm's radius stands 0.45 mm out of its neighbours; over the bones' ridges, millimetres. So once the layer slides more than about half a millimetre round the limb, one surface's corners pass the other's triangles by more than 50 μm. That is the guard's limit, chosen for the probe's block, whose triangles were 0.5 mm across. The guard can then only be met by bending both layers, and the solver makes almost no progress: the arm's first balance is not found. Without a guard, 491 of the 505 corners that cross do so by less than their own bulge. That is the triangles' own error, not the fat passing through itself.

**What the model does instead** (staged, `membranous:settled`). The first balance of the arm is not a motion: it removes the overlaps the model was built with. Through it the two fat layers are bonded corner to corner, so they cannot slide or cross. After it, the slide is paired where they lie, so the layer slides from the settled arm. And the solver now holds the deep fat's corners on the superficial fat's triangles, not the other way round. A tied corner cannot pass the triangles it is tied to, and the triangles between tied corners can pass the other surface only where that surface is hollow (concave) and only by the depth of the hollow. Contact mechanics makes the stiffer side the master side; here that is the superficial side, which the skin carries. The arm's sleeve is convex round every ring, so few places are hollow. No guard is used.

The layers then stay together to the triangles' own error. At 12° after the first balance, the deep fat's corners lie within 0.014 mm of the superficial fat, and the superficial fat's corners lie under the deep fat's triangles by up to 0.89 mm, every one at a hollow and within 0.1 mm of that hollow's depth. Read as corners against triangles, the layers still cross by up to 0.9 mm on this mesh. Removing that needs triangles finer than about 2 mm at the membranous layer, or smooth surfaces in place of flat ones.

**Turning the forearm.** With the elbow straight and every other joint held, the forearm was turned from full supination 48° toward pronation and back. With the new pairing the deep fat never passed up through the superficial fat (12 μm at most), and the superficial fat lay under the deep fat's triangles by up to 1.4 mm, at hollows, at most 0.22 mm beyond their depth. With the old held planes the deep fat passed up through the superficial fat by 2.3 mm. The layer slid up to 8.4 mm, more than half of it as soon as it was let slide: past 0.15 mm the loose tissue between the layers resists with no more than 300 Pa, so the skin's own tension moves it freely.

**Not yet a default.** The 2 kg curl with the skin and fat took 3.4 times the iterations of the curl without them, and at about 4 minutes a step the whole curl would take about 21 hours on the shared computer; it was stopped after its first sixteen steps. None of the skin's own measured checks (its girth and strain over the elbow, the passive moment it adds) has yet been run on the corrected sleeve. So the skin and fat stay staged.
