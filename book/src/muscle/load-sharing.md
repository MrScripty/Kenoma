# Many muscles, one joint

**The question.** Several muscles bend the elbow and one straightens it. When you hold a shopping bag with your forearm level, how hard is each of them working?

The physics of the bag fixes one number: the torque the elbow must supply. It does not say which muscles supply it. A simulator has to decide, because it needs the tension in every muscle to load the tendons, bones and joint. And since nothing moves the simulated arm except its muscles, the same decision is the last step in turning a wanted movement into the signals that switch muscles on.

By the end you will be able to work out by hand how a few muscles share a torque with the least effort, and to follow each step that turns a target motion into muscle excitations.

## More unknowns than equations

The [previous chapter](moment-arms.md) gave each muscle a moment arm $r$: the torque it gives the joint for each newton of tension. [Switching a muscle on and off](activation.md) gave each muscle an activation $a$ between 0 and 1: the fraction of its force-making machinery that is switched on. A muscle that could pull with force $F$ when fully active, at its present length and speed, pulls with $a\,F$.

Call the torque a muscle gives at full activation its **capacity**, $k = F\,r$, in newton-metres (N·m). A muscle that bends the elbow has a positive capacity and one that straightens it has a negative capacity. The torque of all the muscles together is

$$ \tau = k_1 a_1 + k_2 a_2 + \dots + k_n a_n $$

In words: each muscle contributes its capacity multiplied by how far it is switched on.

If the torque $\tau$ is known, this is one equation. The activations are $n$ unknowns. With two muscles there is already a whole line of answers. Suppose biceps has a capacity of 24 N·m and brachialis 12 N·m, and 9.8 N·m is wanted. Biceps alone could give it with $a = 9.8 \div 24 = 0.41$. Brachialis alone could give it with $a = 0.82$. So could every mixture in between. A system with more ways to act than it has demands to meet is **redundant**, and the elbow, with its many muscles and one way to turn, is redundant several times over.

## Muscles that oppose each other

For a wanted torque, a muscle whose capacity has the same sign as the torque is an **agonist**: it helps. A muscle whose capacity has the opposite sign is an **antagonist**: it opposes. Triceps is an antagonist when the elbow is being bent and an agonist when it is being straightened.

Switching on agonists and antagonists together is **co-contraction**. Every bit of torque the antagonist produces has to be cancelled by extra torque from the agonists, so the net torque is unchanged while every tension goes up. Two things change at the joint.

- **The joint is pressed together harder.** Each muscle pulls the forearm towards the upper arm, whichever side of the hinge it passes. Those pulls add up instead of cancelling.
- **The joint is harder to disturb.** If something knocks the forearm, one of the two groups is stretched and the other is allowed to shorten. An active fibre that is being stretched pulls harder than one that is shortening ([How a fibre makes force: speed](force-velocity.md)), and that difference grows in proportion to its activation ([The fibre as a force generator](hill-model.md)). So the more both groups are switched on, the more torque opposes the knock.

The use of co-contraction to set how firmly a joint resists is the subject of [Hogan 1984](../appendix/sources.md#hogan1984), of which only the bibliographic record was checked for this book.

## Choosing one pattern: least effort

To pick one answer from the many, the simulator adds a rule: **of all activation patterns that deliver the wanted torque, take the one with the smallest sum of squared activations.**

$$ \text{minimise}\quad a_1^2 + a_2^2 + \dots + a_n^2 \qquad\text{while}\quad k_1 a_1 + \dots + k_n a_n = \tau \quad\text{and}\quad 0 \le a_i \le 1 $$

The sum of squares is the **effort**. Finding muscle forces this way, one instant at a time, is called **static optimisation**. In a study of walking with a model of 54 muscles, the static problem was stated in exactly this form, and its muscle forces were remarkably similar to those found by optimising over the whole stride at once ([Anderson and Pandy 2001, abstract](../appendix/sources.md#anderson2001)).

Squaring matters. Without it, the cheapest answer would be to use only the muscle with the largest capacity. With it, large activations are penalised: one muscle at 0.4 costs $0.16$, and two muscles at 0.2 cost $0.04 + 0.04 = 0.08$. The rule therefore spreads the work.

### Two muscles, by hand

Take two agonists with capacities $k_1$ and $k_2$.

**Step 1: use the torque equation to remove one unknown.** From $k_1 a_1 + k_2 a_2 = \tau$,

$$ a_2 = \frac{\tau - k_1 a_1}{k_2} $$

**Step 2: write the effort with one unknown.**

$$ E(a_1) = a_1^2 + \left(\frac{\tau - k_1 a_1}{k_2}\right)^2 $$

**Step 3: find the bottom of the curve.** $E$ is smallest where its [derivative](../math/derivatives.md) with respect to $a_1$ is zero. The derivative of $a_1^2$ is $2a_1$. The second term is a square of something whose own derivative is $-k_1/k_2$, so by the chain rule its derivative is $2 \times \frac{\tau - k_1 a_1}{k_2} \times \left(-\frac{k_1}{k_2}\right)$. Setting the total to zero:

$$ 2a_1 - \frac{2k_1(\tau - k_1 a_1)}{k_2^2} = 0 $$

**Step 4: solve.** Multiply by $k_2^2/2$ to get $a_1 k_2^2 = k_1\tau - k_1^2 a_1$, and collect the terms in $a_1$:

$$ a_1 = \frac{\tau\,k_1}{k_1^2 + k_2^2} \qquad\text{and, from step 1,}\qquad a_2 = \frac{\tau\,k_2}{k_1^2 + k_2^2} $$

In words: **each muscle is switched on in proportion to what it can give.** A muscle with twice the capacity gets twice the activation.

The same steps with more agonists give the same pattern. Every agonist gets $a_i = \lambda\,k_i$ with one shared factor

$$ \lambda = \frac{\tau}{k_1^2 + k_2^2 + \dots} \qquad\text{and the least effort is}\qquad E = \frac{\tau^2}{k_1^2 + k_2^2 + \dots} $$

where the sums run over the agonists.

### The limits

Two things interrupt this simple pattern, both because an activation must stay between 0 and 1.

- **Antagonists stay off.** The formula would give an antagonist a negative activation, since its capacity has the wrong sign. A muscle cannot push, so its activation is held at 0 and it drops out of the sums.
- **A muscle can be fully on.** If $\lambda\,k_i$ comes out above 1, that muscle is set to 1. The torque it supplies is subtracted from what is wanted, and the remainder is shared among the other agonists by the same formula.

If every agonist is fully on and the torque is still not reached, the request is beyond the muscles' strength. The part that is missing is the **shortfall**.

### How the simulator solves it

With many muscles and several joints, the limits make it impossible to write the answer as one formula. The function `share_load` in `crates/biomech/src/control.rs` finds it by guessing and checking. It takes the capacity of every muscle about every joint, and the torques wanted.

The pattern found by hand still holds. With several joints there is one factor $\lambda$ for each joint. A muscle's activation is the sum, over the joints it crosses, of that joint's factor times the muscle's capacity there, clipped to the range 0 to 1. So however many muscles there are, the function has only a few numbers to find, one per joint.

It guesses which muscles will end up off, which fully on and which in between. For that guess the factors obey a small set of equations, one per joint, and it solves them. If the activations then land where the guess said they would, the answer is exact. If some do not, it corrects the guess and solves again. For the arm of this book a handful of corrections is enough.

When the torques wanted are beyond the muscles' strength, no factors can deliver them. The function then puts a price on the difference between the torque delivered and the torque wanted, finds the activations that are best at that price, raises the price in proportion to the difference that remains, and repeats. When the difference has stopped shrinking it checks that no muscle could still change in a way that shrinks it. If one could, it settles which muscles the smallest difference holds fully on or off, solves for the others directly, and checks again. It returns the activations and the shortfall.

## A worked example

Four muscles cross an elbow. Their greatest forces and moment arms are round numbers of the size measured in ten arms ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)). Force does not depend on length or speed in this example.

| Muscle | Greatest force | Moment arm | Capacity |
|---|---|---|---|
| Biceps | 600 N | 4 cm | 24 N·m |
| Brachialis | 600 N | 2 cm | 12 N·m |
| Brachioradialis | 160 N | 5 cm | 8 N·m |
| Triceps | 1500 N | −2 cm | −30 N·m |

A 2.5 kg bag hangs 0.4 m from the elbow with the forearm level. Its weight is its mass multiplied by the 9.8 m/s² of gravity, $2.5 \times 9.8 = 24.5$ N, so the elbow must supply $24.5 \times 0.4 = 9.8$ N·m of bending torque. The weight of the forearm itself is left out.

| Quantity | Calculation | Result |
|---|---|---|
| Sum of squared capacities of the agonists | $24^2 + 12^2 + 8^2$ | 784 |
| Shared factor $\lambda$ | $9.8 \div 784$ | 0.0125 |
| Biceps | $0.0125 \times 24$ | 0.30 |
| Brachialis | $0.0125 \times 12$ | 0.15 |
| Brachioradialis | $0.0125 \times 8$ | 0.10 |
| Triceps | antagonist | 0 |
| Torque delivered | $0.30 \times 24 + 0.15 \times 12 + 0.10 \times 8$ | 9.8 N·m |
| Effort | $0.30^2 + 0.15^2 + 0.10^2$ | 0.1225 |
| Sum of the tensions | $0.30 \times 600 + 0.15 \times 600 + 0.10 \times 160$ | 286 N |

Other ways of delivering 9.8 N·m cost more. Biceps alone needs $9.8 \div 24 = 0.408$, an effort of 0.167. All three flexors at the same activation need $9.8 \div 44 = 0.223$ each, an effort of 0.149.

**With co-contraction.** Hold triceps at 0.2. It gives $0.2 \times (-30) = -6$ N·m, so the flexors must give $9.8 + 6 = 15.8$ N·m. Their shared factor becomes $15.8 \div 784 = 0.0202$, and their activations 0.484, 0.242 and 0.161. The net torque is still 9.8 N·m. The effort is $15.8^2 \div 784 + 0.2^2 = 0.358$, nearly three times as much, and the sum of the tensions rises from 286 N to 761 N.

**At the limit.** Biceps reaches full activation when $\lambda \times 24 = 1$, at a wanted torque of $784 \div 24 = 32.7$ N·m. For 34.4 N·m, biceps is set to 1 and supplies 24 N·m. The remaining 10.4 N·m is shared by the other two with $\lambda = 10.4 \div (12^2 + 8^2) = 0.05$: brachialis 0.6 and brachioradialis 0.4. All three together can give 44 N·m. A request for 50 N·m leaves a shortfall of 6 N·m.

## Try it: sharing a torque

<kenoma-lab name="load-sharing"></kenoma-lab>

1. **Check the worked example.** The bars read 0.3, 0.15, 0.1 and 0. The torque delivered is 9.8 N·m and the tensions add up to 286 N. The effort is 0.1225, which the readout shows to three decimals.
2. **Predict, then check.** Double the wanted torque to 19.6 N·m. What happens to each activation, and to the effort? Each activation doubles, to 0.6, 0.3 and 0.2. The effort is a sum of squares, so it is four times as large: 0.49.
3. **Co-contract.** Put the torque back to 9.8 N·m and raise the co-contraction control to 0.2. The narrow pale bars keep the least-effort pattern for comparison. The flexors rise to 0.484, 0.242 and 0.161, the torque delivered stays at 9.8 N·m, and the sum of the tensions reads 761 N. On the ruler, the flexors' arrow reaches 15.8 N·m and the triceps arrow pulls the total back by 6.
4. **Reach a limit.** Set co-contraction to 0 and the torque to 34.4 N·m. Biceps is fully on and the others read 0.6 and 0.4. On the activation plot each curve is straight until biceps reaches 1 at 32.7 N·m; beyond that the other two climb more steeply.
5. **Ask for too much.** Set the torque to 50 N·m. All three flexors are fully on, 44 N·m is delivered and the shortfall is 6 N·m.
6. **Reverse the torque.** Set it to −12 N·m, a straightening torque. Before looking: which muscles are on? Only triceps, at $12 \div 30 = 0.4$. The flexors are now the antagonists.
7. **Press Play** to raise the wanted torque steadily and watch the muscles reach their limits one after another.

## From a task to excitations

A torque is not yet a task. A task is a motion: raise the hand from here to there in one second. Getting the simulated arm to do it takes four steps, repeated at every instant. The scheme is called **computed muscle control**, and the four stages below are those of [Thelen et al. 2003, section 2.2](../appendix/sources.md#thelen-cmc-2003). The simulator's version is `Model::track_ahead` in `crates/biomech/src/task.rs`.

**Step 1: the acceleration that is wanted.** The target motion says, for each instant, what the joint angle $q_\text{t}$, its speed $\dot q_\text{t}$ and its acceleration $\ddot q_\text{t}$ should be. One dot over a symbol marks its rate of change with time, and two dots the rate of change of that rate. If the arm were exactly on target, asking for the target's acceleration would keep it there. It never is exactly on target, so a correction is added for how far off it is and how fast it is drifting:

$$ \ddot q_\text{wanted} = \ddot q_\text{t} + k_v\,(\dot q_\text{t} - \dot q) + k_p\,(q_\text{t} - q) $$

In words: the target's acceleration, plus a push back towards the target that grows with the error in angle and with the error in speed. The numbers $k_p$ and $k_v$ set how hard the push is. Choosing $k_v = 2\sqrt{k_p}$ makes an error die away without swinging back and forth ([Thelen et al. 2003, section 2.2](../appendix/sources.md#thelen-cmc-2003)). Writing $k_p = \omega^2$ and $k_v = 2\omega$, the error dies away at the rate $\omega$ per second; the laboratory below uses $\omega = 25$ per second.

**Step 2: the torque that gives that acceleration.** [The equations of a moving chain](../skeleton/chain-dynamics.md) give the acceleration of the skeleton when the joint torques are known. Run the other way, they give the joint torques needed for a wanted acceleration, including what is needed to hold the limb and its load up against gravity. Using the equations in this direction is called **inverse dynamics**.

**Step 3: the activations that give that torque.** This is the load sharing of this chapter. The capacity of each muscle is worked out afresh at every instant from its moment arm, its length and its speed ([The fibre as a force generator](hill-model.md)).

The length that sets a fibre's force is the fibres' own, and when the tendon stretches that is the length of the whole unit less the tendon's ([Balancing fibre against tendon](fibre-tendon-balance.md)). A loaded tendon is longer than its slack length. Taking it at slack length, as the rigid-tendon simplification does, puts the fibres too long and gives them the wrong force: 6 % too much in the worked example of that chapter. So the controller holds each tendon at the length its present tension stretches it to. That tension is part of the state of the model, and the tendon's curve turns it into a length. The tendon is held at that length for the instant, and taken to go on stretching at its present rate, so each muscle's pull still grows in a straight line with its activation, as the sharing above assumes. The reckoning is then exact whenever the tendon's length is not changing, as when the arm holds still. That is where it matters most. While the arm moves, the correction of step 1 absorbs an error in the reckoning. Once the arm holds still, the correction can make up an error in torque only by asking for more, and it asks for more only in proportion to how far the joint is from its target. So the joint settles short of its target, where the extra torque the correction asks for equals the error.

**Step 4: the excitations that give those activations.** Activation cannot jump: it follows excitation, the signal from the nerve, with a delay ([Switching a muscle on and off](activation.md)). So each muscle is given the excitation, between 0 and 1, that changes its activation $a$ at the rate

$$ \frac{da}{dt} = \frac{a_\text{wanted} - a}{T} $$

where $T = 0.02$ s is the **activation horizon**. In words: close the gap at the pace that would close it in $T$. When an excitation between 0 and 1 can give this rate, the rule of [Switching a muscle on and off](activation.md) gives it exactly; when none can, the nearest one is used.

This is a chase of the kind met in that chapter, with $T$ as its time constant, and a chase lags behind a moving target. Suppose the wanted activation rises steadily, by $c$ every second. The activation settles to rising at the same rate $c$, and by the rule that needs a gap of $a_\text{wanted} - a = c\,T$. But $c\,T$ is how far the wanted activation rises in the time $T$. So at every instant the activation is the value that was wanted $T$ earlier, and the muscles deliver the torques that were wanted 0.02 s before.

A late torque is a wrong torque, wrong by as much as the wanted torque has changed in 0.02 s. A torque error $\Delta\tau$ on a joint gives an error in angular acceleration of $\Delta\tau / I$, where $I$ is the [rotational inertia](../rigid/torque.md) of what the joint turns. The same small error therefore throws a light part, such as the hand, much further than a heavy one, and in a chain the late torques at the shoulder and elbow push on the light parts beyond them as well. The correction of step 1 pulls each joint back, but only after it has strayed.

The cure is to ask now for what will be wanted when the activation arrives. The rate becomes

$$ \frac{da}{dt} = \frac{a_\text{wanted}(t + T) - a}{T} $$

where $a_\text{wanted}(t + T)$ is the activation wanted at the time $T$ from now. If the wanted activation rises steadily, $a_\text{wanted}(t + T) = a_\text{wanted}(t) + c\,T$. With the activation on its wanted value, $a = a_\text{wanted}(t)$, the rate is $c\,T / T = c$: exactly the rate of the wanted value, so the activation stays on it and no lag is left. For a wanted activation that does not change steadily, a smaller error remains.

To know what will be wanted at $t + T$, the controller needs the arm's state then. It predicts it: each joint is moved on by what its target moves in the time $T$, and its speed changed by what the target's speed changes, so its error from the target is carried forward as it is. Steps 1 to 3 are then worked for that instant: with the target's acceleration then, with gravity and the muscles' leverage in the predicted pose, and with the correction of step 1 for the error there is now. One thing is not taken from the predicted pose: the rate at which each tendon is stretching, which belongs to the present state, is found with the path's present length and speed. Found in the predicted pose instead, it is solved at a fibre length that is too long or too short by the path's travel over $T$. For the lift in the laboratory below, asking for the activations wanted at the present instant leaves the elbow up to 0.10° from its target; asking for those wanted $T$ ahead, 0.01°. On the light joints of the forearm and wrist in [the whole arm](whole-arm-1d.md#all-seven-joints-at-once), the same lag costs several degrees.

**The fibres' speed.** A fibre that shortens pulls less than one held still, and one being stretched pulls more ([How a fibre makes force: speed](force-velocity.md)). So the muscles damp any motion of the joint, its error from the target included, as a muscle's own viscosity does. Until 1 December 2026 the controller worked out each muscle's capacity at the speed its fibres would have with the joint's predicted speed, error and all, and so asked for just the activation that cancels that damping. The activation arrives $T$ later, when the error's speed has changed, and the cancelled damping $b$ then acts on the change of the error's speed over $T$: for slow motions a force $-b\,T\,\ddot e$, an extra inertia $b\,T$ that the controller does not see. On a light joint held between strongly co-contracting muscles that is enough to make the error swing. In the whole arm carrying a kilogram, wrist deviation (0.004 kg·m² with the kilogram) swung about 0.4° either way, 1.4 times a second, to the end of the hold: an unseen inertia about four times the joint's own (derived from the swing; hand round H2t). Since then (tissue round 24) the controller works out each fibre's capacity at the speed the target's motion gives its path. Along the target and in a held pose nothing changes; off it, the fibres' damping of the error is left to act and adds to the correction of step 1. The whole arm's joints then settle within 0.02° of their targets, and in the laboratory below the fast lift strays 0.33° where it strayed 0.34°.

The excitations go into the model, the model is [stepped forward in time](../rigid/time-stepping.md), and the four steps are repeated from the new state. In a published test of the scheme, a pedalling model with 30 muscles followed measured motion to within 1° ([Thelen et al. 2003, abstract](../appendix/sources.md#thelen-cmc-2003)).

### A smooth target

The target has to start at rest, end at rest and avoid sudden changes, since a muscle cannot produce a sudden change of force. The rate of change of acceleration is called **jerk**. The move between two rests that has the least total squared jerk is the **minimum-jerk** move. At a fraction $s$ of its duration, it has covered the fraction

$$ 10s^3 - 15s^4 + 6s^5 $$

of the distance ([Flash and Hogan 1985, equation 4](../appendix/sources.md#flash-hogan-1985)). It starts and ends with no speed and no acceleration. Its speed is $30s^2(1-s)^2$ times the average speed, which peaks half-way at $30 \times \tfrac14 \times \tfrac14 = 1.875$ times the average. Flash and Hogan found that people's hands, moving freely between two points, follow nearly straight lines with this bell-shaped rise and fall of speed, and note that the same formula is the minimum-jerk motion of a single joint.

### Counting the energy

A lift can be checked without looking at any muscle. [Energy and work](../rigid/energy.md) showed that work done on a body appears as energy of motion or of height. The only parts of the model that can add energy are the active fibres. So at every moment

$$ \text{work done by the active fibres} = \text{energy gained by the arm and its load} + \text{energy lost to damping at the joint} $$

In words: every joule the fibres deliver is either still in the system or has been turned into heat at the joint. The model's elbow is given a small resistance in proportion to its speed, called **damping**, to stand for the friction of the tissues round it. The energy gained includes the energy of motion, the energy of height, and the energy stored in fibres that have been stretched past their resting length ([How a fibre makes force: length](force-length.md)).

**Worked example.** A 2 kg load is held 0.35 m from the elbow. The elbow goes from 20° to 100° in 1 s along the minimum-jerk move.

| Quantity | Calculation | Result |
|---|---|---|
| Target angle at 0.25 s | $20 + 80 \times (10 \times 0.25^3 - 15 \times 0.25^4 + 6 \times 0.25^5)$ | 28.3° |
| Target angle at 0.5 s | $20 + 80 \times 0.5$ | 60° |
| Greatest target speed | $1.875 \times 80$ °/s | 150 °/s |
| Height gained by the load | $0.35 \times (\cos 20° - \cos 100°)$ | 0.390 m |
| Energy gained by the load | $2 \times 9.81 \times 0.390$ | 7.65 J |

The fibres must do at least 7.65 J of work. They will do more, because the forearm has weight of its own.

## Try it: lifting a load along a target

The arm in this laboratory is the Arm26 model of the elbow ([Arm26](../appendix/sources.md#arm26-osim)): two heads of biceps, brachialis and three heads of triceps, with the shoulder held still.

<kenoma-lab name="reach-task"></kenoma-lab>

1. **Check the worked example.** Press **Play** and let the lift finish. Half a second in, the target passes 60°. At the end the elbow reads 100.0° and was never more than 0.01° from its target. The load has gained 0.389 m, a little less than 0.390 m because the hinge of this elbow is not quite level, and with it 7.63 J.
2. **Read the energy account.** The fibres did 11.58 J of work. The arm and load gained 11.02 J and the joint took 0.56 J; the line "Work − energy gained − energy lost" reads zero. Of the 11.02 J, 7.63 J is the load's and most of the rest is the forearm's own rise.
3. **Read the activations.** The flexors start at about 0.14, 0.13 and 0.07, which is what it takes to hold the load at 20°. They rise during the lift and settle at about 0.24, 0.13 and 0.18 to hold it at 100°. Triceps stays at 0.01, the lowest value the controller uses. Gravity does the braking. The scene still shows triceps pulling with 132 N at the end: bending the elbow has stretched its fibres, and stretched fibres pull without being switched on ([How a fibre makes force: length](force-length.md)). The flexors have to overcome that pull as well.
4. **Predict, then check.** Remove the load. How much work will the fibres do? The forearm still has to be raised: 3.94 J.
5. **Lift fast.** Put the load back to 2 kg and allow 0.4 s. Now the flexors go above 0.7 and then drop almost to nothing while triceps switches on to stop the forearm. The arm strays no more than 0.33° from the target, and the muscles never fall short of what step 2 asks for. The fibre work rises above 13 J and then falls back to 12.4 J: active fibres that are being stretched take energy out again.
6. **Lift something heavy.** Allow 1 s again and raise the load. Up to 9 kg the arm follows the target. At 10 kg a shortfall appears, and at 12 kg the arm lags its target by 9° before catching up.

## Check against measurement

**Strength.** The torque an elbow can produce is measurable from outside, by having a person bend or straighten it as hard as they can while the joint is held still. In eleven men at 90°, the greatest bending torque was 1.45 times the greatest straightening torque, with a standard error of 0.18 ([Buchanan 1995, Results](../appendix/sources.md#buchanan1995)). In five men and five women tested in another laboratory, the means were 55.7 N·m for bending and 42.8 N·m for straightening ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007mom)), a ratio of 1.30. The four muscles of the worked example give 44 and 30 N·m, a ratio of 1.47. That agreement was arranged: the force of triceps in the table was chosen to give it. The bending total of 44 N·m lies between the means of the women, 31.9 N·m, and of the men, 79.5 N·m, in the second study. The same study found that both torques fall to about half their peak when the elbow is at 30° ([Buchanan 1995, Results](../appendix/sources.md#buchanan1995)), which the fixed capacities of the example cannot show. In the simulator a muscle's capacity changes with the elbow angle, through its moment arm and through the length of its fibres.

**Individual muscle forces.** The activations and tensions that load sharing predicts have no direct check of that kind. A review of the field states that direct measurement of muscle forces is generally not feasible in a clinical setting, and names the lack of studies that successfully validate estimated muscle forces as a main obstacle to using them ([Erdemir et al. 2007, abstract](../appendix/sources.md#erdemir2007)). What can be compared is the pattern of electrical activity, and the order in which muscles stiffen. For the elbow's flexors both comparisons have been made like for like, and the model fails them ("Research update", below). Timing can be compared too. In the pedalling test of computed muscle control, the computed excitations were similar in timing to the electrical activity recorded from the riders' muscles ([Thelen et al. 2003, abstract](../appendix/sources.md#thelen-cmc-2003)). The pattern of least effort is a reasoned choice. It is not a measured fact about any person.

**The movement.** The minimum-jerk target is supported for the path of the hand in free reaching ([Flash and Hogan 1985, abstract](../appendix/sources.md#flash-hogan-1985)). Using it for the elbow angle of an arm lifting a load is a convenience.

## Research update: how living flexors share a held load

*From research lane R35a (`r35a-flexor-sharing.md`), solver round P20 (`p20-solver-band.md`) and lane LS1 (`sharing-ls1.md`), 28 and 29 November 2026. LS1 built the tests R35a planned and ran them like for like. All four fail. Nothing was tuned, and no number in the model changed.*

### What the model does now

The arm's controller shares every load by the rule of this chapter: the least sum of squared activations. With fixed capacities that problem has a single lowest point, so **it gives one answer, and only one**. Each flexor is switched on in proportion to its capacity.

In the arm of tissue, the muscle bodies take their activations from the same rule, worked on the line muscles that stand beside them. So the bodies cannot change the ratios between the flexors. At the end of the 2 kg tissue curl as recorded on 28 November 2026, holding at 110° with the forearm palm up, the activations were 0.416 for the long head of biceps, 0.254 for its short head, 0.672 for brachialis and 0.471 for brachioradialis (tissue round 20, section 9.6). Brachialis was at 1.62 times the long head, and brachioradialis at 1.13 times (**derived**). Lane LS1 read the recording's last frame, at 110.1°, as 1.61 and 1.13, and the line muscles' own controller in the same posture gives 1.56 and 1.12: the bodies carry the line controller's ratios, as R35a expected. Research round R35a had worked from the run of tissue round 19, before the passive round: 0.312, 0.268, 0.670 and 0.460, ratios of 2.15 and 1.47 (R35a, section 0). All of these come from the curl with the forearm's turn held, not from the task the measurements below were made in. Since tissue round 22 (30 November 2026) the curl's controller balances the forearm's turn, as LS1 proposed (below): at the end of the re-recorded curl the activations are 0.373, 0.231, 0.489 and 0.284, brachialis at 1.31 times the long head and brachioradialis at 0.76 times (**derived**), against the line controller's 1.29 and 0.62 in LS1's reading of the same posture. Recorded again on 1 December 2026, with extensor carpi radialis brevis a body and the fibres reckoned at the wanted path's speed (above), the activations at the end are 0.363, 0.224, 0.475 and 0.277: the same ratios, 1.31 and 0.76 (**derived**). Recorded again on 2 December 2026, with the forearm free to turn in the skeleton the tissue moves too (tissue round 23), the activations at the end are 0.385, 0.239, 0.572 and 0.410, ratios 1.49 and 1.07 (**derived**): the bodies pronate 0.44 N·m less than their line stand-ins would, which a support used to carry, and the controller makes it up with the pronating flexors, brachioradialis and pronator teres (0.124). Recorded again on 9 December 2026 (round GPU7), with biceps and the long head of triceps on their measured origins and the solver's later defaults, the activations at the end are 0.402, 0.250, 0.630 and 0.426, ratios 1.57 and 1.06 (**derived**), with pronator teres at 0.126: the same reading. Recorded again on 12 December 2026 (tissue round T26), with each internal tendon carrying the force of the fibres that have ended on it, they are 0.541, 0.335, 0.831 and 0.542, ratios 1.54 and 1.00 (**derived**), with pronator teres at 0.156. All four rose by about a third while the ratios barely moved. The tendons' rule is the cause: the same curl with the old rule repeats GPU7's recording exactly. The new rule's bodies give less moment for their activation as the move slows, and the hold keeps the higher activation (T26, section 8.1). Recorded again on 13 December 2026 (tissue round T27), with every tendon cube on the law measured in human tendon, the default since, they are 0.369, 0.230, 0.592 and 0.416, ratios 1.60 and 1.13 (**derived**), with pronator teres at 0.124: about a third lower again, and a little under GPU7's. Against Naito's 7.2 N·m at 90° with the palm up (fitted 0.41, 0.24, 0.35 and 0.11, below), brachialis and brachioradialis are too active under every rule: most under T26's, least under the measured law, where brachialis lies 1.7 standard deviations (0.14) above Naito's measured 0.36 and brachioradialis 2.4 (0.11) above 0.15. Naito's is a different task, so this compares sizes; it is not a test. Tissue round T27 (13 December 2026) held the bodies still at 90° instead. It used the curl's activations at 0.85 s (then 0.375, 0.259, 0.598 and 0.327 for the long head, the short head, brachialis and brachioradialis), all scaled by one factor until the bodies gave Naito's 7.2 N·m. That factor is 0.647–0.662 over both tendon rules and the tendon law from measured tissue (**measured**), so brachialis needs 0.387–0.396, and the long head 0.243–0.248, the short head 0.168–0.171 and brachioradialis 0.212–0.217 (**derived**: the factor times the activations above). Under the measured law, the default, they are 0.248, 0.171, 0.396 and 0.217 (T27, section 3.2).
- Brachialis, brachioradialis and the short head lie within a standard deviation of Naito's means; the long head lies about one below.
- So, held still at 90°, the bodies give the moment at about the activations people use.
- Round T28 (14 December 2026) held them still at 110° instead, the curl's own posture, with the curl's hold activations. Settled, they give 6.35 N·m, against the curl's 6.64 (**measured**). So the curl's high hold activations are not the moving arm's or its controller's: they are what the bodies need at 110°. For 7.2 N·m there they need brachialis at 0.632, against 0.364 at 90° from the same mix (**derived**). People need about the same at both angles: measured maximal strength falls only to 0.935 between them ([Frey-Law et al. 2012](../appendix/sources.md#freylaw2012), men), and a moving curl's brachialis reads 0.26 ± 0.08 over 84–112° and 0.34 ± 0.12 over 112–140° ([Date et al. 2024](../appendix/sources.md#date2024), 20 men; [Measured activation](measured-activation.md)). The bodies, chiefly brachialis, are too weak at 110° ([The whole arm in three dimensions](../arm/whole-arm-3d.md)).
- Round T29 (14 December 2026) found most of the cause and built a fix behind a switch. Pronator teres, bound rigidly at its origin, was pressing on brachialis. With the fleshy origins held at the surface instead (not yet the default), 7.2 N·m takes brachialis 0.352 at 90° and 0.562 at 110° (**derived**, from the same mix). At 90° that is Naito's 0.36 ± 0.14. At 110° it is still more than people use, because biceps and brachialis still fall too steeply between the two angles ([The whole arm in three dimensions](../arm/whole-arm-3d.md)).
- Round T30 (15 December 2026) made the switch the default, with exact fills and biceps's insertion anchored over its measured footprint, and ran the curl again (the run failed its contact check, so it is kept as an experiment, not committed). Held still, 7.2 N·m takes brachialis 0.344 at 90° and 0.531 at 110° (**derived**, the model's interpolation between activation scales, from the same mix). At the end of T30's run the activations are 0.334, 0.208, 0.516 and 0.342 for the long head, the short head, brachialis and brachioradialis, ratios 1.54 and 1.02 (**derived**), with pronator teres at 0.102. While moving through 94–108° brachialis is at about 0.50. People moving a load there show 0.26 ± 0.08 of their maximal surface EMG ([Date et al. 2024](../appendix/sources.md#date2024)), at another speed and load: a mismatched comparison, not a target the model misses. Measured motor units shift load toward biceps in movement, from 36 % to 48 % of the moment ([Tax et al. 1990](../appendix/sources.md#tax1990), abstract). The curl's bodies do not: biceps's share of the flexor bodies' pull is 0.33 halfway through the move and 0.35 at the end (**derived**, pulls rather than moments). Their activations come from the line muscles' sharing rule, which has no such shift.

So the bodies can change the ratios after all, through the joint the line controller balances but the bodies turn: not by their elbow moments, but by their moments about the forearm.

Tissue round 25 (3 December 2026) found which body falls short: brachioradialis. The curl's last instant was balanced again by hand, and each body's moment was read on its own.
- **The cause.** At the end of the curl the forearm is turned 78° palm up. There the brachioradialis body pronates with 0.42 N·m, and its line stand-in would pronate with 0.86 N·m. That difference, −0.44 N·m, is the whole of the forearm's shortfall (−0.41 N·m in all). Extensor carpi radialis longus (−0.15) and pronator teres (−0.06) add a little. The two heads of biceps take a little away (+0.27): their bodies turn the palm up less than their lines.
- **The test.** In that state, the rule above gives brachialis 1.48 times the long head and brachioradialis 1.06 times. With brachioradialis's own shortfall taken out, it gives 1.30 and 0.75, the held forearm's ratios (**derived**). So the shift away from the measured direction is brachioradialis's.
- **Who is right is not known.** Per newton of pull, the body turns the forearm with 6.7 mm of lever there, and its line with 10.2 mm.
  - No one has measured brachioradialis that far round. Ettema's three arms stop at 30° either side of mid-turn ([Ettema et al. 1998](../appendix/sources.md#ettema1998)).
  - Within that range the body is as near the measured arms as its line. At 30° palm up it is nearer: 2.9 mm, against the line's 5.9 and the six strings' mean of 2.1 mm.
  - A measurement of brachioradialis's lever with the palm fully up would decide it (a data request).

So the rule did not change. The bodies and their stand-ins disagree about one muscle in a posture nobody has measured, and that disagreement moved the ratios.

### Measuring activation: EMG normalised to MVC

A muscle's activity can be heard electrically. Each time its fibres are switched on they give off a small electrical signal, and recording it is **electromyography** (EMG). The raw size of the signal, in microvolts, depends on where the electrode sits, how much fat lies over the muscle and how big the muscle is. So the signal of one muscle cannot be compared with another's directly.

The usual cure is to ask the person to pull as hard as they can, a **maximal voluntary contraction** (MVC), and to record each muscle's signal then. Every later signal is given as a percentage of that one, as **% MVC**. In plain words, 40 % MVC means "this muscle's electrical activity is 40 % of what it was when the person tried their hardest". That number can be set beside a model's activation, though not one for one: the electrical signal and the share of force-making machinery switched on are related, not identical (**judged**, as other modellers do).

Brachialis lies under biceps, so an electrode on the skin over it mostly hears biceps. Recording it needs **fine-wire EMG**: thin wires passed through a needle into the muscle itself.

### What research says

**One study is like for like.** Only one study gives each flexor's EMG as a share of its maximum, with fine wires in brachialis, while people held graded loads ([Naito et al. 1998](../appendix/sources.md#naito1998); full text). It had 9 subjects: 6 men and 3 women, aged 22 to 34. The upper arm lay on a table with the shoulder flexed about 90°. A cord at the wrist applied a straightening torque of up to 7.2 N·m with the elbow at 30, 60 or 90°, the palm up or the palm down. At 90° with the palm up and 7.2 N·m, its fitted lines give these activities (as % of each muscle's maximum, **measured**):

| | Biceps, long head | Biceps, short head | Brachialis | Brachioradialis | Brachialis / long head | Brachioradialis / long head |
|---|---|---|---|---|---|---|
| Palm up | 41.3 | 23.8 | 35.0 | 11.3 | **0.85** | **0.27** |
| Palm down | 4.9 | 3.4 | 42.6 | 17.9 | 8.8 | 3.7 |

The ratios are **derived**. In words: with the palm up, brachialis and the long head of biceps work about equally hard, and brachioradialis is nearly quiet. With the palm down, biceps is almost silent and brachialis and brachioradialis carry the hold. From the spread between subjects, R35a worked out ratio windows at 7.2 N·m with the palm up: 0.30 to 1.20 for brachialis over the long head, and 0.04 to 0.58 for brachioradialis over the long head (**derived**).

**The curl is not Naito's task.** R35a's 2.15 and 1.47, and the recorded curl's 1.62 and 1.13, lie outside both windows. But the curl holds at 110° with the shoulder in the atlas pose, a weight in the hand and the forearm's turn held by the controller, while Naito's subjects held at 90° with the shoulder flexed, a cord at the wrist and the forearm held palm up or palm down by their own muscles. So that comparison was a statement of direction only. Lane LS1 replaced it with the like-for-like tests below.

**A second method disagrees with the first.** Shear-wave elastography measures how fast a shear wave crosses a muscle, which rises with the muscle's force. In 13 men at 90° with the palm up, it found brachialis stiffening first and levelling off by about 14 % MVC, brachioradialis next, and biceps only above about 11 % MVC ([Grinspan et al. 2023](../appendix/sources.md#grinspan2023)). That ordering disagrees with Naito's EMG about brachioradialis and about who starts first. EMG measures the drive to a muscle and elastography a stand-in for its force, so the two are kept as separate tests and never averaged.

**No published rule has been shown to reproduce these shares.**
- Five least-cost rules were tested against elbow EMG, and none was adequate ([Buchanan & Shreeve 1996](../appendix/sources.md#buchanan1996), abstract).
- A cost based on energy, in the Delft model of the shoulder and elbow, explained between 0.09 % (long head of biceps) and 30 % (brachioradialis) of the variation in measured flexor EMG ([van Wijk et al. 2011](../appendix/sources.md#vanwijk2011), a master's thesis).
- Computed muscle control in OpenSim over-estimated biceps by up to 0.23 of full activation with 4 kg held, in one man ([Gastaldi et al. 2021](../appendix/sources.md#gastaldi2021)).
- In 7 people pushing 20 N at the wrist in 16 directions, the squared costs (of activation, stress or force) and the pseudoinverse matched how each muscle's EMG changed with the direction best, a correlation of about 0.75; powers of 1 and 3 did significantly worse ([van Bolhuis & Gielen 1999](../appendix/sources.md#vanbolhuis1999), full text). But brachialis and brachioradialis were one group in that model, so the split among the flexors was not tested.
- In 9 people (5 men and 4 women; 8 analysed) making three-dimensional forces with the elbow at about 90°, least squared activation over single muscles explained almost none of the variation in 17 muscles' EMG, R² 0.02 ± 0.20, where an effort counted over groups of muscles working together explained 0.65 ([Borzelli et al. 2013](../appendix/sources.md#borzelli2013)). People co-contract more than the rule predicts.

This chapter's rule is the field's usual choice, and like the others it is unvalidated for the elbow's flexors. What evidence there is mildly favours the squared family it belongs to (**judged**, LS1).

**No simple power of activation can fix it.** Replace the squares in the effort with any power $p$ greater than 1. The same steps as in "Two muscles, by hand" give $p\,a_i^{p-1} = \lambda\,k_i$, so

$$ \frac{a_i}{a_j} = \left(\frac{k_i}{k_j}\right)^{1/(p-1)} $$

In words: the muscle with the larger capacity is always the more active one, whatever the power. In tissue round 19's curl, brachioradialis had 1.47 times the long head's capacity. Powers of 2, 3, 4 and 10 give a ratio of 1.47, 1.21, 1.14 and 1.04, and the limit of very high powers gives 1. None comes near 0.04 to 0.58 (**derived**). A rule that passes would have to bring in something the capacities leave out. One measured candidate is the forearm's turning: a supinated hand holding a weight must resist a pronating moment, and biceps is a supinator. Lane LS1 tested it (below).

### Tested like for like (lane LS1)

Four tests (`crates/biomech_arm/tests/flexor_sharing.rs`) run the line muscles' own controller, which shares the load by least squared activation, in each study's posture and load. The windows are R35a's, computed from the measured tables; none is widened. Below, **BL** and **BS** are the long and short heads of biceps, **BA** is brachialis and **BR** brachioradialis.

**Naito's posture in the model.** The shoulder is flexed 90° and supported, as the table supported it; the elbow is at 90°; the cord's straightening torque is added at the elbow. Palm up is taken as the atlas's reference turn, 78.2° of supination, and palm down as 70° of pronation, each a few degrees short of the model's range ends (**judged**; the paper gives no angle). The model is its own unscaled man, 1.72 m and 65 kg, because the paper gives no stature or mass (**judged**).

**Held and balanced joints.** A joint is **held** when a support keeps it still, so the muscles need supply no moment about it. It is **balanced** when nothing else holds it, so the muscles must. Until tissue round 22 the curl's controller held the forearm's turn, as if a hand gripped the forearm; it now balances it, while the skeleton the tissue moves still holds it, as it holds the wrist. Naito's subjects kept their forearm palm up or palm down with nothing else holding it, and their hand was free, so in the test the forearm's turn and the wrist are balanced: the muscles must hold them as well as the elbow.

**The activation floor.** The controller never asks any muscle for less than 0.01 activation, OpenSim's default minimum. This is the **activation floor**, a numerical choice, not a measurement.

| Test | Model | Measured window | Verdict |
|---|---|---|---|
| T1, palm up, 4.8 N·m: BA/BL, BS/BL, BR/BL, BR/BA | 1.29, 0.20, 0.42, 0.32 | 0.36–1.80, 0.06–1.19, 0–0.89, 0–0.80 | all inside |
| T1, palm up, 7.2 N·m | **1.34**, 0.18, 0.48, 0.36 | **0.30–1.20**, 0.17–0.95, 0.04–0.58, 0.07–0.76 | **fails** (BA/BL) |
| T1, palm down: BA/BL and BR/BL each above 1, at 4.8 and 7.2 N·m | BA/BL 20 to 31; **BR/BL 1.00** (BR and both heads of biceps at the floor) | BA/BL 14 and 5.4; BR/BL 4.1 and 2.8 | **fails** (BR/BL) |
| T2: each muscle's activation within Naito's mean ± SD, both postures, both loads | palm up, every muscle 0.5 to 1.7 SD low; palm down at 7.2 N·m, BR 2.33 SD low | Naito's Fig. 4 | **fails** (7 of 16) |
| T3: each muscle's force rise, as a share of its rise to 30 % MVC, at 10 and 15 % MVC ([Grinspan et al. 2023](../appendix/sources.md#grinspan2023)) | 0.33 and 0.50 for every muscle | biceps 0.05 (SD 0.08) and 0.15 (0.16); BR 0.43 (0.26) and 0.82 (0.29); BA 0.86 (0.34) and 1.03 (0.34) | **fails** (biceps 3.6 SD high) |

The palm-down bars were read off Naito's figure by LS1 at 7.2 N·m: BL 7.8 ± 6.0, BS 5.1 ± 6.7, BA 42.4 ± 15.5 and BR 22 ± 9 % of maximum. For T3 the model is scaled to Grinspan's 13 men (1.799 m, 84.7 kg), the dynamometer holds the forearm and hand (**judged**; the paper does not say how), and MVC is the model's own greatest bending torque there, 61.1 N·m.

**Reading the results.**

- **T1, palm up.** With the forearm balanced, brachioradialis is inside its window at both loads, and at 4.8 N·m every ratio passes. At 7.2 N·m brachialis works 1.34 times as hard as the long head, where Naito's people had 0.85, and it fails. At 30° and 60° of elbow bend the model's BA/BL is 1.14 and 1.16, against Naito's 0.89 at both: too high at every angle. The verdict also depends on the judged "palm up": 15° nearer neutral, BR/BL rises to 0.68, outside its window.
- **T1, palm down.** The controller silences both heads of biceps, as measured (7.8 and 5.1 % of maximum), but silences brachioradialis too, where Naito's people used it at 22 %.
- **T2.** The model holds 7.2 N·m at 15.6 % of its own greatest bending in this posture (46.1 N·m), yet the people's EMG was 35 to 48 % of maximum for the long head and brachialis. EMG as a share of maximum is evidently not activation one for one at low force (**judged**), so T2's amplitudes are weaker evidence than T1's ratios. The test stays as designed, and fails.
- **T3.** With fixed capacities and least squared activation, every force rises in proportion to the moment, so every muscle reads 10/30 and 15/30, as R35a predicted. Living brachialis stiffens first and biceps last.

### What sets the split

**Holding the forearm is the largest single cause** of the curl's high share for brachioradialis. With the palm up, brachioradialis turns the forearm towards palm down (a lever of +10.6 mm about the forearm's axis) and the long head of biceps turns it towards palm up (−3.8 mm). When the forearm is balanced, whatever turn one gives must be undone by another muscle, so the two become each other's partners and the controller uses brachioradialis less:

| BR/BL (BA/BL in brackets), 7.2 N·m or the curl's 2 kg | Forearm held (the curl's rule) | Forearm balanced |
|---|---|---|
| Naito's posture, palm up | 1.02 (1.64) | 0.48 (1.34) |
| The curl's end posture, 110° with 2 kg in the hand | 1.12 (1.56) | 0.62 (1.29) |

Nothing holds the forearm in Naito's task or in a curl with a weight in the hand, so balancing it is anatomy and needs no fitting. Supination effort is known to raise brachialis's and brachioradialis's recruitment thresholds and lower those of biceps ([Gielen & van Zuylen 1986](../appendix/sources.md#gielen1986); [Buchanan et al. 1989](../appendix/sources.md#buchanan1989); [Jamison & Caldwell 1993](../appendix/sources.md#jamison1993); abstracts): qualitative support for the mechanism.

**Palm down, the same rule goes too far.** Both biceps heads and brachioradialis turn a pronated forearm towards palm up (brachioradialis −10.0 mm, the long head −10.7 mm). Pronator teres both bends the elbow and turns the palm down, so it is the cheap answer: it takes 0.235 activation and the three others fall to the floor. The floor itself adds a little: at 0.01 the relaxed supinators turn the forearm with −0.15 N·m, which the pronators must meet. Cancelling that moment raises brachioradialis only to 0.034 activation. The main cause is the cost: any supination brachioradialis adds must be paid for by a pronator, and pronator quadratus has no lever about the forearm at 70° of pronation.

**Brachialis's capacity is the largest.** In Naito's posture, palm up:

| Muscle | Capacity at the elbow (share of the four) | Length, times optimal | Force its fibres can make there, share of full | How its operating length was set |
|---|---|---|---|---|
| BL | 12.9 N·m (26 %) | 0.735 | 0.755 | measured in living arms ([Adkins et al. 2021](../appendix/sources.md#adkins2021pnas)) |
| BS | 1.6 N·m (3 %) | 0.556 | 0.141 | the long head's value, transferred (**judged**) |
| BA | 21.9 N·m (44 %) | 0.923 | 0.944 | **calibrated** to Frey-Law's strength test ([Stage 3](whole-arm-1d.md)) |
| BR | 13.1 N·m (26 %) | 1.083 | 0.971 | measured ([Murray et al. 2005](../appendix/sources.md#murray2005isb)) |

Least squared activation switches each muscle on in proportion to its capacity, so brachialis leads and the short head, at little more than half its optimal length with the shoulder flexed, is nearly powerless. Brachialis's capacity is built from its measured volume, fibre length and lever; only its operating length is calibrated. The levers agree with measurement: at their peaks, with the forearm neutral, the model's long head has 46.1 mm, brachialis 28.2 mm and brachioradialis 76.9 mm, against 47 ± 4, 26 ± 3 and 77 ± 7 mm in 10 limbs ([Murray et al. 2002](../appendix/sources.md#murray2002)). About the forearm's axis they lie within a few millimetres of three embalmed arms measured to 30° either side of neutral ([Ettema et al. 1998](../appendix/sources.md#ettema1998)); the levers at Naito's 78° and 70° are extrapolations of the atlas's paths.

**Other costs, on the same capacities** (forearm balanced, 7.2 N·m; ✓ inside the window, ✗ outside). A muscle's **stress** here is its force divided by its physiological cross-section.

| Cost | Palm up: BA/BL | BS/BL | BR/BL | Palm down: BR/BL |
|---|---|---|---|---|
| Sum of squared activations (the controller's) | 1.34 ✗ | 0.18 ✓ | 0.48 ✓ | 1.00 ✗ |
| Sum of cubed activations | 1.13 ✓ | 0.38 ✓ | 0.62 ✗ | 1.00 ✗ |
| Sum of activations to the fourth | 1.08 ✓ | 0.52 ✓ | 0.68 ✗ | did not converge |
| Sum of squared stresses | 0.99 ✓ | 3.37 ✗ | 0.49 ✓ | 1.00 ✗ |
| Sum of cubed stresses ([Crowninshield & Brand 1981](../appendix/sources.md#crowninshield1981)) | 0.88 ✓ | 4.11 ✗ | 0.58 (on the edge) | 1.00 ✗ |
| Sum of squared forces | 0.19 ✓ | 6.99 ✗ (BS activation 1.26) | 0.96 ✗ | 23 ✓ |

No cost passes every window. Higher powers pull every ratio towards 1, which mends brachialis and breaks brachioradialis. The stress costs make the short head almost free to recruit, because its fibres can make only 0.14 of their force, so its activation balloons. Palm down, every cost but the sum of squared forces silences brachioradialis. LS1 **judged** that no exponent or weight can give the measured split while brachialis has the largest capacity and the short head the smallest: measured, the short head works at 0.58 of the long head and brachialis at 0.85. The cubed-stress cost is supported for walking and cycling, not for the elbow; no elbow validation of it was found ([Prilutsky & Zatsiorsky 2002](../appendix/sources.md#prilutsky2002)).

**So least squared activation is kept.** No cost tried is better on these capacities, and the evidence does not support a change. The cost is to be judged again only against these tests, and only after the two inputs below.

### What is next

1. **Balance the forearm in the curl's controller.** This was the one change the measured evidence supports, and it is made: the curl's controller balances the forearm's turn since 30 November 2026 (tissue round 22), and the tissue arm's skeleton turns it too since 1 December 2026 (tissue round 23), so nothing holds it but the muscles. The four tests above do not change with it: they run the line model's own controller in Naito's and Grinspan's tasks, where the forearm was balanced already, and they still fail.
2. **The short head's operating length with the shoulder flexed.** It rests on the long head's measured value; a measured length for the short head is a data request.
3. **Brachialis's operating length** is still calibrated. Whether to keep it is an open question for the owner.
4. **The activation floor's moments.** Whether the controller should count the floor's small turning moments in what it balances is a question for the owner.
5. Still not built from R35a's plan: a test that repeated curls give the same body forces (no within-person force spread has been measured, so its margin is a judgement to be set with the owner), a side press compared with Siebert's sling (an analogue), and the measured sliding law of [Interface laws](../interfaces/interface-laws.md) on the plane between biceps and brachialis, as a staged variant.

### What the three-dimensional bodies add

The activations are unique, but the forces the bodies deliver for them are not. In solver round P20, repeated 2 kg curls differed only by a change of one part in 100,000 or one part in 1,000,000 in one setting of the solver. The activations between runs differed by at most 0.054. Yet the long head of biceps ended the hold pulling anywhere from **22 to 40 N**, and brachialis took up the difference (166 to 186 N). The joint moment was the same to within ±0.07 N·m. A ten times smaller change moved the split as far as the larger one did.

In living arms the split differs between people, but within one person it repeats from trial to trial: elastography traces repeat with an intraclass correlation of 0.89 to 0.97, on a scale where 1 would mean identical every time ([Grinspan et al. 2023](../appendix/sources.md#grinspan2023)). Each run of the model is the same person, so R35a judged the spread to be numerical, not physical. The biceps lies on brachialis with contact that has no friction, under a sheet of fascia that also slides freely. Nothing but the bodies' own bindings resists one sliding along the other. So there is a direction in which the balance hardly changes, and tiny differences early in the move pick different end points.

The same contact makes the bodies lose pull in a way muscle does not. In tissue round 18, pressed onto brachialis with 90.5 N, the long head of biceps lost **72 %** of its pull, from 108.5 to 30.8 N, and its lever shrank from 32.9 to 20.4 mm. Muscle pressed from the side loses far less. In 15 young men, a 108 N sling across the calf cut the calf muscles' force by 4.8 ± 7.0 % ([Siebert et al. 2018](../appendix/sources.md#siebert2018)), and in rat muscle such loads cost up to about 13 to 14 % ([Siebert et al. 2014](../appendix/sources.md#siebert2014); [Siebert et al. 2016](../appendix/sources.md#siebert2016); abstracts), so at most about 15 %. R35a judged that the loss in the model comes from the contact pushing the bodies' bindings and levers, not from the fibres.

## What this model leaves out

- **Other rules for sharing.** Least squared activation is one criterion among several. Thelen and co-authors point to [Crowninshield and Brand 1981](../appendix/sources.md#crowninshield1981) for the idea of settling redundancy with such a criterion, and for evidence from walking in favour of the sum of squared muscle stresses, a stress being a force divided by the muscle's cross-section ([Thelen et al. 2003, sections 2.2 and 4](../appendix/sources.md#thelen-cmc-2003)). The 1981 paper itself was not read for this book, and no test of that cost at the elbow was found (lane LS1); tried on the model's flexors it fails as the others do ("What sets the split", above).
- **How people hold the forearm's turn in a curl.** Since 1 December 2026 nothing holds it in the tissue arm but the muscles, and the controller keeps it at one angle by feedback. Whether people keep it still or let it turn as the flexors load has not been measured for this task (a data request), so the turn the model allows has nothing to be compared with.
- **Reasons to co-contract.** Least effort never switches on an antagonist. People do, for example to steady a joint. The laboratory lets you add co-contraction by hand; nothing in the model chooses it.
- **Planning further ahead.** The controller looks one activation horizon, 0.02 s, ahead and no further. A muscle that will be needed later in the move is not warmed up in advance.
- **A tendon that changes length within the instant.** Step 3 holds each tendon at its present length. While a tendon is lengthening or shortening that is an approximation, and the correction in step 1 absorbs the difference.
- **Limits of the joint.** Nothing stops this elbow at the ends of its range. The [next chapter](ligaments.md) adds the tissue that does.

## Summary

- A joint crossed by several muscles is redundant: one torque equation, many activations.
- Co-contraction leaves the net torque unchanged and raises every tension, which presses the joint together and makes it harder to disturb.
- Static optimisation picks the pattern with the least sum of squared activations. Agonists are switched on in proportion to their capacity, $a_i = \tau k_i / \sum k^2$, antagonists stay off, and a muscle that reaches 1 hands the remainder to the others.
- A request beyond the muscles' strength leaves a shortfall.
- Tested like for like against living flexors' EMG and elastography (lane LS1), the rule fails all four tests: brachialis takes too large a share palm up, brachioradialis falls silent palm down, and every force rises in step. Holding the forearm's turn is the largest single cause of the curl's high share for brachioradialis. No other cost tried passes on the same capacities, so least squared activation is kept.
- A task becomes excitations in four steps: wanted acceleration with error correction, inverse dynamics, load sharing, and excitations that steer each activation to its share. Asking for the activations wanted one activation horizon ahead removes the lag the steering would otherwise leave.

**Next:** muscles are not the only tissue that crosses a joint. [Ligaments](ligaments.md) tie bone to bone and pull only when stretched.
