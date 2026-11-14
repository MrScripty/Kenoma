# Tissue keeps its volume

**The question.** When a muscle shortens, where does the tissue go?

Bend your elbow against a load and the biceps rises under the skin. A muscle drawn as a line cannot do that, and for a line it does not matter. For a simulator of solid tissue it matters a great deal: the bulge is what presses on neighbouring muscles, lifts tendons away from bone and changes the angle at which fibres pull. All of it follows from one property of the material.

By the end you will be able to predict how much a block of tissue thickens when it shortens, split the stored energy of a soft solid into a part for shape and a part for volume, and estimate how little the volume really changes.

## Easy to bend, hard to squeeze

Most soft tissues, muscle among them, are 70 to 80 % water by weight; one balance sheet of the body's water puts skeletal muscle at 76 % ([Bhave & Neilson 2011, Compartmentalization of Body Water and Table 3](../appendix/sources.md#bhave-neilson-2011)).

Fill a balloon with water and tie it off. You can press it into almost any shape with one finger. What you cannot do with your hands is make it smaller. Muscle behaves in the same way: it changes shape easily and changes volume hardly at all. Rubber does too. Of rubber one textbook lists, side by side, that it "strongly resists volume changes" and is "very compliant in shear" ([Bower 2025, section 3.5](../appendix/sources.md#bower-solids)).

The [last chapter](stored-energy.md) gave the constant for change of shape: the shear modulus $\mu$, about 5 kPa for relaxed muscle. Change of volume has a constant of its own. Squeeze a body from all sides with a pressure $p$ and its volume $V$ shrinks by a small fraction. The **bulk modulus**, written $\kappa$ and measured in pascals, is the pressure needed for each unit of that fraction:

$$ p = -\,\kappa\,\frac{\Delta V}{V} $$

In words: **pressure equals the bulk modulus times the fraction of volume lost.** The minus sign is there because pressure makes the volume smaller. A large bulk modulus means a material that is hard to squeeze ([Bower 2025, sections 3.2.5 and 3.5](../appendix/sources.md#bower-solids)).

A material whose volume cannot change at all is called **incompressible**. Tissue is close to that, and is called nearly incompressible. A published finite-element model of the biceps gave its muscle tissue a bulk modulus of 10 MPa, and its authors note that a bulk modulus a thousand times the shear modulus is enough for nearly incompressible behaviour ([Blemker et al. 2005, section 2.1 and Table 2](../appendix/sources.md#blemker2005)). Ten megapascals is two thousand times the 5 kPa of the last chapter. The laboratories of this part use that value.

## Splitting the energy in two

The simulator gives the two kinds of change their own energies and adds them:

$$ W = W_\text{shape} + U(J) $$

In words: the stored energy density is an energy for the change of shape plus an energy for the change of volume. $J$ is the [volume ratio](deformation.md) ([Blemker et al. 2005, equation 1](../appendix/sources.md#blemker2005)). With two separate terms the two stiffnesses can be thousands of times apart without getting in each other's way.

**The volume part** is

$$ U(J) = \frac{\kappa}{2}\,(\ln J)^2 $$

In words: half the bulk modulus times the square of the natural logarithm of the volume ratio ([Blemker et al. 2005, equation 9](../appendix/sources.md#blemker2005)). The logarithm of 1 is 0, so this energy is zero when the volume is unchanged and positive whether the volume grows or shrinks. Halving the volume and doubling it cost the same, since $\ln\tfrac12 = -\ln 2$, and squeezing a piece towards no volume at all costs energy without limit.

**The shape part** must not respond when the volume alone changes. The way to arrange that is to take the change of volume out of the deformation gradient before measuring anything. Multiplying a matrix by a number $c$ multiplies each of its three columns by $c$, and so multiplies its determinant by $c^3$. Choose $c = J^{-1/3}$:

$$ \bar F = J^{-1/3}\,F \qquad \det \bar F = \left(J^{-1/3}\right)^3 \det F = \frac{1}{J} \times J = 1 $$

In words: shrink or swell the deformed piece evenly, by just enough to bring it back to its reference volume. What is left, $\bar F$, is the same change of shape with the change of size removed, and its volume ratio is always 1.

The shape energy is then the neo-Hookean energy of the last chapter, measured on $\bar F$. The sum of the nine squared entries of $\bar F$ is $J^{-2/3}$ times that of $F$, so

$$ W_\text{shape} = \frac{\mu}{2}\left(J^{-2/3}\,I_1 - 3\right) $$

**A check.** Swell a block evenly, with stretch ratio $c$ in every direction. Then $I_1 = 3c^2$ and $J = c^3$, so $J^{-2/3} I_1 = c^{-2} \times 3c^2 = 3$ and the shape energy is zero. All the energy of an even swelling is in $U$, as it should be. That the shape energy ignores an even change of size, for every deformation, is one of the [proved properties](../appendix/proofs.md#deformable-tissue).

## Why a shortening muscle must bulge

Take a block with a square cross-section. Let its length change by the stretch ratio $\lambda$ and its two sides by the stretch ratio $s$. From the chapter on [deformation](deformation.md), the volume ratio is the product of the three:

$$ J = \lambda \times s \times s = \lambda\,s^2 $$

If the block keeps its volume, $J = 1$:

$$ \lambda\,s^2 = 1 \qquad\Longrightarrow\qquad s^2 = \frac{1}{\lambda} \qquad\Longrightarrow\qquad s = \frac{1}{\sqrt{\lambda}} = \lambda^{-1/2} $$

In words: **a block that keeps its volume and changes its length by the ratio $\lambda$ must change its width by one over the square root of $\lambda$.** There is no choice in the matter. The material that leaves the length has to go somewhere, and sideways is the only place.

| Length ratio $\lambda$ | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | 1 | 1.2 | 1.4 |
|---|---|---|---|---|---|---|---|---|
| Width ratio $\lambda^{-1/2}$ | 1.414 | 1.291 | 1.195 | 1.118 | 1.054 | 1 | 0.913 | 0.845 |

The cross-section is $s^2 = 1/\lambda$ times its reference area: a block that shortens to 0.8 of its length has a cross-section a quarter larger. Shortening by a fifth thickens the block by 12 % in each direction; shortening by half thickens it by 41 %.

## How much does the volume really change?

The rule assumed $J$ was exactly 1. With a bulk modulus that is large but not endless, the volume gives a little. How much can be worked out from the split.

**Step 1: the stresses of the shape part average to zero.** Take a small box of tissue with sides $a$, $b$ and $c$, carrying true stresses $\sigma_1$, $\sigma_2$ and $\sigma_3$ across its three pairs of faces. Swell it evenly, so that each side grows by the same small fraction $\varepsilon$. The force across the first pair of faces is $\sigma_1\,b\,c$ and those faces move apart by $\varepsilon\,a$, so the work done there is $\sigma_1\,a\,b\,c\,\varepsilon$, and likewise for the other two pairs. With $V = a\,b\,c$ the total is

$$ \text{work} = (\sigma_1 + \sigma_2 + \sigma_3)\,V\,\varepsilon $$

An even swelling leaves the shape energy unchanged, as just shown. So the stresses that come from the shape energy can do no work on it, and that requires their sum, and with it their average, to be zero.

**Step 2: the average stress comes from the volume part alone.** The same swelling multiplies the volume by $(1 + \varepsilon)^3 = 1 + 3\varepsilon + 3\varepsilon^2 + \varepsilon^3$, which for a small $\varepsilon$ is $1 + 3\varepsilon$ with the far smaller last two terms dropped. So $J$ grows by $3\varepsilon J$, and the volume energy of the box, which is its reference volume $V/J$ times $U$, grows by $(V/J) \times U'(J) \times 3\varepsilon J = 3\,U'(J)\,V\,\varepsilon$. Here $U'(J)$ is the slope of $U$. Setting work equal to energy stored and dividing by $3V\varepsilon$:

$$ \frac{\sigma_1 + \sigma_2 + \sigma_3}{3} = U'(J) = \frac{\kappa \ln J}{J} $$

In words: **the average of the three true stresses is set by the volume ratio alone.** That the slope of $U$ is $\kappa \ln J / J$ is one of the [proved properties](../appendix/proofs.md#deformable-tissue). For a volume ratio close to 1 the logarithm is very nearly the amount by which $J$ exceeds 1, for instance $\ln 1.01 = 0.00995$, so the right-hand side is very nearly $\kappa\,(J - 1)$. A pressure $p$ on all faces is an average stress of $-p$, and the definition of the bulk modulus at the head of this chapter comes back.

**Step 3: a pull along one direction.** A block pulled along its length with true stress $\sigma$, and with nothing pressing on its sides, has the three stresses $\sigma$, 0 and 0. Their average is $\sigma/3$. So, for $J$ close to 1,

$$ \ln J \approx \frac{\sigma}{3\,\kappa} $$

In words: the fraction of volume gained is one third of the true stress divided by the bulk modulus. With stresses of tens of kilopascals and a bulk modulus of ten megapascals, that is about one part in a thousand.

## A worked example

A block of muscle is 40 mm long and 20 mm square when its fibres are at their optimal length. Switched on to an activation of 0.2 against a weight of 12 N, it shortens to 27.05 mm. The [next chapter](fibres.md) explains what sets that length; here it is taken as given.

| Quantity | Calculation | Result |
|---|---|---|
| Length ratio | $27.05 \div 40$ | 0.676 |
| Width ratio if the volume is kept | $1 \div \sqrt{0.676}$ | 1.216 |
| Width | $1.216 \times 20$ | 24.32 mm |
| Cross-section now | $24.32^2$ | 591.5 mm² |
| Volume | $591.5 \times 27.05$ | 16,000 mm³, or 16.00 cm³ |
| True stress | $12\ \text{N} \div 591.5\ \text{mm}^2$ | 20.3 kPa |
| Gain in volume | $20.3 \div (3 \times 10{,}000)$ | 0.00068, or 0.07 % |
| Volume with that gain | $16.00 \times 1.00068$ | 16.01 cm³ |

The block is a third shorter and a fifth thicker, and its volume has changed by less than a thousandth.

## Try it

The left end of the block rests against a greased plate, so the tissue there is free to widen, and a weight pulls on the right end. The thin outline is the block with its fibres at their optimal length. All the ratios in the readouts are measured from that shape.

<kenoma-lab name="muscle-bulge"></kenoma-lab>

1. **Check the worked example.** At an activation of 0.2 and a weight of 12 N the block is 27.05 mm long and 24.33 mm wide. The width ratio reads 1.216, the same as the ratio that keeps the volume, and the volume reads 16.01 cm³.
2. **Predict, then check.** Raise the activation to 1. The block shortens to 22.29 mm, a length ratio of 0.557. How wide is it? $1 \div \sqrt{0.557} = 1.340$, so 26.80 mm.
3. **Let it go.** Set the activation to 0. The weight now stretches the relaxed block to 49.59 mm, a ratio of 1.240, and it thins to $1 \div \sqrt{1.240} = 0.898$ of its width, 17.97 mm.
4. **Watch it shorten.** Set the activation back to 0.2 and press **Play**. The activation climbs from zero. The block starts long and thin and ends short and thick, and on the plot every shape on the way lies on the dashed curve $1/\sqrt{\lambda}$.
5. **Predict the volume.** Double the weight to 24 N. The block is now 37.19 mm long and 20.76 mm wide. Its true stress is $24 \div 20.76^2 = 55.7$ kPa, so its volume should have grown by $55.7 \div 30{,}000 = 0.0019$. The readout gives 1.002.
6. **Look for the limit of the rule.** Compare the two width ratios in the readouts at 24 N: 1.038 against 1.037. The block is a tenth of a percent wider than the rule says, because its volume has grown by two tenths of a percent and the extra is shared between the two sides.

## Check against measurement

The water content of muscle is a measurement, taken from a review of the body's fluids. The bulk modulus used here is not: it is the value chosen for a published model of the biceps, together with that paper's rule of thumb that a thousand times the shear modulus is enough. No measurement of the bulk modulus of muscle was read for this book, so the 0.07 % of the worked example describes the model and should not be read as a property of living muscle.

## What this model leaves out

- **What makes the block shorten.** The length was taken as given. [Fibres in three dimensions](fibres.md) supplies the pull of the fibres.
- **Flow.** The tissue here is a sealed solid. Nothing moves in or out of it, so its volume can change only by squeezing. No chapter of this book adds the movement of fluid.
- **The cost of a large bulk modulus.** A material that is thousands of times stiffer against one kind of change than another is awkward for a computer. [Cutting a body into bricks](elements.md) meets the first difficulty and [Solving many equations at once](../solving/linear-systems.md) the second.
- **A muscle that is not a block.** A real muscle is tied to tendon at its ends and cannot widen there, so it bulges most in the middle. [A muscle from its surface](bodies-from-surfaces.md) moves from blocks to real shapes.

## Summary

- Tissue is mostly water. It changes shape easily and volume hardly at all: its bulk modulus $\kappa$ is thousands of times its shear modulus $\mu$.
- The stored energy is split in two: a shape part measured on the deformation with its change of volume removed, and a volume part $U(J) = \tfrac{1}{2}\kappa\,(\ln J)^2$.
- A block that keeps its volume and changes length by the ratio $\lambda$ changes width by $\lambda^{-1/2}$. A muscle that shortens must thicken.
- The volume does change a little: for a pull with true stress $\sigma$ along one direction, by about $\sigma \div 3\kappa$. In the worked example that is 0.07 %.

**Next:** what makes the block shorten in the first place is the pull of its fibres, and that pull has a direction: [Fibres in three dimensions](fibres.md).
