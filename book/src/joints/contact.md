# Cartilage in contact

**The question.** Two bones, each with a layer of cartilage, are pressed together. How hard do they push back?

The answer is the joint force that a hinge could never report, and it is what stops the bones of a joint from passing through each other. A simulator needs a rule that turns the positions of two joint surfaces into a force on each bone, and the rule must be cheap enough to apply thousands of times and must not create or destroy energy.

By the end you will be able to find the pressure in a squeezed layer of cartilage, add it up into a contact force for a ball pressed on a flat layer, and say why that force must be the slope of a stored energy.

## A soft layer on a hard bone

Press a fingertip into a thin rubber mat lying on a table. The mat gives a little under the finger and nowhere else. Press harder and it gives more, over a wider patch. The table does not give at all.

Cartilage on bone behaves in the same way. The simulator treats the bones as rigid and lets only the cartilage layers be squeezed, as the elbow model it follows does ([Rahman et al. 2018, section 2](../appendix/sources.md#rahman2018mcl)).

Two words measure what happens.

- **Pressure**, $p$, is the force on each unit of area of a surface, pushing square to it. It is a stress ([Tendon: a stiff spring in series](../muscle/tendon.md)), measured in pascals. One megapascal (MPa) is one newton on each square millimetre.
- **Overlap**, $d$, is the depth by which the two joint surfaces would pass into each other at one place if neither gave way, in metres. The simulator keeps the undeformed shapes of [the last chapter](surfaces.md) and lets them overlap. The overlap is how much the cartilage there has been squeezed. Where the surfaces are apart there is no overlap, and the distance between them is the **gap**.

## A bed of springs

Imagine the cartilage as a great many separate springs standing side by side on the bone, like the springs of a mattress. Each spring stands for a small patch of the layer. Where the surfaces overlap by $d$, the spring there is shortened by $d$ and pushes back. Springs outside the overlap are untouched. This picture is called an **elastic foundation**.

How hard does one spring push? The squeeze is measured, as for a tendon, by strain: the shortening as a fraction of the unsqueezed thickness $h$ of the layer, $d/h$. The pressure is in proportion to it:

$$ p = S\,\frac{d}{h} $$

In words: **pressure equals the layer's stiffness against squeezing, multiplied by the overlap as a fraction of the thickness.** Here $h$ is the thickness of the two cartilage layers together, in metres, because the overlap is shared between them, and $S$ is a stiffness of the material, in pascals. A thin layer is stiffer than a thick one for the same overlap, because the same overlap is a larger strain.

This is the law used for the cartilage of the knee by [Bei and Fregly 2004, equation 1](../appendix/sources.md#bei2004) and for the elbow by [Rahman et al. 2018, equation 3](../appendix/sources.md#rahman2018mcl). The simulator's version is `Foundation` in `crates/biomech/src/joint/contact.rs`.

Dividing the stiffness by the thickness gives one number for a pair of surfaces, the pressure for each metre of overlap:

$$ k = \frac{S}{h} \qquad\text{so that}\qquad p = k\,d $$

## The stiffness of a layer that cannot spread

The stiffness $S$ is not Young's modulus, and the difference is large.

Young's modulus $E$ ([Tendon](../muscle/tendon.md)) describes a strip that is pulled or squeezed along its length and is free to change its width. Squeeze a rubber block between finger and thumb and it bulges at the sides. **Poisson's ratio**, $\nu$ (nu), measures the bulge: it is the sideways strain divided by the lengthways strain, for a block squeezed along its length and free at its sides. A block that keeps its volume has $\nu = 0.5$: squeezed by 1% along its length it must grow by 0.5% in each of the two sideways directions to make up the loss.

A patch of cartilage in the middle of a contact is not free at its sides. Its neighbours are being squeezed too, and the bone it is glued to does not stretch. It cannot bulge. To find its stiffness, let $x$ be the direction through the layer and $y$ and $z$ the two directions along it, and write $\sigma_x, \sigma_y, \sigma_z$ for the stresses and $\varepsilon_x, \varepsilon_y, \varepsilon_z$ for the strains in those directions.

**Step 1: strains from stresses.** Take a material that behaves alike in every direction. A stress along $x$ strains it by $\sigma_x/E$ along $x$, by the definition of Young's modulus, and by $-\nu\,\sigma_x/E$ along $y$ and $z$, by the definition of Poisson's ratio. Stresses along $y$ and $z$ do the same in turn, and the effects add:

$$ \varepsilon_x = \frac{\sigma_x - \nu\,(\sigma_y + \sigma_z)}{E} \qquad \varepsilon_y = \frac{\sigma_y - \nu\,(\sigma_x + \sigma_z)}{E} $$

**Step 2: no bulging.** The patch cannot spread, so $\varepsilon_y = 0$. The two sideways directions are alike, so $\sigma_z = \sigma_y$. The second equation becomes $\sigma_y - \nu\,(\sigma_x + \sigma_y) = 0$, which gives

$$ \sigma_y = \frac{\nu}{1 - \nu}\,\sigma_x $$

In words: holding the sides in takes a sideways stress, and for $\nu$ near 0.5 it is nearly as large as the squeeze itself.

**Step 3: put it back.** Substitute into the first equation:

$$ \varepsilon_x = \frac{\sigma_x}{E}\left(1 - \frac{2\nu^2}{1-\nu}\right) = \frac{\sigma_x}{E}\,\frac{1 - \nu - 2\nu^2}{1 - \nu} = \frac{\sigma_x}{E}\,\frac{(1+\nu)(1-2\nu)}{1-\nu} $$

The last step uses $1 - \nu - 2\nu^2 = (1+\nu)(1-2\nu)$, which multiplying out confirms. Turned round,

$$ \sigma_x = S\,\varepsilon_x \qquad\text{with}\qquad S = \frac{(1-\nu)\,E}{(1+\nu)(1-2\nu)} $$

In words: the stiffness of a layer that cannot spread is Young's modulus multiplied by a factor that grows without limit as Poisson's ratio approaches one half.

Models of cartilage in contact give it a Poisson's ratio close to one half, to stand for its response to a load that lasts a short time ([Bei and Fregly 2004, section 3.1](../appendix/sources.md#bei2004)): squeezed quickly, the layer very nearly keeps its volume. A published model of the elbow uses $E = 0.7$ MPa and $\nu = 0.495$ ([Rahman et al. 2018, section 2](../appendix/sources.md#rahman2018mcl), who take the two values from earlier studies that were not read for this book). The factor is then $0.505 \div (1.495 \times 0.01) = 33.8$, and $S = 23.6$ MPa: a layer that is soft when free to bulge is more than thirty times stiffer where it cannot. The elbow of this book uses other values. In eight elbows from donors, pressed along the forearm with up to 1000 N, the joint's measured stiffness was matched by a model of each elbow whose cartilage had $\nu = 0.4$ and, best, $E = 6$ MPa ([Kahmann et al. 2023](../appendix/sources.md#kahmann2023)). The factor is then $0.6 \div (1.4 \times 0.2) = 2.14$, and $S = 12.86$ MPa. The two pairs give similar answers to a squeeze, $S$ within a factor of two, from Young's moduli almost nine-fold apart.

For the thickness the model adds the mean thickness of the two layers of each pair, measured in 20 elbows of elderly donors ([Miyamura et al. 2019, Results](../appendix/sources.md#miyamura2019)): 0.96 mm on the trochlea and 0.91 mm in the notch of the ulna, 1.87 mm together; 1.08 mm on the capitellum and 0.77 mm in the dish of the radius, 1.85 mm together. The pressure for each millimetre of overlap is therefore $12.86 \div 1.87 = 6.88$ MPa between ulna and humerus and $12.86 \div 1.85 = 6.95$ MPa between radius and humerus, about 6.9 MPa for both.

That is the elbow the chapters of this part run. The seated elbow, built beside it as an option ([Surfaces the model builds](surfaces.md)), takes the thickness from Miyamura's regions instead, so that it varies over the joint: on the trochlea 0.82 to 1.12 mm by zone, and 1.06 to 1.40 mm on its lateral ridge and the groove beside the capitellum; in the notch, a coronoid part rising to 2.20 mm at its front outer corner, a bare middle of 0.27 mm and an olecranon part of 0.68 mm; on the capitellum 0.67 to 1.23 mm, and in the dish from 0.73 mm at its middle to 1.10 mm at its rim. Where the olecranon meets the back of the trochlea the two layers then make 1.5 mm, the thickness measured there on MRI of three donated arms ([Erdemir et al., MULTIS](../appendix/sources.md#multis-simtk)). The surfaces' shapes are unchanged; only the layer under them varies.

## From pressure to force

Pressure acts on area. A patch of area $A$ under pressure $p$ is pushed with a force $p\,A$, square to the surface. The direction square to a surface at a point is its **normal**. The contact force between two bones is the sum of these small forces over every patch that overlaps, each along its own normal. On a curved surface the normals point different ways, and the forces add as [vectors](../math/vectors.md).

Nothing in this rule acts along the surface: there is no friction. Published models of the elbow leave friction out because the fluid in a joint makes its surfaces so slippery ([Terzini et al. 2017, contact section](../appendix/sources.md#terzini2017)).

The simulator carries the rule out as follows (`ContactPair` in the same file). One surface of each pair is kept as its smooth shape, which gives the gap at any point by formula. The other surface is replaced by a few hundred points, each standing for a small area. For every point it finds the overlap, the pressure and the force, and adds the forces up. In the elbow the smooth shapes are the trochlea and the capitellum, and the points lie on the notch of the ulna and the dish of the radius.

## A ball on a flat layer

One case can be worked out with pencil and paper: a hard ball of radius $R$ pressed a small depth $\delta$ (delta) into a flat layer. It shows how overlap turns into force, and it tests the simulator.

**Step 1: the overlap at each place.** Measure the distance $\rho$ sideways from the lowest point of the ball. The ball's surface there is higher than its lowest point by some height $z$. The centre of the ball, the point on its surface and the point directly below the centre at the same height form a right-angled triangle with long side $R$ and short sides $\rho$ and $R - z$, so

$$ \rho^2 + (R - z)^2 = R^2 \qquad\text{which multiplies out to}\qquad \rho^2 = 2Rz - z^2 $$

Near the lowest point $z$ is far smaller than $R$, so $z^2$ is far smaller than $2Rz$ and can be dropped: $z = \rho^2/(2R)$. The ball is pressed in by $\delta$ at its lowest point and by less elsewhere:

$$ d(\rho) = \delta - \frac{\rho^2}{2R} $$

**Step 2: the edge of the contact.** The overlap falls to zero where $\rho^2 = 2R\delta$. The contact is a circle of radius

$$ a = \sqrt{2R\,\delta} $$

**Step 3: the pressure.** Each spring pushes with $p = k\,d$. The pressure is greatest under the lowest point, where it is $k\,\delta$, and falls to nothing at the edge.

**Step 4: add up the force.** Cut the contact circle into thin rings. The ring at distance $\rho$, of width $d\rho$, has area $2\pi\rho\,d\rho$: its length round times its width. The force is the [integral](../math/integrals.md) of pressure times area over the rings:

$$ F = \int_0^a k\left(\delta - \frac{\rho^2}{2R}\right) 2\pi\rho\,d\rho = 2\pi k\left(\frac{\delta\,a^2}{2} - \frac{a^4}{8R}\right) $$

Put in $a^2 = 2R\delta$. The first term in the bracket is $R\delta^2$ and the second is $4R^2\delta^2/(8R) = R\delta^2/2$, so

$$ F = \pi\,k\,R\,\delta^2 $$

In words: **the force is $\pi$ times the pressure per unit of overlap, times the radius of the ball, times the square of the overlap.** The square has a plain reason. Pressing twice as deep doubles the pressure under every spring already touched, and doubles the area of the contact as well.

**Step 5: the energy.** A spring that pushes with $k\,d$ when shortened by $d$ has had work done on it equal to the area under that line, $\tfrac12 k\,d^2$ for each unit of area ([Energy and work](../rigid/energy.md)). Adding this over the rings is easiest with the overlap itself as the variable: write $t$ for the overlap at a ring. As $\rho$ grows by $d\rho$, $t$ falls by $\rho\,d\rho/R$, so $\rho\,d\rho = -R\,dt$, and $t$ runs from $\delta$ at the centre to 0 at the edge:

$$ U = \int_0^a \tfrac12 k\,d^2\; 2\pi\rho\,d\rho = \pi k R \int_0^{\delta} t^2\,dt = \frac{\pi\,k\,R\,\delta^3}{3} $$

In words: the stored energy grows with the cube of the overlap, and it is one third of the force multiplied by the overlap.

## Force is the slope of energy

Take the [derivative](../math/derivatives.md) of the energy with respect to the overlap: $dU/d\delta = \pi k R\,\delta^2$. That is the force of step 4. The force with which the layer resists is the rate at which its stored energy rises as the ball is pressed in.

This is the general rule for any spring-like part, and it was the valley picture of [the first chapter of this part](what-a-joint-is.md): the force along any direction of movement is minus the slope of the stored energy in that direction. Collected over all directions, the force is minus the [gradient](../math/derivatives.md) of the energy.

A contact rule has to obey this, and not every plausible rule does. Suppose the force at some pose were a little larger than the slope of the energy. Then pushing the bone in along one path and letting it out along another could return more work than was put in, and a simulated joint could gain energy from nothing by sliding to and fro. The energy account of [Energy and work](../rigid/energy.md), which the book uses to catch errors, would never close.

The simulator's rule obeys it by construction. Each point's force is its pressure times its area, along the direction in which its gap grows fastest. The energy of that point is the area times the energy per unit area of step 5, and the derivative of that energy with respect to the point's position is exactly that force. So cartilage contact in the simulator stores energy and gives it all back.

## A worked example

A ball of radius 10 mm is pressed 0.2 mm into a layer 1.87 mm thick with $E = 0.7$ MPa and $\nu = 0.495$. Working in millimetres, newtons and megapascals:

| Quantity | Calculation | Result |
|---|---|---|
| Stiffness against squeezing, $S$ | $0.505 \times 0.7 \div (1.495 \times 0.01)$ | 23.65 MPa |
| Pressure per millimetre of overlap, $k$ | $23.65 \div 1.87$ | 12.64 MPa/mm |
| Radius of the contact circle, $a$ | $\sqrt{2 \times 10 \times 0.2}$ | 2.0 mm |
| Area in contact | $\pi \times 2.0^2$ | 12.6 mm² |
| Greatest pressure | $12.64 \times 0.2$ | 2.53 MPa |
| Force | $\pi \times 12.64 \times 10 \times 0.2^2$ | 15.89 N |
| Mean pressure | $15.89 \div 12.6$ | 1.26 MPa |
| Energy stored | $15.89 \times 0.2 \div 3$ | 1.059 mJ |
| Overlap as a share of the thickness | $0.2 \div 1.87$ | 10.7% |

The mean pressure is half the greatest. A contact two millimetres in radius carries the weight of a 1.6 kg mass.

## Try it

The lab presses a ball into a layer with the simulator's contact rule: the ball is covered with points and the layer is the smooth flat surface.

<kenoma-lab name="cartilage-contact"></kenoma-lab>

1. **Check the worked example.** The stiffness against squeezing reads 23.65 MPa and the pressure per millimetre of overlap 12.64 MPa/mm. The greatest pressure is 2.53 MPa, the contact circle has a radius of 2.00 mm and an area of 12.6 mm², and the energy stored is 1.059 mJ. The force reads 15.89 N from the simulator and 15.89 N from the closed form. The rise of the energy per unit of overlap, found by pressing the ball a hair further and a hair less, is 15.89 N too.
2. **Predict, then check.** Press twice as deep: set the overlap to 0.4 mm. What happens to the force? It is four times as large, 63.56 N. The greatest pressure has doubled to 5.06 MPa and the area has doubled to 25.2 mm². The energy is eight times as large, 8.47 mJ.
3. **Use a bigger ball.** Put the overlap back to 0.2 mm and set the radius to 20 mm. The force doubles to 31.78 N. The greatest pressure is unchanged, because it depends only on the overlap: a flatter ball spreads the same pressure over twice the area.
4. **Thicken the layer.** Put the radius back to 10 mm and set the thickness to 3.74 mm, twice as thick. The force halves to 7.94 N.
5. **Stiffen the cartilage.** Put the thickness back to 1.87 mm and set Young's modulus to 1.4 MPa. The force doubles to 31.78 N.
6. **Press Play.** The ball is lifted clear and pressed down again. On the first plot the simulator's curve lies on the closed form. On the second, the steepness of the energy curve at the cursor is the height of the force curve at the cursor.

## Check against measurement

**Against the closed form.** At the worked example the simulator gives 15.890 N and the formula 15.890 N. Over the lab's whole range of ball sizes, thicknesses and stiffnesses, and for overlaps of 0.04 mm and more, the two differ by less than half a per cent. The difference is the cost of replacing the ball's surface by rings of points.

**Against other models' numbers.** One study has measured the stiffness of elbow cartilage itself. Its full text is closed; its abstract gives a ranking (the cartilage of the head of the radius and of the capitellum differs in stiffness from place to place), and a thesis that read it quotes its averages: pressed slowly by a small probe until the fluid had stopped moving, the cartilage of the capitellum and the radial head had an aggregate modulus (the stiffness against squeezing of a layer held at its sides, the $S$ of this chapter) of 0.8 MPa, a Poisson's ratio of 0.07, and a thickness of 1.14 ± 0.29 mm ([Schenck et al. 1994](../appendix/sources.md#schenck1994), as quoted by [Sverrisdottir 2019, Appendix B](../appendix/sources.md#sverrisdottir2019)). That is sixteen times softer than the 12.86 MPa used here, and it is not a disagreement, for the reason given under *Time* below: it is the settled value, and the model's loads last seconds. What can be compared is the stiffness against squeezing that follows from the numbers different models use. A model of the knee uses $E = 4$ MPa and $\nu = 0.45$ ([Bei and Fregly 2004, section 3.1](../appendix/sources.md#bei2004)), which gives $S = 15.2$ MPa. A model of the elbow built from solid elements uses $E = 12$ MPa and $\nu = 0.4$ ([Miguel-Andres et al. 2017, Methods](../appendix/sources.md#miguel2017)), which gives $S = 25.7$ MPa. The 12.86 MPa used here is a little below both, and the 23.6 MPa of the other elbow model lies between them. Four models with Young's moduli seventeen-fold apart agree on $S$ to within a factor of two and a half, because each pairs a low modulus with a Poisson's ratio near one half or a high modulus with a lower ratio.

**Against measured contact.** A ball on a flat layer is not a joint, and no experiment matches it. Pressures and contact areas measured inside elbows from donors are compared with the assembled joint in [Stage 4](real-elbow.md).

## What this model leaves out

- **Neighbours.** Each spring acts alone: squeezing one patch does nothing to the patch beside it. A layer that is all of one piece passes some of its load sideways.
- **Deep overlaps.** The pressure here is in proportion to the overlap. For overlaps that are a large share of the thickness the same source gives a second law in which the pressure rises without limit as the overlap approaches the thickness ([Bei and Fregly 2004, equation 2](../appendix/sources.md#bei2004)). The simulator has that law too, and the elbow of [Stage 4](real-elbow.md) uses it; this chapter's lab keeps the pressure in proportion and stops at an overlap of 0.4 mm, a quarter of its thinnest layer. Neither law stiffens the way measured cartilage does when pressed quickly: from 10% to 30% of its thickness the second law's stiffness rises 1.3-fold, and that of dogs' knee cartilage pressed at 5% of its thickness a second about ten-fold ([Li et al. 2021, Table 1](../appendix/sources.md#li2021cartilage)). The elbow is therefore held to a quarter of its thickness, a limit chosen rather than measured; [Stage 4](real-elbow.md) shows a curl that passes it. The simulator has a third law, built to stiffen as measured cartilage does: $p = A\,(e^{B d/h} - 1)$, whose stiffness grows by $e^{B\,\Delta x}$ over a step $\Delta x$ of the overlap's share. Human knee cartilage pressed at 20% of its thickness a second, from 0 to 30%, gives $B = 9.0$ (a derived figure, from the fitted constants of [Robinson et al. 2016](../appendix/sources.md#robinson2016cartilage); its tangent stiffness rises 6.4-fold from 10% to 30%), and $A = S/B$ keeps the slope at small overlaps equal to this chapter's $S/h$. That law is meant up to 30% of the thickness, the range over which its shape was measured. [Stage 4](real-elbow.md) shows what it does to the elbow and why it is not yet the default. Since joint round J23 the cadaver rigs of the seated elbow check every contact against its law's limit, and a reading taken past it does not count.
- **Time.** Cartilage holds fluid that can flow through it, and under a load that is held the layer goes on sinking as the fluid moves. Once the flow has stopped, cartilage is softer by a large factor: for the elbow's own cartilage the stiffness against squeezing in that settled state is 0.8 MPa (Schenck et al. 1994, above), and for the shoulder's 0.12 to 0.18 MPa ([Huang et al. 2005](../appendix/sources.md#huang2005)) and 0.32 ± 0.12 MPa ([Loy et al. 2018](../appendix/sources.md#loy2018)), against the 12.86 MPa used here. How long settling takes can be estimated: a layer 1 mm thick drains in about 18 to 24 minutes, and far longer when the fluid has to leave sideways out of a contact (a derived figure, with a permeability measured in pig cartilage, [Cutcliffe and DeFrate 2020](../appendix/sources.md#cutcliffe2020)). The loads of this book's tests last seconds, three orders of magnitude shorter, so the model's 6 MPa belongs to that **short-time** response, which for knee cartilage pressed for 20 ms is 4.4 to 27 MPa ([Shepherd and Seedhom 1997](../appendix/sources.md#shepherd1997); abstract only). The settled 0.8 MPa is recorded beside it, as the elbow's own value for a load held an hour or more, and no default changes. The numbers of this chapter are for brief loads.
- **Speed.** The simulator can add a pressure in proportion to how fast the surfaces approach, which turns energy into heat. [Stage 4](real-elbow.md) uses it when the arm moves and accounts for the heat.
- **Friction.** The surfaces slide on each other freely.
- **Uneven layers and rough surfaces.** One thickness and one stiffness serve a whole pair of surfaces.
- **Pulling.** Cartilage can only push. What holds the bones together is the subject of the next chapter.

## Summary

- Cartilage is treated as a bed of separate springs on rigid bone. Where the undeformed surfaces overlap by $d$, the pressure is $p = S\,d/h$, with $h$ the thickness of both layers together.
- $S$ is the stiffness of a layer that cannot spread sideways, $(1-\nu)E / ((1+\nu)(1-2\nu))$. For cartilage with $\nu$ near one half it is about thirty times Young's modulus; the elbow of this book, with $E = 6$ MPa and $\nu = 0.4$, has 12.86 MPa.
- The contact force is the sum of pressure times area along each patch's normal, without friction.
- A ball of radius $R$ pressed $\delta$ into a flat layer makes a contact circle of radius $\sqrt{2R\delta}$ and is pushed back with $\pi k R\,\delta^2$. The simulator reproduces this to within half a per cent.
- The force is the slope of the stored energy. A contact rule built that way neither creates nor loses energy.

**Next:** cartilage pushes the bones apart and cannot pull them together. That is the work of [ligaments between real bones](ligaments-3d.md).
