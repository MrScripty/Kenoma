# Fibres that feel their own speed

**The question.** How does a piece of muscle inside a solid know how fast its fibres are shortening, and what goes wrong if it does not?

The solver of [Finding the shape that balances](equilibrium.md) has no clock. Give it supports, loads and an activation and it returns a shape, with no notion of how long the body took to get there. A fibre's force, though, depends on how fast it is changing length ([How a fibre makes force: speed](../muscle/force-velocity.md)), and a model that leaves that out lets a muscle fling a load at any speed at all. It has a second failing that is harder to see: an active muscle stretched beyond its optimal length has, without speed, no single balanced shape for the solver to find. This chapter gives every small piece of tissue a fibre speed of its own, turns one tick of time into one search for balance, and works out how long the tick may be.

By the end you will be able to work out a fibre's speed from two shapes of a body, say what is solved in one time step, and calculate the longest time step for which a stretched, active muscle has one answer.

## Speed from two shapes

A film is a row of still pictures, and speed is what changes between one picture and the next. The simulator sees a moving body in the same way: as a row of shapes, each a [time step](../rigid/time-stepping.md) $\Delta t$ seconds after the one before.

Take one sample point of one brick. In the shape at the start of the step its fibre stretch was $\lambda_n$; in the shape at the end it is $\lambda$, both worked out from the deformation gradient as in the chapter on [fibres](fibres.md). The fibres there have changed their stretch by $\lambda - \lambda_n$ in the time $\Delta t$. If the reference shape has the fibres at their optimal length, stretch is length in optimal lengths, and the [normalised velocity](../muscle/force-velocity.md) of those fibres over the step is

$$ \widetilde v = \frac{\lambda - \lambda_n}{\Delta t\; v_{max}} $$

In words: **the change of fibre stretch over the step, divided by the length of the step, is the fibre speed in optimal lengths per second; divided again by the maximum shortening velocity it is the normalised velocity.** It is negative when the fibres have shortened. The simulator's $v_{max}$ is 10 optimal lengths per second, the assumed value of the one-dimensional model ([Thelen 2003, Table 1](../appendix/sources.md#thelen2003)).

Every sample point of every brick has its own $\lambda_n$ and its own $\lambda$, and so its own speed. Where one part of a muscle shortens while another is being stretched, each part's fibres feel what they themselves are doing.

A small example: a brick whose fibres go from their optimal length to 0.975 of it in a step of 10 ms has $\widetilde v = (0.975 - 1) \div (0.01 \times 10) = -0.25$. Its fibres are shortening at a quarter of their greatest speed.

## The stress of a moving fibre

The fibre stress of the chapter on [fibres](fibres.md) was the one-dimensional muscle's force with the speed factor left at 1. Put the speed factor back, as in [The fibre as a force generator](../muscle/hill-model.md):

$$ P_f = \sigma_0\,\big[\,a\,f_l(\lambda)\,f_v(\widetilde v) + f_p(\lambda)\,\big] $$

In words: **the stress along the fibres is the specific tension, times activation times length factor times speed factor, plus the passive factor.** The speed factor $f_v$ multiplies the active part only; the passive part pulls the same whether the fibre is moving or not. The ground substance in which the fibres lie has a resistance to speed of its own, described in [Tissue that loses energy](../solving/damping.md). For the brick of the small example, $f_v(-0.25) = 0.471$: fully active at its optimal length, it carries less than half the stress it would carry held still.

## One time step is one search for balance

The solver's task in one step is this: **find the shape at the end of the step in which the forces on every node balance, with every fibre's speed measured from the shape at the start of the step.**

Two things in that sentence need a word.

The forces are worked out in the shape that is being looked for, not in the shape already known. That makes this an [implicit rule](../muscle/muscle-tendon-bone.md): the unknown shape appears on both sides of the question, and the step is an equation to be solved. The rule is the one that [Stiff equations and implicit steps](../solving/stiff-steps.md) calls backward Euler, which follows the rates at the end of the step ([Fjordholm 2022, equation 2.2](../appendix/sources.md#fjordholm-numerical-odes-2022)). That chapter shows why such a rule keeps its footing at long steps where simpler rules lose theirs.

And the step is still a search for the lowest point of an energy. Within one step $\lambda_n$ and $\Delta t$ are plain numbers, already known. The stress above then depends on the one unknown $\lambda$, and a stress that depends on stretch alone is the slope of an energy: the area under it, from $\lambda_n$ to $\lambda$. So the whole apparatus of the chapter on [balance](equilibrium.md) is used unchanged, Newton's method and line search included. All that is carried from one step to the next is the shape. The tissue still has no mass. Given mass, as in the simulator's arm, the energy gains one more term, $\tfrac12 c\,(x - \hat x)^\mathsf{T} M (x - \hat x)$, a bowl centred on where the tissue would coast ([When tissue's own inertia matters](../solving/inertia.md)), and the step is still the search for its lowest point.

Newton's method needs the curvature of that energy, which is the slope of the stress with the stretch. Two of the three factors in the active part change when $\lambda$ changes, the length factor directly and the speed factor through $\widetilde v$, and the change of a product is each factor's change times the other factor:

$$ \frac{dP_f}{d\lambda} = \sigma_0\left[\,a\,f_l'\,f_v \;+\; f_p' \;+\; \frac{a\,f_l\,f_v'}{\Delta t\; v_{max}}\,\right] $$

In words: the slope of the fibre stress over a step is the slope it would have at a fixed speed, which is the first two terms, plus a third term that comes from the speed. A prime marks a slope: $f_l'$ and $f_p'$ are the slopes of the two length curves and $f_v'$ that of the speed curve. The third term divides by $\Delta t\,v_{max}$ because that is how much a change of stretch changes $\widetilde v$.

The third term is always positive, since the speed curve always rises, and it grows as the step shortens. A fibre that is stretched a little further within a step has been stretched faster, and a fibre stretched faster pulls harder. The speed dependence acts as a brake on change, as the chapter on [speed](../muscle/force-velocity.md) said of the one-dimensional muscle, and the brake is stiffer the less time it is given.

The search needs that term. With it in the stiffness matrix, three Newton steps cut the unbalanced force of a time step ten-billion-fold. With it left out of the stiffness matrix, though still in the forces, ten steps had not cut it a hundred-million-fold.

## Beyond optimal length a still fibre gives way

Now the second failing. Look at the first two terms of the slope, the part that is there at any speed. On the rising side of the [force–length curve](../muscle/force-length.md), below the optimal length, $f_l'$ is positive: stretch the fibre and it pulls harder, like any spring. Beyond the optimal length $f_l'$ is negative. An active fibre there pulls less the longer it gets. The passive curve works against this, but until the fibre is very long it is too flat to win.

At 1.3 times the optimal length, fully active, the curves give $f_l' = -2.155$ and $f_p' = 0.902$, so the slope of the stress at a fixed speed is $\sigma_0 \times (-2.155 + 0.902) = -1.253\,\sigma_0$. It is negative: this is a spring that weakens as it is stretched.

To see what that does, picture a block held at both ends, in two halves, each at a stretch of 1.3. Let the near half shorten by a small amount $e$. The far half must lengthen by $e$, since the ends are held. The near half, now shorter, pulls harder; the far half, now longer, pulls less. The stronger half wins and shortens further. The even stretch was a state of balance, but balance on a hilltop, in the words of the chapter on [balance](equilibrium.md), and the potential energy has no lowest point nearby for the search to settle in. The chapter on [fibres](fibres.md) kept its block even by holding every cross-section; a muscle has no such supports.

## What speed does about it

Bring the third term back. Near a state of rest, the stress in each half can be written as its even value plus two corrections:

$$ P \approx P_0 + k\,(\lambda - \lambda_0) + c\,\dot\lambda $$

In words: the stress is its value at the stretch $\lambda_0$ and at rest, plus $k$ for each unit of extra stretch, plus $c$ for each unit of **stretch rate** $\dot\lambda$, the rate at which the stretch is changing, per second. From the slope above, with the speed factor equal to 1 at rest and $\widetilde v = \dot\lambda / v_{max}$,

$$ k = \sigma_0\,(a\,f_l' + f_p') \qquad\qquad c = \frac{\sigma_0\,a\,f_l\,f_v'}{v_{max}} $$

Here $k$ is in pascals and is negative beyond the optimal length, and $c$ is in pascal seconds and is always positive.

Call $e$ the **unevenness**: half the difference between the two halves' stretches, so that the near half is at $\lambda_0 - e$ and the far half at $\lambda_0 + e$. The two halves pull on each other across the same cross-section, so their stresses are equal:

$$ P_0 - k\,e - c\,\dot e = P_0 + k\,e + c\,\dot e \qquad\Longrightarrow\qquad \dot e = -\,\frac{k}{c}\,e $$

In words: **the unevenness changes at a rate equal to itself times $-k/c$.** Where $k$ is positive it dies away. Where $k$ is negative it grows, in proportion to its own size, which is growth of the compound-interest kind: it multiplies by 2.72 in every stretch of time

$$ \tau = \frac{c}{-k} = \frac{a\,f_l\,f_v'}{v_{max}\,\big(-a\,f_l' - f_p'\big)} $$

So the speed dependence does not make an even stretch safe beyond the optimal length. What it does is give the loss of evenness a clock. Without it, an uneven shape was reached in no time at all, by whatever path the search happened to take. With it, unevenness can grow no faster than the fibres can move.

**In one time step.** The solver takes the rate over the step, $(e_\text{new} - e_\text{old})/\Delta t$, and balances the stresses at the end of the step:

$$ k\,e_\text{new} + c\,\frac{e_\text{new} - e_\text{old}}{\Delta t} = 0 \qquad\Longrightarrow\qquad e_\text{new} = \frac{e_\text{old}}{1 + k\,\Delta t / c} = \frac{e_\text{old}}{1 - \Delta t/\tau} $$

In words: beyond the optimal length, each step multiplies the unevenness by one over one minus the step divided by $\tau$. A short step multiplies it by a little more than 1. As the step approaches $\tau$ the factor grows without limit, and for a step longer than $\tau$ the quantity $k + c/\Delta t$, which is the slope of the stress over the step, is negative: the step's own energy has a hilltop where its valley should be, and the step has no single answer. **The longest time step that keeps one answer is $\tau$ itself.**

## A worked example

Fully active fibres held at 1.3 times their optimal length, with $v_{max} = 10$ per second. The speed curve's slope at rest is $f_v' = 2.451$.

| Quantity | Calculation | Result |
|---|---|---|
| Length factor at 1.3 | from the curve | 0.5812 |
| Slope of the stress at a fixed speed, per $\sigma_0$ | $-2.1553 + 0.9023$ | −1.2530 |
| Rise of the stress per unit of stretch rate, per $\sigma_0$ | $0.5812 \times 2.4511 \div 10$ | 0.14246 s |
| Longest time step, $\tau$ | $0.14246 \div 1.2530$ | 0.1137 s |
| Growth of unevenness in a step of 10 ms | $1 \div (1 - 10 \div 113.7)$ | 1.096 |
| Growth in a step of 50 ms | $1 \div (1 - 50 \div 113.7)$ | 1.785 |

The limit depends on where the fibres are on their curve. By the same formula it is 272 ms at 1.1 of the optimal length, 128 ms at 1.2 and nearly 2 s at 1.4; at 1.5 the passive curve is steep enough to make $k$ positive, and there is no limit. At half activation the passive part counts for more, and the limit at 1.3 is 406 ms.

The simulator's own blocks agree, to within what a block adds of its own. The formula is for fibres alone, and the tissue round them shifts it a little, most of all through the stress it already carries. The block of the laboratory below, 40 mm long and cut into sixteen bricks, keeps a positive stiffness matrix up to a step of 98 ms, 14 % short of the 114 ms of its fibres. A longer block with softer ground substance came within 10 %. Doubling $v_{max}$ halved that block's limit to within 2 %, as the formula says it should, and at half activation its limit was more than three times as long.

## Try it: a stretched, active block

The block is held between two fixed plates. To give unevenness something to grow from, its far half is switched on one hundredth less than its near half. Each press of **Step** is one time step.

<kenoma-lab name="falling-side-block"></kenoma-lab>

1. **Check the worked example.** The longest time step reads 113.7 ms and the two-part model's growth 1.096. Press **Step** ten times, which is 100 ms: the labels on the block give the near half's fibres as 1.2965 and the far half's as 1.3027. After thirty steps they read 1.2733 and 1.3260, and the unevenness is growing by 1.095 at each step. The pull on the plates has stayed within a newton of the 87.39 N of the one-dimensional muscle held still.
2. **Predict, then check.** Set the time step to 50 ms. What is the growth for each step? $1 \div (1 - 50 \div 113.7) = 1.785$. After five steps the laboratory reads 1.766.
3. **Go past the limit.** Set the time step to 150 ms and press **Step** once. In that one step the near half has shortened to 1.212 and the far half lengthened to 1.384. The search took 11 steps to find a shape, and for 7 of them the stiffness matrix was not positive and had to be repaired.
4. **Let it run.** Set the step back to 10 ms and press **Play**. What stops the drift? After 600 ms the halves are at 1.114 and 1.488, and from about 900 ms on they stay near 1.06 and 1.54. The far half has been stretched to where the passive curve is steep, and the near half has come back almost to its optimal length: both now stiffen when stretched, and the block has found a valley. It pulls 106 N there, more than it did when even.
5. **The rising side.** Set the length to 0.9 and the step to 200 ms. No limit is shown, because there is none. The halves settle 0.006 apart, the stronger one the shorter, and stay there.
6. **Far beyond.** Set the length to 1.5. The passive curve has taken over, and the block stays even at any step.

In the laboratory the halves drift apart more slowly at first than two separate halves would, because they share a cross-section where they meet and hold each other's width. The dashed curve under the laboratory is the two-part model, pushed by the same difference in activation.

## The one-dimensional muscle comes back

The chapter on [fibres](fibres.md) showed that a block of parallel fibres, evenly stretched and held still, is the one-dimensional muscle. With speed in the fibre stress the same is true of a block that moves.

Hold one end of the example block and move the other at a steady speed. Every sample point then has the same stretch and the same change of stretch in each step, so the same $\widetilde v$, and the fibre stress is the same throughout. Multiplied by the cross-section, and with the small pull of the ground substance added as before:

$$ \text{pull} = F_0\,\big[\,a\,f_l(\lambda)\,f_v(\widetilde v) + f_p(\lambda)\,\big] + \mu\,A\left(\lambda - \frac{1}{\lambda^2}\right) $$

In words: the block pulls as the one-dimensional muscle does at the same length, speed and activation, plus the ground substance.

**A worked example.** The block, with $F_0 = 120$ N, is shortened at a quarter of its greatest speed. Its far end moves at $0.25 \times 10 \times 40\ \text{mm} = 100$ mm/s, which is 1 mm in each step of 10 ms. As it passes its optimal length the length factor is 1, the passive factor 0.0182 and the speed factor 0.4708, and the ground substance is unstretched:

$$ \text{pull} = 120 \times (0.4708 + 0.0182) = 58.69\ \text{N} $$

The simulated block gave 58.69 N. Moved at speeds from 2 % to 60 % of the greatest, shortening and lengthening, from starts below, at and above the optimal length and at full and half activation, the simulator's block stayed within 0.5 % of $F_0$ of the one-dimensional muscle from the second step on, and no step needed more than 8 Newton steps.

## Try it: a block moved at a constant speed

<kenoma-lab name="shortening-block"></kenoma-lab>

1. **Check the worked example.** The block starts at 44 mm, held still and switched on, pulling 119.2 N. Press **Step** four times. The plate has moved 4 mm, the block is at its optimal length, and it pulls 58.69 N against the one-dimensional muscle's 58.69 N; the two differ by 0.002 N.
2. **Predict, then check.** Set the velocity to −0.5. The speed factor there is 0.234, so the pull at the optimal length should be $120 \times (0.234 + 0.018) = 30.3$ N. After four steps the block reads 30.28 N.
3. **Stretch it instead.** Set the velocity to +0.1. An active muscle that is being stretched pulls harder than one held still: $120 \times (1.207 + 0.018) = 147.0$ N. The block reads 146.9 N.
4. **Half switched on.** Set the velocity back to −0.25 and the activation to 0.5. Only the active part halves: $120 \times (0.5 \times 0.4708 + 0.0182) = 30.44$ N, and the block reads 30.44 N.
5. **Look at the first step.** Press **Reset** and then **Step** once, watching the first plot. The pull drops from 119.2 N to 59.5 N in a single step, as soon as the plate moves: the speed factor acts at once.
6. **Read the curve.** The second plot is the block's pull as it passes its optimal length at seven speeds, on top of the one-dimensional muscle's force–velocity curve.

## Released against a spring

One more check joins the moving solver to the still one. A block 60 mm long and 20 mm square, with its fibres along its length and at 0.85 of their optimal length when it is unloaded, pulls on a spring of 16 N/mm fixed to its free end. Solved with the fibres held still, it shortens by 5.98 mm.

Switched on fully at time zero and stepped at 10 ms, the same block covered 40 % of that distance in the first step, 93 % in the first 60 ms and 99 % in 110 ms, never overshooting. After 0.6 s every node was within a tenth of a micrometre of where the still solver had put it. And a single step of ten million seconds, in which no fibre moves at any speed worth the name, gave the still solver's shape to within a nanometre. The moving solver contains the still one as the case of a very long step.

## Check against measurement

Nothing in this chapter was compared with a measurement directly. The block was compared with the one-dimensional muscle, whose force–velocity curve was set beside Hill's measurements on frog muscle in the chapter on [speed](../muscle/force-velocity.md); what was said there about the curve's shape holds here unchanged. No measurement of how unevenly a stretched, active muscle lengthens was read for this book, so the drift in the first laboratory is a property of this model and should not be read as a finding about living muscle.

## What this model leaves out

- **Mass.** The tissue here has none. All that takes time here is the fibres' dependence on speed. [Tissue and skeleton together](../solving/coupling.md) is where tissue meets bodies that do have mass, and [When tissue's own inertia matters](../solving/inertia.md) gives the tissue its own.
- **Switching on.** The activation is given, and in the laboratories it jumps to its value in one step. A real muscle takes tens of milliseconds, as [Switching a muscle on and off](../muscle/activation.md) describes.
- **Speed in anything but the fibres.** The ground substance here is elastic and has no resistance to speed of its own, and neither has the passive part of the fibre stress. In the simulator's arm the ground substance of muscle and tendon and the tendon's fibres do resist speed ([Tissue that loses energy](../solving/damping.md)); the passive stress of the muscle's fibres still does not.
- **Memory.** A fibre's stress depends on its stretch now and at the start of the step, and on nothing earlier. The limits of that were set out in [The fibre as a force generator](../muscle/hill-model.md).
- **A limit for the whole body.** The longest time step was worked out for fibres alone. A block's own limit was 14 % shorter in one case here, and the simulator does not work it out in advance for a whole muscle.

## Summary

- Each sample point of each brick has its own fibre speed: its change of fibre stretch over the time step, divided by the step and by $v_{max}$.
- The fibre stress gains the speed factor of the one-dimensional muscle. One time step is one search for the shape that balances at the end of the step, by the solver of the chapter on balance, with one more term in the stiffness.
- Beyond the optimal length an active fibre held still weakens as it lengthens, and an even stretch is a balance on a hilltop. Speed turns the fall into a drift that multiplies by 2.72 every $\tau = c/(-k)$: 114 ms at 1.3 of the optimal length.
- A time step longer than $\tau$ has no single answer. A step shorter than $\tau$ multiplies unevenness by $1 \div (1 - \Delta t/\tau)$.
- A block moved at a constant speed pulls as the one-dimensional muscle does, to 0.5 % of $F_0$, and a block released against a spring ends where the still solver puts it.

**Next:** muscles lie against bones and against each other, and so far nothing stops one body from passing through another: [Tissues that touch](contact.md).
