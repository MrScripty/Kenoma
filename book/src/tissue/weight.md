# Tissue that has weight

**The question.** How does a body of bricks carry its own weight, and when does that weight matter?

Every body of bricks in this part so far has been weightless. That was not because muscle weighs nothing: the six bodies of the upper arm that the simulator models weigh about 0.63 kg together, more than a third of the upper arm. Their weight was counted with the bones instead, in the masses of the rigid [segments](../skeleton/rigid-body.md). A muscle that hangs, sags or rests on its neighbour needs its weight where the tissue is, and a layer of fat, which is softer still, cannot be modelled at all without it.

By the end you will be able to turn a density into loads on the corners of a brick by hand, say where the weight goes when the tissue's mass is taken off the bones, and tell from one number whether a body's weight will change its shape.

## Weight spread through the bricks

The density of a material, written $\rho$, is its mass for each cubic metre, in kg/m³. Fresh skeletal muscle has a density of 1,060 kg/m³, a little more than water ([Ward & Lieber 2005, abstract](../appendix/sources.md#ward2005-density), quoting an older measurement; only the abstract was read for this book). The fat of the body is a little lighter than water, 925 to 970 kg/m³ in six cadavers ([Martin et al. 1994, abstract](../appendix/sources.md#martin1994)).

Gravity pulls on every small piece of a body, not on its surface or at one point. A force spread through the volume of a body in this way is a **body force**. For gravity it is $\rho\,g$ on each cubic metre, with $g$ the acceleration of gravity, 9.81 m/s² downward. A piece of volume $V$ weighs $\rho\,g\,V$ newtons, the [weight](../rigid/force.md) of its mass $\rho V$.

The solver knows the body only through its nodes, so the weight has to be handed to them. The chapter on [bricks](elements.md) gave each brick eight sample points, each standing for a share of the brick's volume, and gave each corner $a$ of a brick a weight $N_a$ at every point of it, so that a point is carried by the corners as $\mathbf{x} = \sum_a N_a\,\mathbf{x}_a$. The same weights share out the mass. The tissue at sample point $s$ has the mass $m_s = \rho\,v_s$, its density times the volume $v_s$ the point stands for. Corner $a$ is given the part $N_a$ of it, at that point:

$$ \mathbf{f}_a = \mathbf{g} \sum_{s=1}^{8} m_s\,N_a(\xi_s) $$

In words: **each corner carries the weight of each sample point in proportion to its share of that point's position**, added up over the brick's sample points. Here $\xi_s$ is the place of sample point $s$ within the brick, $\mathbf{g}$ is gravity as an arrow, (0, −9.81, 0) m/s² with $y$ up, and $\mathbf{f}_a$ is the load on corner $a$, in newtons. A corner shared by several bricks collects a part from each. Loads found this way from a body force are called **nodal loads**.

Nothing is lost or gained in the sharing. At every point of a brick its eight weights add up to one, so each sample point's mass is handed out exactly once, and the loads of a brick add up to its weight. For a cut brick, whose sample points stand for only the part of it that is tissue (its [filled fraction](bodies-from-surfaces.md) $\phi$), they add up to $\rho\,g\,\phi\,V$: only the filled part weighs. Both statements are proved in the appendix of [proved properties](../appendix/proofs.md).

The solver then needs nothing new. In [Finding the shape that balances](equilibrium.md) a load entered the potential energy as minus its work, and so does the weight: the potential is the stored energy minus $\sum_a \mathbf{f}_a\cdot\mathbf{x}_a$, which falls as the nodes go down. The search for the balanced shape is the same search.

## A worked example: one cut brick

Take a brick 10 mm on a side, half full, with all of its tissue in its lower half. It holds 0.5 cm³ of muscle, so its mass is $1060 \times 0.5 \times 10^{-6} = 0.53$ g and it weighs $0.53 \times 10^{-3} \times 9.81 = 5.20$ mN.

The four lower sample points then stand for all of the tissue and the four upper ones for none ([A muscle from its surface](bodies-from-surfaces.md) measures how the tissue of a cut brick lies in its eight parts). Each lower point therefore stands for $0.53 / 4 = 0.1325$ g. The lower sample points lie 0.211 of the way up the brick, and at that height a lower corner has 0.789 of the weight up the brick and an upper corner 0.211. Across the brick, along $x$ and $z$, each corner's shares of the four points add up to one, as the two points along each of those directions sit at 0.211 and 0.789. So:

| Corner | Share of the tissue's mass | Load |
|---|---|---|
| Each lower corner | $0.1325\text{ g} \times 0.789$ | 1.026 mN |
| Each upper corner | $0.1325\text{ g} \times 0.211$ | 0.274 mN |
| All eight | $4 \times (1.026 + 0.274)$ | 5.20 mN |

The weight lands mostly on the corners next to the tissue, and the eight loads add up to the brick's weight.

## Counting the mass once

The rigid segments of the skeleton were given whole masses: each is a share of the body's mass from measurements on living people ([de Leva 1996](../appendix/sources.md#deleva1996)), and that share includes the muscles. Once the tissue has its own weight, keeping the segments whole would count the muscles twice.

The simulator gives each node's mass to the segment it lies in, using the same planes through the joint centres that divide the body into segments: between the shoulder and the elbow is the upper arm, beyond the elbow the forearm, beyond the wrist the hand ([de Leva 1996](../appendix/sources.md#deleva1996)). On bricks of 8 mm:

| Segment | Mass of the segment | Mass of its modelled tissue | Share |
|---|---|---|---|
| Upper arm | 1.762 kg | 0.628 kg | 35.7 % |
| Ulna, the forearm's inner bone, with its share of the forearm | 0.579 kg | 0.062 kg | 10.6 % |
| Radius, the forearm's outer bone, with its share | 0.474 kg | 0.050 kg | 10.6 % |

There are two ways to keep the totals right, and which one fits depends on whether the tissue also has inertia, the resistance of its mass to being sped up.

- **When the tissue has its own inertia**, its mass, the centre of that mass and its resistance to turning are taken off the segment. All three are sums over the mass, so they can be subtracted. The segment and its tissue together then have the segment's measured mass, centre and inertia in the pose the atlas was drawn in.
- **When the tissue has weight but no inertia**, as in this part of the book, where every shape is a balance, taking the mass off the segment would leave nothing anywhere to resist being sped up. So the segment stays whole and keeps the inertia, and only the weight is moved: the skeleton is given the joint forces that would hold the tissue's mass still in its segment against gravity, which cancels the tissue's weight on the bones, and the tissue's weight then reaches the bones through the tissue, by the corners bound to bone and by contact. The weight is counted once, in the tissue, and the inertia once, in the bones.

## Why weight changes shape and hardly changes force

One number says whether a body's weight matters. A column of tissue $h$ tall carries at its top the weight of everything below it, which is a stress of

$$ \sigma = \rho\,g\,h $$

In words: **the stress from a body's own weight is its density times gravity times its height.** For relaxed muscle 40 mm thick that is $1060 \times 9.81 \times 0.04 = 416$ Pa. The fibres of a fully active muscle pull with about 300 kPa in a published model of the biceps ([Blemker et al. 2005, Table 2](../appendix/sources.md#blemker2005)), seven hundred times as much. The tissue's weight therefore changes the forces in a working muscle, and the forces it puts on the bones, by a fraction of a per cent.

Shape is another matter, because shape answers to the shear modulus $\mu$, and that is small. Divide the stress by it:

$$ \frac{\rho\,g\,h}{\mu} $$

In words: **the weight's stress over the shear modulus is the size of the strain the weight produces.** It has no unit. For relaxed muscle, with $\mu = 5.2$ kPa ([Eby et al. 2015, Table 1](../appendix/sources.md#eby2015)), and $h$ from 50 to 100 mm, it is 0.10 to 0.20. The fat under the skin of the abdomen relaxes to a shear modulus of about 0.5 kPa ([Calvo-Gallego et al. 2018, Table 6](../appendix/sources.md#calvogallego2018), worked out as $\mu\alpha/2$ from its fitted law); with a density of 950 kg/m³ and a layer 10 to 25 mm thick, the number is 0.2 to 0.5. A strain of a tenth is a millimetre in every centimetre. Weight is a small load for a muscle's force and a large one for its shape, and for fat it is the main load there is.

The simulator's arm shows both. In its curl of a 2 kg weight, giving the tissue its weight changed the elbow's angle by at most 0.11° and the moment at the elbow by at most 0.30 N·m during the curl, and by 0.05 N·m, 0.7 %, at its end. The surfaces of the muscles moved by up to 7.4 mm, and at the end of the curl the median movement of a muscle's surface was at most 0.6 mm. The simulator's arm now carries its tissue's weight in every run, with the tissue's inertia and the rate-dependent materials of [Tissue that loses energy](../solving/damping.md); [When tissue's own inertia matters](../solving/inertia.md) gives the curl's numbers with all of them.

## A worked example: a hanging column

A column of muscle tissue 10 mm square and $L = 100$ mm long hangs from its top, with a shear modulus of 50 kPa, about that of working muscle. How far does its foot drop?

Take a thin slice of the column at a height $s$ above the foot. It carries the weight of the column below it, $\rho\,g\,A\,s$ for a cross-section $A$, so the stress in it is $\rho\,g\,s$. A solid that keeps its volume has a Young's modulus of three times its shear modulus ([Stored energy and stress](stored-energy.md)), $E = 3\mu = 150$ kPa, and for a small strain the slice stretches by its stress over $E$ for each metre of its thickness. Add the stretches of all the slices from the foot to the top, as in [Adding up small pieces](../math/integrals.md):

$$ \delta = \int_0^L \frac{\rho\,g\,s}{E}\,ds = \frac{\rho\,g\,L^2}{2E} $$

In words: **a column hanging under its own weight stretches by its density times gravity times its length squared, over twice its Young's modulus.** The thin slices near the foot carry almost nothing and stretch almost nothing; those near the top carry the whole column.

| Quantity | Calculation | Result |
|---|---|---|
| Young's modulus | $3 \times 50$ kPa | 150 kPa |
| Weight of the column | $1060 \times 9.81 \times 10^{-5}$ m³ | 0.104 N |
| Drop of the foot | $1060 \times 9.81 \times 0.1^2 \div (2 \times 150\,000)$ | 0.347 mm |
| Drop ÷ length | $0.347 \div 100$ | 0.0035 |

Written with the number of the last section, the drop is $\delta / L = \tfrac16\,\rho g L / \mu$: here $\rho g L/\mu = 0.0208$, and a sixth of it is 0.0035.

On 2 × 20 × 2 bricks the simulator's column drops 0.340 mm, 2 % less. Its top is glued and cannot narrow as a stretched solid does, which stiffens the column a little there.

## Try it: tissue under its own weight

The column hangs from a plate it is glued to, and the bar is glued to a plate at each end. The thin outline is the body without its weight.

<kenoma-lab name="sag-and-jiggle"></kenoma-lab>

1. **Check the worked example.** The column at 50 kPa weighs 0.104 N, and the glued top carries 0.104 N. Its foot drops 0.340 mm, against the 0.347 mm worked out above.
2. **Predict, then check.** Halve the shear modulus to 25 kPa. The linear answer doubles to 0.693 mm. The column's foot drops 0.683 mm.
3. **Make it softer.** At 5 kPa, relaxed muscle, the foot drops 3.54 mm against 3.47 mm, and at 2.5 kPa, 7.39 mm against 6.93 mm. The column now drops a little more than the linear answer, because a solid that keeps its volume [grows less stiff as it is stretched](stored-energy.md).
4. **Fat.** Set 0.5 kPa. Now $\rho g L/\mu$ is 2.08 and the column stretches by half its length: 51.0 mm, where the linear answer says 34.7 mm. The plot shows the points leaving the dashed line.
5. **Predict, then check.** Choose the bar held at both ends, at 50 kPa. Its middle drops 0.495 mm. At 25 kPa it drops 0.987 mm, twice as far, as it should while the drop is small. At 5 kPa it drops 4.67 mm, a little less than ten times 0.495 mm.
6. **A soft bar holds itself up.** At 0.5 kPa the bar's middle drops 23.7 mm, less than half of the 49 mm that ten times the drop at 5 kPa would give. A bar held at both ends that sags far is stretched along its length, and like a rope it then carries its weight by that stretch.
7. **Switch gravity off.** Nothing moves, and the ends carry nothing.

## Check against measurement

The densities above were measured. How far a living muscle sags under its own weight in a known posture is a different matter: no measurement of it was found for this book, so the model's sags are compared with theory only.

## What this model leaves out

- **Inertia.** The tissue here has weight but no inertia: it settles at once into each balance, and it cannot swing or wobble. [When tissue's own inertia matters](../solving/inertia.md) gives the tissue its mass and lets it wobble.
- **Tendon and skin.** The simulator gives tendon the density of muscle. A standard compilation of the densities of body tissues is listed among the sources as a lead ([Woodard & White 1986](../appendix/sources.md#woodard-white-1986)); only its bibliographic record was checked for this book.
- **Fat.** The arm of this book has no layer of fat. The scale above says that fat, once added, will sag under its weight far more than muscle does.
- **Neighbours and fascia.** A real muscle rests on bone and on other muscles, inside the sheets of connective tissue that wrap it, and those hold it up. [Tissues that touch](contact.md) adds neighbours.

## Summary

- Gravity is a body force, $\rho g$ on each cubic metre. Each sample point's mass is shared among its brick's corners by the corners' weights at that point, and the loads of a brick add up to its weight, $\rho g \phi V$ for a brick filled to the fraction $\phi$.
- The tissue's weight enters the potential energy like any other load; the search for the balanced shape is unchanged.
- The skeleton's segments include the muscles' mass, so the tissue's mass is taken off them, or, for tissue without inertia, only its weight is moved from the bones to the tissue.
- The stress of a body's own weight, $\rho g h$, is small beside a working muscle's, so weight hardly changes forces. The strain it causes, about $\rho g h / \mu$, is 0.1 to 0.2 in relaxed muscle and larger in fat, so weight changes shape.
- A column hanging under its weight drops $\rho g L^2/(2E)$: 0.347 mm for 100 mm of working muscle, which the bricks give to within 2 %.

**Next:** the pieces of this part come together in one muscle: [Stage 5: a muscle in three dimensions](muscle-3d.md).
