# Finding the pose where every force balances

**The question.** A hinge is told its angle and that is its whole pose. A joint with six freedoms is told one of six numbers. Where do the other five come from?

They come from the forces. The forearm settles in the pose where the push of cartilage, the pull of ligaments and muscles, its own weight and whatever load is applied all cancel. The simulator has to find that pose before it can report a joint force, a ligament strain or a laxity, and it has to notice when no such pose exists.

By the end you will be able to take a step of Newton's method by hand, say why a slack joint defeats the plain method and what cures it, and read the simulator's search for balance step by step.

## Balance in five freedoms

[Torque](../rigid/torque.md) said when a body is in balance: when the forces on it add up to zero and the torques on it add up to zero. For the forearm on the humerus there is one such condition for each freedom of [the first chapter of this part](what-a-joint-is.md). The bend is given: the reader, or the muscles, hold it. That leaves five conditions, one for each of the three slides, the tip and the twist, and five unknown numbers to satisfy them.

For any trial pose the simulator can add up what acts along each freedom: the contact forces of [Cartilage in contact](contact.md), the bundle tensions of [Ligaments between real bones](ligaments-3d.md), gravity and the applied load. The sum along one freedom is that freedom's **out-of-balance force**: a force in newtons for a slide, a torque in newton-metres for a tip or a twist. The pose is in balance when all five are zero.

There is no formula for that pose. The out-of-balance forces depend on it through cartilage that touches in some places and not others and through bundles that are slack, in their toe or on their straight part. The pose has to be searched for.

Energy describes the same search. The out-of-balance force along a freedom is the downhill slope of the total energy along it: the energy stored in cartilage and ligaments together with the energy the loads lose as the forearm gives way to them. A pose in balance is a level place in that landscape, and a balance the joint will stay in is the bottom of a valley.

## Newton's method

Take one freedom first. Let $x$ be the position along it and $f(x)$ the out-of-balance force there, counted positive when it pushes towards larger $x$. We want the $x$ at which $f$ is zero.

Near any point a smooth curve is close to its [tangent](../math/derivatives.md), the straight line with the curve's slope there. Moving by a small amount $\Delta$ changes $f$ by about its slope times $\Delta$. In a joint the force that pushes onward shrinks as the tissue is loaded, so the slope of $f$ is negative, and it is convenient to name its size. The **stiffness** $K$ at a pose is the rate at which the out-of-balance force falls as the position grows:

$$ K = -\frac{df}{dx} \qquad\text{so that}\qquad f(x + \Delta) \approx f(x) - K\,\Delta $$

Ask the straight line where the force would vanish: $f(x) - K\,\Delta = 0$. That gives the step

$$ \Delta = \frac{f(x)}{K} $$

In words: **move by the out-of-balance force divided by the stiffness.** It is what one would do with a real spring: a spring of stiffness $K$ that is out of balance by $f$ needs to move $f/K$.

The curve is not its tangent, so the step does not land exactly on the balance. It lands closer. From there the force and the stiffness are worked out again and another step is taken. This is **Newton's method** ([Driscoll and Braun 2022, section 4.3](../appendix/sources.md#driscoll-braun-fnc)). Once it is near the answer it closes in very fast: each step roughly squares the error, so that an error of a hundredth becomes a ten-thousandth and then a hundred-millionth.

## A worked example

The ball of [the contact chapter](contact.md) rests on its layer of cartilage under a load of 16 N. That chapter found that the layer pushes back with $\pi k R\,\delta^2$ at an overlap $\delta$. With $k = 12.64$ MPa/mm and $R = 10$ mm, $\pi k R = 397.2$ N/mm², so, with $\delta$ in millimetres,

$$ f(\delta) = 16 - 397.2\,\delta^2 \qquad K(\delta) = 2 \times 397.2\,\delta $$

In words: the out-of-balance force is the load minus the layer's push, and the stiffness is the rate at which that push grows with overlap. Start with the ball pressed too deep, at 0.5 mm.

| Step | Overlap (mm) | Layer's push (N) | Out of balance (N) | Stiffness (N/mm) | Next step (mm) |
|---|---|---|---|---|---|
| 0 | 0.5000 | 99.31 | −83.31 | 397.2 | −0.2097 |
| 1 | 0.2903 | 33.47 | −17.47 | 230.6 | −0.0758 |
| 2 | 0.2145 | 18.28 | −2.28 | 170.4 | −0.0134 |
| 3 | 0.2011 | 16.07 | −0.07 | 159.8 | −0.0004 |
| 4 | 0.2007 | 16.00 | 0.00 | | |

Four steps find the balance. Here it can be checked exactly: $16 = 397.2\,\delta^2$ gives $\delta = \sqrt{16 \div 397.2} = 0.2007$ mm. The out-of-balance force shrinks from 83 N to 17 N, 2.3 N, 0.07 N and then to less than a thousandth of a newton: slowly at first and then faster with every step.

## Try it: Newton's method on a ball

The lab takes its forces from the simulator's contact rule and finds the stiffness by moving the ball a little either way and reading the change in the layer's push.

<kenoma-lab name="newton-balance"></kenoma-lab>

1. **Check the worked example.** At step 0 the overlap is 0.5 mm, the layer pushes with 99.3 N, 83.3 N is out of balance, the stiffness is 397.2 N/mm and the next step is −0.2097 mm. Press **Step** four times. The overlap reads 0.290, 0.215, 0.201 and 0.201 mm, and the notice reports balance after 4 steps. The closed form and the simulator's own search both give 0.2007 mm.
2. **Start clear of the layer.** Set the starting overlap to −0.1 mm, so that the ball begins a tenth of a millimetre above the cartilage. The stiffness reads 0 and no step is taken. Moving the ball a little changes no force, so the tangent is level and never reaches zero.
3. **Add stiffness.** Set the added stiffness to 200 N/mm. Now the first step is $16 \div 200 = 0.08$ mm towards the layer, and the search reaches balance in 24 steps.
4. **Start barely touching.** Set the added stiffness back to 0 and the starting overlap to 0.01 mm. The stiffness is 7.9 N/mm and Newton's step is 2.01 mm, more than the whole thickness of the layer. The lab stops. With 200 N/mm added it reaches balance in 22 steps.
5. **Predict, then check.** Put the starting overlap back to 0.5 mm, where the plain method needed 4 steps, and add 100 N/mm. How many steps now? It takes 15, and with 400 N/mm it takes 38. Added stiffness makes every step safe and every step short.

## Why a slack joint needs added stiffness

Steps 2 and 4 are not curiosities. They are the ordinary state of a joint at rest.

- **Nothing touches and nothing is taut.** Joint surfaces with a gap between them and bundles shorter than their slack lengths exert no force at all. Moving the bone a little changes nothing, so the stiffness is zero and the step $f/K$ has no value.
- **Something barely touches.** A bundle just into its toe, or cartilage that overlaps by a hundredth of a millimetre, has a small stiffness. Dividing an ordinary force by it gives a step that carries the bone millimetres past the balance, into a pose where everything is different.

The cure is the one the lab used. Add a stiffness $\mu$ (mu) of the searcher's own to the stiffness of the joint:

$$ \Delta = \frac{f}{K + \mu} $$

In words: step as if a spring of stiffness $\mu$ had been added to hold the bone where it is. With $\mu$ large the step is short and goes simply where the out-of-balance force pushes, which is downhill in energy. With $\mu$ small it is Newton's step. A method of this kind passes smoothly between a small safe step that always makes progress and the fast step that is right near the answer ([Driscoll and Braun 2022, section 4.6](../appendix/sources.md#driscoll-braun-fnc)).

Step 5 showed the price: with $\mu$ fixed, the search crawls. So the simulator changes $\mu$ as it goes (`crates/biomech/src/joint/statics.rs`).

1. It starts with $\mu$ large enough that the first step is short.
2. It tries a step. The step is accepted if it is short, at most 2 mm or 0.1 radian in any freedom, and if the forces do positive work along it, so that the energy has gone down.
3. After an accepted step it divides $\mu$ by 4. After a refused one it multiplies $\mu$ by 4 and tries again from the same pose.

Far from balance, or where the joint is slack, $\mu$ stays large and the search creeps downhill. Once contact and ligaments have engaged, $\mu$ melts away and the search finishes with Newton's fast steps. Because every accepted step lowers the energy, the search ends at the bottom of a valley: a balance the joint would stay in.

## Five freedoms at once

With five freedoms the same step is taken in all of them together. The out-of-balance force becomes a list of five numbers, one for each freedom. The stiffness becomes a table of five rows and five columns: the entry in row $i$ and column $j$ says how fast the out-of-balance force along freedom $i$ falls as the joint moves along freedom $j$. Sliding the ulna outward changes the torque that tips it, so the entries off the diagonal are not zero. The step is the list $\Delta$ that satisfies

$$ (K + \mu\,I)\,\Delta = f $$

In words: the stiffness table, with $\mu$ added to each entry on its diagonal, multiplied by the step, gives the out-of-balance forces. Here $I$ is the [identity matrix](../math/matrices.md). This is five ordinary equations in five unknowns ([Driscoll and Braun 2022, section 4.5](../appendix/sources.md#driscoll-braun-fnc)); [Solving many equations at once](../solving/linear-systems.md) describes how such sets are solved.

Two practical points complete the method.

- **The stiffness table is measured.** The simulator nudges each freedom a little one way and the other and reads how the five out-of-balance forces change, exactly as the lab did for the ball. That costs ten extra evaluations of the joint for every step.
- **Slides and turns are put on one scale.** A slide is measured in metres and a turn in radians, and "is 0.001 small?" has different answers for the two. The simulator measures each freedom in a step of its own, 1 mm for a slide and 0.05 radian for a turn. An out-of-balance force multiplied by its freedom's step is an energy in joules, whichever kind of freedom it is. The search stops when the largest of the five is below a billionth of a joule: a millionth of a newton acting through a millimetre.

## A second worked example

The elbow is held bent at 60° and a valgus torque of 2 N·m is applied to the forearm. What must the medial ligament carry?

A torque cannot be balanced by one force. It takes two equal and opposite forces some distance apart: a **couple**, whose torque is one of the forces multiplied by the distance between their lines. A valgus torque is answered by the pull of the medial ligament on one side and the push of the joint surfaces on the other. If the surfaces push through the capitellum, the two lines are as far apart as the ligament's origin is from the capitellum's centre. In the model, measured along the axis of the joint surfaces, the origin of the anterior bundle lies 32.8 mm to the medial side of the elbow's centre and the centre of the capitellum 14.9 mm to the lateral side.

| Quantity | Calculation | Result |
|---|---|---|
| Distance between the two lines | $32.8 + 14.9$ | 47.7 mm |
| Tension needed | $2 \div 0.0477$ | 42 N |
| Strain on the straight part of the law | $42 \div (21.35 \times 20.4) + 0.03$ | 12.6% |

So before any search is run, the answer is known in outline: a tension of about 40 N in the anterior bundle, a push of about the same size on the lateral side, and a strain beyond the failure mark of 8.2%. (With the stiffer 36.15 N/mm per band that two published models give, which the model used until the bundle was given its measured stiffness, the same sum gives 8.7%: [Ligaments between real bones](ligaments-3d.md).)

## Try it: the search for balance in the elbow

The lab applies the torque to the elbow model with every ligament and both pairs of joint surfaces in place, and shows the simulator's own search one step at a time.

<kenoma-lab name="joint-balance"></kenoma-lab>

1. **Check the worked example.** Before the first step the whole torque is out of balance: 2 N·m over the 0.05 radian step is 100 mJ. Press **Step**. After one step the joint has opened 1.49°, and after two 1.94°. Press **Play** to finish: balance comes after 10 steps with the joint opened 3.09°. The anterior band carries 38.1 N and the posterior band 1.8 N, the radius presses on the humerus with 47.7 N and the ulna with 17.1 N, and both lateral bundles are slack.
2. **Read the first plot.** It shows what is left out of balance as a power of ten. For six steps it creeps down from −1 to about −2.7, while the added stiffness is large. Then it drops to −4.8, −7.1, −8.9 and −10.2 in four steps: Newton's method near its answer.
3. **Predict, then check.** Double the torque to 4 N·m. Will the opening double? It reads 4.53°. The first 2 N·m opened the joint 3.09° and the next 2 N·m only 1.44° more: the joint stiffens as its play is taken up and the band leaves its toe. The anterior band's tension has risen to 62.5 N, and the posterior band now carries 19.1 N.
4. **Reverse the torque.** Set −2 N·m, a varus torque. The joint closes on the medial side and opens 3.68° on the lateral side. Now the ulna carries most of the push, 38.6 N, and the lateral bundles carry the pull.
5. **Cut the anterior bundle.** Put the torque back to 2 N·m and choose "anterior bundle cut", which removes both of its bands. The search takes 10 steps and the joint opens 12.9°, held by the posterior bundle with 103 N.
6. **Cut the whole medial ligament.** No balance exists. Step by step the joint opens further, and after 25 steps it has passed 45°, where the lab stops following it. Nothing in the model resists.
7. **Change the gap.** Choose "nothing cut" again and try the four choices of gap between the cartilage surfaces. With no gap the joint opens 1.99°, with 0.25 mm 2.84°, and with 0.5 mm 3.49°. The first quarter of a millimetre of gap is worth 0.85° of laxity.

## Check against measurement

**The method.** On the ball, Newton's steps end at 0.2007 mm, the closed form gives 0.2007 mm and the simulator's search, with its added stiffness, gives 0.2007 mm. For loads from 4 N to 50 N the three agree to better than 0.2%.

**The intact joint.** At 60° under 2 N·m the model opens 3.09°. Eight elbows from donors opened 3.70 ± 0.95° ([Liu et al. 2022, Table 2](../appendix/sources.md#liu2022mcl)). The model is 0.64 standard deviations below the mean (1.3 below, at 2.45°, with the stiffer published bundle). Step 7 showed that this number moves with the gap, and the gap was chosen with these measurements in view; [Stage 4](real-elbow.md) says what the comparison is then worth.

**The cut joint.** With the anterior bundle cut, the model's elbow opens 9.9° further at 60°. In 28 elbows from donors the same cut let the joint open 2.8° further at 60° and 3.2° further at 90°, according to a review of the study ([Labott et al. 2018, section on valgus instability](../appendix/sources.md#labott2018)); the abstract of the study itself gives the value at 90° ([Callaway et al. 1997](../appendix/sources.md#callaway1997)). With the whole medial ligament cut, elbows from donors opened to about 20° ([Søjbjerg et al. 1987](../appendix/sources.md#sojbjerg1987); only the abstract was read), and the model's elbow opens without limit. A real elbow that has lost a ligament is still held by its capsule, by its other tissues and in the end by bone. The model has ligaments and cartilage only.

## What this model leaves out

- **Time.** The search finds where the joint settles. Its steps are steps of a calculation and say nothing about how fast the joint gets there. [Stage 4](real-elbow.md) lets the same joint move in time.
- **A choice among many balances.** A joint that is slack everywhere is in balance over a small range of poses, and the search stops at the first one it reaches. The resting pose of an unloaded joint is therefore known only to within the joint's play.
- **A capsule and a bony stop.** Without them a cut ligament leaves nothing to balance the load. No stiffness for the capsule of the elbow was found to give it ([Rahman et al. 2018, Discussion](../appendix/sources.md#rahman2018msk)). The tissue arm, which comes later, wraps its elbow in a capsule of bricks with two families of fibres, described in [Fabrics: two families of fibres](../interfaces/fabrics.md); this joint model has none.
- **Muscles that respond.** Here the bend is held and the loads are fixed. In life the muscles change their pull as the joint gives. [Stage 4](real-elbow.md) lets muscles hold a weight.
- **Speed for large models.** Measuring the stiffness table by nudging each freedom is affordable for five freedoms. Bodies with thousands of unknowns need the methods of [Solving many equations at once](../solving/linear-systems.md).

## Summary

- The pose of a joint with six freedoms is the pose in which the out-of-balance force along every free freedom is zero. It has to be searched for.
- Newton's method steps by the out-of-balance force divided by the stiffness. Near the answer each step roughly squares the error.
- A slack joint has no stiffness, and a barely loaded one has too little. Added stiffness makes the step short and downhill; the simulator raises it when a step fails and lowers it when a step succeeds.
- With five freedoms the step solves $(K + \mu I)\,\Delta = f$, with slides and turns each measured in a step of their own.
- When a cut ligament leaves nothing to resist a load, no balance exists and the search runs away. This joint model's elbow has no capsule to catch it.

**Next:** every piece is in place. [Stage 4](real-elbow.md) assembles the real elbow and holds it against measurement.
