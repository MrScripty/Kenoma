# Bending a sheet, and why thin bricks refuse to

**The question.** How stiff is a thin sheet in bending, and what goes wrong when a simulator builds it from bricks?

The [last chapter](membranes.md) treated a sheet as a membrane that stores energy only by stretching. That is nearly true, and the word "nearly" matters twice. A sheet with no bending stiffness at all has no shape when it is slack, so a small bending stiffness is needed. And a sheet made of the simulator's ordinary bricks has far more bending stiffness than the real sheet, for two separate reasons: a brick may be too thick, and a brick that is thin enough may still refuse to bend. Either turns a soft sheet into a stiff plate that the muscle under it cannot push out of the way.

By the end you will be able to compare the bending and stretching stiffness of a sheet, work out how much too stiff a thick layer is, and recognise the locking of thin bricks and its cures.

## Bending stiffness grows as the cube of thickness

Bend a strip of sheet $t$ thick into a gentle curve of radius $R$. Its middle surface keeps its length. The material a height $y$ above it is stretched by the fraction $y/R$, and the material below it is squeezed by the same amount. The curvature of the strip is $\kappa = 1/R$, so the strain at height $y$ is $\kappa\,y$ and the stress is $E\,\kappa\,y$, with $E$ the sheet's Young's modulus.

The moment that holds the bend, for each unit of the strip's width, is the stress times its lever arm $y$, added up through the thickness:

$$ m = \int_{-t/2}^{t/2} E\,\kappa\,y \cdot y\;dy = E\,\kappa\,\frac{t^3}{12} = D\,\kappa \qquad\text{with}\qquad D = \frac{E\,t^3}{12} $$

In words: **the moment needed to bend a sheet is its bending stiffness $D$ times its curvature, and $D$ grows as the cube of the thickness.** $D$ is in newton metres (N·m per metre of width). It is the [area moment of inertia](../tissue/elements.md) of a strip one unit wide, $t^3/12$, times Young's modulus. A wide sheet cannot narrow on its stretched side, which raises $D$ by a factor $1/(1 - \nu^2)$, with $\nu$ Poisson's ratio; for tissue that keeps its volume the factor is 4/3.

Stretching the same sheet in its plane takes a force $E\,t$ for each unit of width and each unit of strain: the stiffness grows only as the thickness. So

$$ \frac{D}{E\,t} = \frac{t^2}{12} $$

In words: **halve a sheet's thickness and it becomes half as stiff to stretch but eight times less stiff to bend.** That is why thin sheets act by tension.

## The arm's sheets bend easily

The deep fascia of the forearm is about 0.7 mm thick ([Pirri et al. 2021](../appendix/sources.md#pirri2021)). With the 102 MPa of fascia lata along its fibres ([Bonaldi et al. 2023, Table 1](../appendix/sources.md#bonaldi2023)):

- in its plane, $E\,t = 102 \times 0.7 = 71$ N per mm of width, for each unit of strain;
- in bending, $D = 102 \times 0.7^3 \div 12 = 2.9$ N·mm.

A slab of relaxed muscle 30 mm thick, with the shear modulus of 5.2 kPa measured in the relaxed biceps ([Eby et al. 2015, Table 1](../appendix/sources.md#eby2015)) and so $E = 3\mu = 15.6$ kPa, has $E\,t = 0.47$ N/mm and $D = 0.0156 \times 30^3 \div 12 = 35$ N·mm. In its plane the fascia is 150 times as stiff as the belly it wraps; in bending it is a twelfth as stiff. The sleeve holds the belly's girth by tension and lets it bow.

## A thick layer is too stiff by the cube of its thickness

This is the first way to go wrong, and the simulator's arm has it.

The brachialis has a thin sheet of tendon on its outer face, its aponeurosis, onto which its fibres run. Human aponeuroses of the calf were 0.40 to 0.57 mm thick, with a modulus across their fibres of 0.4 to 2.3 MPa ([Shan et al. 2019](../appendix/sources.md#shan2019)). The tissue arm is built on a lattice of 8 mm cubes, and it makes the brachialis aponeurosis out of whole cubes: every cube of the belly's distal 75 mm whose centre lies within 1.5 cubes, 12 mm, of the outermost cube centre of its cross-section, on the side away from the humerus. The rule reaches 12 mm deep, one or two layers of cubes, and the cubes it selects are given the tendon's law with the ground substance of a published biceps model, a shear modulus of 50 kPa ([Blemker et al. 2005, Table 2](../appendix/sources.md#blemker2005)). On the brachialis it selects 13 cubes, most of them cut by the muscle's surface, holding 1.0 cm³ of tissue: a strip one or two cubes wide whose outer corners move with the whole cubes beside them. The worked example below is the arithmetic of a slab of the rule's depth; the arm's strip is not quite such a slab.

## A worked example

Compare the bending stiffness across the fibres, per metre of width, of the model's layer and of a real aponeurosis. Take $E = 3 \times 50$ kPa $= 150$ kPa for the model's tissue across its fibres, and 1 MPa, inside the measured range, for the real one.

| Layer | Calculation | $D$ |
|---|---|---|
| Model, one cube, 8 mm | $150{,}000 \times 0.008^3 \div 12$ | $6.4 \times 10^{-3}$ N·m |
| Model, two cubes, 16 mm | $150{,}000 \times 0.016^3 \div 12$ | $5.1 \times 10^{-2}$ N·m |
| Real, 0.5 mm | $1{,}000{,}000 \times 0.0005^3 \div 12$ | $1.0 \times 10^{-5}$ N·m |

The model's layer is $6.4 \times 10^{-3} \div 1.0 \times 10^{-5} = 600$ to $5.1 \times 10^{-2} \div 1.0 \times 10^{-5} = 5{,}000$ times too stiff to bend across its fibres, although its material is softer than the real one. The cube of the thickness did it: $(8 / 0.5)^3 = 4{,}096$. With the lower measured modulus, 0.4 MPa, it is 2.5 times worse again.

A layer that cannot bow cannot let the muscle under it thicken. Measured by ultrasound in 8 adults, the fibres of the brachialis lie at 9.0 ± 2.0° to its tendon when it is relaxed, and at 24.7 ± 2.4° when it pulls with all its strength at a right angle of the elbow; the muscle thickens ([Herbert & Gandevia 1995](../appendix/sources.md#herbert1995)).

The tissue arm's brachialis does not behave so. Measured as Herbert measured it, against the humerus in the plane through the middle of the belly, it lies at 8.5° in the pose of the atlas, but at 17° relaxed at 80–90° of elbow bend: the slack body bunches as the elbow bends, where the living muscle's angle was not seen to change with the elbow's; the authors later found that the relaxed angle does change with the elbow's, by an amount too small for that study to see ([Thom et al. 2017](../appendix/sources.md#thom2017)). Fully active at a right angle it lies at 19.4°, and it thins where the living muscle thickens.

The stiff layer is not the cause. Two changes were tried, and neither helped:

- the layer cut to one layer of cubes, soft across its fibres;
- the layer replaced by a sheet of the measured stiffness, 0.5 mm thick, 200 MPa along its fibres and 1 MPa across, embedded in the muscle's surface.

Each leaves the brachialis thinning by 5 to 7 % at an activation of 0.3, and its angle unchanged. What does change it is the sleeve over the flexors, the brachial fascia. Bonded over their free surfaces, it brings the relaxed angle to 9.3° and lets the brachialis thicken, from 25.0 to 28.2 mm. But it costs 18 to 47 % of the muscles' pull, because a bonded sleeve resists the shortening that a real, sliding one allows.

## A thin brick refuses to bend

So make the layer thin. This is the second way to go wrong, and it is less obvious.

A brick is a box whose edges stay straight ([Cutting a body into bricks](../tissue/elements.md)). Bend a single brick, one through the thickness of a sheet, by turning its two end faces towards each other. Its top edge must lengthen and its bottom edge shorten, and the brick does that. But a straight-sided box whose end faces have turned towards each other is also sheared: its end faces are no longer square to its top and bottom. A real bent strip has no such shear. The brick stores energy in it all the same, and that energy is charged at the shear modulus over the whole length of the brick. The longer the brick is beside its thickness, the more of its energy goes into this false shear and the less it bends. This is **shear locking**: a stiffness that comes from the shape of the element, not from the material.

The size of it follows from comparing two energies for the same turn of the brick's end faces. The bending energy grows as $t^3/\ell$, with $\ell$ the brick's length; the false shear is a fixed strain over the brick's whole volume, so its energy grows as $t\,\ell$. Their ratio is $(\ell/t)^2$, and once the false shear dominates, the share of the true deflection a long thin brick reaches falls as

$$ \frac{\delta_\text{bricks}}{\delta_\text{true}} \propto \left(\frac{t}{\ell}\right)^2 $$

In words: **double the brick's length for the same thickness and it bends about four times less.** The averaged volume ratio of [Cutting a body into bricks](../tissue/elements.md) does nothing about it: it cures a fault in how the brick keeps its volume, and this fault is in how it changes shape.

The same averaging has a second effect when one brick is all there is through the thickness. Bent, the brick's stretched side gains volume and its squeezed side loses as much; one volume ratio for the whole brick sees no change. A real sheet that keeps its volume must instead thicken on its squeezed side and thin on its stretched side, which costs shape energy. Work it out for small strains, with the material held from moving across the sheet's width. The real strip has strains $\kappa y$ along it and $-\kappa y$ through it, and stores $2\mu\kappa^2y^2$ for each unit of volume. The brick can only have $\kappa y$ along it and stores $\tfrac23\mu\kappa^2y^2$ (our arithmetic). A brick as thick as it is long is therefore too soft in bending, by up to three times, while a brick much longer than it is thick is far too stiff. Neither gives the right answer except by accident.

## Try it

The sheet is clamped to the wall on the left and loaded at its free end. It is one brick thick and one brick wide, and its nodes cannot move across its width, so it bends as a slice of a wide sheet. Whatever the thickness, the load is chosen so that beam theory bends the free end by 3 mm: the purple curve.

<kenoma-lab name="thin-brick-locking"></kenoma-lab>

1. **The fascia brick.** Set the thickness to 1 mm, with 8 bricks of 8 mm, the arm's cells: a brick 8 times as long as it is thick. The free end moves 0.18 mm, 6.1 % of beam theory's 3 mm.
2. **Predict, then check.** Before trying: at 2 mm thick, how far? By the $(t/\ell)^2$ law, about four times as far in share. The bricks reach 22.9 %, from 6.1 %: 3.8 times.
3. **Refine along the sheet.** Keep 2 mm and choose 16 bricks of 4 mm. The share rises to 74 %, the same as 8 bricks gave at 4 mm thick: it depends on the brick's length over its thickness and on nothing else.
4. **The other side.** Set 8 mm thick with 8 bricks, a brick as long as it is thick: the free end moves 1.70 times as far as beam theory, too soft. With 16 bricks, half as long as it is thick, 2.48 times. One averaged volume ratio through the thickness lets the sheet bend without keeping its volume, and the share climbs towards the factor of three worked out above.
5. **Volume at every point.** Choose the volume ratio at each sample point. At every thickness the sheet barely moves: 2 to 5 % of beam theory. That is volume locking, the fault of [Cutting a body into bricks](../tissue/elements.md), on top of shear locking.
6. **Watch it.** Press **Play**: the load rises from zero.

## A thin sheet in an 8 mm brick

The fascia is 0.7 mm thick and the arm's cells are 8 mm, a brick 11 times as long as it is thick. The laboratory's 1 mm sheet on 8 mm bricks reached 6.1 %; by the $(t/\ell)^2$ law, 11 instead of 8 gives $6.1\% \times (8/11)^2 = 3.2\%$. A fascia built that way would bend with $2.9 \div 0.032 \approx 90$ N·mm in place of its 2.9 N·mm: two and a half times as stiff as the 30 mm belly under it.

## The cures

- **Elements made for thin sheets.** A **solid-shell element** is a brick, one through the thickness, whose strains are interpolated in a way that removes the false shear: assumed strains and added strain modes ([Hauptmann & Schweizerhof 1998](../appendix/sources.md#hauptmann1998)) or fewer sample points with a stabilising term ([Reese 2007](../appendix/sources.md#reese2007)). **Shell elements** describe the sheet by its middle surface alone and treat bending directly; low-order shells that let the normal tilt need a mixed interpolation of the shear for the same reason ([Bathe & Dvorkin 1985](../appendix/sources.md#bathe-dvorkin-1985)). Shells whose normal stays square to the surface need a surface that is smooth across element edges, which splines give ([Kiendl et al. 2009](../appendix/sources.md#kiendl2009); [Buganza Tepole et al. 2015](../appendix/sources.md#tepole2015) used them for skin and heart valves) and so do subdivision surfaces on triangles ([Cirak et al. 2000](../appendix/sources.md#cirak2000)). Only the bibliographic records of most of these were checked for this book.
- **A membrane with a hinge.** Build the sheet from flat triangles that store only stretch, and add an energy at each edge between two triangles that grows with the angle between them. Graphics has used such discrete shells for cloth and leaves ([Grinspun et al. 2003, abstract](../appendix/sources.md#grinspun2003)). For two flat strips of length $\ell$ meeting at a small angle $\theta$, spreading the bend over one strip's length gives a curvature $\theta/\ell$ and an energy per unit width $\tfrac12 D\,\theta^2/\ell$ (our arithmetic). Its $D$ can be set to the sheet's own few newton millimetres, or lower, as the small regularising stiffness the last chapter needed.

## What this model leaves out

- **The sheet's own law.** The laboratory's sheet is rubber, to make the bricks' fault plain. The fascia's fibres make it far stiffer along them than across, and stiffer in tension than in bending: [Fabrics: two families of fibres](fabrics.md).
- **Large bends.** The deflections here are small. A fold of fascia a few millimetres long is a large bend, and needs the hinge's full angle, not its small-angle form.
- **Contact between the sheet and the muscle.** A sheet is useful only when it presses on what it wraps: [Surfaces that touch everywhere](surface-contact.md).
- **A shell in the simulator's arm as built.** The arm's fascia is a membrane, with no bending at all ([Sheets that only pull](membranes.md)); its elbow capsule is made of bricks two through the thickness. Embedded membranes, sheets whose corners are points inside the cubes of a muscle, exist for the brachialis aponeurosis as an option.

## Summary

- A sheet's bending stiffness is $D = E\,t^3/12$ per unit width; its stretching stiffness is $E\,t$. Their ratio is $t^2/12$.
- The arm's fascia is 150 times as stiff as a muscle belly to stretch and a twelfth as stiff to bend: it acts by tension.
- A layer built thicker than the real sheet is too stiff to bend by the cube of the ratio of thicknesses: a slab of the depth the tissue arm's rule gives its brachialis aponeurosis, 8 to 16 mm, is 600 to 5,000 times too stiff across its fibres. Thinning the arm's aponeurosis changed nothing measurable; the bonded fascia, not the aponeurosis, decides the muscle's shape.
- A brick one through a sheet's thickness locks in shear: its share of the true deflection falls as $(t/\ell)^2$, 6 % at 8 times as long as thick. The averaged volume ratio does not cure it, and makes a brick as long as it is thick too soft.
- Solid-shell elements, shells, or membranes with a hinge energy bend correctly.

**Next:** the fascia is not rubber but a fabric of fibres that pull in two directions: [Fabrics: two families of fibres](fabrics.md).
