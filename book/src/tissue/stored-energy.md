# Stored energy and stress

**The question.** How hard does a piece of soft tissue pull back when it is deformed?

The last chapter measured a change of shape and said nothing of force. A simulator needs the force: the pull of a stretched muscle on its tendon, the push of a squeezed one on its neighbour. For a soft solid the force is not written down directly. One function is written down instead, the energy the material stores when it is deformed, and every force follows from it.

By the end you will be able to get a stress from a stored energy, work out the pull of a stretched block of the simplest soft solid, and say what its one constant means and how large it is for muscle.

## A deformed solid stores energy

Stretch a rubber band and you do [work](../rigid/energy.md): your hand pulls with a force and moves through a distance. Let go and the band gives that work back. In between, the work was stored in the stretched rubber.

A material that gives back all the work done on it is called **elastic**. What it has stored depends only on how it is deformed now, not on how it got there.

A large block stores more than a small one deformed in the same way, so the useful quantity is the energy in each unit of volume. The **stored energy density**, written $W$, is the energy stored in a piece of material divided by the volume that piece had in the reference shape. Its unit is the joule per cubic metre, which is the same as the pascal: a joule is a newton metre, and a newton metre per cubic metre is a newton per square metre.

For an elastic material $W$ is a function of the [deformation gradient](deformation.md) $F$ and nothing else. Choosing that function is choosing the material ([Bower 2025, section 3.5](../appendix/sources.md#bower-solids)).

## Stress

The chapter on [tendon](../muscle/tendon.md) defined stress as force divided by the area of the cross-section that carries it. A block that is being stretched grows thinner, so there are two areas to choose from, and two stresses.

- The **nominal stress** is the force divided by the cross-section the block had in the reference shape.
- The **true stress** is the force divided by the cross-section it has now.

This chapter uses the nominal stress and writes it $P$, in pascals. The reference cross-section is a fixed number, which makes the next step simple.

## Stress is the slope of the energy

Take a bar of reference length $L$ and reference cross-section $A$, held at a stretch ratio $\lambda$ by a force $f$ on its end. Its length is $\lambda L$. Now pull the end a little further, so that the stretch ratio grows by a small amount $d\lambda$.

- The end moves through the distance $L\,d\lambda$, so the force does the work $f\,L\,d\lambda$.
- The stored energy density rises by some small amount $dW$. The bar has reference volume $A\,L$, so its stored energy rises by $A\,L\,dW$.

Nothing else takes or gives energy: the sides of the bar are free, so no force does work on them. The work done equals the energy stored:

$$ f\,L\,d\lambda = A\,L\,dW $$

Divide both sides by $A\,L\,d\lambda$. The left side becomes $f/A$, which is the nominal stress, and the right side becomes the [rate of change](../math/derivatives.md) of $W$ with $\lambda$:

$$ P = \frac{dW}{d\lambda} $$

In words: **the nominal stress is the rate at which the stored energy density rises as the stretch ratio rises.** A material whose energy climbs steeply as it is stretched pulls back hard.

The same holds for any deformation, one entry of the deformation gradient at a time. The nominal stress is then a matrix, and each of its entries is the [partial derivative](../math/derivatives.md) of $W$ with respect to the matching entry of $F$ ([Bower 2025, section 3.5.3](../appendix/sources.md#bower-solids)). The simulator relies on this at every point of every tissue, and for the law below the agreement between its stress and the slope of its energy [has been proved](../appendix/proofs.md#deformable-tissue).

## The simplest soft solid

What should $W$ be? Three requirements narrow the choice.

- It is zero in the reference shape and positive in every other.
- Turning the deformed body changes nothing ([the last chapter](deformation.md)), so $W$ may depend on stretch ratios but not on the bare entries of $F$.
- The material has no grain, so turning it before it is deformed changes nothing either.

The simplest function that meets them uses one number taken from $F$: the sum of the squares of its nine entries, written $I_1$.

$$ I_1 = \text{the sum of the squares of all nine entries of } F $$

Add the squares up column by column. Each column of $F$ is what becomes of a unit arrow along one axis, so the sum of the squares in a column is the square of the stretch ratio along that axis. Hence $I_1 = \lambda_x^2 + \lambda_y^2 + \lambda_z^2$: **$I_1$ is the sum of the squared stretch ratios along three perpendicular directions in the material.** In the reference shape each is 1 and $I_1 = 3$.

Both kinds of turn leave $I_1$ alone. Turn the deformed body and each column of $F$ is turned, which does not change its length. Turn the material before it is deformed and it is the rows of $F$ that are turned, and the same sum of nine squares, added up row by row, is again unchanged.

The **neo-Hookean solid** is the material whose stored energy density is

$$ W = \frac{\mu}{2}\,(I_1 - 3) $$

for deformations that keep the volume. In words: **the stored energy is half a constant $\mu$ times the amount by which the sum of the squared stretch ratios exceeds its value at rest.** The constant $\mu$ is in pascals. This is the law the simulator uses for the soft material in which muscle fibres lie, which this book calls the **ground substance**. In the arm's muscles the law gives the shape of the energy, but its constant depends on how fast the tissue is loaded, from 448 Pa when it is held for a long time to 5.3 kPa when it is shaken at 300 Hz; the value used in this chapter, $\mu = 5.23$ kPa, is the fast one, measured with shear waves near 300 Hz. [Tissue that loses energy](../solving/damping.md) describes that dependence. The form of the law, and the term that is added to it when the volume does change, follow [Bower 2025, section 3.5.5](../appendix/sources.md#bower-solids); the [next chapter](volume.md) is about that added term.

## What the constant means

Push the top of a block sideways while its base is held, as when the top of a deck of cards is pushed along. Each layer slides by $k$ times its height. The number $k$ is the **shear strain**: the sideways displacement of the top divided by the height. The force along the top face divided by the area of that face is the **shear stress**, and the ratio of shear stress to shear strain, for a small shear, is called the **shear modulus** of a material ([Dourmashkin 2022, section 26.3](../appendix/sources.md#dourmashkin-elastic-properties)).

The matrices chapter gave the matrix of this move. Its columns are $(1,\ 0,\ 0)$, $(k,\ 1,\ 0)$ and $(0,\ 0,\ 1)$, and its determinant is 1, so the volume is kept and the law above applies. The sum of the nine squares is

$$ I_1 = 1 + (k^2 + 1) + 1 = 3 + k^2 $$

so $W = \tfrac{1}{2}\,\mu\,k^2$. Sliding the top a little further, by $dk$ times the height $h$, the force $f$ along the top does the work $f\,h\,dk$, and the block of volume $A\,h$ stores $A\,h\,dW$ more. Setting the two equal and dividing by $A\,h\,dk$, as before, gives the shear stress:

$$ \frac{f}{A} = \frac{dW}{dk} = \mu\,k $$

In words: the shear stress is $\mu$ times the shear strain. So **the constant $\mu$ of the neo-Hookean solid is its shear modulus**: the stress needed along a face for each unit of shear strain. A small $\mu$ means a material that is easy to push out of shape.

## How large is it?

| Material | Shear modulus | What it is | Source |
|---|---|---|---|
| Steel | 75,000,000 kPa | Table of values | [Dourmashkin 2022, Table 26.2](../appendix/sources.md#dourmashkin-elastic-properties) |
| Rubber | 200 to 1,000 kPa | Table of values | [Dourmashkin 2022, Table 26.2](../appendix/sources.md#dourmashkin-elastic-properties) |
| Vulcanised rubber | 400 kPa | Neo-Hookean fit to stretching tests | [Bower 2025, section 3.5.7](../appendix/sources.md#bower-solids) |
| Relaxed biceps, elbow at a right angle | 5.2 kPa (standard deviation 1.9) | Measured in 45 adults aged 20 to 29 | [Eby et al. 2015, Table 1](../appendix/sources.md#eby2015) |
| Relaxed biceps, elbow straight | 16.1 kPa (standard deviation 4.5) | The same 45 adults | [Eby et al. 2015, Table 1](../appendix/sources.md#eby2015) |
| Muscle in a model of the biceps | 0.5 kPa | Chosen by the modellers | [Blemker et al. 2005, Table 2](../appendix/sources.md#blemker2005) |

Relaxed muscle is about a hundred times easier to shear than rubber and ten million times easier than steel.

The measurements on living muscle were made with ultrasound. The instrument sends a ripple of shear through the muscle and times it; the faster the ripple travels, the stiffer the tissue. The study covered 133 healthy adults aged 21 to 94, and the table gives its youngest group ([Eby et al. 2015, Methods and Table 1](../appendix/sources.md#eby2015)).

The value in the last row is a choice, not a measurement. The authors of that model wrote that the resistance of muscle to shear along and across its fibres had not been measured, and that they chose values "within a physiological range" ([Blemker et al. 2005, Discussion](../appendix/sources.md#blemker2005)). Between that choice and the measurements lies a factor of ten to thirty. The laboratories of this part use 5 kPa.

## Pulling a block

Now the case that has an exact answer, against which the laboratory below sets the simulator. A block is pulled to a stretch ratio $\lambda$ along its length, and its sides are left free.

The sides draw in. Call their stretch ratio $s$. The volume ratio is the product of the three stretch ratios, $J = \lambda\,s\,s$. Rubber and muscle hardly change their volume; the [next chapter](volume.md) says why, and what happens to the little change there is. For now, take the volume as kept: $\lambda\,s^2 = 1$, so $s^2 = 1/\lambda$.

**Step 1: the energy.** The sum of the squared stretch ratios is $I_1 = \lambda^2 + s^2 + s^2 = \lambda^2 + 2/\lambda$, so

$$ W = \frac{\mu}{2}\left(\lambda^2 + \frac{2}{\lambda} - 3\right) $$

**Step 2: the stress.** The nominal stress is the slope of $W$. By the power rule the slope of $\lambda^2$ is $2\lambda$, and the slope of $2/\lambda = 2\lambda^{-1}$ is $-2\lambda^{-2}$:

$$ P = \frac{dW}{d\lambda} = \frac{\mu}{2}\left(2\lambda - \frac{2}{\lambda^2}\right) = \mu\left(\lambda - \frac{1}{\lambda^2}\right) $$

In words: **the pull on each unit of reference cross-section is the shear modulus times the stretch ratio less one over its square.** At $\lambda = 1$ it is zero. Above 1 it is a pull and below 1 it is a push. Both steps [have been proved](../appendix/proofs.md#deformable-tissue) for every stretch ratio.

**Step 3: a small stretch.** The chapter on tendon called the slope of the stress–strain curve Young's modulus. The slope of $P$ is $\mu\,(1 + 2/\lambda^3)$, which at $\lambda = 1$ is $3\mu$. So for a small stretch

$$ P \approx 3\mu\,(\lambda - 1) $$

In words: **a soft solid that keeps its volume has a Young's modulus of three times its shear modulus.** The factor of three will be needed again in the chapter on [bricks](elements.md).

## A worked example

A block 40 mm long and 20 mm square has a shear modulus of 5 kPa. It is pulled to 52 mm, a stretch ratio of 1.3.

| Quantity | Calculation | Result |
|---|---|---|
| Stretch ratio of the sides | $1 \div \sqrt{1.3}$ | 0.877 |
| Width | $0.877 \times 20$ | 17.54 mm |
| Stored energy density | $\tfrac{1}{2} \times 5 \times (1.69 + 1.538 - 3)$ kPa | 0.571 kPa, or 571 J/m³ |
| Stored energy | $571 \times 16 \times 10^{-6}$ m³ | 9.14 mJ |
| Nominal stress | $5 \times (1.3 - 1 \div 1.69)$ | 3.54 kPa |
| Pull | $3{,}540\ \text{Pa} \times 4 \times 10^{-4}\ \text{m}^2$ | 1.42 N |

A pull of 1.42 N is the weight of about 145 grams. That is all it takes to stretch a block of this material, as thick as two fingers, by nearly a third.

## Try it

The block is held between two greased plates, so its ends can thin freely. The simulator is not given the formula above. It knows the energy of the material, cuts the block into sixteen bricks, and searches for the shape in which every part is in balance; the last two chapters of this group explain how. The dashed curves are the formulas of this chapter.

<kenoma-lab name="stress-stretch"></kenoma-lab>

1. **Check the worked example.** At a stretch ratio of 1.3 and 5 kPa the closed forms read 3.541 kPa and 9.138 mJ. The simulated block reads 3.540 kPa, a pull of 1.416 N, 9.135 mJ and a width ratio of 0.877.
2. **Predict, then check.** What happens to the pull if the shear modulus is doubled to 10 kPa? Every stress and energy doubles: 7.08 kPa, 2.83 N and 18.27 mJ. The shape does not change at all.
3. **Push instead of pull.** Set the shear modulus back to 5 kPa and the stretch ratio to 0.8. The stress is $5 \times (0.8 - 1 \div 0.64) = -3.81$ kPa: the plate now pushes with 1.52 N, and the block is 11.8 % wider.
4. **Read the slope.** Move the stretch ratio slowly through 1. The energy curve has its lowest point there, and the stress curve crosses zero there: the stress is the slope of the energy, and at the bottom of a valley the slope is zero.
5. **Stretch it further.** Before trying: is the pull at a stretch ratio of 1.6 twice the pull at 1.3? Less than twice: $5 \times (1.6 - 1 \div 2.56) = 6.05$ kPa against 3.54 kPa. The curve bends over, because the block grows thinner as it is pulled.
6. **Look at the fourth digit.** The simulated block and the closed form differ by about one part in two thousand, and the volume ratio reads 1.000 only after rounding: at a stretch of 1.6 it is 1.0006. The block in the laboratory changes its volume very slightly. The next chapter is about that.

## Check against measurement

The two measurements in the table above were made on the same muscles: 5.2 kPa with the elbow at a right angle and 16.1 kPa with the elbow straight, where the biceps is longer. Every one of the 133 people measured had the higher value with the elbow straight ([Eby et al. 2015, Results](../appendix/sources.md#eby2015)). Relaxed muscle stiffens threefold as it is stretched.

The neo-Hookean solid cannot do that. It has one shear modulus, the same at every stretch. So this law alone is a poor description of muscle that is being stretched, and the simulator does not use it alone: the stiffening comes from the fibres, which [Fibres in three dimensions](fibres.md) adds. One caution belongs with the measurements. The people measured were told to relax, and their relaxation was judged by eye, so some of the stiffness measured may have been slight activity of the muscle, as the authors themselves say.

## What this model leaves out

- **Change of volume.** The closed form assumed the volume was exactly kept. [Tissue keeps its volume](volume.md) deals with the small change there is, and with the constant that controls it.
- **Fibres.** This solid is the same in every direction. Muscle and tendon are not. [Fibres in three dimensions](fibres.md) gives the material a direction.
- **Stiffening with stretch.** One shear modulus serves every stretch here, against the measurements above.
- **Loss of energy.** An elastic material gives back all the work done on it. The chapter on [tendon](../muscle/tendon.md) noted that real tendon does not. The ground substance here always does. The arm's muscle ground substance does not: it loses about the same share of the work, a loss tangent of about 0.33, at every rate of loading from 0.01 to 800 Hz, as [Tissue that loses energy](../solving/damping.md) describes.
- **The search for the balanced shape.** The simulator's side of the comparison was taken on trust here. [Cutting a body into bricks](elements.md) and [Finding the shape that balances](equilibrium.md) explain it.

## Summary

- An elastic solid is described by one function: the stored energy density $W$, the energy stored per unit of reference volume.
- Stress is the slope of that energy. For a bar, the nominal stress is $P = dW/d\lambda$.
- The neo-Hookean solid has $W = \tfrac{1}{2}\mu\,(I_1 - 3)$, with $I_1$ the sum of the squared stretch ratios. Its constant $\mu$ is the shear modulus.
- A block of it that keeps its volume, pulled to a stretch ratio $\lambda$, pulls back with $\mu\,(\lambda - 1/\lambda^2)$ on each unit of reference cross-section, and for small stretches its Young's modulus is $3\mu$.
- Relaxed biceps muscle measured 5.2 kPa with the elbow bent and 16.1 kPa with it straight; a published model used 0.5 kPa.

**Next:** the derivation leaned on the block keeping its volume. Why it does, and what that forces a shortening muscle to do: [Tissue keeps its volume](volume.md).
