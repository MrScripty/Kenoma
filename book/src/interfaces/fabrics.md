# Fabrics: two families of fibres

**The question.** How do you describe a sheet woven from fibres that run two ways, and where do its constants come from?

Fascia, aponeuroses and joint capsules are not uniform. Each is a soft matrix with bundles of collagen running through it, in layers whose bundles run in different directions. Such a sheet pulls hard along its fibres, barely across them, and not at all when it is shortened. A simulator that gives it one modulus in every direction makes it pull where it should be slack and push where it should wrinkle, and the simulator's own elbow capsule did exactly that until it was rebuilt as a fabric.

By the end you will be able to write the energy of a sheet with two families of fibres, explain why the matrix between them matters even when it is weak, and say what kind of test its constants must come from.

## Two families in a soft matrix

A **fabric**, in this book, is a sheet whose stiffness comes from two or more fibre families that carry tension only, held in a soft matrix. Its energy for each unit of volume is the sum of three parts:

$$ W = \underbrace{\frac{\mu}{2}\left(\lambda_1^2 + \lambda_2^2 + \lambda_3^2 - 3\right)}_{\text{matrix}} \;+\; w_a(\lambda_a) \;+\; w_b(\lambda_b) $$

In words: the matrix's energy, as for the [ground substance](../tissue/stored-energy.md), plus one fibre energy for each family, each depending only on how far its own fibres are stretched. A family with unit direction $\mathbf a$ in the sheet is stretched by $\lambda_a = |F\,\mathbf a|$, the length that a unit arrow along its fibres has after the [deformation](../tissue/deformation.md). Each $w$ is zero when its fibres are not stretched.

The fibres decide what the sheet does in tension. The matrix decides two things the fibres cannot.

- **What the sheet does when it is shortened.** Then its fibres are slack, and the matrix is all there is.
- **Whether the sheet has a shape at all.** A motion that stretches no fibre is free unless the matrix resists it. Shearing a sheet whose two families run along its edges changes neither family's length to first order, and without a matrix the balance search meets a singular matrix, as in [Sheets that only pull](membranes.md).

So the matrix is kept, even where it is a hundred times softer than the fibres.

## A worked example

Take a square of sheet with one family along each edge. Its fibres, once straight, have a modulus of 2.97 MPa, the linear modulus fitted to tensile tests of the shoulder's joint capsule ([Moore et al. 2010](../appendix/sources.md#moore2010)). Its matrix has $\mu = 0.02$ MPa. Pull it and then push it along one family, its sides free, and compare it with an isotropic sheet of the same tensile modulus.

The isotropic sheet keeps its volume, so its Young's modulus is $3\mu$ and $\mu = 2.97/3 = 0.99$ MPa. Pulled with its sides free, a solid that keeps its volume has a nominal stress $\mu(\lambda - \lambda^{-2})$ ([Stored energy and stress](../tissue/stored-energy.md)).

| Stretch along a family | Isotropic sheet, $0.99(\lambda - \lambda^{-2})$ | Fabric: fibres | Fabric: matrix, $0.02(\lambda - \lambda^{-2})$ |
|---|---|---|---|
| 1.02 (pulled) | +0.058 MPa | $2.97 \times 0.02 = $ +0.059 MPa | +0.001 MPa |
| 0.90 (pushed) | −0.331 MPa | 0 | −0.0067 MPa |

Pulled, the two sheets are nearly the same: that is how the fabric's fibres were chosen. Pushed by 10 %, the isotropic sheet resists 50 times as hard as the fabric. A capsule lies folded over the joint and is shortened in one place or another at almost every angle, so this is the case that matters.

The tissue arm met it. Its elbow capsule, built first as an isotropic sheet with the capsule's tensile modulus, was laid slack between full extension and 120°, yet still pulled 17 N on the humerus behind the joint and 7 N in front with the elbow at rest at 90°: a sheet drawn bulging off the bones cannot change its curvature as the joint turns without stretching in its own plane, and an isotropic sheet resists that as hard as it resists tension. Rebuilt as a fabric of two tension-only families, one along the lines from bone to bone and one across them, in a matrix of $\mu = 0.02$ MPa, the same sheets pulled 2.7 N and 0.5 N at rest. In seven elbows from donors, cutting the capsule with the ligaments intact changed no laxity that was measured ([Nielsen & Olsen 1999, abstract](../appendix/sources.md#nielsen1999)), which a capsule that pulls hard at rest would contradict.

## Fibres at an angle

The arm's fascia has layers whose bundles cross at an angle, and no measurement of their directions relative to the arm has been found. With two families at $\pm\varphi$ to a direction, a stretch $\lambda_1$ along it and $\lambda_2$ across it lengthens both by $\lambda_f = \sqrt{\lambda_1^2\cos^2\varphi + \lambda_2^2\sin^2\varphi}$ ([Sheets that only pull](membranes.md)). For a small stretch $\varepsilon$ along direction 1 with nothing across, $\lambda_f \approx 1 + \varepsilon\cos^2\varphi$, so the fibres' stress along their own direction is $E_f\,\varepsilon\cos^2\varphi$, and its component along direction 1 carries one more factor $\cos^2\varphi$:

$$ E_1 \approx E_f\cos^4\varphi \qquad E_2 \approx E_f\sin^4\varphi $$

In words: **a pair of families at an angle is stiff along the line they straddle and soft across it, by the fourth power of the cosine and sine of the angle.** At ±37° to the arm's axis, $\cos^4 37° = 0.41$ and $\sin^4 37° = 0.13$, a ratio of 3.1. At ±20° the ratio is 57. The direction of a fabric's fibres is as much a part of its law as their modulus.

## Constants come from tests that pull two ways

A sheet is tested by cutting a strip and pulling it, or by cutting a cross and pulling all four arms at once. The first is a **uniaxial test**, the second a **biaxial test**. The two give very different pictures of the same tissue.

- Human aponeurosis of the calf, pulled in strips, was 196 to 323 MPa along its fibres and about 0.4 MPa across them ([Shan et al. 2019](../appendix/sources.md#shan2019)): a ratio of several hundred.
- Pig aponeurosis of the triceps, pulled in crosses with both arms stretched equally, carried stresses along and across in a ratio of about ten, and was fitted by inverse finite-element analysis with a matrix of 0.185 MPa and fibres of 44 MPa ([Grega et al. 2020](../appendix/sources.md#grega2020)).
- Sheep fascia lata was stiffer along than across by 6.1 times when pulled in strips, 3.2 times when held from narrowing, and 2.1 times when pulled equally both ways ([Aparici-Gil et al. 2025, Table 1](../appendix/sources.md#aparicigil2025)).

The last is the warning. Stretching one direction of that fascia stiffens the other. A law with two families that store energy independently has no term that does this, and constants fitted to the strip tests describe the tissue in strips. A sleeve round a swelling muscle is stretched both ways at once, so its constants should come from biaxial tests, and a law fitted to one kind of test is checked by running it through the others. A term in which each family's energy depends on the other's stretch, or a spread of fibre directions about each family's mean ([Gasser et al. 2006](../appendix/sources.md#gasser2006), whose record only was checked for this book), are the usual ways to add the coupling.

## Try it

The sleeve of [Sheets that only pull](membranes.md) is a fabric of two families with a soft matrix. Its laboratory shows how the direction of the families sets what a fabric does.

<kenoma-lab name="pressed-sleeve"></kenoma-lab>

1. **Fibres at ±37°.** At 13 mmHg with the matrix on, the sleeve stretches 0.63 % round the arm. The families straddle the arm's axis, so round the arm they are the soft direction.
2. **Predict, then check.** Turn the fibres to run round the arm. The fibres now lie along the stretch: predict the ratio of stretches before reading it. By $\cos^4 53° = 0.13$ against $\cos^4 0° = 1$, the fibres alone would make it about 7.6. The lab gives 0.095 %, 6.6 times less; the matrix carries part of the load in both.
3. **Fibres along the arm.** Now no fibre lies round the arm and only the matrix resists: 4.6 %.
4. **The matrix's second job.** With the fibres along the arm, take the matrix away. Nothing resists, and there is no balance.

## Check against measurement

No mechanical test of the arm's fascia, septa or brachialis aponeurosis has been published in a form read for this book, and the one biaxial test of the bicipital aponeurosis reports its moduli only in a closed full text ([Ocran et al. 2025, abstract](../appendix/sources.md#ocran2025)). The fabric's constants in this book are therefore borrowed from fascia lata, from the calf's aponeurosis and from the pig's triceps, and its fibre directions are chosen. What is checked is the capsule's behaviour against the elbow it holds: the [joint chapters](../joints/ligaments-3d.md) compare the model's ligaments and joints with donor elbows.

## What this model leaves out

- **The fibres' soft start.** Collagen bundles are wavy and straighten as they are first stretched, so a real fabric starts soft and stiffens. The capsule's fibres follow the ligament law of [Ligaments: passive ties](../muscle/ligaments.md); the sleeve's are straight from the start.
- **Coupling between the families**, needed to fit tissue that stiffens across when stretched along.
- **Slow give.** Fascia relaxes to about half its stress over a minute when held stretched ([Bonaldi et al. 2023](../appendix/sources.md#bonaldi2023)); the fabric here is elastic.
- **The sheets themselves.** The tissue arm's fabrics are its elbow capsule, built from bricks, and its sleeve of fascia with its septa, built as membranes ([Sheets that only pull](membranes.md)). The aponeuroses inside the muscles are not built.

## Summary

- A fabric is a soft matrix with fibre families that carry tension only; each family's energy depends on its own stretch.
- The matrix decides what a shortened fabric does and keeps the sheet's shape determined; a fabric pushed by 10 % resists 50 times less than an isotropic sheet of the same tensile modulus.
- The tissue arm's elbow capsule, rebuilt as a fabric, pulled 2.7 N and 0.5 N at rest where its isotropic version pulled 17 N and 7 N.
- Two families at $\pm\varphi$ are stiff along their mean direction and soft across it, about as $\cos^4\varphi$ to $\sin^4\varphi$.
- Along-to-across ratios differ by test: several hundred in strips of human aponeurosis, about ten in equal biaxial tests of pig aponeurosis. A sleeve's constants belong to the biaxial kind.

**Next:** a tendon is a long fabric of fibres all running one way. Its simplest description is a line: [Rods: a line and a frame](rods.md).
