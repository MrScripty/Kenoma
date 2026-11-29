# When tissue's own inertia matters

**The question.** So far the muscle has had no mass of its own: at the end of every step it sits in balance, wherever the bones have put it. When does that stop being good enough, and how can a step that gives the tissue its mass still be one search for balance?

Shake a relaxed forearm and the flesh keeps moving after the bone has stopped. That wobble is the tissue's own inertia. In a slow lift it is too small to see, and the massless tissue of [Tissue and skeleton together](coupling.md) is right. In a fast movement that stops hard the bellies swing past their resting shape by centimetres, and a simulator that leaves their mass out gets their shape wrong, however well it follows the joint.

By the end you will be able to estimate the frequency at which a soft layer wobbles, judge from it whether a movement needs the tissue's inertia, write one step with inertia as a minimisation, and say what each of the simulator's integrators does to a wobble.

## How fast does soft tissue wobble?

A **natural frequency** is a frequency at which a body, disturbed and let go, vibrates by itself. For the wobble of a soft layer the lowest one matters most.

Think of a slab of relaxed muscle fixed to a bone along its base and free on its outer face, sheared sideways. A sideways disturbance travels through it as a shear wave, at the speed

$$ c_s = \sqrt{\frac{\mu}{\rho}} $$

In words: the wave speed is the square root of the shear modulus $\mu$, in Pa, divided by the density $\rho$, in kg/m³. A stiffer material carries it faster, a heavier one slower. In the slowest way the slab can vibrate, the fixed base does not move and the free face moves most, so the slab is a quarter of a wavelength thick. With $h$ the thickness in metres, the wavelength is $4h$ and the frequency is

$$ f \approx \frac{c_s}{4h} = \frac{1}{4h}\sqrt{\frac{\mu}{\rho}} $$

For relaxed muscle, $\mu = 5.23$ kPa ([Eby et al. 2015](../appendix/sources.md#eby2015)) and $\rho = 1060$ kg/m³, so $c_s = \sqrt{5230/1060} = 2.22$ m/s. A layer 40 mm thick then has $f \approx 2.22 / (4 \times 0.04) = 13.9$ Hz. Measured on one man's forearm after palm-heel strikes, the soft tissue vibrated at $13.4 \pm 2.2$ Hz ([Pain and Challis 2002](../appendix/sources.md#pain2002)). Measured after drop landings, the shank's soft tissue moved at 14, 28 and 50 Hz and the thigh's at 14 and 18 Hz ([Pain and Challis 2006](../appendix/sources.md#pain2006)).

## When can the wobble be ignored?

A body with a natural frequency $f_n$, pushed by a force that changes at a lower frequency $f$, is moved further than the same force held still would move it. Take one mass $m$ on a spring of stiffness $k$, so that $\omega_n^2 = k/m$ with $\omega_n = 2\pi f_n$, pushed by $F\cos\omega t$:

$$ m\,\ddot x + k\,x = F\cos\omega t $$

Try $x = X\cos\omega t$. Then $\ddot x = -\omega^2 X\cos\omega t$, and the equation becomes $(k - m\omega^2) X = F$, so

$$ X = \frac{F}{k - m\omega^2} = \frac{F/k}{1 - (\omega/\omega_n)^2} = \frac{F}{k} \cdot \frac{1}{1 - (f/f_n)^2} $$

In words: the movement is the one the force would cause held still, $F/k$, times the **dynamic amplification** $1/(1 - (f/f_n)^2)$. A tissue that is always in balance has an amplification of exactly 1.

The slow curl of the arm part, 90° in a second, changes at about 2 Hz or less. Against 13.4 Hz the amplification is $1/(1 - (2/13.4)^2) = 1.02$: the tissue's shape is 2 % further from rest than balance says. A curl in 0.3 s has most of its motion near 3 Hz, where the amplification is $1/(1 - (3/13.4)^2) = 1.05$; but its hard stop is a sudden change, which contains every frequency and sets the wobble going directly. That is where the tissue's mass is needed.

The simulator's arm, run both ways, agrees. In the slow 2 kg curl, the tissue with mass and the tissue without it differ by at most 0.10° in the elbow angle and 0.22 N·m in its torque, and the tissue's kinetic energy never exceeds 4.9 mJ. In a fast curl of 1 kg through 90° in 0.3 s, the elbow's motion still barely changes, because the forearm's tissue is a small part of what the elbow swings; but at the stop the bellies swing up to 28 mm past the shape a massless tissue would have, and are still up to 25 mm away from it after the stop.

## A step with mass

The massless step of [Fibres that feel their own speed](../tissue/fibre-speed.md) finds the shape $x$, the list of every node's position, at which the stored energy $E(x)$ less the work of the loads $f$ is least. With mass, Newton's second law adds the nodes' accelerations. Take backward Euler, which uses the speeds and accelerations at the end of the step ([Stiff equations and implicit steps](stiff-steps.md)). With step $h$, positions $x_0$ and velocities $v_0$ at its start, and $M$ the tissue's [mass matrix](../skeleton/chain-dynamics.md), here the table that turns the nodes' accelerations into the forces needed to cause them:

$$ x_1 = x_0 + h\,v_1, \qquad M\,\frac{v_1 - v_0}{h} = f - \nabla E(x_1) $$

The first equation gives $v_1 = (x_1 - x_0)/h$. Put it into the second:

$$ \frac{1}{h^2}\, M\,(x_1 - x_0 - h\,v_0) + \nabla E(x_1) = f $$

Write $\hat x = x_0 + h\,v_0$, where the nodes would coast to with no force, and $c = 1/h^2$. Then this is the condition for the least value of

$$ \Pi(x) = \tfrac12\, c\,(x - \hat x)^\mathsf{T} M\,(x - \hat x) + E(x) - f \cdot x $$

In words: one step with mass is a search for the least value of an **incremental potential**: the stored energy, less the loads' work, plus a bowl centred on where the tissue would coast, as steep as the mass divided by the step squared ([Gast et al. 2015](../appendix/sources.md#gast2015-optimization-integrator)). That the least value of such a potential obeys Newton's law is among the [proved properties](../appendix/proofs.md), for one coordinate on a spring.

Two things follow. The same Newton search for balance as before does each step, with one more term. And that term adds $c\,M$ to the stiffness, a stiffness that grows as the step shrinks. It makes every matrix the search solves more firmly bowl-shaped: in the slow curl the search needed 27 % fewer iterations with the mass than without it (9.5 a solve against 13.0).

The other integrators have the same form with their own $c$ and $\hat x$. The [trapezoidal rule](stiff-steps.md) averages the accelerations at the two ends of the step, and has $c = 4/h^2$; the Newmark family of rules, to which it belongs, goes back to [Newmark 1959](../appendix/sources.md#newmark-1959).

## What each integrator does to a wobble

On one mass on a spring of angular frequency $\omega$, backward Euler divides the energy by exactly $1 + (\omega h)^2$ in every step, and the trapezoidal rule keeps it exactly; both are [proved](../appendix/proofs.md). The amplitude goes as the square root of the energy, so backward Euler keeps

$$ \frac{1}{\sqrt{1 + (\omega h)^2}} $$

of the amplitude in each step. This is a loss made by the rule. The material has nothing to do with it.

The trapezoidal rule keeps a resolved wobble, which is right, but it also keeps every vibration the step cannot follow: the stiff compressions of the nearly incompressible tissue, which ring at hundreds of hertz in a 40 mm block and thousands at the scale of one brick, and the kicks that contact gives. Those vibrations are artefacts of the penalty that keeps the volume and of the mesh, not physics, and a rule that keeps them lets them ring for ever.

The **Bossak rule**, a member of the Newmark family that weights the inertia between the two ends of the step ([Wood, Bossak and Zienkiewicz 1980](../appendix/sources.md#wood-bossak-zienkiewicz-1980); [Chung and Hulbert 1993](../appendix/sources.md#chung-hulbert-1993) give the family it belongs to), is built to tell the two apart. Its one setting is the **spectral radius at infinity**, $\rho_\infty$: the fraction of its amplitude that a vibration far too fast for the step keeps in each step. With $\rho_\infty = 1$ it is the trapezoidal rule; with smaller values it removes what it cannot follow and keeps nearly all of what it can. Its constants follow from $\rho_\infty$:

$$ \alpha_m = \frac{\rho_\infty - 1}{\rho_\infty + 1}, \qquad \gamma = \tfrac12 - \alpha_m, \qquad \beta = \tfrac14 (1 - \alpha_m)^2 $$

A fast vibration's energy goes as the square of its amplitude, so after $n$ steps $\rho_\infty^{2n}$ of it is left. To leave 1 % takes $n = \ln 0.01 / (2\ln\rho_\infty)$ steps: 3.3 at $\rho_\infty = 0.5$, 10.3 at 0.8, 22 at 0.9. At 5 ms steps, 0.8 forgets a kick in about 50 ms.

One more detail decides the first step. The Newmark rules carry the acceleration from step to step, and the simulator starts them at rest with zero acceleration. A block let go from a bent shape is out of balance at that moment, so its true acceleration is not zero, and the first step comes out half a step late. The cure is to start from the acceleration the forces give, $M a_0 = f - \nabla E(x_0)$, a cheap solve with a lumped mass matrix. The simulator's arm starts that way; the laboratory below starts from zero, to show the late first step.

## A worked example

A 40 mm cube of relaxed muscle, in 4 × 4 × 4 bricks, is bound by its base to a carriage that stays still. A sideways weight of 1 g bends it; it is let go and rings in its lowest mode. With the trapezoidal rule at 5 ms steps, which keeps the wobble, it rings at 10.35 Hz. That is lower than the 13.9 Hz of the quarter wave above, because a cube bends as well as shears.

Under backward Euler at $h = 5$ ms, take $\omega = 2\pi \times 10.35 = 65.0$ rad/s:

- $\omega h = 0.325$, and one step keeps $1/\sqrt{1 + 0.325^2} = 0.951$ of the amplitude;
- backward Euler stretches the period to 99.4 ms, which is $99.4/5 = 19.9$ steps;
- so one period keeps $0.951^{19.9} = 0.37$ of the amplitude.

The wobble falls to about a third in every swing, with no damping in the material at all.

## Try it: a block of muscle that wobbles

The lab is the cube of the worked example. The top's movement is drawn on a ruler magnified ten times. Each press of **Step** takes one time step; **Play** runs 0.4 s.

<kenoma-lab name="tissue-wobble"></kenoma-lab>

1. **Check the worked example.** With backward Euler at 5 ms, press **Play**. The period reads 99.4 ms and the amplitude kept per period 0.36, against 0.37 by hand.
2. **The rule that keeps energy.** Choose the trapezoidal rule. The block keeps its wobble: 1.00 of the amplitude a period, at 10.35 Hz. About 3 % of the energy is gone by the end: the rule is exact only for a linear spring, and its first step starts late, as described above.
3. **Predict, then check.** Back to backward Euler. What will 2.5 ms give, and what 10 ms? By the formula, a shorter step loses less: 0.60 at 2.5 ms and 0.15 at 10 ms. The wobble's decay is set by the step, not by the tissue.
4. **Forget only the fast.** Choose Bossak with $\rho_\infty = 0.8$ at 5 ms. The wobble keeps 0.90 of its energy over the run; with $\rho_\infty = 0.5$, 0.79. At 10 ms, 0.68 and 0.38: the resolved wobble is damped more when there are fewer steps in a period.
5. **No inertia.** Choose "no inertia". The massless block is in balance at once: it is back in its unbent shape after the first step, and nothing rings.
6. **Against the forearm.** Compare the frequency with the 13.4 Hz measured on the forearm, marked on the plot's axis.

## The simulator's arm

The arm built of tissue bodies is solved with all of this by default. Its tissue has weight and inertia, stepped by the Bossak rule with $\rho_\infty = 0.5$, which leaves 1 % of a kick's energy after three or four steps and keeps the resolved wobble, and each run starts from the consistent acceleration. Its muscle tissue loses energy the way the next chapter describes, its tendons too, and each step's search is the shifted search of [Steps near a saddle](saddles.md), stopped by the energy it would still gain.

With those settings the arm curls 2 kg, held in its closed fingers, from 20° to 110° in a second and holds it. The elbow peaks at 110.1° and ends 0.09° from 110°, turning at 0.017 rad/s; it is never more than 1.26° from the wanted path in the lead-in and 1.13° once the move has begun. The bodies give the elbow about a quarter of the moment their line stand-ins would give in the same state, and the controller's correction makes up the rest. The other muscles of the forearm and hand, 22 of them, have no bodies yet: they pull beside the bodies as the line muscles of [Stage 3](../muscle/whole-arm-1d.md) and touch nothing ([Line muscles beside the bodies](line-and-tissue.md)). At the end the tissue gives the elbow a moment of 5.65 N·m and those line muscles 1.31 N·m more. The searches took 17,789 Newton steps, 27.5 each time the tissue was solved, and the whole run hours on a desktop computer shared with other work. No muscle ends up more than 0.45 mm inside a bone, and no two of the muscles, every pair of which is kept apart, more than 0.40 mm inside each other. The fibres did 12.74 J of work; the tissue did 9.98 J on the skeleton and the line muscles 1.13 J. The amplification above says that the slow curl's inertia alone moves the elbow by about a tenth of a degree.

**Not yet re-measured (28 November 2026).** The curl's numbers in this section were measured before pronator teres was given its pooled fibre length of 6.0 cm ([Stage 3](../muscle/whole-arm-1d.md)). That change made the muscle's body and its line stand-in about a fifth weaker, so these numbers await a new run of the curl on the present model. They are kept here as they were measured.

## Check against measurement

The forearm's soft tissue vibrated at 13.4 ± 2.2 Hz after impacts, and moved 1.7 ± 0.3 cm ([Pain and Challis 2002](../appendix/sources.md#pain2002)). The 40 mm cube rings at 10.3–10.4 Hz, 7 % below the lower edge of that spread; a 32 mm cube rings at 12.8–13.0 Hz, within it. That is the right size of frequency, not a test of the arm's bellies, whose sizes, attachments and neighbours differ. In the simulated fast curl the bellies swing by centimetres at the stop, the size of the forearm's measured movement, but under a different loading. The measured wobble also dies within about two oscillations, which the next chapter takes up.

## What this model leaves out

- **The tissue's own damping.** The cube here has none: whatever decay it shows is the integrator's. [Tissue that loses energy](damping.md) adds it.
- **An account of where the energy goes.** [Keeping the books on energy](energy-ledger.md) builds it.
- **Starting from the true acceleration, in the laboratory.** The laboratory's Newmark rules start from zero acceleration, which puts the first step half a step late when the tissue starts out of balance; the simulator's arm starts from the true one.
- **Solving tissue and skeleton as one.** The tissue's inertial pull on the bones is computed at the pose the skeleton predicts, as in [Tissue and skeleton together](coupling.md). This is stable while the tissue carried is a small part of what the joint swings, 0.2–0.4 % at the elbow.
- **Contact in time.** How a contact that changes during a step meets a rule that keeps energy is in [Keeping the books on energy](energy-ledger.md).

## Summary

- A soft layer of thickness $h$ wobbles near $\sqrt{\mu/\rho}/(4h)$: about 14 Hz for 40 mm of relaxed muscle, against 13.4 Hz measured on the forearm.
- A movement at frequency $f$ moves the tissue $1/(1 - (f/f_n)^2)$ times as far as balance says: 1.02 for the slow curl, so a massless tissue is right there; a fast stop is not.
- A step with mass is still one minimisation: the incremental potential adds a bowl $\tfrac12 c\,(x - \hat x)^\mathsf{T} M (x - \hat x)$ that makes each search easier.
- Backward Euler keeps $1/\sqrt{1 + (\omega h)^2}$ of a wobble's amplitude a step, whatever the tissue; the trapezoidal rule keeps all of it, and also every artefact it cannot resolve; Bossak removes what it cannot resolve at a rate set by $\rho_\infty$.

**Next:** real tissue loses its wobble within two swings; [tissue that loses energy](damping.md) says why, and how the simulator does the same.
