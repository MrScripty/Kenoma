# A muscle from a few numbers

**The question.** How few numbers can describe the shape of a muscle, and what does each of them do?

The muscles of this book come from an anatomy atlas, each as a closed surface of a thousand or more triangles ([A muscle from its surface](../tissue/bodies-from-surfaces.md)). A surface like that can be drawn and laid on a lattice, but it cannot easily be adjusted: there is no single number in it that says "this muscle is thicker", and no handle by which to give it a measured volume or move its widest part. A description by a few named numbers has those handles. It is also the starting point for the next two chapters, where the same numbers give coordinates inside the muscle and meshes that follow it.

By the end you will be able to describe a cross-section by a short Fourier series, work out its area from its coefficients by hand, find the volume of a body from its sections, and say why one muscle of the arm cannot be described this way.

## A line, and a section at each place on it

Slice a loaf of bread straight across, every centimetre. Each slice has an outline, and the stack of outlines in order is enough to rebuild the loaf. A muscle can be treated the same way. Choose a line that runs along it, called its **axis**. At each place along the axis cut the muscle square to it; the cut face is a **cross-section**, or **section** for short. If each section can be told in a few numbers, and those numbers change smoothly along the axis, the whole muscle is told in a few numbers.

A shape made this way, by carrying a section along a line, is a **swept shape**. Shapes of muscle built from stacks of outlines are an old idea in computer graphics. One study fitted smooth solids to stacks of outlines traced from photographs of a frozen body sliced thin, with a centre line running through the middle of each outline ([Ng-Thow-Hing & Fiume 2002](../appendix/sources.md#ngthowhing2002)). This chapter keeps the simplest version: a straight axis, the x axis, and a section in each plane square to it.

## A section as a radius that changes round a centre

Stand at the centre of a section and look outwards. In each direction the outline is some distance away. Call the direction an angle $\theta$, measured round from one fixed direction, and the distance the **radius** $r(\theta)$, in metres. For a circle $r$ is the same in every direction. For an oval it is longer in two opposite directions and shorter in the two between.

This works only if every line from the centre leaves the section exactly once. A section of that kind is **star-shaped** about its centre: from the centre you can see the whole outline. A crescent seen from its middle is not; some lines from the centre cross the outline twice, and some miss it altogether.

For a star-shaped section, write the radius as a **Fourier series**: a constant plus waves that go round the section a whole number of times.

$$ r(\theta) = a_0 + \sum_{k=1}^{K} \bigl(a_k \cos k\theta + b_k \sin k\theta\bigr) $$

In words: **the radius in each direction is a mean radius $a_0$ plus $K$ waves; wave $k$ rises and falls $k$ times as you go once round.** Each wave is called a **harmonic**, and its two numbers $a_k$ and $b_k$, in metres, are its **coefficients**: how much of a cosine and how much of a sine of that order the radius contains. Each harmonic does one thing you can picture.

| Harmonic | What it does to a circle |
|---|---|
| $a_0$ | sets its size |
| $k = 1$ | pushes it to one side (to first order it moves the circle without changing it) |
| $k = 2$ | squeezes it into an oval |
| $k = 3$ | gives it three gentle lobes, like a rounded triangle |
| $k = 4$ and up | flattens sides and sharpens corners, finer each time |

## The area from the coefficients

The area of a star-shaped section can be added up from thin wedges. A wedge with its point at the centre, its edge on the outline and a small angle $\Delta\theta$ is nearly a triangle with two sides $r$ and the angle $\Delta\theta$ between them, so its area is $\tfrac12 r^2\,\Delta\theta$. Adding the wedges all the way round, and letting them become thin, gives the [integral](../math/integrals.md)

$$ A = \frac12 \int_0^{2\pi} r(\theta)^2 \, d\theta $$

Square the series and integrate it term by term. Three facts about a whole turn do all the work:

- a cosine or sine of a whole order $k \ge 1$ integrates to zero, because it is above zero for exactly as long as it is below;
- the product of two different waves, $\cos j\theta \cos k\theta$ with $j \ne k$, or any cosine times any sine, also integrates to zero, because it is itself a sum of waves of orders $j - k$ and $j + k$;
- the square of one wave, $\cos^2 k\theta$ or $\sin^2 k\theta$, integrates to $\pi$, because $\cos^2 k\theta = \tfrac12(1 + \cos 2k\theta)$ and only the $\tfrac12$ survives.

So of all the products in $r^2$ only the squares are left, and

$$ A = \pi a_0^2 + \frac{\pi}{2}\sum_{k=1}^{K}\bigl(a_k^2 + b_k^2\bigr) $$

In words: **the area is that of the circle of the mean radius, plus half of $\pi$ times the square of every coefficient of every wave.** The waves never subtract: an oval with the same mean radius as a circle has more area than the circle. This formula, for any number of harmonics, is one of the [proved properties](../appendix/proofs.md#shapes-from-numbers).

### Worked by hand: an oval section

Take the section $r(\theta) = 12 + 3\cos 2\theta$ mm: a mean radius of 12 mm and one second harmonic of 3 mm. It reaches 15 mm in the directions $\theta = 0$ and $\pi$ and only 9 mm in the two directions between.

| Quantity | Calculation | Result |
|---|---|---|
| Area of the circle of mean radius | $\pi \times 12^2$ | 452.39 mm² |
| What the oval adds | $\tfrac{\pi}{2} \times 3^2$ | 14.14 mm² |
| Area of the oval | $452.39 + 14.14$ | 466.53 mm² |

Now describe the same oval with no harmonics at all, $K = 0$. The best single radius is the mean, 12 mm, so the section becomes the circle of 452.39 mm², 3 % too small. In each direction the circle misses the outline by $3\,|\cos 2\theta|$ mm: 3 mm at worst, and $3/\sqrt2 = 2.12$ mm as a **root mean square** (the square root of the mean of the squared misses, a usual way to sum up many errors as one).

## Fitting a section to an outline

A real outline is not given as a series; it is given as a curve. To fit it, cast $N$ equally spaced rays from the section's centre, at the angles $\theta_j = 2\pi j/N$, and measure the radius along each. The coefficients that make the series pass closest to those $N$ radii, in the sense that the sum of the squared misses is least, can be written down directly. The mean radius is the mean of the measured radii, and

$$ a_k = \frac{2}{N}\sum_{j=0}^{N-1} r_j \cos k\theta_j, \qquad b_k = \frac{2}{N}\sum_{j=0}^{N-1} r_j \sin k\theta_j $$

In words: **each coefficient is twice the average of the radii weighted by its own wave.** This works because sampled at equally spaced angles the waves are still independent of one another, as they were in the integral, as long as there are more than twice as many rays as harmonics. The simulator casts 72 rays, one every 5°. The centre is the centroid of the outline, the point at which the section would balance on a pin.

## Carrying the numbers along the muscle

Each section now has $2K + 1$ coefficients and a centre with two coordinates. Along the muscle these $2K + 3$ numbers change. Each is carried along by a smooth curve, a **B-spline**: a weighted mix of a few **control values**, in which each control value matters only over a short stretch of the length, and the weights at every place are never negative and add up to one. A cubic B-spline with $n$ control values bends smoothly and can follow a quantity that rises and falls a few times. The control values are fitted, again, to make the squared misses least.

The whole muscle is then fixed by

$$ (2K + 3)\,n $$

numbers. With four harmonics and ten control values that is $11 \times 10 = 110$ numbers.

## The volume from the sections

Go back to the loaf. Each slice is nearly a flat plate, whose volume is its area times its thickness. Adding the slices gives the volume of the loaf, and the thinner the slices the closer the sum comes. In the limit,

$$ V = \int A(s)\,ds $$

In words: **a body's volume is the integral, along any line, of the areas of its sections square to that line.** This is **Cavalieri's rule** (it is also one of the [proved properties](../appendix/proofs.md#shapes-from-numbers)). It needs nothing about the shape of the sections, only their areas.

The simulator cuts a surface into slabs of equal thickness, close to 5 mm, covering its whole length, and takes the section through the middle of each. The volume is then the sum of those sections' areas times the thickness, the **midpoint rule**. For the oval body, 120 mm long with the oval section everywhere, the sum is the area times the length: $466.53\ \text{mm}^2 \times 120\ \text{mm} = 55.98$ cm³, and with the circle of $K = 0$, $452.39 \times 120 = 54.29$ cm³.

## Try it: fitting sections

The coloured surface is the fitted shape, coloured by how far each point of the measured outline is from the fitted one. The pale surface is the one it was fitted to. Sections that a ray from the centre crosses more than once, or not at all, are drawn as orange outlines.

<kenoma-lab name="section-fit"></kenoma-lab>

1. **Check the worked example.** The test body has the oval section all along its 120 mm. With two harmonics and ten control values it takes 70 numbers. The fitted section in the middle reads 466.53 mm², the exact area, and the error reads 0.00 mm: the fit is exact, because the oval has no harmonic higher than the second. Cavalieri's sum of the fitted sections reads 55.98 cm³.
2. **Predict, then check.** Set the harmonics to 0. What area and what error do you expect? The section becomes the circle of 452.39 mm², the root mean square error 2.12 mm and the largest 3.00 mm, and the volume 54.29 cm³.
3. **The first harmonic.** Set it to 1. Nothing changes: the oval is centred on its centroid, so it has no first harmonic to find.
4. **A muscle.** Choose the long head of the biceps, with four harmonics and ten control values: 110 numbers, where the atlas surface stores 2,124 coordinates. The error is 1.00 mm root mean square, and the largest, 8.19 mm, is at the ends, where the straight axis cuts the curved tendon at a slant. Cavalieri's sum of the surface's own 71 sections, 95.43 cm³, is within 0.03 % of the 95.46 cm³ the surface encloses.
5. **More numbers.** Set six harmonics and sixteen control values: 240 numbers and 0.49 mm root mean square, the largest error 4.02 mm. Twelve harmonics and twenty control values, 540 numbers, give 0.32 mm. Each step buys less than the one before.
6. **A muscle that is not a tube.** Choose the brachioradialis: with 110 numbers its error is 0.76 mm. Now choose the brachialis. Of its 45 sections, 27 are not star-shaped; the orange outlines show crescents, where the muscle wraps round the front of the humerus. With 110 numbers the error is 2.25 mm, and even 540 numbers leave 1.06 mm. Worse, the fitted volume grows as numbers are added, to 79.22 cm³ with 110 and 81.97 cm³ with 540, against the 76.71 cm³ of the surface: a radius measured to the farthest crossing fills in the hollow of each crescent.

## Check against measurement

Three studies give the place along the biceps where its section is largest. In 21 adults scanned by magnetic resonance imaging (MRI), the largest section of the two heads taken together lay at about 48 % of the muscle's length from its upper end; that figure was read from a graph, to within 3 to 5 % ([Kobayashi et al. 2026, Figure 4](../appendix/sources.md#kobayashi2026)). One person scanned by ultrasound had it at 46 % ([Hallock et al. 2018](../appendix/sources.md#hallock2018)), and the predicted outlines of an open ultrasound data set put it at a median 46 % of the length they cover ([OpenArm 2.0](../appendix/sources.md#openarm_simtk)). The laboratory puts the largest section of the atlas long head, 789 mm², at 51 % of the length of its surface. The two are not quite the same measure: the atlas length includes the tendons at both ends, the axis is straight, and the atlas is one man.

The same MRI study found the largest section of the brachioradialis at about 57 % of its length, and of the brachialis at about 53 to 56 %, on a plateau from 50 to 65 %. The atlas brachialis has its largest section, 701 mm², at 57 %, close to those; the atlas brachioradialis has it at 41 %, well above the measured place.

Volume is where the atlas parts most from the living. The atlas brachialis encloses 76.7 cm³. Ten young adults measured by MRI had a mean of 143.7 cm³, with a standard deviation of 63.7 ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)), and eighteen older adults 96.7 cm³, standard deviation 25.1 ([Vidt et al. 2012, Table 3](../appendix/sources.md#vidt2012)). A shape fixed by a few numbers can be set to a measured volume by changing its mean radii; an atlas surface cannot be, except by stretching every triangle. [One muscle, many people](../arm/shape-variation.md) takes that up.

How compact the swept description is was measured elsewhere too. A description by a line through the muscle and a radius at each place, sampled every 8 mm, stored hip and thigh muscles about 14 times more compactly than their surfaces, at a mean error of 0.61 mm ([Gilles & Magnenat-Thalmann 2010](../appendix/sources.md#gilles2010)).

## What this model leaves out

- **A curved axis.** The axis here is straight, so the curved ends of a muscle are cut at a slant and carry the largest errors. A curved centre line with a frame that turns along it removes most of that; the volume formula then needs the centre of each section to lie on the line.
- **Sections that are not star-shaped.** Brachialis needs another description: a block whose bottom face lies on the bone, as in [Coordinates that live in the muscle](muscle-coordinates.md), or outlines given as closed curves and not as radii.
- **Branches.** The two heads of the biceps join one tendon. Each head is one swept shape, and the join needs a third shape tied to both.
- **What is inside.** A swept shape says where the outside of the muscle is. Where its fibres run is the subject of [the next chapter](muscle-coordinates.md).
- **Tendon.** The atlas surfaces include their tendons, and so do the fits. Which part is tendon is decided as in [A muscle from its surface](../tissue/bodies-from-surfaces.md).

## Summary

- A swept shape is an axis, a centre and a section at each place along it; a star-shaped section is a radius $r(\theta)$ round its centre.
- Written as a Fourier series, the section's area is $\pi a_0^2 + \tfrac{\pi}{2}\sum(a_k^2 + b_k^2)$: the circle of the mean radius plus every wave's share.
- Each number of the section is carried along the muscle by a cubic B-spline; $(2K + 3)n$ numbers fix the whole shape.
- Cavalieri's rule gives the volume as the integral of the sections' areas along the axis.
- With 110 numbers the long head of the biceps comes within 1.00 mm of the atlas, and 240 numbers within 0.49 mm; brachialis, whose sections are crescents, cannot be described by a radius round a centre.

**Next:** the outside of the muscle is now a few numbers. [Coordinates that live in the muscle](muscle-coordinates.md) uses the same idea to say where every point inside it is, and which way its fibres run.
