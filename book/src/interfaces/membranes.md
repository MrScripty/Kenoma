# Sheets that only pull

**The question.** How does a sheet of tissue far thinner than the muscle it wraps hold that muscle in shape?

The arm is full of thin sheets. The **deep fascia** is a sleeve of dense collagen under the skin and fat that wraps every muscle of the arm and forearm. The **intermuscular septa** are two walls of the same tissue that run from the sleeve in to the humerus and part the front muscles from the back ones. The **bicipital aponeurosis**, also called the lacertus fibrosus, is a sheet that leaves the biceps tendon and fans out over the forearm muscles. The **interosseous membrane** joins the radius to the ulna along most of their length. Each is under a millimetre to a few millimetres thick, and the bodies they hold are centimetres across. A simulator that built them as solid bricks would need bricks a fraction of a millimetre across; one that left them out would let the muscles spread and fold as no real arm does.

By the end you will be able to work out how thin a stretched sheet becomes, find the tension a sleeve needs to hold a given pressure, and say why a sheet that is not stretched has no shape of its own.

## A sheet stores energy by stretching in its plane

Pull a sheet of cling film between your hands and it resists. Push your hands together and it does not: it crumples. A sheet of tissue behaves the same way, for the same reason. It is so thin that bending it takes almost no effort, and only stretching it along its own surface takes work.

A sheet that stores energy only by stretching in its own plane is called a **membrane**. Two numbers describe how a small square of it is stretched: the stretch ratio $\lambda_1$ along one edge of the square and $\lambda_2$ along the other. The stretch ratio is new length over old length, as in the chapter on [measuring a change of shape](../tissue/deformation.md). The thickness changes too, by a third stretch ratio $\lambda_3$, but nothing pushes on the sheet's faces. A membrane in this state is in **plane stress**: the stress across its thickness is zero, and only the stresses in its plane are left.

## Its thickness follows from its stretch

Tissue keeps its volume ([Tissue keeps its volume](../tissue/volume.md)). A small square of sheet, $a$ by $b$ and $t_0$ thick, has volume $a\,b\,t_0$. Stretched, it is $\lambda_1 a$ by $\lambda_2 b$ and $\lambda_3 t_0$ thick, so its volume is $\lambda_1\lambda_2\lambda_3\,a\,b\,t_0$. Keeping the volume means

$$ \lambda_1\,\lambda_2\,\lambda_3 = 1 \qquad\Longrightarrow\qquad \lambda_3 = \frac{1}{\lambda_1\,\lambda_2} $$

In words: **a sheet that keeps its volume thins by exactly as much as its area grows.** The thickness is not a third unknown. It is fixed by the two stretches in the plane ([Buganza Tepole et al. 2015, section 3](../appendix/sources.md#tepole2015)).

The [ground substance](../tissue/stored-energy.md) stores $W = \tfrac{\mu}{2}(\lambda_1^2 + \lambda_2^2 + \lambda_3^2 - 3)$ for each unit of volume. Put $\lambda_3 = 1/(\lambda_1\lambda_2)$ into it and multiply by the thickness, and the energy of each unit of the sheet's area depends on the two stretches in the plane alone:

$$ W_\text{sheet} = t_0\,\frac{\mu}{2}\left(\lambda_1^2 + \lambda_2^2 + \frac{1}{\lambda_1^2\,\lambda_2^2} - 3\right) $$

In words: the sheet's energy per unit area is its thickness times the energy density of the solid, with the thickness stretch written in terms of the other two. Its slope with $\lambda_1$, times $\lambda_1$, is $t_0\,\mu\,(\lambda_1^2 - \lambda_3^2)$. That is the thickness times the stress along direction 1 of the same solid when its faces are free. So the sheet needs no law of its own: substituting the thickness gives the solid's law in plane stress.

## A sheet of fibres

A fascia is not a uniform rubber. It is a soft matrix with bundles of collagen running through it in two or three layers, each layer with its own direction ([Bonaldi et al. 2023](../appendix/sources.md#bonaldi2023)). Each set of parallel bundles is a **fibre family**. A fibre family stretched by $\lambda_f$ adds an energy $w_f(\lambda_f)$, as the fibres of [Fibres in three dimensions](../tissue/fibres.md) did, with one difference: collagen bundles shortened even slightly buckle and carry nothing. A law whose fibres store energy when stretched and none when shortened is **tension-only**.

The simulator's sheet law has a matrix with $\mu = 2C_1$ and a pair of families at $\pm\varphi$ to direction 1. When the square is stretched along its edges, both families stretch by

$$ \lambda_f = \sqrt{\lambda_1^2\cos^2\varphi + \lambda_2^2\sin^2\varphi} $$

In words: a fibre at an angle to the stretch is lengthened by a mixture of the two stretches, weighted by how nearly it lies along each. Between them the families store $\tfrac12 E_f(\lambda_f - 1)^2$ for each unit of volume when $\lambda_f > 1$ and nothing otherwise, with $E_f$ the modulus of the straightened fibres. Real collagen starts softly and stiffens as its wavy bundles straighten, a part of the curve this law leaves out.

## Under compression it wrinkles

A membrane that is shortened in its plane has two ways out. It can shorten, which costs matrix energy, or it can buckle out of its plane into small wrinkles, which a membrane does for free. A real sheet takes the wrinkles. The theory of sheets that store nothing in the directions they are compressed is called **tension-field theory** ([Steigmann 1990](../appendix/sources.md#steigmann1990) sets it out), and tension-only fibres are a version of it.

For the simulator this is a trap. A sheet that stores nothing in some motion pushes back on nothing, and the [stiffness matrix](../tissue/equilibrium.md) of the balance search has a row of zeros there. The matrix is **singular**: it has no inverse, and a Newton step cannot be computed. A slack sheet has no defined shape, and the simulator has to be given one. Two cures are used. A small matrix stiffness under the fibres keeps a sheet's stretches determined. A small bending energy, the subject of the [next chapter](thin-bending.md), keeps its curvature determined. The skin takes a third way ([Skin, fat and the bursae](../arm/skin-and-fat.md)): its energy is the **relaxed energy**, the least energy the sheet could have over every pattern of wrinkles too small to see, so a compressed direction stores nothing, as a wrinkled sheet's does.

## A sleeve round a pressed body

A sleeve round a muscle is pressed from inside. A cross-section of it is a ring, and the question is how much tension the ring needs.

Cut the ring in half along a diameter and look at one half. The pressure $p$ pushes on its inside. Every bit of pressure pushes square to the ring, so the parts that point sideways cancel between the two quarters, and what is left is the pressure times the length of the cut, $p \times 2r$ for each unit of length along the sleeve. The two cut ends hold it with the tension $T$ in the sheet, one at each end: $2T$. In balance

$$ 2T = 2\,p\,r \qquad\Longrightarrow\qquad T = p\,r $$

In words: **the tension in a sleeve, per unit of its length, is the pressure inside times its radius.** This is **Laplace's law** for a cylinder. $T$ is in newtons per metre, the force carried across each metre of a cut along the sleeve. The stress in the sheet is $T$ divided by its thickness.

The simulator's ring is made of $N$ straight sides. Each side's share of the pressure, $p$ times its length $s$, pushes square to the side, half on each end. A node of the ring gets two such halves, each tilted from its outward direction by the half angle $\pi/N$, so it is pushed out with $p\,s\cos(\pi/N)$. Its two sides pull it in with $2T\sin(\pi/N)$. With $s = 2r\sin(\pi/N)$ the node balances exactly when

$$ T = p\,r\cos(\pi/N) $$

In words: for a ring of straight sides, Laplace's law holds with the distance from the centre to the middle of a side in place of the radius. With 64 sides the two differ by 0.12 %.

## A worked example

The resting pressure in the muscle compartments of the forearm was 9.7 to 12.9 mmHg in children with uninjured arms ([Tharakan et al. 2016, abstract](../appendix/sources.md#tharakan2016)); no adult value has been read for this book. Take 13 mmHg. One mmHg is 133.3 Pa, so $p = 1733$ Pa. Take a sleeve of radius 40 mm, an arm about 28 cm round less its skin and fat, and the forearm's fascia, 0.70 to 0.72 mm thick by ultrasound ([Pirri et al. 2021, Tables 2 and 4](../appendix/sources.md#pirri2021)).

| Quantity | Calculation | Result |
|---|---|---|
| Tension round the sleeve | $1733 \times 0.040$ | 69.3 N/m, 0.069 N/mm |
| Stress round the sleeve | $69.3 \div 0.0007$ | 0.099 MPa |
| Stretch round it, fibres round the arm at 102 MPa | $0.099 \div 102$ | 0.1 % |
| Stretch, if only an 8 MPa across-fibre stiffness resists | $0.099 \div 8$ | 1.2 % |

The modulus of human fascia lata along its stiffer layer averaged 102 MPa in 4 donors, and 4.5 to 12.5 MPa across it ([Bonaldi et al. 2023, Table 1](../appendix/sources.md#bonaldi2023)); no tensile test of the arm's own fascia has been published. So the sleeve needs a tension of about 0.07 N for each millimetre of its length, and stretches by a tenth of a percent to a percent to carry it, depending on which way its fibres run. A sleeve that holds a muscle at rest is barely stretched. If it was 1.2 % shorter than that in the body, it would be slack.

The thickness follows. Stretched 0.63 % round the arm and not at all along it, $\lambda_3 = 1/1.0063 = 0.9937$, and the 0.70 mm sheet thins to 0.696 mm.

## Try it

The ring is a sleeve of fascia in cross-section, pressed from inside. Its fibres can be set to run round the arm, along it, or in two families at ±37° to its long axis: the human limb fascia has its layers at an angle to each other, and that angle is a choice made here, since no measurement of the arm fascia's fibre directions has been found.

<kenoma-lab name="pressed-sleeve"></kenoma-lab>

1. **Check the worked example.** At 13 mmHg with the fibres at ±37° and the matrix on, the tension is 69.7 N/m. The ring has grown to a radius of 40.25 mm, so $p\,a = 1733 \times 0.04025 \times \cos(\pi/64) = 69.7$ N/m: the two agree to rounding. The sheet is stretched 0.63 % round the arm and has thinned to 0.696 mm. Take the matrix away and the stretch rises to 0.74 %: the matrix carries a sixth of the load.
2. **Predict, then check.** Turn the fibres to run round the arm. Will the tension change? It hardly does: 69.3 N/m, because the pressure and the radius set it, whatever the sheet is made of. The stretch falls to 0.095 %, the worked example's tenth of a percent.
3. **Turn them along the arm.** Now only the matrix resists the stretch round the arm. The stretch rises to 4.6 % and the tension to 72.4 N/m: the ring has grown to 41.8 mm, and Laplace's law gives the larger tension for the larger radius.
4. **Take the matrix away.** With the fibres along the arm and no matrix, nothing in the sheet resists a stretch round it. The lab reports that the ring has no defined shape: the matrix of the balance search is singular.
5. **Release the pressure.** Set the pressure to 0. The sides carry no tension, a side can swing sideways for nothing, and again there is no shape. A sleeve that is not stretched is held in shape only by what it wraps.
6. **Watch it fill.** Press **Play**: the pressure rises from zero and the ring grows. The plot shows the stretch round the sleeve against pressure for each fibre direction, with the children's resting pressures marked.

## The arm's sleeve

The tissue arm wraps its muscle bodies in a sleeve of this kind ([Stage 5: a muscle in three dimensions](../tissue/muscle-3d.md)). It is a body of its own: a membrane with nodes and triangles and no bricks (776 nodes over 587 cm² with its septa), round the upper arm from a third of the way down to just above the elbow, 0.60 mm thick in front and 0.80 mm behind, as ultrasound measured the arm's fascia ([Pirri et al. 2021](../appendix/sources.md#pirri2021)). Its law is the fabric's, with fibres of fascia lata, and its two septa are strips of the same sheet bound to the humerus. Each ring of the sleeve is built a little stretched round the limb, by 0.13 to 0.54 %, so that by the ring's law it holds a resting pressure of 8 mmHg, a value composed from measurements in which no adult arm's own fascia was tested.

The muscles slide in the sleeve without friction, and the sleeve may lift off them where they fall away from it (the touching law of [Stuck, sliding, or free to part](interface-laws.md)). Where it was first held to them on both sides, it pulled them outward wherever it had been laid inward of its own outline. After the first balance it presses on the bodies with a mean of 0.2 to 6.8 mmHg, less than the 8 mmHg it was built for: the bodies give way under it, and in the grooves between them it lifts off. At the end of the arm's 2 kg curl, with the flexors working, it presses on biceps and brachialis with 23 to 44 mmHg on average, the order measured inside biceps holding a tenth to a fifth of its greatest effort, 30 to 42 mmHg ([Vedsted et al. 2006, abstract](../appendix/sources.md#vedsted2006)), though the two are not the same quantity; and the muscles in front of the humerus have slid up to 7 cm inside it.

**Dated.** The pressures and slides at the end of the curl in this section were measured before pronator teres was given its pooled fibre length of 6.0 cm and before the passive round softened the line muscles' passive curve. The curl was recorded again on 28 November 2026 (tissue round 20), but the sleeve's pressures were not re-printed from that run, so these numbers are an earlier model's and await a reading of the new recording.

## Check against measurement

No adult resting pressure, no prestrain and no tensile test of the arm's fascia or septa has been read for this book. The sleeve's numbers here rest on fascia of the thigh, on ultrasound thickness of the forearm's fascia and on pressures measured in children. What can be checked is the law itself: the ring of the laboratory meets the polygon form of Laplace's law to rounding, and its sheet thins exactly as $1/(\lambda_1\lambda_2)$.

## What this model leaves out

- **Bending.** A membrane has none. A small bending energy keeps a slack sheet's shape, and a sheet built from bricks has far too much of it: [Bending a sheet, and why thin bricks refuse to](thin-bending.md).
- **The shape of the fibres' curve, and coupling between them.** The fibres here are straight from the start, and the two families do not affect each other. Fitting a fabric to tests in which it is pulled two ways at once is in [Fabrics: two families of fibres](fabrics.md).
- **The body inside.** The pressure here is given. In the arm it comes from muscles that swell as they shorten and press on the sleeve and on each other.
- **How the sleeve meets the muscles.** Muscles slide on the deep face of the fascia, and some forearm muscles arise from it. The laws for stuck and sliding surfaces are in [Stuck, sliding, or free to part](interface-laws.md).
- **The arm's other sheets.** The forearm's fascia and the bicipital aponeurosis are built as an option and are not the default; the aponeuroses inside the muscles are not built as sheets, and the joint capsule of the elbow is built from bricks: [Fabrics: two families of fibres](fabrics.md).

## Summary

- A membrane stores energy only by stretching in its own plane, and nothing pushes on its faces.
- A sheet that keeps its volume has its thickness fixed by its two stretches: $\lambda_3 = 1/(\lambda_1\lambda_2)$.
- Fibres that carry tension only, and a sheet that wrinkles when compressed, store nothing in some motions; without a little matrix stiffness or bending, a slack sheet has no defined shape.
- A sleeve pressed from inside carries the tension $T = p\,r$ per unit of its length; a ring of $N$ straight sides carries $p\,r\cos(\pi/N)$.
- At a resting pressure of about 13 mmHg, a 40 mm sleeve of fascia carries about 0.07 N/mm and stretches by 0.1 % to about 1 %, depending on its fibres.

**Next:** a sheet's small bending stiffness keeps its shape when it is slack, and a sheet made of bricks has the wrong amount of it: [Bending a sheet, and why thin bricks refuse to](thin-bending.md).
