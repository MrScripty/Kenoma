# How the simulator is checked

**The question.** A simulator will print an elbow angle to twelve decimal places whether or not any of them is right. What reasons are there to believe its numbers?

Nobody can compare a simulated arm with a living one at every instant, so belief has to be built from pieces. This simulator rests on four kinds of evidence, and each answers a different question and is silent on the others. Knowing which is which is what lets a reader decide how far to trust a result, including the results in this book.

By the end you will be able to name the four kinds of evidence, say what each can and cannot show, and run one check yourself.

## Two questions

A wrong number can come from two places. The program may fail to solve its equations, or the equations may fail to describe a body. The two failures have names.

**Verification** is the work of determining that a program represents its equations, and their solution, accurately. **Validation** is the work of determining how far those equations are an accurate picture of the real world, for the use the model is meant for ([Thacker et al. 2004, section 1.1](../appendix/sources.md#thacker-2004)). A review written for models of muscle and bone puts them as two questions: "are we solving the equations correctly?" and "are we solving the correct equations?" ([Hicks et al. 2015, section 1.1](../appendix/sources.md#hicks-2015)).

Verification is about mathematics and validation is about physics. Verification comes first, because a mistake in the mathematics can produce the right answer for the wrong reason and so hide a mistake in the physics. And neither can prove a model right in every case: each gathers evidence that the model is accurate enough for a stated use ([Thacker et al. 2004, section 1.1](../appendix/sources.md#thacker-2004)).

Three of the four kinds of evidence below are verification. The fourth is validation.

## Answers known in closed form

Some cases are simple enough for algebra to give the answer, and the simulator can be run on exactly those cases ([Thacker et al. 2004, section 3.1](../appendix/sources.md#thacker-2004)). Every chapter of this book has done it once, in its worked example. A few of the comparisons kept with the simulator:

- A muscle running straight across a hinge, from 0.25 m above it to 0.04 m below, has the length and the moment arm that the triangle of [Stage 1](../muscle/muscle-on-bone.md) gives. At four elbow angles the simulator's path agrees with both to within $10^{-12}$ m.
- A weight on a 0.35 m rod, swinging 2 rad to each side, is far outside the small swings for which a pendulum has a simple formula, but its period is still known exactly. The simulated period agrees to within a millionth of a second.
- A block of rubber-like tissue stretched to 1.3 times its length should pull with its shear modulus times $(1.3 - 1.3^{-2})$ on each unit of its cross-section, if it keeps its volume exactly. The simulated block agrees to within 0.3 %. It should not agree better: its bulk modulus is a thousand times its shear modulus and not infinite.
- Over a whole lift, the energy the arm gains must equal the work done by its active fibres less what joint damping removes. The simulator's account closes to within a millionth of the work.

**What this shows.** That one law, in one case, is computed as intended. Because the case is small, a failure points straight at its cause.

**What it cannot show.** Anything about cases without a formula, and those are all the cases a simulator is built for. The straight path says nothing about a path that wraps round a bone. Closed-form answers check the parts, one at a time.

## Another simulator

The second kind of evidence compares the whole against a program written by other people. [OpenSim](../appendix/sources.md#opensim-core-4.6) implements the same published muscle model ([De Groote et al. 2016](../appendix/sources.md#degroote2016)) and its own rigid-body mechanics. It was run on a published arm with two joints and six muscles ([Arm26](../appendix/sources.md#arm26-osim)), and its results were stored as tables. Given that same small arm and those same muscle curves, this simulator must reproduce them.

This is a test of the program, not of the arm. The arm this book builds has its own anatomy and its own measured parameters, and nothing in it is set to agree with OpenSim. Its results are judged against measurements of real people, in the last section of this chapter. OpenSim serves only as a second, independently written program, run on a shared test case so that the arithmetic of the two can be compared to many decimal places. Measurements cannot do that job. People differ from one another by 30 % or more, so a programming slip that moves a result by 10 % would hide inside the spread of any measurement. Two programs given identical inputs should agree to rounding, so such a slip stands out at once.

| Quantity compared | Cases | Largest difference allowed |
|---|---|---|
| The four muscle curves | over 4000 values | $10^{-12}$ |
| Muscle lengths | over 500, six muscles in many poses | $10^{-12}$ m |
| Moment arms | the same muscles and poses | $10^{-10}$ m |
| Fibre length with fibre and tendon in balance | over 200 cases | $10^{-9}$ m |
| Tendon force in the same cases | | 1 part in $10^{7}$ |
| Elbow angle of a forearm swinging under gravity | every millisecond for 0.5 s | $10^{-9}$ rad |
| Joint angles of the arm driven by its muscles, with rigid and with stretching tendons, including a 2 kg lift | over 150 instants in each run | $10^{-6}$ rad |
| Tendon forces in those runs | | 1 part in $10^{5}$ |

A computer carries about sixteen digits, so the first rows are agreement to within rounding. The runs through time agree less closely, and for a reason that has nothing to do with either program's equations: both step through time, each with its own rule and its own small error. Recomputed by OpenSim itself with a looser setting and with a different stepping rule, the reference runs moved by about $10^{-7}$ rad. A comparison cannot be finer than its reference.

**What this shows.** Two programs, written independently from the same published description, turn the same inputs into the same outputs. A slip of programming in either would have to be matched by the same slip in the other.

**What it cannot show.** That the shared description is right. If both programs took a formula from a paper with a misprint in it, they would agree perfectly and both be wrong, which is why agreement between programs counts as circumstantial evidence and not as proof ([Thacker et al. 2004, section 3.2](../appendix/sources.md#thacker-2004)). Nor does it reach beyond the cases in the tables.

Disagreement is evidence too. On the arm as published, OpenSim's own two ways of getting a moment arm, asking for it directly and measuring how the muscle's length changes as the joint turns, differ by up to 0.15 mm for one muscle where its path wraps round a bone. The comparisons of moment arms and of muscle-driven motion above are made on a copy of the arm with the wrapping removed, where the two ways agree to rounding. A comparison between programs tests their definitions as well as their arithmetic.

## Proofs checked by machine

The third kind of evidence is about the equations themselves. The [appendix of proved properties](../appendix/proofs.md) lists facts such as these: a longer tendon always pulls harder; the formula that turns a fibre's force back into its speed undoes the force–velocity curve exactly; one step of TR-BDF2 never makes a decaying quantity grow. Each has been proved with a proof assistant, which accepts an argument only when no step is missing.

A proof covers every input at once, and no amount of trying examples can do that. But notice what it is about. It is about an equation with exact real numbers. The simulator evaluates the same equation with sixteen-digit numbers and rounds after every operation, and the proof does not read the program at all.

So each proved property is also tried on the program, at many inputs.

- The proof says the speed formula undoes the force–velocity curve for every speed. The program, at 2001 speeds from five times the fastest shortening to five times the fastest lengthening, returns to the speed it started from to within one part in $10^{10}$. That small remainder is the rounding.
- The proof says one step of TR-BDF2 multiplies a decaying quantity by the factor derived in [Stiff equations and implicit steps](stiff-steps.md). The program's step, at 131 values of $h\lambda$ from 0.03 to 100 000, gives that factor to within one part in a million.

There is even a place where real numbers and computer numbers part company. One term of the active force–length curve divides by a width that is zero at a single fibre length. In the computer the division gives infinity and the term comes out as 0, which is also the value the term approaches from both sides. In exact mathematics division by zero has no such answer, so the proof has to state the value 0 at that length explicitly.

**What this shows.** That the mathematics the simulator is built on holds together, for every input and not only the ones tried.

**What it cannot show.** That the program computes that mathematics, which is what the trials at many inputs are for. And it says nothing about bodies: a proof that the tendon curve always rises does not show that a tendon follows the curve.

## Published measurements

The last kind of evidence is the only one that looks at a body. The arm model of [the last part of this book](../arm/anatomy.md) is compared with three sets of measurements. The measured moment arms and fibre movements were not used in building it. The strength measurements were, in part, and the difference matters.

**Moment arms.** In ten arms from cadavers, the greatest elbow moment arm of each muscle was measured ([Murray et al. 2002, table 3](../appendix/sources.md#murray2002)).

| Muscle | Model | Range across the measured arms |
|---|---|---|
| Biceps, two heads | 46.1 and 46.3 mm | 42–54 mm |
| Brachialis | 28.2 mm | 21–30 mm |
| Extensor carpi radialis longus | 31.0 mm | 26–45 mm |
| Triceps, three heads | 18.5 to 21.8 mm | 18–28 mm |
| Brachioradialis | 76.9 mm | 70–90 mm |
| Pronator teres | 15.9 mm | 13–20 mm |

Every one lies inside the range of real arms. Two did not until their origins were placed by measurement rather than by the atlas: the same study found that a muscle's greatest moment arm follows the distance from the axis to its nearer attachment, and brachioradialis and pronator teres now arise at the distance that relation gives for the measured moment arms ([Stage 3](../muscle/whole-arm-1d.md)). With the atlas's own origins they peaked at 52.0 and 10.5 mm, below the range.

**How far the fibres move.** The same group reported the change in fibre length over 100° of elbow movement, 90° for the triceps, as a fraction of optimal fibre length ([Murray et al. 2000](../appendix/sources.md#murray2000)). The model gives 55 % for the long head of the biceps against 56 % measured, 49 % against 48 % for the short head, and 26 % against 28 % for the long head of the triceps. For brachioradialis it gives 59 % against 55 %: with its origin placed by measurement its fibres now travel a little further than measured, where with the atlas's origin they travelled 42 %.

**Strength.** Thirty men pushed and pulled as hard as they could with the elbow held at five angles ([Frey-Law et al. 2012, tables 4 and 5](../appendix/sources.md#freylaw2012)). The men were larger than the man whose anatomy the model is built from, so the model is first made their size, and its muscles are driven as the men drove theirs ([Stage 3](../muscle/whole-arm-1d.md)). Its elbow then straightens more weakly than the average man at four of the five angles, by 0.5 to 0.9 standard deviations, and as strongly at 110°: at 40° it gives 36.8 N·m where the men averaged 50.5 N·m with a standard deviation of 14.7. Nothing in the extensors was adjusted to these measurements, so this is a fair comparison, and it says the model's triceps is on the weak side of ordinary.

The flexors are a different case. Driven the same way the model gives 48.1 N·m at 40° against 62.9 ± 14.8, 66.3 N·m at 65° against 63.0 ± 12.9, and 32.2 N·m at 15° against 56.4 ± 13.5, 1.79 standard deviations below the average there and within one of it at the other four angles. But one number in the model was chosen with these very measurements in view. How long the flexors' fibres are when the elbow is nearly straight was not known for this arm. The value adopted, 1.23 times their optimal length, is among those that bring the flexion torque at 15° within two standard deviations of the men: every value from 1.05 to 1.30 does, the best only just, 1.67 below for 1.08 to 1.13, and 1.23 leaves it 1.79 below, so the adjustment makes the model pass with little to spare. **Calibration** is the adjusting of a model's numbers to improve its agreement with measurements. It is a proper part of building a model, and it is not validation: measurements used to set a number cannot also be used to test it ([Thacker et al. 2004, glossary and sections 4 and 5](../appendix/sources.md#thacker-2004)). The flexion figures show how well one adjustable number could be made to fit, and that here it only just fits.

**Since then** (passive rounds M1 and M2, 28 and 29 November 2026). The figures above are from the round in which the calibration was made. Passive round M1 gave the biceps its measured operating length in place of the calibrated value, and the flexion test at 15° began to fail. Passive round M2 then made the comparison like for like: Frey-Law subtracted each angle's relaxed torque from the men's peaks, and the model's relaxed moment is now subtracted too. The model bends with 27.9 N·m at 15°, 2.11 standard deviations below, and straightens within 0.61 of the men at every angle ([Stage 3](../muscle/whole-arm-1d.md)). The failure is kept: a calibration that is replaced by a measurement does not come back to rescue a test. On today's model, with the elbow's muscles on their measured attachments and the biceps and long triceps on their measured scapular origins (own-mesh stage 11, 3 December 2026), the same like-for-like test gives 40.5 N·m at 40°, 61.2 N·m at 65° and 23.6 N·m at 15°, 2.43 standard deviations below the men there (`reports/ownmesh-stage11.md`, section 1; the first two **derived** from the printed standard scores, −1.51 and −0.14).

**What this shows.** That for these quantities, in these poses, the model behaves like a person within the spread of people, and where it does not, by how much and in which direction.

**What it cannot show.** Anything outside what was measured: other joints, moving contractions, another person. A model is valid for the range in which it was compared ([Thacker et al. 2004, section 4](../appendix/sources.md#thacker-2004)). The measurements carry errors of their own, and were made for their authors' purposes and not to test a model ([Thacker et al. 2004, section 4.3](../appendix/sources.md#thacker-2004)). A torque is a force times a moment arm, so a right torque can hide two errors that cancel, which is why the moment arms are compared separately ([Thacker et al. 2004, section 4.1](../appendix/sources.md#thacker-2004)). In the same way a right total can hide a wrong split: since lane LS1 the share each elbow flexor takes of a held load is compared with living flexors' EMG and elastography, and the model fails all four of those tests while its bending strength at 90° passes against thirty men ([Many muscles, one joint](../muscle/load-sharing.md#tested-like-for-like-lane-ls1)). And a comparison counts only while the model has not been adjusted to pass it, as the flexors show.

## The four side by side

| Evidence | The question it answers | What it leaves open |
|---|---|---|
| Closed-form answer | Is this law computed as intended? | Every case without a formula |
| Another simulator | Do two independent programs agree? | Whether the description they share is right |
| Machine-checked proof | Do the equations have this property for every input? | Whether the program computes those equations |
| Published measurement | Does the model behave like a body, here? | Everything that was not measured |

No row can stand in for another. A model can pass the first three and still describe no arm that ever lived, and a model that matches a measurement may be doing so by a mistake that happens to help.

## A worked example: halving the step

One check asks for no formula, no second program and no measurement, and anyone can run it. A stepping rule of order $p$ has an error in proportion to the step raised to the power $p$. Halve the step, and the error must fall by a factor of $2^p$: 2 for a first-order rule, 4 for a second-order one, 16 for a fourth-order one. If a rule is programmed with a wrong weight or a slope taken at the wrong moment, it usually still gives plausible answers, and this factor is where the fault shows. Refining the step until the answer settles is the most common check on any computed solution ([Thacker et al. 2004, sections 1.1 and 2](../appendix/sources.md#thacker-2004)). The same check made in space, with bricks in place of steps, is [How fine is fine enough?](../accuracy/convergence.md).

Take the weight of [Stepping through time](../rigid/time-stepping.md), let go from 60°, and ask where it is 0.48 s later. A reference computed to thirteen digits says −43.43°. The table gives the size of each rule's error.

| Step | Explicit Euler | Backward Euler | TR-BDF2 | Runge–Kutta 4 |
|---|---|---|---|---|
| 20 ms | 4.624° | 4.849° | 0.042 11° | 0.000 084 4° |
| 10 ms | 2.363° | 2.418° | 0.010 48° | 0.000 005 01° |
| 5 ms | 1.191° | 1.205° | 0.002 62° | 0.000 000 305° |
| 20 ms ÷ 10 ms | 1.96 | 2.01 | 4.02 | 16.85 |
| 10 ms ÷ 5 ms | 1.98 | 2.01 | 4.01 | 16.45 |

To check one cell: $0.042\,11 \div 0.010\,48 = 4.02$. The two first-order rules halve their error, TR-BDF2 quarters it, and Runge–Kutta 4 divides it by a number that closes on 16 as the step shrinks. The semi-implicit rule of [Stepping through time](../rigid/time-stepping.md) is first order too, and its error halves in the same way in that chapter's laboratory.

## Try it

The lab opens with steps of 20 ms. Each press of **Step** halves the step and computes the swing again with all four rules.

<kenoma-lab name="step-halving"></kenoma-lab>

1. **Check the worked example.** The readouts give the first row of the table: 4.624° for explicit Euler and 0.0421° for TR-BDF2. Press **Step**: the errors are 2.363° and 0.0105°, divided by 1.96 and 4.02.
2. **Predict, then check.** After three more presses the step is 1.25 ms, a sixteenth of where it started. What will TR-BDF2's error be? About $0.0421 \div 4^4 = 0.000\,164°$; the lab says 0.000 163°.
3. **Read the first plot.** Each rule's points settle on one of the dashed lines at 2, 4 and 16.
4. **Read the second plot.** It counts the decimal places of the angle that each rule has right. Each halving is worth 0.3 of a place to a first-order rule, 0.6 to TR-BDF2 and 1.2 to Runge–Kutta 4.
5. **A different swing.** Set the starting angle to 170°, nearly upside down, and halve five times. The errors are different and the factors are the same: 1.99 and 2.01 for the two Euler rules, 4.00 for TR-BDF2 and 15.9 for Runge–Kutta 4.

## Faults caught before they became readings

A check of the solver's own state, read before any number is compared with a measurement, catches faults that no comparison would. The skin-and-fat probe of the soft-tissue rounds gives four worked examples ([Skin, fat and the bursae](../arm/skin-and-fat.md)).

- **Read the crossing everywhere** (soft-tissue rounds ST6 and ST7). Two layers of fat that slide on each other must never pass through each other. A check that the layers have not crossed, made over the whole section rather than along the probe's centre line, found the superficial fat passing through the deep fat before any compliance was read; read only on the centre line it had looked clean.
- **A held plane has no curvature** (ST7). Each point of one layer was held on a fixed plane through the nearest point of the other, renewed once a step. For a frictionless slide the surface's curve is the only thing that holds a point in place, and a plane has none, so the points drifted off.
- **The Gauss–Newton stiffness leaves out a faceted surface's folds** (ST7). The nearest point searched afresh at every iteration kept the layers together, but the solver crawled: a surface of triangles bends only at their edges, and the stiffness it was given left that bend out. With it, each press reaches its peak in about thirty steps.
- **A tie one way lets the other face through** (ST7). Holding one layer's nodes on the other's surface did not keep the other's nodes out; a contact the other way does.
- **A free probe slides off a convex limb** (ST8). Pressed with nothing holding it sideways, a frictionless probe on a rounded limb slides off: there is no balance to find. MULTIS's operators held the probe on a line drawn on the skin, so the model's probe is held on its line, like for like.
- **Two faceted surfaces cannot be guarded both ways** (ST9). Tied one way and guarded against crossing the other, two surfaces of flat triangles are over-constrained once they slide far enough. Slid by $s$ round a limb of radius $R$ on triangles $h$ across, the far surface's corner stands about $s(h - s)/2R$ out of the tied surface's chord (derived), so a guard of $\delta$ is breached once $s$ passes about $2R\delta/h$: with $R$ = 35 mm, $h$ = 6.9 mm and the guard's 50 μm, about half a millimetre. The solver then cannot balance. The cure is to tie the corners of one surface on the triangles of the other and to guard nothing; contact mechanics makes the stiffer, convex side the master.

## What this model leaves out

- **How uncertain the inputs are.** The checks above take the model's inputs as given. A muscle's strength and a tendon's slack length are themselves measurements with a spread, and that spread passes through the model into its results. Following it through is a study of its own ([Thacker et al. 2004, section 4.4](../appendix/sources.md#thacker-2004)); [What the model leaves out](../arm/limits.md) lists what is known to matter for the arm.
- **Experiments made for the purpose.** The measurements used here were found in the literature. An experiment designed to test a model records everything the model needs as input, on the same person ([Thacker et al. 2004, section 4.3](../appendix/sources.md#thacker-2004)).
- **Other people.** One model of one arm is compared with groups of other people. [Fitting the arm to a person](../arm/scaling.md) is about closing that gap.
- **How far two runs may differ.** Halving the step checks a stepping rule; it does not say how much a whole run moves when a solver setting changes by a negligible amount. [When two runs disagree](two-runs.md) measures that spread on the arm's curl.

## Summary

- Verification asks whether the equations are solved correctly; validation asks whether they are the correct equations. Neither can do the other's work.
- A closed-form answer checks one law in one case, to rounding. Another simulator checks the whole program, as far as the description both share is right.
- A proof covers every input of an equation and says nothing about the program, so each proved property is also tried on the program at many inputs.
- Published measurements are the only check against a body. The arm model matches most of them within the spread of people and misses some, and a measurement used to set one of the model's numbers no longer counts as a check.
- Halving the step should divide a rule's error by two to the power of its order. It is a check anyone can run.
- Checks of the solver's own state, such as whether two layers have crossed anywhere, catch faults before they become readings: a held plane with no curvature, a stiffness that leaves out a faceted surface's folds, a tie that holds one way, a probe free to slide off, and a guard two faceted surfaces cannot meet.

**Next:** a solver can be verified and still give two runs that disagree. How large a difference is the model's own spread? [When two runs disagree](two-runs.md).
