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

Cut a piece of skin out and it shrinks: by about 9 % along the lines of tension and 5 % across them in a classic study. Skin in the body is **pre-stretched**. The model builds its skin stretched by 1.05 along the fibres and 1.08 across them (a judged composite, R14h section 4): its unstressed shape is the built one shortened by those factors.

**What tension does that hold?** With the constants above and skin 1.41 mm thick as built, the tension is about 22.3 N/m along the fibres and 22.2 N/m across them (`tools/research/st3/st3_checks.py` B). The measured leads give 5.6–11.4 N/m ([Flynn et al. 2011](../appendix/sources.md#flynn2011)) and 17.6–19.0 N/m ([Diridollou et al. 2000](../appendix/sources.md#diridollou2000)): **the judged pre-stretch holds more tension than either lead.** The model reports this and does not tune the stretch to it; the leads are abstracts, and the stretch is the quantity a measurement would settle.

**Except over the olecranon.** In a straight arm the skin behind the elbow lies in loose folds. The model builds the skin over the olecranon (within 45° of straight behind, from 15 mm above the elbow's centre to 25 mm below it) without pre-stretch, so that it is free of stress with the arm straight. This rule was fixed before any run, so that the skin's strain over the elbow, measured in six people, is a test and not something the rule was set to match.

**Which way do the fibres run?** The skin's stiff direction on the front of the forearm has been measured, and the studies disagree, partly because the elbow's posture changes it ([Gahagnon et al. 2012](../appendix/sources.md#gahagnon2012)). The model pools the studies made at a posture like its own: 69.7° from the limb's axis in 12 men ([Lakhani et al. 2021](../appendix/sources.md#lakhani2021)), and 35.6° in 7 men and 21.7° in 23 women ([Elouneg et al. 2025](../appendix/sources.md#elouneg2025)). The men's two studies together give 57.1°; the women's 21.7°; **weighting the sexes equally, 39.4°**, the model's direction everywhere on the sleeve. [Kirby et al. 2022](../appendix/sources.md#kirby2022) (near 90° in two of five people, inclined in three) and [Khatyr et al. 2004](../appendix/sources.md#khatyr2004) (5°, an abstract) are checks at their own postures. Which way round the arm the fibres turn is not measured; the model's choice is a judgement.

## 5. Fat as a layer of wedges

The fat under the skin is 2.6 to 5.5 mm thick and thins to nothing over the bony points of the elbow. The model's bodies are built on cubes 8 mm across ([Cutting a body into bricks](../tissue/elements.md)), too coarse for such a layer. So the fat is built as one layer of **wedges** (six-cornered prisms, a triangle at each face) between the skin's triangles outside and an inner face set in by the fat's measured thickness. The law is the bricks' own: a nearly incompressible neo-Hookean solid whose shape-changing energy is sampled at six points and whose volume change is taken once per wedge, so that the layer does not lock ([Tissue keeps its volume](../tissue/volume.md)).

**A worked check.** Squeeze a block of such fat between two smooth plates. A neo-Hookean solid that keeps its volume carries a nominal stress $P = \mu(\lambda - \lambda^{-2})$ at a stretch $\lambda$ along the squeeze. A slab of 64 wedges pressed with $P = 0.1\mu$ settles at the stretch that solves this equation to within 0.2 % of its change, with its top flat (`a_slab_squeezed_on_a_smooth_floor_follows_the_closed_form`).

**How thick.** Away from the elbow the fat and the skin follow the same measured table as the model's volume (Neumann et al. 2018, by side and level). At the elbow no living measurement exists; nine donated arms measured on CT ([R25b](../appendix/sources.md#schimmoeller2020)) give the shape: over the olecranon the fat is 0.03 of each donor's upper-arm mean, over the medial epicondyle 0.48, in the cubital fossa 0.42, and the level's mean dips to 0.29 just below the elbow (sexes weighted equally). Scaled by the model's 5.46 mm, the fat is 0.17 mm over the olecranon, 2.6 mm over the epicondyles and 2.3 mm in the fossa. Because this profile is the model's geometry, comparing the model with it would test nothing; it is a build identity.

## 6. How stiff is fat? Ninety-five people and a probe

No one has measured the arm's fat directly in a stiffness tester. The MULTIS study pressed an ultrasound probe by hand into the upper arm and the forearm of 95 people (47 men, 48 women) and filmed each layer thinning as the force rose ([Neumann et al. 2018](../appendix/sources.md#neumann2018)). The fat's **compliance**, its thinning per unit of the probe's pressure, is measured in every trial, at four sites.

To turn compliance into a stiffness, the probe has to be modelled. A thin layer pressed by a probe wider than itself must flow sideways to thin, so its apparent stiffness is many times its own. R25b built a two-dimensional section through each trial's layers, linear and with the skin as a soft solid, and found **6.68 kPa**.

The model's own section is built from its own parts: the skin membrane with its pre-stretch and fibres, the fat as wedges sliding on the muscle, the muscle as wedges on bone, the probe flat and frictionless, every trial at its measured thicknesses and peak pressure (`crates/biomech/tests/soft_tissue_indentation.rs`). Pressed like that, the section is stiffer than R25b's at the same moduli: **its compliance is 0.44 to 0.60 of R25b's.** Most of the difference is the skin: without it the section is 1.5 to 3.7 times more compliant, and the pre-stretch alone accounts for 12 to 23 %. A stretched membrane over a pressed hollow pushes back with its tension times its slope, which a linear model of a soft solid layer leaves out.

Fitting the moduli again inside the model's own section does not settle. Holding each trial's ratio of the two sections fixed and refitting moves the fat from 6.68 to 3.27 kPa, and refitting again at 3.27 moves it to 19.4: the fat's thinning in that section is set mostly by the skin, so it barely tells the fat's stiffness. The model's default is therefore R25b's section refitted with two changes: **each sex's trials weigh equally** (the model's rule for any average over people), and the skin is as stiff across the limb as the model's own skin law at small stretch (0.16 MPa, where R25b assumed 0.13). That gives **6.33 kPa** for 95 people (48 women, 47 men). Fitted on half the people and checked on the other half, R25b's section predicts every site's mean compliance within its measured spread. The subgroups, kept for fitting the model to a person later: women 5.87 kPa, men 8.76; 18–35 years 5.67, 56 and over 7.92; the young lean men the model's body is built for, 9.65 (only 11 of them).

**And in the model's own section?** At the default, the section built of the model's parts thins less than the measured means everywhere; at the two forearm sites the fat and muscle together lie outside the measured spread (191 against 315 ± 113 mm/MPa in front, 161 against 263 ± 102 behind). That test fails, and stays failing. In a living arm the skin can draw in from round the probe's ends, which a section that is flat along the probe's 45 mm cannot do; a three-dimensional probe would tell whether that is the cause.

## 7. The bursae: frictionless, with a bound

No friction of any bursa has ever been measured. The nearest measurements are synovium sliding on glass, 0.042 ± 0.024 ([Gangi et al. 2024](../appendix/sources.md#gangi2024)), and tendons in their sheaths, 0.02 to 0.06. The model's bursae are frictionless: the triceps tendon and the skin and fat meet the olecranon by contact that may slide and lift but not pass through. A friction coefficient of 0.03 could add at most 0.03 times the normal force on the bone times the olecranon's distance from the elbow's centre to the elbow's moment; the model's measurement of the arm prints that bound in every pose.

## 8. Two layers of fat, not one

Pull the skin of the forearm sideways under a sliding sheet and film it with ultrasound: a point 2 mm deep moves almost as far as the skin (0.8 to 1.1 of it), and a point 4 to 5 mm deep barely moves (0.1 to 0.3) ([Yamada et al. 2024](../appendix/sources.md#yamada2024), five young men). The model's fat, one layer sliding on the fascia through loose tissue that gives way after a fraction of a millimetre, moves as a block: 0.997 and 0.985 of the skin's slide. **The test fails.** The measurement says the slip happens inside the fat, between a layer that moves with the skin and a layer that stays with the fascia. A fat of two layers would follow it, and needs the two layers' thicknesses on the arm, which are not measured (a data request).

## 9. In the arm

The skin and fat are built round the model's elbow as one **layer body**: a body made of nodes, like the fascia's sleeve, whose energy is its skin triangles and fat wedges. It runs from 0.30 of the humerus's length over the elbow to 0.30 of the ulna's below it, 32 nodes round each of 34 rings: 2,112 triangles of skin (698 cm²) over 2,081 wedges of fat (270 cm³), 0.17 to 8.65 mm thick. Its inner face slides on the muscles it lies on, is bonded along the crease in front of the elbow and to the epicondyles, and is kept out of the bones, which over the olecranon is the bursa.

The elbow's **fat pads** and the **cubital fossa's fat** are built the same way, as layers on the humerus and on brachialis, to the depth the model's volume gives them. As layers offset from one face they do not hold their shapes: the pads come out at 1.99 cm³ against 3.23 ± 0.65 measured in nine donated arms, the fossa's fat at 7.97 against 2.9 to 4.1. Both fail their check; built from their own closed surfaces they would not need to be offset.

What the skin does to the arm's girth when the elbow bends (+6.6 ± 3.0 % at mid upper arm in ten young adults), to the skin's own strain over the elbow, and to the elbow's passive stiffness, the model is built to measure but has not yet been run for.

## 10. Why it is staged

The model's rule for a new part ([What the model leaves out](limits.md)) is that it becomes the default only when it meets every measured check it can be compared with and breaks none the model passed before. The skin and fat fail three checks so far: the probe in the model's own section, the slip through the fat, and the pads' and fossa's volumes. They stay staged, switched on by `TISSUE_SOFT=skin` (or `pads`, or `all`) in the measurements.

## Summary

- Skin is a membrane whose fibres stiffen exponentially once drawn taut; under compression it wrinkles, and the model takes the least energy over every hidden wrinkle (tension-field theory).
- Built with the judged pre-stretch, the model's skin holds about 22 N/m, more than the measured leads' 5 to 20.
- The skin's stiff direction, pooled over the studies at the model's posture with the sexes weighted equally, is 39.4° from the limb's axis.
- Fat is built as wedges between the skin and the fascia, 6.33 kPa from 95 people pressed with a probe, the sexes weighted equally.
- In the model's own section the skin carries much of the probe's load, the fat's stiffness cannot be refitted there, and the forearm's compliance comes out too low; the fat moves with the skin where living fat slips inside itself. Both tests fail and the parts stay staged.
