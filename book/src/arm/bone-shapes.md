# Bones from CT scans: one bone, many people

**The question.** The model's humerus, ulna and radius are one man's, taken from an anatomy atlas. How do you make a bone that stands for many people from their scans, and what does an average bone keep and what does it lose?

[Fitting bones to CT scans](../joints/fitting-to-ct.md) corrected the atlas bones where scans of other arms showed them to be wrong: it shortened the ulna, seated its head and extended the olecranon. [One muscle, many people](shape-variation.md) described shape modes, the main patterns in which people differ, and found that no one has published them for any arm muscle. For the three long bones of the arm the project has now built its own: a mean bone and its shape modes, from the CT of nine donated arms. This chapter follows that work from the scan to the mean bone. It also says plainly what is not done yet: the model still uses the atlas bones.

By the end you will be able to say how a bone is cut out of a CT scan and turned into a surface, why a surface with a hole through it is a problem, what lining shapes up and averaging them does, and what a shape mode is. You will also be able to read how many modes a model of nine bones can support, and to say why an average bone has a blunter styloid than any of the bones it was made from.

## Why replace the atlas bones?

The arm in this book is built on BodyParts3D, an atlas of one man's anatomy ([Mitsuhashi et al. 2009](../appendix/sources.md#bodyparts3d-2009)). One person is one sample. The project's rule for a default is the mean of what has been measured in many people, with the measured spread beside it. The best way to meet that rule for a bone's shape is to measure the shape itself in many people and average it.

Set beside the nine donated arms described below, measured by the same rules, the atlas bones are ordinary in some ways and unusual in others:

- **Ordinary.** The atlas humerus is 309.8 mm long, against the donors' 324.0 ± 33.6 mm: 0.4 standard deviations (SD) short. Its head, its width across the elbow and its forearm bones' lengths all lie 0.4 to 0.6 SD below the donors' means.
- **Unusual.** At the elbow, the atlas olecranon's tip stands 22.86 mm beyond the radial head's top, against the donors' 29.75 ± 1.72 mm: 4.0 SD short. The coronoid's tip reads +1.07 mm against the radial head's top, against the donors' −2.35 ± 0.92 mm: 3.7 SD the other way. The trochlea's groove and the capitellum are small (1.6 and 1.1 SD).

The joint fit of [Fitting bones to CT scans](../joints/fitting-to-ct.md) corrects some of these by moving and extending parts of the atlas bones. A mean bone built from scans would need no such patches, because it would be measured shape from the start.

### The scans: MULTIS

The scans are the whole-arm CT of the nine **cadaver** arms (arms of bodies given to science) in the MULTIS in vitro collection. MULTIS, Reference Models for Multi-Layer Tissue Structures, was made at the Cleveland Clinic ([Erdemir et al., MULTIS](../appendix/sources.md#multis-simtk); [Schimmoeller et al. 2020](../appendix/sources.md#schimmoeller2020)).

| | |
|---|---|
| Donors | 9: 4 women and 5 men, aged 39 to 65 (51.8 ± 8.9 years); statures 145 to 198 cm (mean 171.6 cm) |
| Arms | right arms, frozen fresh, scanned with the elbow straight |
| Scan | whole arm, 690 to 870 mm long; pixels 0.31 to 0.56 mm across, slices 0.6 mm apart |
| What each scan holds | the whole humerus with its head, the forearm, and the whole hand |
| Licence | Creative Commons Attribution 4.0 (CC BY 4.0), © 2019 Cleveland Clinic Foundation |

> **Credit.** The bone surfaces and shape models in this chapter are derived from MULTIS (Reference Models for Multi-Layer Tissue Structures) on SimTK, by A. Erdemir and colleagues, Copyright (c) 2019 Cleveland Clinic Foundation, available under the Creative Commons Attribution 4.0 International Public License (simtk.org/projects/multis). The changes made: the bones were segmented, meshed, template-fitted and averaged. MULTIS was conducted by the Cleveland Clinic Foundation under award W81XWH-15-1-0232 of the U.S. Army Medical Research and Materiel Command; its views, opinions and findings are its authors' and not an official Department of Defense or Army position. The full list is on the [credits page](../appendix/credits.md).

CC BY 4.0 lets anyone share and adapt the data for any purpose, commercial use included, provided the source is credited and the changes are named. So the bone surfaces made from these scans can be committed with the project, which is what the project wants: bones it can show, change and pass on.

## Step 1: cutting the bones out of the scan

**Computed tomography** (CT) records how strongly each small box of the body, each **voxel**, absorbs X-rays. The number is given in **Hounsfield units** (HU): water is 0 and air −1000 by definition. In these scans bone runs from about 200 HU at its faintest edges to over 1000 HU where it is densest. Bone shows bright, so the first idea for finding it is a **threshold**: keep every voxel brighter than some level and call it bone.

**Segmentation** is the general name for labelling which voxels belong to which part. Here it means giving every bone voxel the name of its bone: humerus, ulna or radius.

### Why one threshold fails

These donors are 39 to 65 years old, and the ends of their long bones are **osteopenic**: the bone there is thinner and less dense than in young adults. A threshold has nowhere good to sit:

- **Set high**, the ends break apart. Above 550 HU the bone at a thin end falls into separate pieces. An earlier attempt treated each piece as a bone of its own, and the radius and ulna lost their styloids and parts of their heads.
- **Set low**, the bones join. At 400 HU the humerus and ulna of three donors fused across the elbow, while at 450 HU the same elbows' condyles already broke into pieces.

### The rule used: grow from seeds

The segmentation grows each bone from **seeds** instead of cutting at one level. In plain words:

1. **Seeds.** Take the voxels above 550 HU, shrink them by one voxel, and keep the pieces of 20 voxels or more. These are certainly bone.
2. **Flood.** Grow every seed outward, brightest voxels first, down to a floor of 200 HU. Two growing regions meet along the darkest line between them, which is usually a joint. This is a **watershed**: picture the image as a landscape, with bright bone as valleys, and rising water filling each valley from its seed.
3. **Merge.** Join two regions if the brightest path between them is at least 330 HU, so that the pieces of one bone's end come together. The humerus is never joined to a forearm bone.
4. **Split the forearm.** The radius and ulna touch at both ends, so they are separated slice by slice, working outward from the middle of their shafts.
5. **Clean up.** Fill the hollows inside each bone, close short gaps of up to four slices along the arm, and drop what is not bone: the fixture and its potting above the humeral head, and markers on the skin.

**The checks** (n 9):

- each of the 27 bones is one piece;
- along the shafts, the bright wall of the bone closes round the hollow inside in 95 to 100 % of slices;
- the ends are closed by a wall of at least 400 HU within one voxel over 66 to 99 % of their surface.

Moving the floor from 200 to 250 HU moves every length, width and elbow relation by about 0.5 mm or less: that is how precisely the scan fixes the bones' edges. At 150 HU the flood leaks into soft tissue next to thin bone, so 150 HU is too low for this rule.

**The hand is not done.** At this resolution the second row of wrist bones and the joints at the bases of the metacarpals are bridged by bright voxels. No single merge level separates them and also keeps the thin ends of the forearm bones whole. The hand's bones were left unnamed and were not meshed.

### From voxels to a surface

A labelled block of voxels is a staircase. To get a smooth surface, the bone's label is blurred slightly (by 0.5 mm) and the surface is drawn where the blur crosses half-way. That keeps the bone's volume. The blurred label is then sampled on a grid with 1.3 mm spacing, and **marching cubes** turns it into triangles. Marching cubes is the usual way to draw a surface through a grid of numbers: it looks at each little cube of eight grid points and puts triangles where the level passes through it.

The result is 27 **meshes**, surfaces made of triangles: one humerus, one ulna and one radius for each donor, 17.8 MB in all. Every one is closed and in one piece. Each mesh encloses 98.4 to 99.7 % of its bone's voxel volume; the little that is lost is judged to be the smoothing's shrinkage at thin tips and rims, such as the styloids. Building them again gives identical files, byte for byte.

### The handle problem

A closed surface can have **handles**. A ball has none; a doughnut has one, a hole right through it; a pretzel has several. The number of handles is the surface's **genus**. A real long bone's outer surface is like a ball's, genus 0.

There is a simple count that reveals handles. For a closed triangle mesh, take the number of corners $V$, less the number of edges $E$, plus the number of triangles $F$:

$$\chi = V - E + F.$$

This is the **Euler characteristic**. For any closed surface with no handles it is 2, however many triangles there are, and each handle lowers it by 2. A cube, for example, has 8 corners, 12 edges and 6 faces: $8 - 12 + 6 = 2$.

Of the 27 meshes, 23 have $\chi = 2$. Four do not: the humeri of donors 007 and 009 ($\chi = 0$, one handle), the humerus of 010 ($-2$, two) and the radius of 010 ($-4$, three). The handles are tiny tunnels near the bones' ends. The likeliest reading is thin bone wall perforated by blood vessels, where the bone widens towards its ends. Whether a tunnel survives depends on how the 1.3 mm grid happens to fall, and a simple patch-up of the label, one voxel deep, does not remove them reliably.

Handles matter because the next step needs every bone to be the same kind of surface. A surface with a tunnel cannot be laid point for point on one without.

## Step 2: one template, fitted to every bone

To average nine humeri, you need to know which point on one humerus is the same place as a given point on another: the tip of the medial epicondyle on one with the tip of the medial epicondyle on all the others, and so on over the whole surface. This pairing is called **correspondence**. The 27 meshes do not have it. Each has its own triangles, in its own numbers, in its own places.

The project gets correspondence by fitting one **template**, a single surface of each bone, onto every donor's bone. Because the same template is bent onto every bone, its corner number 1 lands on the same anatomical place on each donor, and so does every other corner.

**The template** has no handles (genus 0). It is made in two passes:

1. **First pass.** Take the donor whose bone lies nearest the others', the **medoid** (the humerus of 005, the ulna of 010 and the radius of 007; only meshes without handles were eligible) and rebuild its surface with even triangles of 1.5 mm edges ([Even triangles](../interfaces/remeshing.md)). Fit it to every donor.
2. **Second pass.** Use the mean of the first pass, lightly smoothed ([Taubin 1995](../appendix/sources.md#taubin1995)), as the template, and fit again. Now every donor is fitted from the same central shape, not from one donor's. The statistics use the second pass.

The templates have 15,029 corners for the humerus, 5,999 for the ulna and 5,173 for the radius.

**Placing the template.** Each donor's bone is first set in its own anatomical frame, the bone's axes as defined by the International Society of Biomechanics ([Wu et al. 2005](../appendix/sources.md#wu-isb-upper-limb-2005)). These axes are drawn from **landmarks**, named points that can be found on every bone, such as the epicondyles, the styloid tips and the coronoid's tip. The template is then moved, turned and scaled so that its landmarks lie as close as possible to the donor's.

**Bending it on.** The fit follows the approach of [Amberg et al. 2007](../appendix/sources.md#amberg2007nicp). Each round, it moves every corner of the template to make four things small at once:

- each template corner's distance to the nearest point of the donor's surface;
- each donor corner's distance to the nearest point of the template, which pulls the template out into tips and ridges that the first term alone leaves short;
- how much the template bends away from its own shape, so that the fit stays smooth;
- each landmark's distance to the donor's landmark.

The weight on smoothness starts high (1000) and falls in steps to 1, so the fit first moves the template as a whole and only later lets it follow fine detail. The template keeps its own triangles throughout. That is what removes the handles: whatever the donor's mesh looks like, the fitted surface has the template's genus, 0. Every fitted surface has $\chi = 2$, including the four donors whose own meshes do not.

**How close?** The **surface distance** is measured both ways: from each fitted corner to the donor's surface, and from each donor corner to the fitted surface.

| Bone | Mean distance, per donor | 95 % of points within | Largest |
|---|---|---|---|
| Humerus | 0.026–0.038 mm | 0.074–0.110 mm | 0.50–2.93 mm |
| Ulna | 0.032–0.065 mm | 0.089–0.196 mm | 0.53–2.06 mm |
| Radius | 0.031–0.051 mm | 0.089–0.149 mm | 0.50–2.22 mm |

The target set beforehand was a root-mean-square distance under half a mesh edge, 0.65 mm (a judgement). Every fit meets it at least 4.6 times over. The few large distances are a handful of points at the bones' ends: in the donors checked (008 to 010), at most 0.4 % of a donor's corners lie more than 1 mm away, at the humeral head and lower end, where the handles were, and at the rim of the radial head.

These distances are to the meshes of step 1, not to the scan. On donor 004, the step from voxels to mesh moved some readings more than the template fit did; that is taken up below.

**Folded triangles.** A triangle is counted as **folded** when the fit has flipped it over: its outward direction has turned more than 90° from the template's. Folds are 0 to 0.8 % of the triangles, in patches of a few at the styloid tips, the olecranon and the coronoid, the sharpest places on the bones. The worst is the ulna of donor 009, with 92 of 11,994. Over all nine donors the second pass reduced them: in the humeri from 233 to 204, in the ulnae from 232 to 148, in the radii from 40 to 23.

Several fixes were tried: stopping the smoothness steps earlier, other smoothness terms, other distance measures, a smoother template, ignoring the points round a fold, and smoothing the folds open after the fit. None removed them without a cost elsewhere; the last also took 009's styloid off. The reading is that the folds follow creases finer than the 1.3 mm grid of the meshes. They are small against what matters here, the measurements, and are recorded donor by donor. A fit that cannot fold is a later improvement.

## Step 3: line the shapes up, then average

Once every bone is the same template, each bone is a list of the same corners, in the same order. The mean bone is the average, corner by corner. But first the bones must be lined up, or the average is spoiled.

### A worked example: why lining up matters

Take two toy bones, each just two points 300 mm apart: a top end and a bottom end. They are the same bone, but bone A was scanned pointing up the page and bone B pointing across it, turned 90°.

- **Without lining up.** Put each bone's centre at the origin. A runs from $(0, -150)$ to $(0, 150)$; B from $(-150, 0)$ to $(150, 0)$. Average the bottom ends and the top ends: the mean bone runs from $(-75, -75)$ to $(75, 75)$. Its length is $\sqrt{150^2 + 150^2} = 212.1$ mm. The average of two 300 mm bones has come out 30 % short.
- **Lined up.** Turn B by 90° so that it lies on A. Now both run from $(0, -150)$ to $(0, 150)$, and so does their mean: 300 mm.

In words: averaging shapes that point different ways pulls the average in towards the middle. Lining them up first stops that. Keep this example in mind; the styloid below is the same effect at a smaller scale.

### Generalised Procrustes alignment

**Procrustes alignment** finds the move and turn that lay one shape on another with the least sum of squared distances between partner points ([Umeyama 1991](../appendix/sources.md#umeyama1991)). With many shapes there is no single shape to lay them on, so **generalised Procrustes analysis** ([Gower 1975](../appendix/sources.md#gower1975)) goes round in a loop:

1. take the average of the shapes as they are;
2. line every shape up on that average;
3. average again, and repeat until the average stops changing.

Because the bones start in their anatomical frames, already nearly lined up, this settles in 3 to 6 rounds.

**Size kept or removed.** The alignment can be done two ways, and both are used.

- **Form** keeps each bone's size: only moves and turns are allowed. The model's default bone needs this, because a bone's real length matters to every muscle that crosses it.
- **Shape** first scales every bone to the same size, so that only proportions remain. The size used is the **centroid size**: the square root of the sum of the squared distances of all the points from their centre.

Two toy bones 280 and 320 mm long, lined up, have a mean form 300 mm long, and they differ in form. As shapes, scaled to one size, they are identical: they differ only in size.

The mean form is finally placed back in an average anatomical frame, so that the mean humerus, ulna and radius fit together as an arm.

## Step 4: the main ways the bones differ

Each donor's bone now differs from the mean bone by a list of displacements, one for every corner: about 45,000 numbers for a humerus. Those numbers are not independent. A long humerus tends to have a big head and wide elbow as well. **Principal component analysis** (PCA) finds the main directions in which the shapes differ, in order: the first mode is the single pattern of change that accounts for the largest share of the differences, the second the largest share of what is left, and so on. A **shape mode** is one such pattern. Each donor's bone is the mean plus each mode times a weight, the donor's **score** on that mode.

### A worked example with two numbers

Real bones need thousands of numbers. Two show the idea. Take three invented bones, already lined up, each described by its length $L$ and its width $W$ across the end:

| Bone | $L$ (mm) | $W$ (mm) | $L$ less the mean | $W$ less the mean |
|---|---|---|---|---|
| A | 310 | 62 | −10 | −2 |
| B | 320 | 66 | 0 | +2 |
| C | 330 | 64 | +10 | 0 |
| Mean | 320 | 64 | | |

**The spreads.** The **variance** of a quantity is its standard deviation squared: the squares of the differences from the mean, added, divided by one fewer than the number of bones. The **covariance** of two quantities is built the same way from the products of their differences; it is positive when the two tend to rise together.

- variance of $L$: $(100 + 0 + 100)/2 = 100$ mm² (SD 10 mm);
- variance of $W$: $(4 + 4 + 0)/2 = 4$ mm² (SD 2 mm);
- covariance of $L$ and $W$: $\bigl((-10)(-2) + (0)(2) + (10)(0)\bigr)/2 = 10$ mm².

**The first mode** is the direction in the $(L, W)$ plane along which the bones spread most. For two numbers with variances $a$ and $c$ and covariance $b$, the largest spread and the least are

$$\lambda_{1,2} = \frac{a + c}{2} \pm \sqrt{\left(\frac{a - c}{2}\right)^2 + b^2},$$

and the first mode points at an angle $\theta$ from the $L$ axis with $\tan 2\theta = 2b / (a - c)$.

Here $a = 100$, $c = 4$, $b = 10$:

$$\lambda_{1,2} = 52 \pm \sqrt{48^2 + 10^2} = 52 \pm 49.03, \quad \text{so } \lambda_1 = 101.03 \text{ and } \lambda_2 = 2.97 \text{ mm}^2.$$

$\tan 2\theta = 20/96$, so $\theta = 5.9°$. The first mode is mostly length, tilted a little towards width: about 1 mm wider for every 10 mm longer. Its share of the total spread is $101.03 / (100 + 4) = 97.1$ %. The second mode, at right angles to it, holds the remaining 2.9 %.

In words: these three bones differ almost entirely in one way, being bigger or smaller as a whole. That one pattern is "size", and a single number per bone, its score on mode 1, describes nearly everything about how it differs.

Nine real bones, with no more than eight independent differences among them, can have at most eight modes.

### What the real bones show

**Form (size kept).** In all three bones, mode 1 is size.

| Bone | Mode 1 | Mode 2 | Mode 3 | Mode 1 at 1 SD moves the surface by | Mode 2 at 1 SD |
|---|---|---|---|---|---|
| Humerus | 96.2 % | 1.9 % | 0.8 % | 11.7 mm | 1.6 mm |
| Ulna | 93.9 % | 2.5 % | 1.2 % | 7.9 mm | 1.3 mm |
| Radius | 97.1 % | 1.2 % | 0.6 % | 8.3 mm | 0.9 mm |

(The movements are root-mean-square over the surface.)

Mode 1's scores follow each bone's centroid size exactly, and follow the donor's stature with a **correlation coefficient** $|r|$ of 0.91 in all three bones. The correlation coefficient runs from 0, no straight-line relation, to 1, a perfect one. The sign of a mode is arbitrary, which is why it is quoted as $|r|$. Taller donors have bigger bones, as expected. Mode 2 is small, and its scores follow none of stature, sex or age with $|r|$ above 0.45.

**Shape (size removed).** With size taken out, the differences spread over more modes: mode 1 holds 51.1 % in the humerus, 36.4 % in the ulna and 35.4 % in the radius.

## Step 5: how many modes can nine bones support?

A model with every mode reproduces its own nine donors perfectly, but that proves nothing. Three measures from the shape-modelling literature ([Davies et al. 2002](../appendix/sources.md#davies2002ssm)) say how many modes are worth keeping:

- **Compactness:** the share of the variance the first few modes hold (the table above).
- **Generalisation, by leave-one-out:** build the model from eight donors, then try to rebuild the ninth from it. The **leave-one-out error** is the mean distance between the rebuilt bone and the real one, averaged over all nine choices of the donor left out. It asks whether a mode found in eight people also describes a ninth.
- **Specificity:** draw shapes at random from the model and measure how near each lies to the nearest real donor. It asks whether the model makes bones that look like real ones.

**Leave-one-out error** (form; mean distance in mm, mean over the nine):

| Modes kept | 0 | 1 | 2 | 3 | 7 |
|---|---|---|---|---|---|
| Humerus | 10.40 | 2.53 | 2.18 | 2.16 | 1.67 |
| Ulna | 7.23 | 2.09 | 1.72 | 1.68 | 1.55 |
| Radius | 7.48 | 1.52 | 1.38 | 1.32 | 1.16 |

With no modes, the held-out donor is "rebuilt" as the mean of the other eight, and misses by 7 to 10 mm, mostly because of size. Mode 1 alone brings that to 1.5 to 2.5 mm. After that, each mode helps less.

**The rule.** Adding a mode can only bring a held-out donor nearer, so every improvement is positive and a statistical test of it decides nothing. The rule chosen was: **keep modes in order while each lowers the leave-one-out error by at least 5 % of the error before it, and keep at most 3** (a judgement: nine donors cannot support more).

| | Humerus | Ulna | Radius |
|---|---|---|---|
| Form: lowering by modes 1, 2, 3 | 75.7, 14.0, 0.6 % | 71.0, 17.9, 2.2 % | 79.6, 9.3, 4.8 % |
| **Form modes kept** | **2** | **2** | **2** |
| Shape modes kept | 3 | 1 | 0 |

So each bone's form model is size plus one more mode. The size-free shape keeps 3, 1 and 0 modes. The radius's first size-free mode, which holds 35 % of the variance, barely generalises (it lowers the error by 3.1 %); its second and third do better.

**Specificity** for the form models rises only from 2.3–3.8 mm with no mode to 3.0–3.9 mm with all eight. Shapes drawn from the model stay about as near the donors as the donors are to each other.

**This rule is a choice.** In the humerus, mode 4 lowers the error by 21.5 % although mode 3 lowers it by only 0.6 %. With eight donors, the order of the modes by variance is not the order of what generalises. The rule is stated so that it can be changed. All eight modes' variances, the leave-one-out tables and each donor's scores are kept, with the donor's sex, age, stature and mass, so that a later model can relate shape to the person. That personalisation is not built.

## What the mean bone gets right

The mean bones were measured by exactly the rules used on the donors' scans and on the atlas, like for like:

| Quantity | Nine donors (scan), mean ± SD | Mean bone | Atlas |
|---|---|---|---|
| Humerus length, greatest | 324.0 ± 33.6 mm | 323.9 mm | 309.8 mm |
| Humeral head, sphere radius | 24.80 ± 2.37 mm | 25.07 mm | 23.27 mm |
| Width across the epicondyles | 65.7 ± 6.9 mm | 64.9 mm | 63.2 mm |
| Ulna length (M1) | 266.3 ± 25.7 mm | 266.2 mm | 255.1 mm |
| Radius length (M1) | 248.9 ± 25.4 mm | 248.6 mm | 237.5 mm |
| Ulna less radius | 17.40 ± 2.48 mm | 17.64 mm | 17.60 mm |
| Olecranon's tip beyond the radial head's top | 29.75 ± 1.72 mm | 30.09 mm | 22.86 mm |
| Coronoid's tip beyond the radial head's top | −2.35 ± 0.92 mm | −2.25 mm | +1.07 mm |
| Span, olecranon's tip to coronoid's tip | 27.40 ± 1.51 mm | 27.85 mm | 23.93 mm |
| Ulnar styloid beyond the head's dome | 2.54 ± 1.79 mm | 0.66 mm | 0.44 mm |
| Radial styloid beyond the notch's rim | 7.92 ± 1.79 mm | 6.16 mm | 7.71 mm |
| Trochlear notch arc | 190.2 ± 7.8° | 180.0° | 187.7° |

([Martin's maximum length, M1](../joints/fitting-to-ct.md), runs from end to end of the bone along its axis. The relations that depend on the forearm's turn are read in the mean bones' average pose.)

Every length, the head, the width and the elbow relations of the mean bone lie within 0.1 to 0.8 mm of the donors' means, a small fraction of how much the donors differ. The two elbow relations on which the atlas was furthest out, the olecranon at −4.0 SD and the coronoid at +3.7 SD, read on the mean bone as the donors do. The joint fit had to extend the atlas olecranon by 3.56 mm to reach the measured span; the mean bone has it already.

## What averaging blunts

Three rows of that table do not agree, and the reasons differ.

**The ulnar styloid.** Each donor's styloid is a clear spike, standing 2.54 ± 1.79 mm beyond the dome of the ulna's head by the rule the joint fit uses. The mean bone reads 0.66 mm, and by a second rule, measured from the neck, 0.00. Yet the styloid's tip landmark on the mean bone stands 2.09 mm beyond the dome's centre, against the donors' 2.23 mm. The spike is there; the rule fails to see it.

The cause is the effect of the first worked example. The donors' styloids sit at different angles round the ulna's head, from 10 mm towards the back of the hand to 6 mm towards the palm. Their average lies nearer the head's centre line, inside the 3 mm core that the rule counts as dome, not styloid. **A rule's reading on a mean shape is not the mean of the rule's readings on the people.** For the model, the styloid will need either a landmark at its base in the fit, or the joint fit's own styloid correction applied to the mean bone.

**The trochlear notch's arc.** The donors read 190.2 ± 7.8°, the mean bone 180.0°. Most of this is the input, not the averaging. On donor 004, the rule read 185.4° on the scan's voxels, 179.0° on its mesh and 179.5° on its fitted template: on surfaces the rule reads about 6° lower than on voxels. An earlier study of these donors had already found the rule fragile, moving by up to 10° between segmentations.

**The radial styloid.** The mean bone reads 6.16 mm beyond the notch's rim, against the donors' 7.92 ± 1.79 mm. On donor 004, the change from voxels to mesh alone moved this reading by 2.21 mm, and moving the segmentation's floor moved it by up to 2.6 mm. The styloid and rim readings are the least robust of all the measures, and this difference is not yet explained.

Only the mean bone, donor 004's mesh and the fits of donors 004 and 008 have been measured this way so far. The work was stopped early to free the machine; the other donors' fits are still to be measured.

## The atlas against the mean bone

Measured by the same rules, the atlas bones are shorter than the mean bones by 4.4 to 4.7 %:

| Bone | Mean bone | Atlas | Mean longer by |
|---|---|---|---|
| Humerus | 323.9 mm | 309.8 mm | 4.6 % |
| Ulna | 266.2 mm | 255.1 mm | 4.4 % |
| Radius | 248.6 mm | 237.5 mm | 4.7 % |

They are thinner too. To give the atlas bones the mean bones' surface area, they must be scaled up by 1.053 (humerus), 1.126 (ulna) and 1.074 (radius): their areas are 10, 27 and 15 % smaller. Scaled that way and lined up, the atlas and mean surfaces lie 1.1 to 2.0 mm apart on average. They differ most at the ends, where the joints are: the elbow end of the humerus and the ulna, and both ends of the radius.

Shorter does not mean wrong. The atlas's lengths are 0.4 SD below the nine donors' mean, well inside their spread. The donors' own forearm bones are about 4 % longer than a large CT study's proportions of their recorded statures would predict ([Hong et al. 2021](../appendix/sources.md#hong2021)), and the reason is not known. Which size the default arm should take is one of the open choices below.

## Stage 3: the mean bones in the arm, staged

**Two choices, made.** The project's owner decided on 2026-11-29 that the default bones weight the sexes equally, and that they keep the donors' own mean size rather than being scaled to another study's proportions. With four women and five men, each woman's bone now counts 1/8 and each man's 1/10 in the average, so the women and the men each make up half of it. Every donor's sex stays on record, so the sexes can be separated later. The weighting moves the mean towards the women by about 2 mm in length: the humerus is 321.3 mm along its axis, against 323.5 mm with every donor counted once.

Measured by the same rules as before, the mean bones sit within 0.16 SD of the donors on every length, the head and the width across the epicondyles, and within 1 SD on the elbow's relations. For example:

- the humerus is 321.7 mm long, against 321.8 ± 33.7 mm, the sexes weighted equally;
- the olecranon–coronoid span is 27.09 mm, against 27.33 ± 1.57 mm.

The ulnar styloid stays blunted, as the section above explains.

**The swap is built, but only as a variant.** A variant is a version of the model built beside the committed one, so that the two can be compared. This one, `mean-bones`, puts the three mean bones in the atlas arm, and the default model still uses the atlas bones. Five steps build it:

1. **Map the atlas onto the mean.** Each atlas bone is fitted to its mean bone with the same template fit as the donors. Afterwards every point of the atlas surface has a place on the mean bone, within 0.02 to 0.04 mm on average.
2. **Place the mean bones where the atlas has its bones.** The humerus takes the atlas humerus's frame, so the shoulder's centre stays. The mean head is 24.4 mm in radius against the atlas's 22.9, so its centre is moved 2.0 mm out of the shoulder socket, and the head meets the socket as the atlas's did.

   The forearm bones sit on the humerus as the donors' did. Each donor's forearm is first turned to the atlas's elbow bend (15.6°) and forearm turn, so that bones lying at different angles are not averaged into a blunted mean, as in the first worked example. The hand moves rigidly with the end of the radius.
3. **Carry everything else through the map.** A point that lies on an atlas bone moves to its place on the mean bone. A point between bones moves by a blend of the bones' moves, the nearest bone counting most.

   So every muscle attachment found by where an atlas muscle touches an atlas bone is found again at the corresponding place on the mean bone. The landmarks, the joint centres, the wrapping surfaces, the nerves' and veins' paths all move with them. The muscles keep their measured strengths; only their paths move.
4. **Re-seat the elbow.** The joint surfaces, the cartilage map, the seat and every ligament's footprint, including the measured footprints of the medial collateral ligament, are fitted again on the mean bones by the same rules.

   The mean elbow needed far less seating than the atlas's: the ulna moved 0.95 mm and turned 1.1°, against 2.48 mm and 6.2°. The atlas ulna's three corrections, its shortening, the seat of its head and the extended olecranon (see [Fitting bones to CT scans](../joints/fitting-to-ct.md)), are not used. They fixed faults of the atlas bone that the mean bone does not have.
5. **Check before switching.** Every test of the model was run on the variant.

**What the check found.** The variant is not yet good enough to become the default.

- **New failures.** It fails 22 measured checks that the atlas model passes. Among them: the biceps' lever at the elbow peaks at 104° instead of within the measured 80–93°; seven checks at the shoulder fail; and the relaxed elbow finds no resting angle.
- **New passes.** Two measured checks that the atlas model fails now pass: the strength of sideways wrist bending, and one wrist muscle's lever as the forearm turns.
- **Other failures, not judged against a measurement.** Thirty-eight are numbers quoted in this book, and pinned values of the model's own. Thirteen are checks that read atlas files directly or were written for the atlas's geometry.

Most of the new failures have two causes. Several parts were fitted to the atlas bones and only carried across, not fitted again: the wrist bones' seat, the joint between the forearm bones, the shoulder's seat and the elbow's lateral flank. And the muscle surfaces that cross the elbow were stretched by the map rather than attached by measured sites.

**The atlas against the donors, one SD and beyond.** The atlas lies more than one standard deviation from the nine donors in 10 of the 23 quantities measured. The furthest:

- the olecranon, −3.9 SD;
- the coronoid, +3.8 SD;
- the angle of the forearm to the elbow's axis, −2.7 SD;
- the olecranon–coronoid span, −2.2 SD.

The mean bones lie beyond one SD only on the styloid, which averaging blunts, and on two readings of the forearm's posture.

**The carrying angle.** One difference was found only when the bones were put in the arm. With the elbow straight, the forearm of a real arm angles away from the body; this angle is called the **carrying angle**. It is 11.6 ± 3.2° in men and 16.7 ± 2.6° in women ([van Roy et al. 2005, abstract](../appendix/sources.md#vanroy2005)). The atlas arm's is 0.3° (−1.9° since its forearm was re-seated in joint round J25); the mean bones' is 13.4°. On the mean bones, the wrist therefore sits about 72 mm further from the body. Joint round J27 found where the atlas loses it, by measuring the angle between each bone's shaft and the elbow's axis as Bottlang did ([Bottlang et al. 2000](../appendix/sources.md#bottlang2000)) on the nine donors: the atlas humerus lies within their spread, and the atlas ulna's shaft is tilted about 12° inwards of theirs. The mean bones match the donors on both. Joint round J28 followed the atlas ulna along its length: its notch sits on the humerus as the donors' do, and the tilt starts just below the coronoid and carries the whole forearm, the radius and the hand with it. A **measured ulna** is staged beside the default (the variant `measured-ulna`): the atlas ulna's shaft turned 10.1° outwards about the capitellum's centre over 12.5 to 25% of its length, the radius and the hand turned with it, the notch, the coronoid and the olecranon kept. Its shaft then lies 95.3° from the elbow's axis (the donors 95.5 ± 4.4°), and the carrying angle is 8.8°, inside the sexes-equal band of 6.4 to 21.9°. The default keeps the atlas ulna until the atlas bones are replaced as a set.

What adoption still needs is listed in the stage 3 report (`reports/ownmesh-stage3.md`, section 7): fit those parts again on the mean bones, measured attachment sites for the muscles that cross the elbow, the tissue rebuilt, and then every measured check run again.

**Stage 4a: the joint fits run again on the mean bones.** Own-mesh stage 4a ran every fit that stage 3 had only carried through the map again on the mean bones, each by its own committed script and rule, against the same data: the shoulder's seat, the joint fit of the wrist and forearm bones, the contacts of the radio-ulnar joint and the olecranon, and the membrane (`reports/ownmesh-stage4a.md`). The default still uses the atlas bones. It then sorted stage 3's 22 new measured failures (computed there):
- **1 fixed by a re-fit:** the relaxed elbow finds its rest again.
- **1 a fault of the test:** Bottlang's angle between the elbow's axis and the humerus's shaft was read on the lateral side, where his 86.1° is the medial angle. Read as measured, the atlas fails it (91.5°) and the mean bones pass (86.9°). Bottlang's check had passed the atlas only through that fault, so it now fails on the default, honestly ([Stage 4](../joints/real-elbow.md)).
- **17 from atlas geometry carried across:** the surfaces and attachments of the muscles that cross the elbow, the shoulder's attachments and the nerve's stations, which wait for measured sites.
- **3 genuine disagreements:** the elbow's anterior bundle never meets the mean humerus (two tests), and its laxity with that bundle cut at 120°.

The re-fits add two measured failures: in Kahmann's potted rig the radius takes 21 % against 39 to 75 %, and the olecranon's stop meets at straight. On the mean bones the carrying angle (11.8°) and Bottlang (86.9°) both pass, where the default fails both.

**The joint fit's own choice is a disagreement.** On the mean bones the fit's selection rule (Akaike's information criterion, which weighs a better fit against the number of corrections it takes) chose to move and shorten the radius and to shorten the ulna by 8.5 mm. Nearly all of that gain is one relation: the radial head against the coronoid, which the mean bones miss by −4.4 SD of the measured value ([Doornberg et al. 2006](../appendix/sources.md#doornberg2006)); the nine donors themselves read −2.27 ± 1.17 mm by the same rule. With that relation left out, the rule chooses moving the carpus alone, and that is the variant's seat: no correction of the mean ulna, and 15 of 17 carpal spaces inside the CT wrists' range ([Fitting bones to CT scans](../joints/fitting-to-ct.md)).

**Stage 5: the set weighed as the default.** Own-mesh stage 5 ran every check on the mean bones beside the default (`reports/ownmesh-stage5.md`).

What the mean bones gain, by measurement:
- three checks the default fails now pass: the humerus's axis against Bottlang (86.9°), the forearm axis with its side (93.6°) and the ulna's shaft (95.5°);
- the carrying angle passes too (11.9°);
- so do the shape of the elbow's bending strength across angles ([Pinter et al. 2010](../appendix/sources.md#pinter2010)) and one wrist lever ([Loren et al. 1996](../appendix/sources.md#loren1996)).

What they lose: 18 measured checks and 2 rig criteria that the default passes. None of them is a pass the default gets for a wrong reason. Each comes from one of two causes:
- parts still carried from the atlas onto the mean bones: the shoulder's insertions, the biceps's and triceps's wrapping surfaces, the wrist paths and the ulnar nerve's stations;
- elbow rules built after the mean bones were last fitted, and not yet applied to them: the radial head stands 1.0 mm off the capitellum at rest, against at most 0.55 mm measured.

Two further checks pass on the mean bones (Smithson's loaded shares and Kim's head travel). They are not counted until the radial head is seated by those rules, since a head that bears late can pass them for the wrong reason.

The swap waits for ten listed items, the largest being measured shoulder insertions and the tissue built on the new bones.

**Stage 6: the first six items worked on the mean bones.** Own-mesh stage 6 took the first six items on the variant (`reports/ownmesh-stage6.md`):
- **The elbow's seat.** The mean bones now take the elbow rules built after they were last fitted: the forearm's axis passes 0.4 mm behind the radial head's centre, as measured in living forearms ([Oki et al. 2019, abstract](../appendix/sources.md#oki2019)), and the forearm is seated so that the capitellum's centre lies where the nine donors have it. The joint's contacts were fitted again on that seat. The radial head now stands 0.44 mm off the capitellum at rest, inside the 0.55 mm measured. The head's travel through rotation falls to 0.40 mm, against 1.17 ± 0.56 mm measured ([Kim et al. 2011, abstract](../appendix/sources.md#kim2011)): its earlier pass came from the head's fitted orbit, so it was a pass for a wrong reason, and it is now an honest failure, as on the default.
- **The biceps's path.** Where the radius's shaft wrap ends, the path now passes over the end's edge instead of being drawn straight through the bone (the default since defaults round D1, on both bone sets). On the mean bones the jump at the end is gone, but another, from how the builder counts the tendon's turns about the shaft, remains in strong pronation.
- **The ulnar nerve.** Its stations are now placed by their measured rules on the mean bones' own landmarks. Its strain above the cubital tunnel with flexion is 8.4 %, inside the measured 6.7 to 11.9 % ([Mihata et al. 2025](../appendix/sources.md#mihata2025)), but its slide 3 cm above the tunnel is now 12.1 mm, against 7 ± 3 mm measured ([Novak et al. 2012, abstract](../appendix/sources.md#novak2012)). Both follow how far behind the elbow the nerve is held, which a judged rule sets (the tunnel midway between the epicondyle and the olecranon's tip); on the atlas's short olecranon it is 4 mm nearer the axis.
- **Not yet cleared:** the triceps (the same rule that passes on the atlas's short olecranon gives levers above all ten of Murray's arms on a normal-sized one), the wrist levers of two thumb and wrist tendons (the atlas carpus sits on the larger mean radius) and the elbow's anterior ligament band at 120°.
- **Two earlier passes withdrawn.** The radial head's travel (above) and the shape of the elbow's bending strength across angles ([Pinter et al. 2010](../appendix/sources.md#pinter2010)): on the mean bones that passed only while the biceps's path cut through the radius.

**Stage 8: the triceps settled by the donors, and the shoulder on the mean bones.** Own-mesh stage 8 (`reports/ownmesh-stage8.md`):
- **The triceps.** The rule that wraps the triceps over the olecranon was read on each of the nine donors' own ulnae and humeri. At 30° of flexion, how far the olecranon reaches behind the elbow's axis plus half the tendon's thickness is 33.4 mm on average (the sexes weighted equally; men 34.2, women 32.6), from 28.0 to 36.4 mm. All nine lie above the top of Murray's ten arms (28.0 mm; [Murray et al. 2002](../appendix/sources.md#murray2002)), eight of them if each donor's flexion is read by the model's own convention. The model's atlas olecranon gives 26.3 mm, below every donor. So the default's pass of Murray's triceps check rests on an olecranon shorter than any donor's: it does not count. The disagreement is between the rule and Murray's arms, not the mean bones; what would settle it is the tendon's thickness over the olecranon's tip, or a lever measured on the same arms as the olecranon.
- **The humeral head.** The mean bones now take the head's own fitted radius, 24.87 mm, instead of the atlas's carried onto them (24.35 mm).
- **Still not cleared:** the biceps's second jump (the builder counts the tendon's turns about the radius from the path's points, but where the path comes over the shaft's end it turns from the end's edge), the two thumb and wrist tendons, and the anterior ligament band.

## Try it by hand

1. **Check the first worked example.** Two 300 mm bones, centred, one pointing up the page and one turned 90°. Average them without turning one onto the other: the mean runs from $(-75, -75)$ to $(75, 75)$, 212.1 mm long.
2. **Predict, then check: a smaller turn.** Two 300 mm bones, centred, at 60° to each other. How long is their unaligned mean? Each half-bone lies 30° from the line between them, so the mean is $300 \cos 30° = 259.8$ mm long. The smaller the turn, the less the average is blunted.
3. **Count a handle.** A cube has $\chi = 8 - 12 + 6 = 2$. A bone mesh with one tunnel through it has $\chi = 0$. What does the radius of donor 010, with $\chi = -4$, have? Three handles: $2 - 2 \times 3 = -4$.
4. **Redo the second worked example with a new bone.** Replace bone B by $(320, 64)$, at the mean. The variances become 100 and 2 mm², the covariance 10 mm². Show that $\lambda_1 = 101.0$ and $\lambda_2 = 1.0$ mm², and that mode 1 now holds 99.0 % of the spread.
5. **Apply the mode rule.** From the ulna's leave-one-out errors, 7.23, 2.09, 1.72 and 1.68 mm for 0 to 3 modes, work out how much each mode lowers the error before it: 71.1, 17.7 and 2.3 %. (The report's 71.0, 17.9 and 2.2 % come from the unrounded errors.) The third is under 5 %, so two modes are kept.

## What this model leaves out

- **The swap itself.** The default model still uses the atlas bones. The mean bones are built into the arm only as the variant `mean-bones`. Weighed again in own-mesh stage 5, it passes four measured checks the default fails. It still fails 18 measured checks and 2 rig criteria that the default passes, so it is not yet the default. Own-mesh stage 6 cleared the elbow's seat on it and placed its ulnar nerve by measured rules; the triceps, two wrist levers, the nerve's slide, the elbow's anterior ligament band and the shoulder remain.
- **The hand, the shoulder blade and the collarbone.** The hand's bones are not separated in these scans, and only the humerus, ulna and radius were modelled.
- **Young adults, and most of the world.** Nine cadaver arms aged 39 to 65, all right arms, are the whole sample. Larger collections of other bones, for example of the wrist and the shoulder, are planned for later.
- **The inside of the bone.** The meshes are outer surfaces; the dense wall and the marrow are not separated in them.
- **A fit that cannot fold.** Up to 0.8 % of triangles fold at the sharpest tips.
- **The full check.** Only the mean bone and two donors' fits have been measured against the scans, and a second build to confirm the files byte for byte was started but not finished.
- **Bones shaped to a person.** Every donor's scores are kept with their sex, age, stature and mass, but no bone is yet shaped to anyone.

What the model still lacks, and which checks fail, is kept in [What the model leaves out](limits.md).

## Summary

- The atlas bones are one man's. The MULTIS whole-arm CT of nine donors (4 women, 5 men, 39 to 65; CC BY 4.0, Cleveland Clinic Foundation) gives the humerus, ulna and radius of nine people.
- A single threshold fails on the thin ends of older bones; the bones are grown from bright seeds instead, then drawn as closed triangle surfaces. Four of the 27 surfaces had small tunnels, handles, which the Euler characteristic $V - E + F$ reveals.
- One handle-free template, fitted to every bone in two passes, gives every point a partner on every bone, within 0.03 to 0.07 mm on average; a few triangles fold at the sharpest tips.
- Generalised Procrustes lines the shapes up and averages them, with size kept (form) or removed (shape). PCA finds the main directions in which they differ: mode 1 is size, 94 to 97 % of the differences, following stature at $|r|$ 0.91. Leave-one-out error supports two form modes per bone.
- The mean bone keeps the donors' lengths and elbow relations within 0.8 mm. Averaging blunts the ulnar styloid as a rule reads it, and the notch's arc reads about 6° low on any surface.
- The atlas bones are 4.4 to 4.7 % shorter than the mean bones. The default bones weight the sexes equally at the donors' own size. Built into the arm as the variant `mean-bones`, with every attachment carried through a map of the atlas bones onto them, they fix the atlas's elbow ends and give a 13.4° carrying angle. In own-mesh stage 5 they still failed 18 measured checks and 2 rig criteria that the atlas model passes, mostly parts still carried from the atlas, so they are not yet the default.

**Next:** [How much does a bone bend?](bone-bending.md) asks how far the bones themselves give under load.
