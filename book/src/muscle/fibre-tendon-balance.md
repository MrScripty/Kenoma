# Balancing fibre against tendon

**The question.** The skeleton fixes the total length of a muscle and its tendon. How is that length shared between fibres that pull and a tendon that stretches, and what force comes out?

We have a rule for the force of the fibres and a rule for the force of the tendon. Each needs a length, and the bones give only the sum of the two. Before the simulator can report the pull on a bone it must find the one division of the total length on which both rules agree. This chapter finds it, first for a muscle held still and then for one that is moving.

By the end you will be able to find the force of a muscle–tendon unit held at a given length, by hand, and explain how the simulator carries a stretchy tendon through time.

## One length, two parts

A muscle's fibres and its tendon, joined end to end, make a **muscle–tendon unit**. Its total length $l_{MT}$, in metres, runs from one bone attachment to the other, and it is the sum of the tendon and the belly ([De Groote et al. 2016, equation 5](../appendix/sources.md#degroote2016-paper)):

$$ l_{MT} = l_T + l\cos\alpha $$

where $l_T$ is the tendon length, $l$ the fibre length and $\alpha$ the pennation angle of [Fibres at an angle](pennation.md). In words: whatever length the tendon takes up is not available to the fibres.

## In series means the same force

Think of the point where the fibres join the tendon. The fibres pull it one way and the tendon pulls it the other. That point has almost no mass, so by [Newton's second law](../rigid/force.md) the smallest difference between the two pulls would give it an enormous acceleration. It moves, instantly for our purposes, until the two pulls are equal. So at every moment

$$ F_0\,f_t(\varepsilon) = F_0\,\big[\,a\,f_l(\widetilde l)\,f_v(\widetilde v) + f_p(\widetilde l)\,\big]\cos\alpha $$

In words: **the tendon force equals the fibre force along the tendon.** The left side is the tendon curve of [the last chapter](tendon.md) at the tendon's strain $\varepsilon$; the right side is the fibre force of [The fibre as a force generator](hill-model.md) times the cosine. This is the **equilibrium condition** ([De Groote et al. 2016, equation 7](../appendix/sources.md#degroote2016-paper)). Two springs joined end to end always carry the same force; the fibre is a strange spring, but the rule holds.

## Solving it when nothing moves

Hold the unit at a fixed length and wait until nothing is moving, so that $\widetilde v = 0$ and $f_v = 1$. Everything in the equilibrium condition now depends on one unknown, the tendon length $l_T$: it sets the strain on the left, and through $l = (l_{MT} - l_T)/\cos\alpha$ it sets the fibre length on the right.

One equation, one unknown, and yet there is no formula for the answer. The left side is an exponential in $l_T$. The right side is a sum of three bell curves and another exponential, all in $l_{MT} - l_T$. No amount of algebra will bring $l_T$ out on its own. The answer has to be found by trying values.

Trying values blindly would be slow. **Bisection** tries them cleverly.

1. Find two tendon lengths that are certainly on opposite sides of the answer. With the tendon slack it carries no force while the fibres do, so the fibres win. With the tendon stretched far enough it carries more than the fibres can, so the tendon wins. The answer lies between.
2. Try the middle. If the fibres win there, the answer lies in the upper half; if the tendon wins, in the lower half.
3. Throw away the half that cannot contain the answer, and repeat.

Each step halves the range. Ten steps shrink it a thousandfold, twenty a millionfold. Bisection cannot fail as long as the two ends really are on opposite sides, which is why the simulator uses it here. The simulator bisects on the tendon force instead of the tendon length, between zero and five times $F_0$; the two amount to the same thing, because each tendon force goes with exactly one tendon length ([OpenSim 4.6](../appendix/sources.md#opensim-core-4.6)).

## A worked example

The long head of the biceps: $F_0 = 350$ N, $l_0 = 128$ mm, tendon slack length $l_s = 229$ mm, no pennation. Hold the unit at $l_{MT} = 357$ mm, which is $l_s + l_0$: with a slack tendon the fibres would be exactly at their optimal length. Switch the muscle fully on, $a = 1$.

For a trial tendon force, the tendon length follows from the tendon curve turned round, $\varepsilon = \ln(f_t/0.2 + 1)/k_T$ with $k_T = 36.57$; the fibres get what is left of the 357 mm; and the fibre force follows from the length factor and the passive factor.

| Trial | Tendon force | Tendon length | Fibre length | $\widetilde l$ | Fibre force | Who wins |
|---|---|---|---|---|---|---|
| Lower end | 0 N | 229.00 mm | 128.00 mm | 1.000 | $350 \times 1.018 = 356.4$ N | fibres |
| Upper end | 350 N | 240.22 mm | 116.78 mm | 0.912 | $350 \times 0.959 = 335.5$ N | tendon |
| Step 1, middle | 175 N | 236.85 mm | 120.15 mm | 0.939 | $350 \times 0.983 = 343.9$ N | fibres |
| Step 2, middle of 175 and 350 | 262.5 N | 238.76 mm | 118.24 mm | 0.924 | $350 \times 0.969 = 339.3$ N | fibres |

To check one cell: at 175 N, $f_t = 0.5$, so $\varepsilon = \ln(3.5)/36.57 = 0.03426$ and $l_T = 229 \times 1.03426 = 236.85$ mm.

After two steps the answer is known to lie between 262.5 N and 350 N. The next middles are 306.3 N (fibres win), 328.1 N (fibres win) and 339.1 N (tendon wins). Carried to the end:

**The unit pulls with 336.1 N. The tendon is 240.01 mm long, stretched by 4.81 %, and the fibres are 116.99 mm long, 0.914 of their optimal length.**

Repeating the search at other activations:

| Activation | Force | Fibre length | Tendon length | Tendon strain |
|---|---|---|---|---|
| 0.01 | 9.6 N | 127.19 mm | 229.81 mm | 0.35 % |
| 0.25 | 91.0 N | 122.78 mm | 234.22 mm | 2.28 % |
| 0.5 | 174.1 N | 120.18 mm | 236.82 mm | 3.42 % |
| 0.75 | 255.7 N | 118.37 mm | 238.63 mm | 4.21 % |
| 1 | 336.1 N | 116.99 mm | 240.01 mm | 4.81 % |

## What "isometric" means now

In [the chapter on length](force-length.md) an isometric contraction was one at fixed fibre length. Outside the laboratory the word is used for a contraction in which the joint does not move. The table shows that these are different things. The ends of the unit never moved, yet between rest and full activity the fibres shortened by 10.2 mm, 8 % of their optimal length, and the tendon took up the difference.

This has been seen directly. With the elbow held still, ultrasound showed the junction between the biceps and its tendon moving by more than a centimetre at 80 % of greatest effort ([Smart et al. 2021, Results](../appendix/sources.md#smart2021)), and the fibres of the brachialis swinging from 9° to about 25° as they shortened ([Herbert & Gandevia 1995, Summary](../appendix/sources.md#herbert-gandevia-1995)).

## The rigid-tendon shortcut

If the tendon did not stretch there would be nothing to solve: $l_T = l_s$ always, the fibre length would follow at once from the skeleton, and the force formula would give the answer directly. This is the **rigid-tendon** simplification. For our example it puts the fibres at their optimal length and gives 356.4 N, which is 6.0 % above the balanced value of 336.1 N.

How wrong it is depends mostly on how long the tendon is compared with the fibres. Repeating the example with other slack lengths:

| Tendon slack length ÷ optimal fibre length | 0.5 | 1 | 1.8 (this muscle) | 3 | 5 | 8 |
|---|---|---|---|---|---|---|
| Rigid-tendon force is too high by | 1.0 % | 2.6 % | 6.0 % | 12.6 % | 24.7 % | 57.9 % |

A published comparison of muscle models reached the same conclusion: the rigid-tendon model was accurate, on average within 5 % of $F_0$, when the slack length was less than the optimal fibre length, and its errors grew quickly beyond that ([Millard et al. 2013, section 3](../appendix/sources.md#millard2013)). Among the elbow muscles the ratio runs from about 1 for brachioradialis to 2.7 for extensor carpi radialis longus ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)), and for the finger flexors it is about 3 ([Ward et al. 2006, Table 1](../appendix/sources.md#ward2006)). So the shortcut is reasonable for some arm muscles and poor for others.

## Moving through time

When the unit's length is changing, or the activation is, the fibres are moving and $f_v$ is no longer 1. The skeleton tells us the speed of the whole unit but not how that speed is shared. The simulator handles this by keeping the **tendon force as a state**: one number per muscle that it carries from step to step, like the angle of a joint ([De Groote et al. 2016, supplement, section 2](../appendix/sources.md#degroote2016-supplement)). At each moment it does the following.

1. **Tendon force to lengths.** From the tendon force, turn the tendon curve round to get the tendon length. What is left of $l_{MT}$ gives the fibre length and the pennation angle.
2. **What must the speed factor be?** The fibres must carry the tendon force. Solve the force formula for the one thing not yet fixed:
$$ f_v = \frac{F_T/(F_0\cos\alpha) - f_p(\widetilde l)}{a\,f_l(\widetilde l)} $$
3. **Speed factor to speed.** Turn the force–velocity curve round to get the fibre velocity that gives this $f_v$.
4. **What is left stretches the tendon.** Tendon velocity is the unit's velocity minus the fibres' velocity along the tendon.
5. **Tendon velocity to a change of force.** The tendon force changes at a rate equal to the tendon's stiffness times its velocity. Step it forward with the methods of [Stepping through time](../rigid/time-stepping.md).

In words: **the fibre speed is whatever makes the forces balance.** If the tendon force is below what the fibres can give when still, $f_v$ comes out below 1, the fibres shorten, the tendon stretches, and its force rises toward the balance. If it is above, the fibres are dragged longer and the force falls.

For our example, switched on suddenly from rest with time constants of 15 and 60 ms, the simulator gives:

| Time after switch-on | Activation | Force | Fibre speed |
|---|---|---|---|
| 25 ms | 0.75 | 192 N | shortening at 0.13 m/s |
| 50 ms | 0.90 | 284 N | shortening at 0.04 m/s |
| 100 ms | 0.98 | 328 N | shortening at 0.005 m/s |
| 250 ms | 1.00 | 336 N | still |

At 25 ms the muscle is three-quarters active but delivers only 57 % of its final force. The fibres are busy shortening to stretch the tendon, and a shortening fibre pulls less. The tendon adds a delay of its own on top of activation.

## Why activation must stay above zero

Look at step 2. It divides by $a\,f_l$. If the activation were exactly zero there would be no active force for the speed to adjust: the passive force either matches the tendon force or it does not, and the equation says nothing about how fast the fibres move. The division fails. The same happens, less obviously, if the fibres are so long or so short that $f_l$ is nearly zero.

So in this formulation activation is never allowed to reach zero. The published model keeps it between 0.01 and 1 ([De Groote et al. 2016, Methods](../appendix/sources.md#degroote2016-paper)), and this book does the same. A "resting" muscle in the simulator is therefore 1 % active: in the first row of the table above it pulls with 9.6 N.

## Try it

The lab holds the biceps unit between two fixed points and raises its activation slowly, finding the balance at every moment. The first plot shows the two sides of the equilibrium condition against tendon length; they cross at the cursor.

<kenoma-lab name="fibre-tendon-balance"></kenoma-lab>

1. **Check the worked example.** At the start the muscle is at rest: 9.6 N, fibres 127.2 mm, tendon 229.8 mm. Press **Play** and wait until the activation reaches 1. The force is 336.1 N, the fibres 117.0 mm, the tendon 240.0 mm and its strain 4.81 %. The fibres have shortened by 10.2 mm; the rigid-tendon force is 356.4 N, an error of 6.0 %.
2. **Watch the crossing.** Reset and play again, looking at the first plot. The tendon curve does not move. The fibre curve rises as the activation rises, and the crossing point climbs the tendon curve.
3. **Predict, then check.** Set the activation at the start to 1 and the tendon strain at greatest force to 1 %, a much stiffer tendon. What happens to the fibre shortening and to the rigid-tendon error? The fibres shorten by only 2.1 mm and the error falls to 0.7 %.
4. **A longer unit.** Put the tendon strain back to 4.9 % and set the length to 372 mm. With a rigid tendon the fibres would be 143 mm long, beyond their optimal length. The balanced force is 357.6 N and the rigid-tendon force is lower, 340.4 N: stretching the tendon has brought the fibres back toward their best length.
5. **A shorter unit.** Predict the sign of the error at 345 mm, then set it. Now the shortcut is 9.9 % too high.

## Check against measurement

The balance itself is arithmetic: once the two curves are chosen, the answer follows. What can be compared with measurement is its consequence, that fibres shorten in a contraction at fixed joint angle. For the biceps tendon at the elbow the measured movement of the junction at 80 % effort, 15.5 ± 4.4 mm in young men ([Smart et al. 2021, Results](../appendix/sources.md#smart2021)), is of the same size as the 10.2 mm of our example at full activity. The agreement is rough. That study took the whole torque at the elbow to act through this one tendon, and our example rests on an assumed slack length and an uncertain $F_0$.

## What this model leaves out

- **The skeleton.** Here the unit's length was simply given. In [Stage 2: muscle, tendon, bone](muscle-tendon-bone.md) it comes from the angle of the elbow, and the force found here turns the forearm.
- **Mass and damping inside the muscle.** The junction is taken to have no mass and the fibres no friction of their own. Some models add a damping term to the fibre so that activation can reach zero ([Millard et al. 2013, section 2.3](../appendix/sources.md#millard2013)); this one does not.
- **Everything the fibre and tendon models leave out.** History, energy loss in the tendon, and thickening of the belly are absent here because they are absent from the parts.

## Summary

- Fibres and tendon share the length the skeleton allows, and being in series they carry the same force: tendon force equals fibre force times $\cos\alpha$.
- At rest that condition has one unknown and no formula. Bisection finds it by halving a range that is known to contain the answer.
- A joint that is held still does not hold the fibres still: they shorten as the tendon stretches.
- Treating the tendon as rigid removes the search. It is reasonable when the tendon is no longer than the fibres and increasingly wrong as the tendon gets longer.
- In motion the simulator carries the tendon force as a state; the fibre speed is whatever balances the forces, which requires the activation to stay above zero.

**Next:** the complete unit is attached to the forearm: [Stage 2: muscle, tendon, bone](muscle-tendon-bone.md).
