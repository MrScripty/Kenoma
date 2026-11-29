# Stage 2: muscle, tendon, bone

**The question.** What changes when the cord between a muscle and its bone can stretch?

[Stage 1](muscle-on-bone.md) joined fibres to bone with a cord of fixed length, so the elbow angle alone decided how long the fibres were. A real tendon is a spring. Under the full force of its muscle it lengthens by a few per cent, and for a muscle with a long tendon that is enough to change how long the fibres are, how hard they can pull, how quickly the force arrives at the bone, and how small a step the simulator must take through time.

By the end you will be able to say how far the fibres shorten against a stretching tendon, follow the energy a tendon stores and gives back, and explain why a resting muscle is the hardest thing in this model to simulate.

## One length shared by two parts

The arm, the person and the muscle are those of Stage 1: the long head of the biceps, running in a straight line from 0.37 m above the elbow to 0.047 m below it, with maximum isometric force $F_0 = 624.3$ N, optimal fibre length $l_0 = 0.116$ m and tendon slack length $l_s = 0.272$ m ([Holzbaur et al. 2005, table 1](../appendix/sources.md#holzbaur2005)). The elbow angle still fixes the muscle length $L$ from origin to insertion, by the law of cosines.

What it no longer fixes is how that length is divided. The fibres, of length $l_f$, and the tendon, of length $l_t$, lie end to end. This muscle's fibres run straight along its tendon, with a pennation angle of zero ([Fibres at an angle](pennation.md) gives the rule for muscles whose fibres slant), so

$$ L = l_f + l_t $$

In words: muscle length is fibre length plus tendon length. One equation cannot settle two unknowns. The second condition is the one from [Balancing fibre against tendon](fibre-tendon-balance.md): the point where fibre meets tendon has no mass, so the two must pull on it equally hard at every instant.

The tendon's force comes from its stretch. Its strain $\varepsilon$ is its stretch as a fraction of its slack length, $\varepsilon = l_t / l_s - 1$, and the simulator's tendon curve, from [Tendon: a stiff spring in series](tendon.md), is

$$ F_t = F_0 \times 0.2\,\big(e^{k\varepsilon} - 1\big), \qquad k = \frac{\ln 6}{\varepsilon_0} $$

Here $e^{x}$ is the exponential function, the number $e \approx 2.718$ raised to the power $x$, and $\ln 6 = 1.792$ is the power to which $e$ must be raised to give 6. In words: the tendon force is zero at slack length and climbs ever more steeply with strain, and the constant $k$ is chosen so that the force reaches the maximum isometric force $F_0$ at the strain $\varepsilon_0$, where the bracket is $6 - 1 = 5$. The form of the curve is that of [De Groote et al. 2016, supplement, equation S1](../appendix/sources.md#degroote2016-supplement), with the constants of [OpenSim 4.6](../appendix/sources.md#opensim-degrootefregly2016muscle), where $\varepsilon_0 = 0.049$: the tendon is 4.9 % longer than slack when it carries $F_0$. That makes $k = 36.57$.

For this muscle 4.9 % of 0.272 m is 13.3 mm. The fibres are only 116 mm long at their best, so the stretch of the tendon is worth more than a tenth of their length.

## One more number to carry through time

The **state** of a model is the list of numbers that must be known at one instant in order to carry on from it. Stage 1 had three: the elbow angle, the angular velocity and the activation. From those three everything else followed, the fibre length included.

Stage 2 needs a fourth, because the elbow angle no longer gives the fibre length. The simulator carries the tendon force, as [De Groote et al. 2016](../appendix/sources.md#degroote2016) do in the first of their formulations. At each instant it works out how fast that force is changing in six short steps.

1. **Tendon length.** Turn the tendon curve round: from the force, find the strain, and from the strain the tendon length $l_t$.
2. **Fibre length.** The fibres have what is left: $l_f = L - l_t$. Read the two force–length factors $f_L$ and $f_P$ at that length.
3. **The speed the fibres must have.** The fibre force must equal the tendon force. In the force formula of Stage 1, $F = F_0\,(a\,f_L\,f_V + f_P)$, everything is now known except the force–velocity factor, so solve for it: $f_V = (F_t / F_0 - f_P) \div (a\,f_L)$.
4. **Fibre speed.** Read the force–velocity curve backwards: find the speed $v_f$ at which the fibres lengthen that gives this factor. A factor below 1 means they are shortening.
5. **Tendon speed.** The muscle as a whole lengthens at $dL/dt$, which is the moment arm times the angular velocity, with a minus sign because bending shortens it. What the fibres do not take up, the tendon must: $dl_t/dt = dL/dt - v_f$.
6. **Rate of change of the force.** The tendon force changes by its stiffness, the slope of the tendon curve in newtons per metre, times the speed at which the tendon stretches.

In one line:

$$ \frac{dF_t}{dt} = K_t\,\Big(\frac{dL}{dt} - v_f\Big) $$

In words: the tendon force rises when the muscle is pulled out faster than its fibres lengthen, at a rate set by the tendon's stiffness $K_t$.

Step 3 divides by the activation. With no activation at all the fibre speed could not be found this way, which is one reason the model, like [De Groote et al. 2016](../appendix/sources.md#degroote2016), never lets the activation fall below 0.01.

## A contraction with both ends held

Lock the elbow. The muscle length cannot change, so $dL/dt = 0$ and the rule above becomes very simple: the tendon lengthens exactly as fast as the fibres shorten. A **fixed-end contraction** is this experiment: the two ends of a muscle are held still and the muscle is switched on. It is the plainest way to see a tendon at work, because nothing outside the muscle moves at all.

Take the elbow locked at 70°, where the muscle is 38.86 cm long, and step the excitation from rest to 1.

| | Fibre length | Tendon length | Tendon strain | Force on the bones |
|---|---|---|---|---|
| At rest, activation 0.01 | 11.56 cm | 27.30 cm | 0.36 % | 17.4 N |
| Fully active, steady | 10.36 cm | 28.49 cm | 4.76 % | 586.7 N |

Three things have happened that Stage 1 could not show.

**The fibres shortened although the joint did not move.** They are 12.0 mm shorter, a tenth of their optimal length, and the tendon is 12.0 mm longer.

**The force is smaller.** At 70° the fibres of Stage 1 sit almost exactly at their optimal length and give 636.5 N. Here they have shortened to 0.894 of it, down the left side of the force–length curve, and give 586.7 N, 8 % less.

**The force arrives later.** In Stage 1 the force follows the activation at once: 0.05 s after the step it is 545 N. Here the fibres must shorten to stretch the tendon, and a shortening fibre gives less force, so after 0.05 s the bones feel only 436 N.

**Worked example: checking the balance.** The steady state cannot be found by hand, because the fibre length that balances the tendon is the answer to an equation with curves on both sides. It can be checked by hand.

| Quantity | Calculation | Result |
|---|---|---|
| Tendon strain | $28.4945 \div 27.2 - 1$ | 0.04759 |
| Tendon force | $624.3 \times 0.2 \times (e^{36.57 \times 0.04759} - 1) = 124.86 \times (e^{1.7404} - 1) = 124.86 \times 4.700$ | 587 N |
| Fibre length ÷ optimal | $(38.8593 - 28.4945) \div 11.6$ | 0.8935 |
| Factors read from the curves at 0.8935 | | $f_L = 0.931$, $f_P = 0.0089$ |
| Fibre force, at rest so $f_V = 1$ | $624.3 \times (1 \times 0.931 + 0.0089)$ | 587 N |

The two forces agree, so this division of the length is the balance.

**The energy.** A stretched spring holds energy: the work that was done to stretch it, which is the area under its curve of force against stretch. With both ends held, no work is done on the bones, so the work done by the active fibres has nowhere to go but the two springs.

| Quantity | Result |
|---|---|
| Work done by the active fibres | 2.64 J |
| Energy gained by the tendon | 2.74 J |
| Energy gained by the passive fibres, which shortened | −0.10 J |

The tendon has gained a little more than the active fibres supplied, and the difference came out of the passive spring. Let the muscle relax and the account runs backwards: the tendon shortens, pulls the fibres back out, and returns its energy to them.

## Try it: a contraction with both ends held

The lab draws the muscle straightened out along a ruler, with all the fibres at the left and all the tendon at the right. The pale copy below is the muscle as it was at the start. The lab runs ten times slower than life.

<kenoma-lab name="fixed-end-contraction"></kenoma-lab>

1. **Check the worked example.** Before pressing anything, the fibre length reads 11.56 cm and the tendon length 27.30 cm. Press **Play** and let the run finish. The force on the bones settles at 586.7 N against 636.5 N for a tendon that cannot stretch, the fibres are 11.98 mm shorter than at the start, the tendon strain is 4.759 %, and the factors read 0.931 and 0.009. The work done by the active fibres is 2.644 J, the tendon has gained 2.740 J and the passive fibres −0.096 J.
2. **Watch the delay.** Press **Reset**, then **Step** until $t = 0.05$ s. The force reads 435.5 N against 545.2 N, and the force–velocity factor reads 0.852: the fibres are still shortening.
3. **Predict, then check.** Lock the elbow at 30° instead, where the fibres of Stage 1 are too long, at 1.202 of their optimal length. Will the tendon that stretches give more force than the cord, or less? Play it: 623.9 N against 537.4 N. Shortening by 11.09 mm has brought the fibres to 1.087 of optimal, nearer their best.
4. **Read the torque plot.** It shows where every such contraction ends, at every angle, for both tendons. The tendon that stretches gives the greater torque below 57° and the smaller torque above it, and its peak is lower and earlier: 24.7 N·m at 75° against 27.6 N·m at 80°.
5. **Stiffen the tendon.** Set the elbow back to 70° and the tendon strain at maximum isometric force to 1 %. Predict how far the fibres will shorten. They shorten 2.53 mm and the force is 631.3 N, within 1 % of Stage 1. At 10 % they shorten 22.98 mm and the force falls to 518.8 N.
6. **Let go.** Play a run at 4.9 % until the force has settled, then pull the excitation down to its lowest value. The tendon energy gained and the work done by the active fibres both return to zero: the fibres, still partly active while the tendon pulls them out, take back what they gave.

## Tendon length against fibre length

How much a tendon matters depends on how its stretch compares with the length of the fibres it is attached to. The stretch at maximum isometric force is $\varepsilon_0\,l_s$. Divide it by the optimal fibre length:

$$ \frac{\varepsilon_0\,l_s}{l_0} $$

In words: the tendon's stretch under the muscle's greatest force, as a fraction of the fibres' best length. The first factor is a property of tendon as a material. The second, $l_s / l_0$, is the **tendon-to-fibre ratio**: the tendon slack length divided by the optimal fibre length. It is a property of the muscle's build.

| Muscle ([Holzbaur et al. 2005, table 1](../appendix/sources.md#holzbaur2005)) | Tendon slack length | Optimal fibre length | Tendon-to-fibre ratio | Stretch at $F_0$ ÷ optimal fibre length |
|---|---|---|---|---|
| Biceps, long head | 27.2 cm | 11.6 cm | 2.34 | 0.115 |
| Brachialis | 5.4 cm | 8.6 cm | 0.63 | 0.031 |

The brachialis lies under the biceps and bends the same joint ([Piagkou et al. 2024, introduction](../appendix/sources.md#piagkou2024); [Gray 1918, p. 444](../appendix/sources.md#gray1918)), but with a tendon a fifth as long. Its fibres give up 3 % of their length to their tendon at full force; those of the long head give up 11.5 %. For the brachialis the cord of Stage 1 is a fair description. For the biceps it is not.

The effect on the joint is a shift of the whole torque curve. At every angle the fibres of the fully active muscle are shorter than Stage 1 says, by up to 0.115 of their optimal length. Where they were too long, shortening helps; where they were already short, it hurts.

| Elbow angle | Torque, tendon that cannot stretch (N·m) | Torque, tendon that stretches (N·m) |
|---|---|---|
| 30° | 11.36 | 13.19 |
| 60° | 24.05 | 23.59 |
| 75° | 27.43 | 24.74 |
| 90° | 26.65 | 23.40 |
| 110° | 21.45 | 14.73 |

In the labs the slider changes $\varepsilon_0$ and leaves the tendon's length alone. Because only the product $\varepsilon_0\,l_s$ enters the tendon's stretch, doubling $\varepsilon_0$ has the same effect on the joint as attaching the same fibres to a tendon twice as long, with the origin moved away by the extra length.

## The lift again

Now free the elbow and repeat the lift of Stage 1: forearm, hand and a 2 kg load let go at rest at 20°, excitation 1. The energy account gains one term, for the second spring:

$$ \begin{aligned} \text{work done by the active fibres} = {} & \text{kinetic energy gained} + \text{gravitational energy gained} \\ & + \text{tendon energy gained} + \text{passive fibre energy gained} \end{aligned} $$

In words: every joule the active fibres deliver is found again as motion, as height, or as stretch of one of the two springs.

The lift begins with a fixed-end contraction. A tenth of a second after the excitation is switched on, the fibres have shortened by 10.5 mm, yet the muscle as a whole is only 0.3 mm shorter: the forearm has hardly moved, and the other 10.2 mm has gone into the tendon. By 0.13 s the tendon holds 2.63 J more than at the start and pulls on the forearm with 577 N. The muscle of Stage 1 never exceeds 494 N in this lift, because at these angles its fibres are too long, whereas the stretched tendon has let the fibres of Stage 2 shorten toward their best length.

Then the forearm gathers speed, the force falls, and the tendon shortens again, handing its energy on to the forearm. The forearm reaches 130° after 0.500 s, 0.024 s sooner than in Stage 1, turning at 6.56 rad/s instead of 6.66. At that moment:

| Quantity | Stage 1 | Stage 2 |
|---|---|---|
| Gravitational energy gained | 15.05 J | 15.05 J |
| Kinetic energy gained | 6.71 J | 6.52 J |
| Tendon energy gained | | 0.06 J |
| Passive fibre energy gained | −0.89 J | −0.77 J |
| Work done by the active fibres | 20.87 J | 20.85 J |

Of the 2.63 J the tendon held at its fullest, all but 0.06 J has been passed on. The tendon acted as a store: it took energy early, when the forearm could not yet use it, and paid it out later. The work done by the active fibres is almost the same in the two stages.

## Try it: the lift with a tendon that stretches

The pale forearm is the lift of Stage 1, run beside this one for comparison. The lab runs four times slower than life.

<kenoma-lab name="muscle-tendon-lift"></kenoma-lab>

1. **Check the worked example.** Press **Play**. The run stops at 130° at $t = 0.50$ s, with the pale forearm still at 120.6°. The angular velocity reads 6.565 rad/s, and the energies 6.518 J kinetic, 15.05 J gravitational, 0.056 J in the tendon and −0.773 J in the passive fibres, which add up to the 20.85 J of work done by the active fibres.
2. **Read the length plot.** For the first tenth of a second the curve of the fibres falls while the curve of the whole muscle stays flat, and the curve of the tendon rises to mirror the fibres. Later the tendon's curve comes back down: it is shortening while the muscle shortens, so the fibres need to shorten less quickly than the muscle does.
3. **Read the energy plot.** The tendon's energy rises to 2.63 J at $t = 0.13$ s and then drains away as the forearm's energy climbs.
4. **Predict, then check.** Set the tendon strain at maximum isometric force to 1 %. Will the lift be nearer to Stage 1? It arrives at 0.516 s, 0.008 s ahead of the pale forearm instead of 0.024 s.
5. **Hold a load.** Set the strain back to 4.9 % and the excitation to 0.5. The forearm settles near 110°, while the pale forearm of Stage 1 runs on to 130°. At rest the tendon still holds 0.49 J: a muscle that is holding a load keeps its tendon stretched.

## Why the time step shrinks

The extra equation has a cost that Stage 1 never paid. To see it, lock the elbow again, leave the muscle at rest, and suppose the tendon force the simulator carries is slightly wrong: a little above the balance. Step 3 above then asks the fibres for more force than they give at rest, so they must be lengthening; the tendon shortens; the force falls back toward the balance. The error corrects itself, at a rate in proportion to its size:

$$ \frac{d(\text{error})}{dt} = -\lambda \times \text{error} $$

In words: the error shrinks at a rate $\lambda$ times itself. The number $\lambda$ is measured per second, and $1/\lambda$ is the time the error takes to fall to about a third.

For this muscle at 70°, $\lambda$ is 82 per second when the muscle is fully active and 1500 per second when it is at rest. The resting muscle corrects itself eighteen times as fast. The reason is in step 3: the mismatch of force is divided by the activation, so when the activation is 0.01 a tiny mismatch demands a large fibre speed. A resting muscle hardly resists being moved, and its tendon snaps back to balance almost at once.

That sounds harmless, and for the muscle it is. For a stepping rule it is not. Take the simplest rule of [Stepping through time](../rigid/time-stepping.md), which moves each number forward by its present rate times the step $h$. Applied to the error it gives

$$ \text{new error} = \text{error} - h\,\lambda \times \text{error} = (1 - h\,\lambda) \times \text{error} $$

In words: each step multiplies the error by $1 - h\lambda$. If that factor lies between −1 and 1 the error dies away, as it should. If $h\lambda$ is more than 2 the factor is below −1: the error changes sign and grows at every step, and the simulation is destroyed by an error that the real system would have wiped out in a millisecond. So this rule needs

$$ h < \frac{2}{\lambda} $$

In words: the step must be shorter than twice the time the fastest correction takes. For the active muscle that allows 24 ms. For the resting muscle it allows 1.3 ms, although nothing is happening.

Equations like these are called **stiff**: the step is dictated by the need to stay stable and not by the accuracy wanted ([Driscoll and Braun, section 11.4](../appendix/sources.md#driscoll-braun-fnc-stiffness)). The same section gives the general picture. Each way a small error can die away has its own time, $1/\lambda$; a rule that works only from rates it already knows, an **explicit** rule, must keep its step in proportion to the shortest of those times; and a rule built to stay stable however fast the errors die can choose its step for accuracy alone. Such a rule is **implicit**: the rates at the end of the step, which are not yet known, appear in it, so every step means solving an equation.

The simulator has both kinds. Over one second of rest with the elbow locked, its explicit rule, which adjusts its own step to keep the error small, is forced by stability to take about 450 steps where the fully active muscle needs fewer than 20. Its implicit rule takes 4.

A stiffer tendon makes this worse, because $\lambda$ grows with the tendon's stiffness: at 1 % strain at maximum isometric force, $\lambda$ at rest is 7200 per second and the simple rule needs steps shorter than 0.28 ms. In the limit of a tendon that cannot stretch at all, the step would have to be zero, and that is why Stage 1 is built as a separate model with no tendon equation, and not as Stage 2 with a very stiff spring.

## Check against measurement

**Tendon strain at the muscle's greatest force.** The model's tendon is 4.9 % longer than slack at $F_0$; in the fixed-end contraction at 70° it reaches 4.76 %. The tables this book draws on hold no such measurement for the biceps tendon. They hold three for other tendons, each made in a different way. [Magnusson et al. 2001](../appendix/sources.md#magnusson2001) followed by ultrasound the Achilles tendon and the sheet of tendon above it, on which the calf muscles end, in five men pushing as hard as they could, and found strains of 4.4 ± 0.5 % and 5.6 ± 0.4 % at two measuring sites (mean ± standard error). [Maganaris and Paul 1999](../appendix/sources.md#maganaris1999) found 2.5 ± 0.4 % (mean ± standard error) in the tendon of the tibialis anterior, a muscle that acts at the ankle, in five men at the strongest electrical stimulation they tolerated. [Ward et al. 2006](../appendix/sources.md#ward2006) pulled finger tendons taken from cadavers to the greatest tension their muscles were estimated to give and found 1.20 ± 0.38 % (mean ± standard deviation). The model's value sits with the calf, at the top of these measurements.

**Stretch of the biceps tendon with the elbow held.** [Smart et al. 2021](../appendix/sources.md#smart2021) followed the junction between the biceps and its tendon at the elbow with ultrasound while people held steady efforts with the elbow bent 70° from straight. In nine young men the tendon had lengthened by 13.88 ± 4.15 mm at 60 % of their greatest effort and by 15.47 ± 4.38 mm at 80 % (mean ± standard deviation); in nine older men by 9.78 ± 2.27 mm and 11.26 ± 3.50 mm. Taking the muscle to work at the same percentage of its own greatest force, the model's tendon lengthens by 9.0 mm and 10.6 mm. It is stiffer than the young men's tendons by a little more than one of their standard deviations, and close to the older men's. At small efforts the model is too stiff as well: 0.6 mm and 1.9 mm at 5 % and 10 %, where 2.78 ± 1.94 mm and 3.98 ± 2.42 mm were measured across all groups. The lab plots these points beside the model's curve.

**Fibre length in a relaxed arm.** [Nelson et al. 2016](../appendix/sources.md#nelson2016) measured the fibre bundles of the long head by ultrasound in eleven people with their arms relaxed, at three elbow positions given as 25°, 55° and 80°. The lengths ranged from 8.26 cm to 15.51 cm over all subjects and positions, and grew by 2.50 ± 0.23 cm (mean ± standard error) as the elbow was extended. The model's resting fibres are 13.87, 12.54 and 10.82 cm long at those angles, inside the measured range, and grow by 3.05 cm, a fifth more than measured.

**Shortening during a bend.** [Pappas et al. 2002, table 2](../appendix/sources.md#pappas2002) used magnetic resonance imaging to follow pieces of the biceps while twelve people bent the elbow from 7° to 86° against light loads, 5 % and 15 % of the most they could hold. Halfway along the muscle, on its centreline, the tissue shortened by 26.3 ± 6.3 % and 28.2 ± 6.1 % of its length (mean ± standard deviation). The model's fibres, held at activations of 0.05 and 0.15, shorten by 27.7 % and 28.4 % between those angles. The same study found that the shortening was far from even: near the tendon at the elbow it was 7.3 % and 3.7 %, and along the front surface of the muscle 21 %. A model with one fibre length cannot show that.

## What this model leaves out

- **Energy lost in the tendon.** This tendon gives back every joule it stores. The abstract of [Maganaris and Paul 2002](../appendix/sources.md#maganaris2002) reports that the calf tendon of living people returned 18 % less than was put in.
- **Different parts of a tendon.** The model's tendon is one spring with one strain. The abstract of [Magnusson et al. 2003](../appendix/sources.md#magnusson2003) reports that in the calf, under one force, the free tendon stretched by 8.0 % and the sheet of tendon above it by 1.4 %.
- **Uneven fibres.** Every fibre here has the same length and shortens by the same fraction.
- **The bend in the path, the other muscles, the ends of the range, the shoulder and a controller**, as in Stage 1. [Leverage: moment arms and wrapping paths](moment-arms.md), [Many muscles, one joint](load-sharing.md), [Ligaments: passive ties](ligaments.md) and [Stage 3](whole-arm-1d.md) add them.

## Summary

- With a tendon that stretches, the elbow angle fixes only the sum of fibre length and tendon length. The balance of fibre force against tendon force decides the split.
- The model carries one more number through time, the tendon force. Its rate of change is the tendon's stiffness times the speed at which the tendon is stretching.
- In a fixed-end contraction the fibres shorten and the tendon lengthens by the same amount. For the long head of the biceps that is 12 mm, a tenth of the fibres' optimal length, and it costs 8 % of the force at 70°.
- A tendon matters in proportion to its stretch at full force divided by the optimal fibre length. It moves the peak of the torque curve toward the straight arm, and in a lift it stores energy early and returns it later.
- A resting muscle on a tendon that stretches corrects errors in milliseconds, which makes the equations stiff: an explicit stepping rule must take steps that short, and an implicit rule need not.

**Next:** the straight line from origin to insertion gave this muscle no leverage with the arm straight; real muscles bend round bone: [Leverage: moment arms and wrapping paths](moment-arms.md).
