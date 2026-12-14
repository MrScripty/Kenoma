# Fibres in three dimensions

**The question.** How do you put the pull of a muscle fibre into a solid?

The solid of the last two chapters is the same in every direction, and it does nothing of its own accord. Muscle is neither. It is full of fibres, it pulls along them and nowhere else, and it pulls harder when it is switched on. The one-dimensional part of this book already says how hard a fibre pulls at each length and activation. What is missing is a way to place that pull inside a piece of tissue that also has a shape.

By the end you will be able to find the stretch of a fibre from the deformation of the tissue around it, turn a fibre force into a stress along a direction, and say when a block of fibres and the one-dimensional muscle give the same answer.

## A direction in the material

At every point of a muscle the fibres run one way. The **fibre direction** is a unit [vector](../math/vectors.md) $\mathbf{a}_0$, drawn in the material in its reference shape, that points along them.

It is an arrow drawn in the material, so the chapter on [deformation](deformation.md) says what becomes of it. The deformation gradient carries it to $F\,\mathbf{a}_0$. The fibre now points along that new arrow, and since $\mathbf{a}_0$ was one unit long, the length of the new arrow is the stretch ratio of the fibre, the **fibre stretch**:

$$ \lambda_f = |F\,\mathbf{a}_0| $$

In words: **the fibre stretch is the length of what the deformation makes of the unit arrow along the fibres.** It is written $\lambda_f$ and has no unit. No new idea is needed. The tissue is deformed, and the fibres, being part of it, are stretched and turned with it.

If the reference shape is chosen so that the fibres are at their optimal length in it, the normalised fibre length $\widetilde l$ of the [chapter on length](../muscle/force-length.md) is this stretch ratio: $\widetilde l = \lambda_f$.

## From a force to a stress

The one-dimensional model gives the force of a whole bundle of fibres held still ([The fibre as a force generator](../muscle/hill-model.md), with the speed factor at 1):

$$ F = F_0\,\big[\,a\,f_l(\widetilde l) + f_p(\widetilde l)\,\big] $$

A solid has no single force. It has a stress at every point. To pass from one to the other, divide by the cross-section of the fibres. The chapter on length wrote the maximum isometric force as $F_0 = \sigma_0 \times \text{PCSA}$, with $\sigma_0$ the specific tension. Dividing the force by that same area leaves

$$ P_f = \sigma_0\,\big[\,a\,f_l(\lambda_f) + f_p(\lambda_f)\,\big] $$

In words: **the stress along the fibres is the specific tension, multiplied by activation times the length factor plus the passive factor.** $P_f$ is a nominal stress, in pascals: force along the fibres for each unit of the fibres' cross-section in the reference shape. Used in this role, $\sigma_0$ is the greatest active stress the tissue can produce.

This way of building a muscle material, a fibre stress taken from the force–length curves and scaled by a greatest stress and by activation, follows [Blemker et al. 2005, equations 5 to 7](../appendix/sources.md#blemker2005). That paper used a greatest stress of 300 kPa, which is 30 N/cm² and lies among the lower values in the table of specific tensions in the chapter on length. The laboratories here use the same 300 kPa, with the force–length curves of this book.

## A fibre energy

The chapter on [stored energy](stored-energy.md) said that a solid is described by its stored energy and that stress is the slope of the energy. To fit into that scheme, the fibre stress needs an energy whose slope it is. That energy is the area under the stress curve:

$$ w(\lambda_f,\ a) = \int_1^{\lambda_f} P_f\ d\lambda $$

In words: the fibre energy density, in joules per cubic metre, is the [sum of small pieces](../math/integrals.md) of fibre stress times change of stretch, from the reference shape to the present stretch, with the activation held at its present value. By the rule that rates and totals undo each other, its slope with respect to $\lambda_f$ is $P_f$ again.

For the passive part this is energy in the plain sense: stretch a relaxed muscle and it stores the work. For the active part it is book-keeping. A fibre that is switched on draws on chemical fuel, which the model does not follow, and the "energy" is only the function whose slope gives the active stress at a fixed activation. The book-keeping earns its place in the chapter on [finding the balanced shape](equilibrium.md), where the whole problem becomes a search for the lowest point of one function.

The stored energy density of muscle tissue is then a sum of three parts:

$$ W = \underbrace{\frac{\mu}{2}\left(J^{-2/3} I_1 - 3\right)}_{\text{ground substance}} \;+\; \underbrace{w(\bar\lambda_f,\ a)}_{\text{fibres}} \;+\; \underbrace{\frac{\kappa}{2}(\ln J)^2}_{\text{volume}} $$

The first and third are the two parts of the [last chapter](volume.md). The fibre part is given the fibre stretch with the change of volume taken out, $\bar\lambda_f = J^{-1/3}\,\lambda_f$, in the same way and for the same reason as the ground substance: change of shape and change of volume are kept in separate terms ([Blemker et al. 2005, equations 1 and 2](../appendix/sources.md#blemker2005)). As long as the tissue keeps its volume, $\bar\lambda_f$ and $\lambda_f$ are the same number.

## A uniform block is the one-dimensional muscle

Take a block whose fibres all run along its length and whose every part is stretched alike. Let its length ratio be $\lambda$. The fibres are as long as the block, so $\lambda_f = \lambda$. If the block keeps its volume, its sides change by $\lambda^{-1/2}$, and the energy of the ground substance is the one found two chapters ago. The stored energy density is

$$ W(\lambda) = \frac{\mu}{2}\left(\lambda^2 + \frac{2}{\lambda} - 3\right) + w(\lambda,\ a) $$

The nominal stress along the block is the slope of this. The slope of the first term was worked out before, and the slope of the second is the fibre stress:

$$ P = \mu\left(\lambda - \frac{1}{\lambda^2}\right) + \sigma_0\,\big[\,a\,f_l(\lambda) + f_p(\lambda)\,\big] $$

Multiply by the reference cross-section $A$ to get the force on the ends, and write $F_0 = \sigma_0 A$:

$$ \text{pull} = F_0\,\big[\,a\,f_l(\lambda) + f_p(\lambda)\,\big] + \mu\,A\left(\lambda - \frac{1}{\lambda^2}\right) $$

In words: **a uniform block of fibres pulls with exactly the force of the one-dimensional muscle, plus the small pull of its ground substance.** The one-dimensional model is what the solid becomes when every fibre is straight, parallel and stretched alike. Everything the solid adds, it adds where those three conditions fail.

## Tendon is the same solid

Tendon needs no new machinery. It is the same three-part energy with a different fibre stress: nothing below the slack length, and above it the tendon curve of the chapter on [tendon](../muscle/tendon.md),

$$ P_f = \frac{F_0}{A_t}\,f_t(\lambda_f - 1) \quad \text{when } \lambda_f > 1, \qquad P_f = 0 \quad \text{otherwise} $$

In words: the stress along the tendon's fibres is the tendon curve, scaled so that at the reference strain the stress is the muscle's maximum isometric force $F_0$ divided by the tendon's cross-section $A_t$. The reference shape is the tendon at its slack length. The published model already cited treats its tendon tissue in the same way, as the muscle's solid with its own fibre stress and stiffer constants ([Blemker et al. 2005, equation 8 and Table 2](../appendix/sources.md#blemker2005)).

This scaled curve is the law of the laboratory below, and it was the tissue arm's tendon law until 13 December 2026. It has one weakness: a tendon's stiffness then follows its muscle's force over its own cross-section, not the material. Since tissue round T27 the arm's tendon cubes take a law measured in human tendon instead, a toe and then a straight line of slope 785.6 MPa, whatever force the muscle has ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles)). The scaled curve stays behind a switch.

One thing changes sharply. Muscle fibres carry at most a few hundred kilopascals. A tendon carries tens of megapascals. The fibre energy is fed the stretch with the change of volume taken out, so any volume the tendon gains under that stress is stretch its fibres do not feel, and on a curve as steep as the tendon's a little lost stretch is a lot of lost force. For the solid to follow the one-dimensional curve, its bulk modulus must be far above the stress it carries. The tendon in the laboratory below is given 20,000 MPa for that purpose. That figure is a setting of the model, chosen to hold the volume, and was not taken from a measurement.

## A worked example

**Muscle.** A block 40 mm long and 20 mm square, with its fibres along its length and at their optimal length in the reference shape. Its cross-section is 4 cm², so with $\sigma_0 = 300$ kPa it is a muscle with $F_0 = 300{,}000\ \text{Pa} \times 4 \times 10^{-4}\ \text{m}^2 = 120$ N. It is half active and held at 0.9 of its reference length, 36 mm.

| Quantity | Calculation | Result |
|---|---|---|
| Length factor at 0.9 | from the curve | 0.937 |
| Passive factor at 0.9 | from the curve | 0.009 |
| Force of the fibres | $120 \times (0.5 \times 0.937 + 0.009)$ | 57.3 N |
| Ground substance | $5\ \text{kPa} \times (0.9 - 1 \div 0.81) \times 4\ \text{cm}^2$ | −0.67 N |
| Pull on the ends | $57.3 - 0.67$ | 56.7 N |
| Width | $20 \div \sqrt{0.9}$ | 21.08 mm |

The ground substance has been squeezed along the block, so it pushes back a little.

**Tendon.** A piece of the tendon of the long head of the biceps, 40 mm long at its slack length. From the chapter on tendon, its muscle has $F_0 = 350$ N and its cross-section is 23 mm², so at the reference strain of 4.9 % the stress along its fibres is $350 \div 23 = 15.2$ MPa. Stretch the piece by 2.5 %, to 41 mm.

| Quantity | Calculation | Result |
|---|---|---|
| Tendon curve at 2.5 % | from the curve | 0.299 |
| Force of the fibres | $0.299 \times 350$ | 104.6 N |
| Ground substance | $50\ \text{kPa} \times (1.025 - 1 \div 1.025^2) \times 23\ \text{mm}^2$ | 0.08 N |
| Stress | $104.6\ \text{N} \div 23\ \text{mm}^2$ | 4.5 MPa |

## Try it: a block of fibres

The block is held between two plates at the length you set, and the pale lines show its fibres. Every cross-section is held at an even spacing along the block, so the stretch is the same all along it; the last section of this chapter says why.

<kenoma-lab name="fibre-block"></kenoma-lab>

1. **Check the worked example.** At an activation of 0.5 and a length of 0.9 the one-dimensional model gives 57.35 N, the ground substance −0.669 N, and their sum 56.68 N. The block pulls on its plates with 56.66 N. It is 5.4 % wider than in its reference shape.
2. **Predict, then check.** Set the activation to 1 and the length to 1. What is the pull? The curves give $120 \times (1 + 0.018) = 122.2$ N and the ground substance, unstretched, gives nothing. The block reads 122.1 N.
3. **Stretch a relaxed muscle.** Set the activation to 0 and the length to 1.4. The passive factor there is 0.264, so the fibres resist with $0.264 \times 120 = 31.6$ N, and the ground substance adds 1.8 N. The block reads 33.4 N.
4. **Read the plot.** Set the activation back to 0.5. The block's pull, found at seventeen lengths, lies on the curve of the one-dimensional model at every one of them.
5. **Turn the fibres across the block.** Set the length to 1 and choose fibres across the block. The one-dimensional model, which knows a length and no direction, still reports a pull of 62.2 N. The block does something else. Its fibres shorten across it, to 0.564 of their optimal length, the tissue they squeeze has to go somewhere, and the plates are pushed apart with 4.3 N. A muscle pulls along its fibres and nowhere else.
6. **Relax it in that position.** Set the activation to 0 with the fibres still across. The fibres are still shorter than optimal, at 0.89, and the plates still feel a push of half a newton. The passive curve of this book gives 1.8 % of the greatest stress at the optimal length, so the reference shape is not quite a shape of rest, and relaxed fibres with nothing to hold them shorten a little.

## Try it: a piece of tendon

<kenoma-lab name="tendon-block"></kenoma-lab>

1. **Check the worked example.** At 2.5 % beyond its slack length the one-dimensional tendon curve gives 104.6 N and the piece of tendon pulls with 104.5 N, a stress of 4.5 MPa.
2. **Predict, then check.** At 4.9 % the tendon should carry its muscle's maximum isometric force, 350 N. The solid reads 348.7 N. It is 0.4 % short because its volume has grown by 0.03 %, and its fibres feel that much less stretch.
3. **Go slack.** Set the stretch to −2 %. The fibres carry nothing. Only the ground substance resists, and it pushes back with 0.07 N.
4. **Compare the two solids.** Across the range of its laboratory the muscle block's width ran from 0.85 to 1.29 of its reference width. The tendon's stays within 3 % of its own: a tendon works at strains of a few percent, where there is little shape to change.

## Check against measurement

**Across the fibres, in the arm** (soft-tissue round ST5). The relaxed muscle's stiffness across its fibres can be measured directly, by timing a shear wave with the ultrasound probe turned across the fibres (**shear-wave elastography across the fibres**). The model's cross-fibre shear modulus, the ground substance's shear modulus times each muscle's cross-fibre ratio, is compared with such readings in the arm's posture: the biceps 3.7 kPa against 2.4 to 6.5 kPa measured, brachialis 1.4 against 1.1 to 3.4 kPa, both inside (`biomech_arm` test `the_models_cross_fibre_shear_lies_in_the_measured_swe_range`; [Skin, fat and the bursae](../arm/skin-and-fat.md)).

The model that this construction follows was compared with living muscle. Its authors built the long head of the biceps from about 20,000 small elements with fibre directions taken from ultrasound, lengthened it by 4 cm at 15 % activation, and compared the changes in length along the muscle with those measured by magnetic resonance imaging in 12 people bending their elbows against a light load. The model's values lay within one standard deviation of the measured ones. Along the centre line of the muscle tissue they ranged from 5 % to 35 % ([Blemker et al. 2005, sections 2.2, 2.3 and 3](../appendix/sources.md#blemker2005)).

Two things follow. A solid with a fibre stress of this kind can reproduce what is seen inside a working muscle. And the result is far from uniform: in the model that matched the measurements, one part of the muscle tissue changed its length by 5 % and another by 35 %. A uniform block cannot show that, and neither can the one-dimensional model, which has one fibre length for the whole muscle. The comparison was made by that paper's authors with their own force curves and constants. The blocks in these laboratories have been checked against the one-dimensional curves and against nothing measured.

## What this model leaves out

- **An even stretch that holds itself.** Beyond the optimal length an active fibre grows weaker as it lengthens. In a block held only at its ends, a part that lengthened a little would weaken, lengthen more and leave the rest to shorten, so an even stretch would not last. The laboratory holds every cross-section in place to keep the comparison with the one-dimensional model exact at every length. A real muscle has no such supports. [Stage 5: a muscle in three dimensions](muscle-3d.md) looks at a whole muscle.
- **Speed.** The fibre stress here is for tissue held still. [Fibres that feel their own speed](fibre-speed.md) brings back the speed factor.
- **Fibres that change direction from place to place.** One direction served the whole block. [A muscle from its surface](bodies-from-surfaces.md) gives each part of a real muscle its own.
- **Separate resistance to shear along and across the fibres.** The ground substance here has one shear modulus for every direction. The model this chapter follows has two, one for sliding along the fibres and one across them, and so has the simulator's arm. Its ground substance shears across the fibres with 0.27 of the modulus along them in brachialis, as shear waves measured in one volunteer's relaxed muscle give, 1.58 against 5.86 kPa ([Gennisson et al. 2010, Table 1](../appendix/sources.md#gennisson2010)), so 5.23 and 1.41 kPa at the waves' frequency of about 300 Hz. Both heads of biceps take 0.69, worked out from the same volunteer's wave speeds in that muscle (5.23 and 3.62 kPa), and every other muscle brachialis's 0.27, for want of its own measurement. The forearm's muscles take 0.61 instead (the default since soft-tissue round ST8, after the two-kilogram curl with it met every check; `TISSUE_PATH` item `matrix-anisotropic` gives them brachialis's 0.27 again): the one forearm muscle measured across its fibres, the flexor carpi radialis of 20 adults (10 men and 10 women), reads 3.25 kPa there ([Yin et al. 2018](../appendix/sources.md#yin2018swe), read only in abstract), and the extensors, never measured across their fibres, take the same by analogy, since every study that compares them puts them at or above the flexors ([Smith et al. 2023](../appendix/sources.md#smith2023mre); [Romano et al. 2021](../appendix/sources.md#romano2021)). The value rests on one study read only in abstract, so it stays on the model's list of gaps.
- **Fibres much shorter than half their optimal length.** The fibre energy is found by adding up the stress numerically, and for fibres that short it no longer matches the stress closely enough to balance the tissue finely. The laboratories keep away from that range.

## Summary

- A fibre direction $\mathbf{a}_0$ is a unit arrow drawn in the material. The fibre stretch is $\lambda_f = |F\,\mathbf{a}_0|$.
- The one-dimensional fibre force becomes a stress along the fibres: $\sigma_0\,[\,a\,f_l + f_p\,]$, with $\sigma_0$ the specific tension. Its energy is the area under that curve, added to the energies of the ground substance and of volume.
- A uniform block with straight, parallel fibres pulls exactly as the one-dimensional muscle does, plus the small pull of its ground substance. In the laboratory the two agree to 0.02 N in 57 N.
- Tendon is the same solid with the tendon curve as its fibre stress, and needs a bulk modulus far above the stress it carries.
- Turn the fibres across the block and the pull along it turns into a small push: the solid knows direction, and the one-dimensional model does not.

**Next:** a real muscle is stretched differently in each of its parts, and a computer can hold only a finite list of numbers. The way out is to cut the body into pieces: [Cutting a body into bricks](elements.md).
