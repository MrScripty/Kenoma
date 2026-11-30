# Reading stress out of a body

**The question.** The simulator knows the stress inside a body of bricks only at a few points in each brick. How is that turned into a picture that can be trusted, and which of the many measures of stress should the picture show?

Where a muscle is loaded hardest, where a tendon is close to tearing, where tissue presses on bone: these are questions about stress, and they are among the reasons for simulating soft tissue in three dimensions at all. But a stress computed on bricks is less accurate than the shape it comes from ([How fine is fine enough?](convergence.md)), it jumps from brick to brick, and the most familiar single number for it, the one engineering programs colour their pictures by, says almost nothing about muscle.

By the end you will be able to name the stresses the simulator reports and say what each means, work out a fibre stress, a pressure, the principal stresses and the von Mises stress from one stress matrix, explain the checkerboard and how averaging removes it, describe patch recovery and the error map, and check a stress picture against the force through a cut.

## Stress lives at the sample points

The chapter on [stored energy](../tissue/stored-energy.md) defined the **nominal stress** $P$: force divided by the area it acts on in the reference shape, a matrix whose entries are the rates of change of the stored energy density with the entries of the [deformation gradient](../tissue/deformation.md) $F$. It is what the simulator's law computes, at each of the eight [sample points](../tissue/elements.md) of each brick.

For reading, a different stress is better. The **Cauchy stress** $\sigma$ is the force divided by the area it acts on now, in the deformed body. The two are related by

$$ \sigma = \frac{1}{J}\,P\,F^{\mathsf T} $$

In words: **the true stress is the nominal stress turned into the deformed body by $F^{\mathsf T}$ and divided by the volume ratio $J$**, because each unit of reference area has become $J$ divided by the stretch of the lines in it ([Bonet & Wood 2008](../appendix/sources.md#bonet-wood-2008) is the standard treatment; only its record was checked for this book). A third stress, the second Piola–Kirchhoff stress $S = F^{-1}P$, lives entirely in the reference shape; it is convenient for writing laws and less so for reading them, and the simulator does not report it.

The Cauchy stress of every law in the simulator is **symmetric**: the entry in row $i$, column $j$ equals the entry in row $j$, column $i$. For the ground substance and for fibres, $P$ has the form $\alpha F + \beta F\,\mathbf a\mathbf a^{\mathsf T} + \gamma F^{-\mathsf T}$ for numbers $\alpha$, $\beta$, $\gamma$ and the reference fibre direction $\mathbf a$, and then $P F^{\mathsf T} = \alpha F F^{\mathsf T} + \beta (F\mathbf a)(F\mathbf a)^{\mathsf T} + \gamma I$, a sum of symmetric matrices. That this holds for every $F$ [has been proved](../appendix/proofs.md#how-good-is-the-answer).

At one sample point, then, the simulator has a symmetric 3 × 3 matrix in pascals: six numbers. The rest of this chapter is about two things: which numbers to show, and how to carry them from the sample points to a smooth picture.

## Which stress to show

The force per unit area on a small plane through a point, whose unit normal is $\mathbf n$, is the **traction** $\mathbf t = \sigma\,\mathbf n$. Every useful measure of stress is a way of reading tractions.

**Normal stress along a direction.** The part of the traction on a plane across a unit direction $\mathbf a$ that pulls along $\mathbf a$ is

$$ \sigma_{aa} = \mathbf a \cdot \sigma\,\mathbf a $$

In words: how hard the material on one side pulls the material on the other, along $\mathbf a$, per unit area; positive in tension.

**Fibre stress.** For a muscle the direction that matters is the fibre direction, and the simulator reports the **fibre tension**: the part of the stress the fibres carry, $\bar\lambda\,w'(\bar\lambda)/J$, with $w$ the fibres' stored energy and $\bar\lambda$ their stretch ([Fibres in three dimensions](../tissue/fibres.md)). It is split into its **active** part, the stress the fibres make because they are switched on, and its **passive** part, the stress they would carry at that stretch switched off. In a tendon the passive part is the tendon's load.

**Pressure.** Squeezing from all sides at once is measured by the **pressure**

$$ p = -\tfrac13\,(\sigma_{11} + \sigma_{22} + \sigma_{33}) $$

In words: minus the mean of the three normal stresses along the axes; positive when the material is squeezed. Tissue keeps its [volume](../tissue/volume.md), so it can carry a large pressure with almost no change of shape, and in this element the pressure is one number for each brick: the bulk modulus times $\ln\theta/\theta$, with $\theta$ the brick's [mean volume ratio](../tissue/elements.md), with its sign turned.

**Principal stresses.** Some planes through a point carry no shear at all: their traction is straight along their normal. For a symmetric $\sigma$ there are three such planes, square to one another, whose normals are the **principal directions**, and the normal stresses on them are the **principal stresses**, the eigenvalues of $\sigma$ (the numbers $s$ for which $\sigma\mathbf e = s\,\mathbf e$ for some direction $\mathbf e$). The largest principal stress is the greatest tension on any plane through the point, and the smallest is the greatest compression. The normal stress along any direction, the fibres' included, lies between them: writing $\mathbf a$ in the principal directions, $\mathbf a\cdot\sigma\mathbf a$ becomes the principal stresses averaged with weights that are the squares of $\mathbf a$'s components, which add to 1 ([proved](../appendix/proofs.md#how-good-is-the-answer)).

**von Mises stress.** Engineers designing in metal colour their pictures by

$$ \sigma_\text{vm} = \sqrt{\tfrac32\, s : s} \qquad s = \sigma + p\,I $$

In words: the size of the **deviator** $s$, the part of the stress left when the pressure is taken out ($s : s$ is the sum of the squares of its nine entries). A metal yields when its von Mises stress reaches a limit, which is why it is the default in their programs. For soft tissue it misleads twice. It **cannot see the pressure**: adding any pressure to every normal stress leaves it unchanged ([proved](../appendix/proofs.md#how-good-is-the-answer)), and pressure can be most of the stress in a tissue that keeps its volume. And it **has no direction**, so it cannot say whether the fibres are pulling or the ground substance is shearing. This book shows fibre stress, pressure and the principal stresses, and von Mises stress only as a labelled extra measure of the deviator's size.

## A worked example: one stress, four readings

Muscle fibres along $x$ pull with a tension of 100 kPa, and the tissue round them is squeezed with a pressure of 40 kPa. The fibres' part of the stress is $t\,(\mathbf a\otimes\mathbf a - \tfrac13 I)$ with $t = 100$ kPa and $\mathbf a$ along $x$ ([Fibres in three dimensions](../tissue/fibres.md)), and the pressure adds $-40$ kPa to each normal stress. In kPa:

$$ \sigma = \begin{pmatrix} 66.7 - 40 & 0 & 0 \\ 0 & -33.3 - 40 & 0 \\ 0 & 0 & -33.3 - 40 \end{pmatrix} = \begin{pmatrix} 26.7 & 0 & 0 \\ 0 & -73.3 & 0 \\ 0 & 0 & -73.3 \end{pmatrix} $$

| Reading | Calculation | Result |
|---|---|---|
| Normal stress along the fibres | $\sigma_{11}$ | 26.7 kPa |
| Pressure | $-(26.7 - 73.3 - 73.3) \div 3$ | 40.0 kPa |
| Principal stresses | the diagonal, already | 26.7, −73.3, −73.3 kPa |
| Deviator | $\sigma + 40\,I$ | diag(66.7, −33.3, −33.3) kPa |
| von Mises | $\sqrt{1.5 \times (66.7^2 + 33.3^2 + 33.3^2)}$ | 100.0 kPa |

Now let the pressure be 400 kPa instead. The normal stress along the fibres becomes −333 kPa, compression, though the fibres still pull with 100 kPa; the principal stresses become −333 and −433 kPa; and the von Mises stress is still exactly 100 kPa. A picture of von Mises stress would not change at all.

## Carrying stress to the corners

A picture needs a value at every point of a surface, and the simulator has values only at the sample points, eight per brick, with jumps from one brick to the next. Three ways of filling in the gaps:

- **Raw.** Each brick shown with its own value. Honest, and blocky.
- **Averaged to the corners.** Each node takes the mean of the values of the bricks round it, weighted by the tissue each holds, and the picture blends between nodes.
- **Recovered.** A smooth field fitted through the sample-point values of each node's neighbourhood.

### The checkerboard

The pressure is the clearest case. A brick with one mean volume ratio has one pressure, and nothing in the element ties a brick's pressure to its neighbours'. A pattern in which the pressure alternates from brick to brick, high, low, high, like the squares of a chessboard, costs the element almost nothing: it can appear on top of the true pressure and grow where the material is hard to squeeze. It is the **checkerboard**, a spurious pressure mode of elements of this kind, analysed for fluids by [Sani et al. (1981)](../appendix/sources.md#sani1981), who also showed that filtering can recover a usable pressure from such results.

Averaging to the corners is such a filter. An interior node of a regular lattice is shared by eight bricks, and in a checkerboard four of them are high and four low by the same amount. With checkerboard pressures of +5 and −5 kPa and equal volumes, the node's average is

$$ \frac{4 \times 5 + 4 \times (-5)}{8} = 0 $$

In words: at every interior node the alternating part cancels exactly and only the smooth part is left ([proved](../appendix/proofs.md#how-good-is-the-answer)). The simulator also reports what it removed: the **checkerboard** of a brick is its own pressure less the mean of its corners' averaged pressures.

### Why averaging is not enough

Averaging smooths, but it also smears. A node on the top surface of a bent bar, with one brick below it and none above, takes that brick's value, which belongs half a brick inside. With one brick through the depth of a bar, the top and bottom nodes of a cross-section take the same mean of the bricks on either side, and the bending stress, tension above and compression below, averages to nothing.

### Patch recovery

The bricks' sample points are not equally good. Inside an element there are places where the computed rate of change is more accurate than elsewhere, and [Barlow (1976)](../appendix/sources.md#barlow1976) showed that such optimal stress points exist and how to find them for common elements. **Patch recovery** uses that accuracy: at each node, take the **patch** of bricks round it, fit a linear function of position, $c_0 + c_1 X + c_2 Y + c_3 Z$, to the stress values at all their sample points by least squares, each point weighted by the tissue it stands for, and evaluate the fit at the node ([Zienkiewicz & Zhu 1992](../appendix/sources.md#zienkiewicz-zhu-1992a)). Each entry of the stress is fitted the same way. The fit is linear in the data, so the weights are worked out once for a body and each new shape costs a sum.

Two properties make it trustworthy. If the sample-point stresses are themselves a linear function of position, the fit returns that function exactly, whatever the weights, as long as the points are not all in one plane ([proved](../appendix/proofs.md#how-good-is-the-answer)); so a uniform stress, or one that changes steadily, is never distorted. And on regular meshes the recovered values at nodes are more accurate than the raw ones: Zienkiewicz and Zhu report one order of accuracy more for linear elements in one- and two-dimensional tests. That claim is taken from their abstract and has not been measured on this model.

The simulator recovers the deviator of the stress and the fibre tensions this way. The pressure is averaged to interior nodes, which cancels the checkerboard; at a node on the boundary the patch is extended inward and a linear fit to the bricks' pressures is evaluated there, which, on a bar four bricks across bent by a load at its end, brings the bending moment of the recovered stress through a cut from 2.9 % to 0.1 % of the load's.

Another route is to recover the deformation gradient $F$ at the nodes and then evaluate the material law there, so that the recovered stress is one the law can produce. The simulator does not do this; it recovers the stress itself.

## The error map

Recovery gives two stresses at every sample point: the raw one, $\sigma_h$, and the recovered field interpolated there, $\sigma^*$. Where the bricks are fine enough for the stress the two agree; where they are too coarse they differ. Their difference is an estimate of the error:

$$ \eta_e^2 = \sum_g V_g\,\big\|\sigma^*(X_g) - \sigma_h(X_g)\big\|^2 $$

In words: **for each brick, the squared difference between the recovered and the raw stress at its sample points, each weighted by the tissue volume $V_g$ it stands for.** This is the **Zienkiewicz–Zhu error indicator**, chosen because it is cheap enough to compute in any finite element program and still estimates the error well, both overall and brick by brick ([Zienkiewicz & Zhu 1987](../appendix/sources.md#zienkiewicz-zhu-1987)). With a recovery that is more accurate than the raw stress, the estimate approaches the true error as the bricks shrink ([Zienkiewicz & Zhu 1992b](../appendix/sources.md#zienkiewicz-zhu-1992b)). The simulator reports it per brick as a root-mean-square stress, $\sqrt{\eta_e^2/V_e}$, and for the whole body as one relative number, $\sqrt{\sum\eta_e^2}\big/\sqrt{\sum\int\|\sigma^*\|^2}$. A map of it says where to look harder, and, in [Bricks of two sizes](refinement.md), where to make the bricks smaller.

## The most accurate forces, and checking a picture

Not every force is computed with the error of a stress. Two are better.

- **Reactions.** The force with which a held node holds the body is the force the solver balances there, the sum of what the bricks round it exert. It is as accurate as the balance itself, and it is what the stress through any cut must add up to.
- **Contact pressures.** Where bodies touch, the contact force on each surface point is part of the solver's answer ([Tissues that touch](../tissue/contact.md)). It too is a balanced force, but only at the points where contact is sampled: on a coarse surface, a pressure carried by a patch of tissue may be reported as a spike on a few points.

They give a check on any stress picture. Cut a body in two with a plane. The part beyond the cut is in balance, so the traction $\sigma\mathbf n$ over the cut, added up, must equal the load on that part, and its moment must equal the load's moment. A picture whose stress does not carry the load through every cut is wrong somewhere, however smooth it looks.

## A worked example: the force through a cut

The rubber bar of the chapter on [bricks](../tissue/elements.md), 60 mm by 10 mm square, clamped at the wall and loaded with 0.05 N at its free end, on the simulator's bricks two across (5 mm). Cut it 30 mm from the wall. The part beyond the cut carries the 0.05 N load, whose moment about the middle of the cut is $0.05 \times 30 = 1.50$ N·mm (1.495 N·mm on the bent bar, whose end has moved slightly towards the wall).

| Stress used | Downward force through the cut | Bending moment at the cut | Share of the load's moment |
|---|---|---|---|
| Patch recovery | 0.0493 N | 1.484 N·mm | 99.2 % |
| Averaged to the corners | 0.0501 N | 0.788 N·mm | 52.7 % |

Both carry the load's force. Only the recovered stress carries its moment: averaging has smeared the bending stress, tension above and compression below, toward zero at the top and bottom faces. The error indicator for the bar is 52 %, and it says the same thing: two bricks across are too few for the bending stress.

## Try it

**Reading a bar.** The bar of the worked example. The quantity is coloured on its surface and on a lengthwise cut through its middle; the purple line marks the cut where the force is checked.

<kenoma-lab name="stress-recovery"></kenoma-lab>

1. **Check the worked example.** With bricks 5 mm across and the check 30 mm from the wall (0.5 of the length), the readouts give 0.0493 N and 1.484 N·mm through the cut from patch recovery, 0.0501 N and 0.788 N·mm from averaging, against 0.05 N and 1.495 N·mm.
2. **See the checkerboard.** Show the pressure raw, one value per brick. Each brick has its own colour, and the readouts put the part that alternates from brick to brick at 0.69 kPa (root mean square) against a largest brick pressure of 5.7 kPa. Switch to averaged and to patch recovery: what is left is smooth.
3. **Predict, then check.** With one brick across (10 mm), what will the averaged stress carry through the cut? Every node is on the top or the bottom face and takes the mean of the bricks on either side: no bending moment at all. The readouts say 0.000 N·mm averaged, and 0.795 N·mm, 53 % of the load's, from patch recovery. The error indicator is 79 %.
4. **Refine.** Three bricks across: the error indicator falls to 34 %, the recovered moment is 1.469 N·mm (98.2 %) and the averaged one 1.127 N·mm (75 %).
5. **Read the error map.** Show the recovery error. Each brick is coloured by its own root-mean-square difference between the recovered and the raw stress, in kPa; it is the indicator of the readouts, 79 %, 52 % and 34 % of the stress for one, two and three bricks across, brick by brick.
6. **Squeeze harder.** Raise the bulk modulus from 10 to 2,000 times the shear modulus, with two bricks across. The bar keeps its volume more tightly, the alternating pressure grows from 0.55 to 0.69 kPa, and the recovered force and moment through the cut hardly change (0.0494 N and 1.478 N·mm against 0.0493 N and 1.484 N·mm).

**Which stress.** A block of muscle 60 mm long and 20 mm square, its fibres along it, clamped at both ends, half activated and pressed on its belly by a pad. Every measure of this chapter can be shown, raw, averaged or recovered, on its surface and on a cut.

<kenoma-lab name="stress-inside"></kenoma-lab>

1. **The fibres.** The lab opens on the active fibre stress, recovered, on a lengthwise cut: 71 to 154 kPa. The mean nominal active fibre stress is 121 kPa against the peak stress times the activation, 150 kPa, because the fibres are not all at their best length. The pull through the cut plane from the recovered stress is 54.7 N against the solver's 54.1 N on the far clamp: the stress picture carries the clamp's force.
2. **The pressure.** Show the pressure: −30 to −54 kPa, negative everywhere. The fibres pull with about 120 to 155 kPa, and their part of the stress, $t(\mathbf a\otimes\mathbf a - \tfrac13 I)$, pushes with $t/3$ across them. The block's sides are free, so the stress across the fibres must stay near zero, and the pressure takes the value $-t/3$ that cancels it: about −40 to −50 kPa here, far more than the pad's squeeze.
3. **Predict, then check.** Show von Mises stress. What will it show? 125 to 159 kPa: almost exactly the fibre tension, because the deviator of $t(\mathbf a\otimes\mathbf a - \tfrac13 I)$ has a von Mises stress of $t$. It sees neither the negative pressure nor that the stress runs along the fibres.
4. **The principal stresses.** Show the largest principal stress: 121 to 157 kPa, the same range as the normal stress along the fibres. The greatest tension in this block is along its fibres, and the short lines drawn on a cut across the fibres show its directions. The smallest principal stress, −19 to +5.5 kPa, is the squeeze across them.
5. **Switch the muscle off.** Set the activation to zero. The active fibre stress vanishes, the passive fibre stress is 2 to 14 kPa, and the pressure now runs from −6.9 to +1.2 kPa: without the fibres' pull, the pad's squeeze shows.

## Check against measurement

**Fibre stress.** The force a muscle makes per unit of its physiological cross-section is its **specific tension**, the measure a nominal fibre stress is compared with. A systematic review of whole human muscle in life put its quality-weighted median at 26.8 N/cm² (interquartile range 20–43 N/cm²), and that of the elbow flexors at 53.4 N/cm² ([Persad et al. 2024](../appendix/sources.md#persad2024)). In the simulator's arm lifting 2 kg, solved with a tissue without mass or rate dependence, the mean nominal active fibre stress of the four elbow flexors, divided by their activation, is mostly 300–550 kPa (30–55 N/cm²): near the elbow-flexor value, which is what the model's specific tension of 50.8 N/cm² was fitted to.

**Pressure.** Pressure inside a muscle can be measured with a catheter. In the biceps, intramuscular pressure rises nearly in proportion to the load held at the wrist, though by amounts that differ between people and between places in one muscle ([Körner et al. 1984](../appendix/sources.md#korner1984-imp)). The simulator's pressure is not that quantity: its tissue has no fluid, and a fibre tension $t$ alone puts $-t/3$ into its pressure, so it reads negative where the fibres pull. A comparison needs a model of the fluid in muscle.

**Contact.** In the arm's curl, the contact pressures on bone appear on a few surface points at a time, at up to 7 MPa: forces that balance correctly, on too few points to make a pressure field.

## Stress at a body's surface

**What the reader needs first:** at the surface of an embedded body, the recovered stress used to be spoiled by a pressure no load asked for, and making the bricks smaller did not cure it. The cause was found and the fix is now built: each aggregate of bricks keeps one volume rule. On a test with an exact answer the error now falls as the bricks shrink. The arm's own bricks are still too coarse for a vein's channel, so there the model still reads the push on a wall from the term that pushes.

A body built [from its surface](../tissue/bodies-from-surfaces.md) has a skin of bricks that the surface cuts. Many of their corners lie outside the tissue. Left free, such corners slide and the body loses pull, so the arm **ties** them: each follows the bricks wholly inside the body next to it, as if those bricks were carried on outward. A whole brick together with the cut bricks tied to it is called an **aggregate**.

**The test.** A vein's channel through a tube of muscle ground substance has an exact answer, Lamé's solution. With the outside pressed, the channel's wall is a **free surface**, and the push across it must be zero. On bricks 0.75 mm across, the recovered push on the wall is wrong by 0.15 of the load with the corners free. With them tied and one volume rule per brick, as the arm's were, it is wrong by 0.36 to 0.43 of the load at every size from 1.5 mm down. The tying follows [Badia, Verdugo & Martín (2018)](../appendix/sources.md#badia2018-aggregated-unfitted).

**Where the error is.** Split the push into its pressure and the rest of the stress, the deviator. On 0.75 mm bricks the deviator's error is 0.137 of the load tied and 0.132 free, nearly the same. The pressure's is 0.234 tied and 0.015 free, and with ties it grows as the bricks shrink. The ties spoil the pressure only.

**Why.** A tied cut brick has no corners of its own to move: its shape is set by the aggregate. But it still has its own rule for keeping its volume, one per brick. An aggregate therefore has more volume rules than corners free to meet them. This is the trouble of [locking](../tissue/elements.md#a-brick-that-must-keep-its-volume-locks) in a new place. In tissue whose bulk modulus is thousands of times its shear modulus, the small leftover volume changes are multiplied into a large pressure that no load asked for. In the words of [Bricks that can curve](higher-order.md), the pairing of tied corners with one pressure per cut brick fails the **inf–sup condition** near the surface: there are pressure patterns there that the corners do not feel.

The ties hold that pressure with hidden forces of their own, one on each tied corner. These **tie reactions** add up to no force and no turning moment, and they do no work on any motion the ties allow. So the body still balances, the force through a cut deeper inside is still right, and the energy books still close. The surface, though, is quietly being pushed. The stress read there includes that push, and a better fit through the same sample points cannot remove it. Fitting only the whole bricks does not help either, because the whole bricks next to the surface carry the same wrong pressure.

**Two checks** that this is the cause, made in a two-dimensional copy of the test with bricks down to a twentieth of the channel's radius:
- With an easily squeezed material (Poisson's ratio 0.3), the tied surface's error falls steadily, to 0.047 of the load.
- With the muscle's near-incompressibility and one volume rule per aggregate instead of per brick, it falls to 0.035, where one rule per brick stays near 0.39. The tie reactions drop to about a tenth.

**The fix.** It is the step the simulator already takes for each brick ([one volume ratio for each brick](../tissue/elements.md#one-volume-ratio-for-each-brick)), taken once more: one volume ratio for each aggregate. The aggregate's volume is the sum of its bricks' tissue volumes, and one volume energy is charged on it. Its forces and stiffness are that energy's exact derivatives, so the energy books still close. The same choice was made when the tying method was carried over to flows that keep their volume ([Badia, Martín & Verdugo 2018](../appendix/sources.md#badia2018-mixed-aggregated)). The arm's bodies are now built this way.

**What it gives.** On the tube, the free wall's error now falls with every halving: 0.60, 0.42, 0.23, 0.17 and 0.11 of the load on bricks of 2, 1.5, 1, 0.75 and 0.5 mm, close to the free corners' 0.58, 0.36, 0.21, 0.15 and 0.10. With one rule per brick it was 0.39 on 0.5 mm. The pressure's part of the error falls to 0.01 (it was 0.31), and the tie reactions to a tenth of what they were.

**What it costs.** Near the surface the bodies are a little softer, because the extra volume rules had been stiffening the cut layer. A spindle-shaped muscle on 7.5 mm bricks, tied, pulls 0.85 of its one-dimensional muscle with one rule per aggregate, against 0.93 with one per brick; on 5 mm bricks 0.93 against 0.94, and the two agree as the bricks shrink. So part of the old agreement on coarse bricks came from the fault, and the check that asked for it now fails ([what this model leaves out](#what-this-model-leaves-out)). The arm's 2 kg curl meets its checks with the new rule. Its solver took about a tenth more iterations.

**A second reading.** Wherever the push on a surface is known (zero on a free surface, the vein's pressure on its wall), impose it and read the rest of the stress, such as the stress along the wall, from the deviator. This is how constrained patch recoveries treat boundaries ([Ródenas et al. 2007](../appendix/sources.md#rodenas2007-sprc); on fixed grids, [Nadal et al. 2013](../appendix/sources.md#nadal2013-cgfem)). It is built as a check. On the tube it converges with or without the fix, but on these bricks it is the less accurate reading: along the free wall it is wrong by 0.29 of the load on 0.75 mm bricks, where the recovered stress with one rule per aggregate is wrong by 0.13. Two parts of the deviator enter it, and their errors add.

**What the model does now.** In the arm at rest, the push read on the free walls of the veins' channels is 42 to 68 mmHg (root mean square) on bricks of 8 to 4 mm, against 61 to 112 mmHg with one rule per brick. Neither falls steadily: bricks of 4 to 8 mm cannot resolve a vein's channel 2 to 4 mm across. So the pressure a vein feels is still read from the vein's own term in the balance, the channel's contact pressure, which is exact up to the solver's tolerance, and stress pictures at a body's surface are still pictures, not readings.

## What this model leaves out

- **Recovering the deformation and evaluating the law.** The simulator recovers the stress itself. Recovering $F$ and putting it through the law would give a recovered stress the material can actually carry.
- **Stress in cut cubes.** At the edge of an [embedded](../tissue/bodies-from-surfaces.md) body, most cubes are partly empty, and sample points in nearly empty eighths are left out of the fit. With the outer corners tied and one volume rule per aggregate, as the arm's bodies now are, the push recovered on a free surface that cuts its cubes falls with every halving, to 0.11 of the load on 0.5 mm cubes ([Stress at a body's surface](#stress-at-a-bodys-surface)). The arm's cubes are far coarser than a vein's channel, so stress shown at the surface of an arm body is still not a reading.
- **Bodies softer near their surface on coarse cubes.** With one volume rule per aggregate, a tied spindle on 7.5 mm cubes pulls 0.85 of its one-dimensional muscle, 0.93 on 5 mm: the check that a tied body pulls alike on coarse and fine cubes, met before only with one rule per brick, fails.
- **Refinement where the map says.** The error map points to where bricks are too coarse; [Bricks of two sizes](refinement.md) refines them.
- **Raw values on the surface of a recording.** A recorded run of the arm keeps, for every frame, the recovered stresses at the surface and, inside, both the recovered values at the bricks' corners and each brick's raw value. The desktop's replay colours a cut through a muscle by either, but its surface shows recovered values only. The arm's present curl, run with the tissue's weight, inertia and relaxing materials, writes such a file of about 8.6 MB.

## Summary

- The simulator computes stress at the sample points of each brick; the Cauchy stress $\sigma = PF^{\mathsf T}/J$ is symmetric for its laws.
- For tissue, show the fibre stress (active and passive), the pressure and the principal stresses. von Mises stress ignores the pressure and has no direction; it is only a measure of the deviator's size.
- One pressure per brick can alternate in a checkerboard; averaging to interior nodes cancels it exactly.
- Patch recovery fits a linear field to the sample points round each node and reproduces any linear stress exactly; the difference between the recovered and the raw stress is an error map.
- The force and moment through a cut must equal the load beyond it: a check any stress picture can be held to.
- At an embedded body's surface, tied corners and one volume rule per brick spoil the pressure, whatever the brick size; one rule per aggregate, now the arm's, fixes it. The arm's bricks still cannot resolve a vein's channel, so the push on a vein's wall is read from the vein's own term.

**Next:** the error map shows where bricks are too coarse. [Bricks of two sizes](refinement.md) makes them smaller only there.
