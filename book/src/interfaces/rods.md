# Rods: a line and a frame

**The question.** When is a tendon well described by a line, and what does the line not know?

A tendon is long and slender, and the one-dimensional chapters described it as a spring along a path ([Tendon: a stiff spring in series](../muscle/tendon.md)). The step up from a spring is a **rod**: a line that can stretch, bend and twist, and that carries a cross-section along with it. Rods are cheap, a few hundred unknowns for a whole tendon, and they give a tendon's force and turning effects well. A simulator that wants the stress inside the tendon, where it wraps a bone or where it meets the bone, has to know whether a rod can give that too.

By the end you will be able to say what a rod's unknowns and strains are, recover the stress across a section from the rod's forces, and work out how far from a loaded end that recovered stress becomes right.

## A line that carries a section

A rod is a curve, its **centre line**, with a frame of three perpendicular directions attached at each point of it. One direction is the line's own, and the other two say how the cross-section is turned. The cross-section itself is not an unknown: its shape and area are given, and it stays flat and keeps its shape. So a rod is one-dimensional. Nothing across the tendon moves on its own.

Rods differ in what their frame may do.

- A **strand** carries no frame, only a smooth centre line. Hand tendons routed through their sheaths and over bones have been animated this way; its authors wrote that it should work well where tendons lie near the surface with little fat, and that more work is needed for regions with volumetric muscles such as the shoulder ([Sueda et al. 2008, sections 3 and 7](../appendix/sources.md#sueda2008)).
- A **Kirchhoff rod** adds one twist angle, so its frame turns about the line but its section stays square to it ([Bergou et al. 2008](../appendix/sources.md#bergou2008), whose record only was checked for this book).
- A **Cosserat rod** lets the frame turn freely, so its section may also tilt against the line ([Simo 1985](../appendix/sources.md#simo1985-beam); [Antman 2005](../appendix/sources.md#antman2005); records only). It has six strains at each point: one stretch, two shears, two bends and one twist. A model of the elbow built from such rods made each head of the biceps a bundle of 18 of them, with tapered tendons, and its biceps changed its area at 90° by about 28 % against the 30 to 34 % observed ([Zhang et al. 2019](../appendix/sources.md#zhang2019-elastica)).

## What a rod knows about the stress

At each place along it, a Cosserat rod knows six **resultants**: the forces and moments that the material on one side of a cut exerts on the other, added up over the cut. They are the axial force $N$, two shear forces, two bending moments and the torque about the line. A resultant is one number for the whole section. To say what the stress is at a point of the section, something has to be assumed about how it is spread.

Beam theory assumes the section stays flat, so the strain along the rod changes in a straight line across it, and so, for a uniform material, does the stress. With $y$ measured across the section from its **centroid**, the point about which its area balances, the stress along the rod at height $y$ is

$$ \sigma(y) = \frac{N}{A} + \frac{M\,y}{I} $$

In words: **the stress across a beam's section is the axial force spread evenly over the area, plus the bending moment spread as a straight line through the centroid.** $A$ is the section's area and $I$ its [area moment of inertia](../tissue/elements.md) about the bending axis.

This recovery is consistent. For a rectangle $w$ wide and $h$ high, with $A = w\,h$ and $I = w\,h^3/12$, add the stress up over the section:

$$ \int_{-h/2}^{h/2} \sigma\,w\,dy = \frac{N}{A}\,w\,h + \frac{M}{I}\,w\,\frac{y^2}{2}\Big|_{-h/2}^{h/2} = N + 0 = N $$

and its moment about the centroid:

$$ \int_{-h/2}^{h/2} \sigma\,y\,w\,dy = \frac{N}{A}\,w\,\frac{y^2}{2}\Big|_{-h/2}^{h/2} + \frac{M}{I}\,w\,\frac{y^3}{3}\Big|_{-h/2}^{h/2} = 0 + \frac{M}{I}\cdot\frac{w\,h^3}{12} = M $$

In words: the recovered stress carries exactly the force and the moment it was made from. The terms that vanish do so because $y$ is measured from the centroid; from any other line they would not.

## Saint-Venant's principle, and where it fails

Pull a rubber strip by a clamp over half of its end. Near the clamp the stress is crowded into the half that is pulled. A little further along it has spread across the whole width and lies on the straight line of beam theory. That the details of how a load is applied matter only near where it is applied is **Saint-Venant's principle**. In a uniform, isotropic strip the crowding dies away within about one width.

A tendon is not isotropic. Its collagen fibres all run along it and are hundreds of times stiffer than the matrix that holds them together in shear. To spread the load from the pulled half into the unpulled half, the matrix must shear, and a soft matrix shears little for a given stress, so the load stays in the fibres it started in for a long way. For a fibre-reinforced strip the distance over which end effects die away is of order

$$ b\,\sqrt{E/G} $$

with $b$ the strip's width across its fibres, $E$ its modulus along them and $G$ its shear modulus along them ([Horgan 1982, abstract](../appendix/sources.md#horgan1982); [Choi & Horgan 1977, abstract](../appendix/sources.md#choi-horgan-1977)). In words: **the stiffer the fibres beside the matrix, the further a crowded load runs before it spreads.** Only the abstracts of these papers were read, so the laboratory below works the effect out for itself.

## A worked example

Take the free part of the distal biceps tendon, 63.0 mm long and 6.0 mm wide, 3.0 mm thick at its middle third ([Walton et al. 2015, Table 1](../appendix/sources.md#walton2015)). Take $E = 1.2$ GPa, the modulus measured in the tendon of tibialis anterior at its greatest force ([Maganaris & Paul 1999](../appendix/sources.md#maganaris1999)). The shear modulus along a tendon's fibres has not been read for this book. A ligament of the knee sheared along its fibres reached 1.72 MPa ([Weiss et al. 2002, abstract](../appendix/sources.md#weiss2002)); a published biceps model gives its tendon a matrix of 50 kPa ([Blemker et al. 2005, Table 2](../appendix/sources.md#blemker2005)).

| Shear modulus | $\sqrt{E/G}$ | $b\sqrt{E/G}$, with $b = 6$ mm |
|---|---|---|
| 1.72 MPa | $\sqrt{1200/1.72} = 26$ | 160 mm |
| 50 kPa | $\sqrt{1200/0.05} = 155$ | 930 mm |

Even taking a third of the smaller figure, about 50 mm, the end zone covers most of the 63 mm free tendon. Its two ends, the muscle at one and the bone at the other, are both places where load enters unevenly: the fibres of the short head reach the bone after a 90° turn and end on a different part of it from those of the long head ([Walton et al. 2015](../appendix/sources.md#walton2015)). Between them there is no station far enough from both for beam theory's straight line to be the real stress.

## Try it

A slice of fibre-reinforced tissue 96 mm long and 6 mm wide is held at its right end and pulled at its left end over its upper half only, the way a tendon is pulled by its attachment. The plot shows the stress along the fibres across one section, brick by brick, beside beam theory's straight line worked out from the same section's force and moment: what a rod would say.

<kenoma-lab name="saint-venant-tendon"></kenoma-lab>

1. **Close to the attachment.** With $E/G = 64$, the section 5 mm from the pulled end differs from beam theory by 22 % of the mean stress: the pulled half carries more than the line says, and the unpulled half less.
2. **Walk away from it.** Drag the section along the strip and watch the two curves meet. Within 5 % of the mean stress everywhere beyond 15 mm, two and a half widths.
3. **Predict, then check.** Set $E/G$ to 256, four times as much: by $b\sqrt{E/G}$, the distance should double. The lab gives 27 mm, 1.8 times. At 5 mm the mismatch is now 34 %.
4. **The isotropic end.** Set $E/G$ to 4, nearly the 3 of a uniform material that keeps its volume. The crowding is gone within 11 mm, about two widths; at 16 it is 9 mm. At these small ratios the slice's own width, not $\sqrt{E/G}$, sets the distance.
5. **Read the second plot.** It shows the distance for each ratio against $\sqrt{E/G}$, with a guide line of the width times $\sqrt{E/G}$ divided by π. At the two largest ratios the bricks follow the guide.

## Check against measurement

No measurement of the stress across a human tendon near its ends has been read for this book. The rod's resultants can be checked: the force a tendon carries is what the one-dimensional model computes and what its laboratories compare with measured tendon stretch. The stress the rod recovers can only be checked against a model that resolves the section, which is what the laboratory does.

## What this model leaves out

- **Everything across the section.** A rod cannot carry the pressure where a tendon wraps a bone, an attachment spread over an area, a sheet of tendon becoming a cord, or fascicles that slide on each other. Those are why the arm's main tendons are built as bodies: [Tendons as bodies](tendon-volumes.md).
- **A real tendon's section.** The slice here is a uniform rectangle with straight fibres and no twist. Its fibres are straight from the start and carry tension only.
- **Joining a rod to a volume.** Methods exist that embed a rod in a solid and pass its force over the solid's bricks; their line load makes the solid's stress next to the rod singular, which defeats the purpose of resolving it ([Steinbrecher et al. 2020](../appendix/sources.md#steinbrecher2020), read in its first four sections).

## Summary

- A rod is a centre line carrying a frame and an assumed, rigid cross-section; a Cosserat rod has six strains: stretch, two shears, two bends and twist.
- A rod knows six resultants at each section; beam theory spreads the axial force and bending moment as $\sigma = N/A + M\,y/I$, which integrates back to them when $y$ is measured from the centroid.
- That stress is right only far from where loads enter. In fibre-reinforced material "far" is of order $b\sqrt{E/G}$: in the laboratory, 15 mm at $E/G = 64$ and 27 mm at 256 on a 6 mm strip.
- For the distal biceps tendon that distance is as long as the free tendon or longer, so a rod gives its force and moments but not the stress inside it.

**Next:** where the stress inside a tendon is wanted, the tendon has to be a body of its own: [Tendons as bodies](tendon-volumes.md).
