# How a fibre makes force: speed

**The question.** If a muscle can hold 350 N without moving, how fast can it move 175 N, and what happens when it is given 420 N?

Throw a tennis ball and your arm moves fast; push a car and it barely moves. The same muscles are working, as hard as they can, in both cases. The faster a muscle shortens, the less force it has left, and a simulator that ignored this would let a simulated arm fling heavy loads at absurd speeds. The effect also steadies the arm, as we will see.

By the end you will be able to find the speed at which a fully active fibre moves a given load, and the power it delivers while doing so.

## Light loads move fast, heavy loads move slowly

Pick up a pencil and a full bucket in turn, each time as fast as you can. The pencil moves much faster. The difference is not a matter of effort or of the nerves: the same thing is found in a muscle removed from the body and stimulated electrically. It is a property of muscle itself ([Hill 1938, p. 181](../appendix/sources.md#hill1938-paper)).

Three cases mark out the behaviour.

- **No load.** The muscle shortens at its greatest speed, and delivers no force.
- **A load equal to its maximum isometric force $F_0$.** The muscle holds the load and does not move.
- **A load greater than $F_0$.** The muscle cannot hold it. The load pulls the active muscle longer, and the muscle resists with a force above $F_0$ while it is being stretched.

## Hill's experiment

In 1938 A. V. Hill measured what lies between. He stimulated a frog's sartorius muscle while it was held at fixed length, then released it against a lever arranged to pull back with a constant force, and recorded the speed at which it shortened. Repeating this with different loads gave speed as a function of load. His results fitted one equation ([Hill 1938, equation 2, p. 161](../appendix/sources.md#hill1938-paper)):

$$ (P + a)(v + b) = (P_0 + a)\,b $$

- $P$ is the load, and so the force the muscle exerts, in newtons.
- $v$ is the speed of shortening, in metres per second.
- $P_0$ is the force at zero speed: the isometric force.
- $a$ and $b$ are two constants of the muscle, $a$ a force and $b$ a speed.

In words: load plus a constant, multiplied by speed plus another constant, always gives the same number. If one factor goes up the other must come down. Drawn as force against speed, this is a curve called a hyperbola, so the relation is known as **Hill's hyperbola**.

Hill found the equation while measuring heat. A shortening muscle releases extra energy, as work on the load and as heat, and he found that the rate of this extra release was "a rather exact linear function of the load": greatest with no load and zero at the isometric force. Written as $(P + a)\,v = b\,(P_0 - P)$, that statement rearranges into the equation above.

For frog muscle at 0 °C his constants were $a/P_0 \approx 0.25$, the mean of eleven experiments, and $b \approx 0.33$ muscle lengths per second. The constant $b$ roughly doubled for every 10 °C of warming ([pp. 160–162 and Table III](../appendix/sources.md#hill1938-paper)).

## Normalising speed

Setting $P = 0$ in Hill's equation gives the speed with no load, $v = b\,P_0/a$. This is the **maximum shortening velocity**, $v_{max}$. For Hill's cold frog muscle it was $0.33/0.25 \approx 1.3$ muscle lengths per second.

Speed is quoted in lengths per second for a reason Hill gave himself: a muscle twice as long, built of the same material, shortens twice as fast under the same load, because it has twice as many sarcomeres in series and each one shortens at its own speed. So, as with length and force, we divide the muscle's size out. The **normalised velocity** is

$$ \widetilde v = \frac{v}{v_{max}\, l_0} $$

where $v$ is now the rate of change of fibre length in metres per second, $l_0$ is the optimal fibre length in metres, and $v_{max}$ is in optimal lengths per second. In this book $\widetilde v$ is **negative when the fibre shortens** and positive when it lengthens, because that is how a length changes. So $\widetilde v = -1$ is the fastest possible shortening.

The simulator takes $v_{max} = 10$ optimal lengths per second. This is an assumed value, not a measurement of human muscle ([Thelen 2003, Table 1](../appendix/sources.md#thelen2003)). A model fitted to a rat muscle arrived at 5.3 to 5.5 ([Millard et al. 2013, section 3](../appendix/sources.md#millard2013)), and Hill's frog muscle at 0 °C managed 1.3. Treat the top speed of a simulated muscle as uncertain by a factor of two.

With forces divided by $P_0$ and speeds by $v_{max}$, Hill's equation needs one constant, $k = a/P_0$. Writing $s$ for the shortening speed as a fraction of the greatest speed:

$$ \frac{P}{P_0} = \frac{k\,(1 - s)}{k + s} $$

To check: at $s = 0$ the right side is 1, and at $s = 1$ it is 0.

## The simulator's curve

The simulator's **force–velocity curve**, $f_v(\widetilde v)$, gives the fraction of the isometric force that an active fibre produces at normalised velocity $\widetilde v$. We will call its value the **speed factor**. It is not Hill's hyperbola. It is

$$ f_v(\widetilde v) = d_1 \,\operatorname{asinh}(d_2\,\widetilde v + d_3) + d_4 $$

with $d_1 = -0.321$, $d_2 = -8.149$, $d_3 = -0.374$ and $d_4 = 0.883$. The function $\operatorname{asinh}(x) = \ln\!\big(x + \sqrt{x^2 + 1}\big)$ is the inverse hyperbolic sine: an S-shaped curve through zero that keeps rising, ever more slowly, in both directions. In words: the speed factor is that S-shape, shifted and scaled so that it is exactly 0 at $\widetilde v = -1$ and exactly 1 at rest ([De Groote et al. 2016, supplement, equation S4](../appendix/sources.md#degroote2016-supplement), with the constants of [OpenSim 4.6](../appendix/sources.md#opensim-core-4.6)).

| $\widetilde v$ | −1 | −0.75 | −0.5 | −0.25 | −0.1 | 0 | 0.1 | 0.25 | 0.5 | 1 |
|---|---|---|---|---|---|---|---|---|---|---|
| $f_v$ (simulator) | 0 | 0.096 | 0.234 | 0.471 | 0.745 | 1 | 1.207 | 1.401 | 1.588 | 1.794 |
| Hill, $k = 0.25$ | 0 | 0.063 | 0.167 | 0.375 | 0.643 | 1 | | | | |

The two curves share their end points and their general shape. In between, the simulator's curve gives more force at every shortening speed, by about a tenth of $F_0$ at most.

## Being stretched

The right half of the table is the third case: a load above $F_0$ stretching an active fibre. That the force then exceeds the isometric force was known long before Hill, and his equation, continued past zero speed, predicts it: $1.25\,P_0$ when the muscle is stretched at a speed of $b/6$. But the same equation predicts an infinite force at a stretching speed of $b$, and Hill found that a real muscle "gives" suddenly under loads much above the isometric force. He did not test the equation on that side ([p. 162 and p. 180](../appendix/sources.md#hill1938-paper)).

The simulator's curve rises smoothly to 1.79 at $\widetilde v = +1$. The ceiling is another modelling choice: the model it descends from puts it at 1.4 for young adults and 1.8 for old ([Thelen 2003, Table 1](../appendix/sources.md#thelen2003)).

## Power

**Power** is the rate of doing work, in watts (W), and for a force moving its point of application it is force multiplied by speed:

$$ \text{power} = F \times (\text{shortening speed}) $$

A fibre holding $F_0$ without moving delivers no power, and neither does one shortening at $v_{max}$ with no force. The greatest power lies between. On Hill's hyperbola it comes with a load of about 0.31 $P_0$, a result Hill worked out himself ([p. 189](../appendix/sources.md#hill1938-paper)). On the simulator's curve it comes at a load of 0.343 $F_0$ and a speed of 0.364 $v_{max}$, where the power is $0.125\,F_0\,v_{max}$.

When the fibre is being stretched the shortening speed is negative, and so is the power: the load does work on the fibre.

## A worked example

The long head of the biceps from [the previous chapter](force-length.md): $F_0 = 350$ N, $l_0 = 0.128$ m. Its greatest shortening speed is $10 \times 0.128 = 1.28$ m/s. The fibres are fully active and near their optimal length, so the length factor is 1.

| Load | Load ÷ $F_0$ | $\widetilde v$ from the curve | Speed | Power |
|---|---|---|---|---|
| 0 N | 0 | −1 | shortens at 1.28 m/s | 0 W |
| 120 N | 0.343 | −0.364 | shortens at 0.466 m/s | $120 \times 0.466 = 55.9$ W |
| 175 N | 0.5 | −0.229 | shortens at 0.293 m/s | $175 \times 0.293 = 51.3$ W |
| 350 N | 1 | 0 | holds still | 0 W |
| 420 N | 1.2 | +0.096 | stretched at 0.123 m/s | $-51.7$ W |

To read a speed from the curve, find the load on the force axis and read across; the lab does this for you.

## Why this matters to a simulator

**It limits how fast a load can move.** However a simulated arm is driven, no fibre can deliver more than $0.125\,F_0\,v_{max}$ of power, and none can shorten faster than $v_{max}$.

**It is a built-in brake.** Look at the curve near zero speed. If something starts to stretch an active fibre, its force rises at once; if the fibre starts to shorten, its force falls. Either way the change in force opposes the change in motion. A force that opposes velocity is called **damping**, and it is what stops a system from oscillating. Near rest the curve's slope is 2.45, so for our example the fibre force changes by $2.45 \times 350 / 1.28 = 670$ N for every metre per second of speed. A muscle that is switched on is steadier than a spring of the same strength would be, and this is why.

## Try it

The lab releases the fully active fibres against a constant load, as in Hill's experiment. Fibre movement is fast, so the lab starts in slow motion.

<kenoma-lab name="fibre-load"></kenoma-lab>

1. **Check the worked example.** With the load at 175 N the fibres shorten at 0.293 m/s and deliver 51.3 W.
2. **Predict, then check.** What are the speed and the power with no load at all? Set the load to 0: 1.28 m/s, and 0 W, because nothing is being lifted.
3. **Too heavy.** Set 350 N: nothing moves. Now predict what 420 N does, and set it. The weight sinks, the fibres are stretched at 0.123 m/s, and the power is negative.
4. **Find the best load.** Move the load until the power is as large as you can make it. It peaks at 55.9 W with 120 N.
5. **Compare the curves.** The dashed line is Hill's hyperbola with $a/P_0 = 0.25$. Where on the power plot does its peak sit, compared with the simulator's? Further left and lower: 0.31 of the greatest speed.
6. **See the real speed.** Switch playback to life speed, set 175 N and press **Play**. The whole movement takes 44 thousandths of a second.

## Check against measurement

**Shape.** Hill's hyperbola was fitted to frog muscle at 0 °C and the simulator's curve to no particular muscle, so the comparison in the table is between two descriptions, not a test. No measurement of the force–velocity curve of human arm fibres was available for this book; the chapters on the whole arm compare elbow torque against speed instead.

**Speed and length together.** The model multiplies the length factor by the speed factor and uses the same $v_{max}$ at every length. Gordon, Huxley and Julian measured the speed of nearly unloaded frog fibres as they shortened from a sarcomere length of 3.10 µm to 1.95 µm. It fell by about 15 % while the isometric force rose from 40 % to 100 % of its greatest value ([Gordon et al. 1966, pp. 182–183](../appendix/sources.md#gordon1966)). So over that range the unloaded speed is almost independent of overlap, as the model assumes. Below 1.9 µm the measured speed dropped sharply, which the model does not reproduce.

**Stretching.** One measurement quoted by the same authors found the speed of stretching, for a small load above isometric, to be about one-sixth of the speed of shortening for an equally small load below it ([p. 190](../appendix/sources.md#gordon1966)). That is a sharp change of slope at zero speed. The simulator's curve is smooth there: its slope is 2.6 just on the shortening side and 2.1 just on the stretching side.

## What this model leaves out

- **Partial activity.** The curve is for a fully active fibre, and the model uses the same curve at every level of activity. Some models make $v_{max}$ smaller at low activity ([Thelen 2003, Appendix](../appendix/sources.md#thelen2003)). Activity itself is the subject of [the next chapter](activation.md).
- **What the fibre was just doing.** The force here depends only on the present speed. Real fibres remember being stretched or shortened; see [The fibre as a force generator](hill-model.md).
- **The tendon.** A fibre in the body pulls through a tendon that stretches, so the fibre's speed is not the speed of the bone. [Balancing fibre against tendon](fibre-tendon-balance.md) deals with that.
- **Temperature and fibre type.** Hill's constants changed two-fold with 10 °C. The model has one $v_{max}$ for every muscle.

## Summary

- A fully active fibre shortens fastest with no load, holds its maximum isometric force without moving, and produces more than that force while it is being stretched.
- Hill's 1938 hyperbola, $(P + a)(v + b) = (P_0 + a)\,b$, describes the shortening side. The simulator uses a different smooth curve, an inverse hyperbolic sine, through the same end points.
- Speed is measured in optimal fibre lengths per second. The simulator's $v_{max}$ of 10 is an assumption.
- Power is force times shortening speed and peaks at about a third of the greatest speed.
- Because force falls as shortening speed rises, an active fibre damps motion.

**Next:** a muscle is not simply on or off: [Switching a muscle on and off](activation.md).
