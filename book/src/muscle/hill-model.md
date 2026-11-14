# The fibre as a force generator

**The question.** Given how active a fibre is, how long it is and how fast it is moving, what force does it produce?

This is the question the simulator asks of every muscle at every step of time. The last three chapters each answered part of it. Here the parts are put together into one formula, the formula is given its name and its history, and its limits are set out plainly, because every later result in this book inherits them.

By the end you will be able to compute the force of a fibre bundle from four numbers, and say what the formula cannot do.

## Putting the three factors together

Start from the one state we know exactly. A fibre that is fully active, at its optimal length and not moving produces its maximum isometric force, $F_0$. Now change one thing at a time.

**Change the length.** Fewer cross-bridges are within reach of a thin filament, and the force falls to $F_0\,f_l(\widetilde l)$, where $f_l$ is the length factor of [the chapter on length](force-length.md) and $\widetilde l$ is the fibre length divided by the optimal length.

**Let it move.** Each cross-bridge that is working delivers less force while the fibre shortens and more while it is stretched. The force becomes $F_0\,f_l(\widetilde l)\,f_v(\widetilde v)$, where $f_v$ is the speed factor of [the chapter on speed](force-velocity.md) and $\widetilde v$ is the fibre velocity divided by its greatest shortening speed, negative when shortening.

**Switch part of it off.** Only a share $a$ of the machinery is working, the activation of [the last chapter](activation.md). The force becomes $F_0\,a\,f_l(\widetilde l)\,f_v(\widetilde v)$.

**Add the passive force.** Stretched tissue resists whether or not the fibre is active, so its force is added, not multiplied: $F_0\,f_p(\widetilde l)$.

The result ([De Groote et al. 2016, equation 4](../appendix/sources.md#degroote2016-paper)):

$$ F = F_0\,\big[\,a\;f_l(\widetilde l)\;f_v(\widetilde v) + f_p(\widetilde l)\,\big] $$

In words: **fibre force equals maximum isometric force, multiplied by the sum of an active part and a passive part. The active part is activation times length factor times speed factor.**

- $F$ is the force along the fibres, in newtons.
- $F_0$ is the maximum isometric force, in newtons.
- $a$ is the activation, between 0 and 1.
- $f_l$, $f_v$ and $f_p$ are the three curves; they have no units.

## Why multiply?

Multiplying says that each factor scales the force without changing how the others work. For length and speed there is direct evidence. In frog fibres the tension at lengths above the plateau was in proportion to the number of cross-bridges overlapped, while the speed of unloaded shortening hardly changed, and the experimenters concluded that changing the length only alters "the number of sites acting in parallel" ([Gordon et al. 1966, pp. 185–186](../appendix/sources.md#gordon1966)). The length factor counts the sites; the speed factor says what each site does.

For activation, multiplication is an assumption of the model: half the activation, half the active force at any length and speed.

## What "Hill-type" means

The formula has a name. A. V. Hill ended his 1938 paper by describing active muscle as a system of two components: a part that contracts, obeying his force–velocity equation, in series with a purely elastic part, a spring ([Hill 1938, p. 184](../appendix/sources.md#hill1938-paper)). Models built on that picture are called **Hill-type**. The modern version has three elements ([Thelen 2003, Fig. 1](../appendix/sources.md#thelen2003)):

- a **contractile element**, which produces the active force $F_0\,a\,f_l\,f_v$;
- a **parallel elastic element** beside it, a spring that produces the passive force $F_0\,f_p$;
- a **series elastic element** in line with both, a spring that stands for the tendon.

This chapter covers the first two, which together are the fibre. The tendon is added in [Tendon: a stiff spring in series](tendon.md).

A Hill-type model contains no filaments and no cross-bridges. It is a set of curves fitted to how whole fibres were seen to behave, joined by the assumption that the curves can be multiplied. That makes it fast: one force costs a few dozen arithmetic operations. It also sets its limits, which come at the end of the chapter.

## A worked example

The fibres of the long head of the biceps: $F_0 = 350$ N, optimal length $l_0 = 12.8$ cm, greatest shortening speed $10 \times 0.128 = 1.28$ m/s.

Suppose the muscle is half active, its fibres are 11.52 cm long, and they are shortening at 0.128 m/s.

| Quantity | Calculation | Result |
|---|---|---|
| Normalised length | $11.52 \div 12.8$ | $\widetilde l = 0.9$ |
| Normalised velocity | $-0.128 \div 1.28$ | $\widetilde v = -0.1$ |
| Length factor | from the curve | $f_l = 0.937$ |
| Speed factor | from the curve | $f_v = 0.745$ |
| Passive factor | from the curve | $f_p = 0.009$ |
| Active part | $0.5 \times 0.937 \times 0.745$ | 0.349 |
| Sum | $0.349 + 0.009$ | 0.358 |
| Fibre force | $350 \times 0.358$ | 125.5 N |

Of the 125.5 N, 122.2 N is active and 3.3 N passive.

## Try it

The lab shows the fibre bundle above and the calculation below it, one bar for each quantity. **Play** moves the fibres at the speed you set, as a motor-driven test rig would, in slow motion.

<kenoma-lab name="fibre-force"></kenoma-lab>

1. **Check the worked example.** With the default settings the bars read 0.50, 0.937 and 0.745, their product is 0.349, the passive part 0.009, and the force 125.5 N.
2. **Predict, then check.** What is the force if the activation is doubled to 1? Not quite double: 247.7 N, because the passive 3.3 N does not change.
3. **The reference state.** Set activation 1, length 1.0 and speed 0. The force is 356.4 N, a little above $F_0$: in this model the passive curve already gives 1.8 % of $F_0$ at the optimal length.
4. **A muscle that is switched off.** Set activation 0 and length 1.4. The fibres still resist with 92.2 N, all of it passive.
5. **Which matters more?** Before trying: which costs a fully active fibre more force, being 30 % shorter than optimal, or shortening at half its greatest speed? Set each in turn. Length 0.7 leaves a factor of 0.684; speed −0.5 leaves 0.234. Speed is by far the stronger effect.
6. **Let it run.** Set activation 0.5, length 0.9 and speed −0.1 again, and press **Play**. The fibres shorten at a steady speed, the cursor slides down the left side of the length curve, and the force falls with it.

## Check against measurement

**How strong is this muscle?** Our $F_0$ of 350 N came from a cadaver cross-section of 2.5 cm² and a specific tension of 140 N/cm². Two published arm models give the same muscle 624 N ([Holzbaur et al. 2005, Table 1](../appendix/sources.md#holzbaur2005)) and 525 N ([Saul et al. 2015, Table 3](../appendix/sources.md#saul2015)). The curves of a Hill-type model have a definite published form. The number that multiplies them does not: for one named muscle it varies here by a factor of 1.8.

**Does force depend only on the present?** The formula says that two fibres with the same activation, length and speed produce the same force. Measurement says otherwise. In fourteen men, the thumb muscle adductor pollicis was stimulated electrically and held still. When it had first been stretched while active, its steady force afterwards was 116 % of the force at the same length without the stretch. When it had first been allowed to shorten while active, the force afterwards was 85 to 91 % ([Seiberl et al. 2015, Results](../appendix/sources.md#seiberl2015)). These effects are called **residual force enhancement** and **force depression**. A Hill-type model gives 100 % in every case.

## What this model leaves out

Some of these gaps are filled later in the book. Others are limits of the whole approach, and are listed here so that later results can be read with them in mind.

- **The angle of the fibres.** In many muscles the fibres do not pull straight along the tendon. [Fibres at an angle](pennation.md) adds this.
- **The tendon.** The force above is the force at the ends of the fibres. [Tendon: a stiff spring in series](tendon.md) and [Balancing fibre against tendon](fibre-tendon-balance.md) pass it to the bone.
- **Shape.** A fibre bundle here has a length and nothing else. Muscle as a solid that bulges and presses on its neighbours belongs to the later part of the book on deformable tissue.
- **History.** Enhancement after stretch and depression after shortening are absent, as shown above, and no later chapter adds them. Their causes are, in the words of the study quoted, "not entirely understood".
- **Mechanism.** Because there are no cross-bridges in the model, it cannot predict what a change inside the fibre would do. Every effect must be built into a curve in advance.
- **Independence of the factors.** The same speed curve is used at every length and every activation. In frog fibres shorter than the plateau, the unloaded speed fell much faster than this assumes ([Gordon et al. 1966, p. 184](../appendix/sources.md#gordon1966)).
- **Fatigue and differences between fibres.** Every fibre in the muscle is identical and never tires.

## Summary

- Fibre force is $F_0\,[\,a\,f_l(\widetilde l)\,f_v(\widetilde v) + f_p(\widetilde l)\,]$: activation, length factor and speed factor multiplied, plus a passive part.
- This is a Hill-type model: a contractile element with a spring beside it, and later a spring in series for the tendon.
- The curves are fits to the behaviour of whole fibres. There are no filaments in the model, so it has no memory: force enhancement after stretch, 16 % in one human study, is missing.
- The largest uncertainty is $F_0$ itself: for the long head of the biceps this book uses 350 N, and two published models use 525 N and 624 N.

**Next:** in many muscles the fibres lie at an angle to the tendon they pull on: [Fibres at an angle](pennation.md).
