# Tissue that loses energy

**The question.** A real wobble of the forearm's flesh dies within about two swings. Where does its energy go, how much is lost in each swing, and how can the simulator make its tissue lose that energy the way tissue does, and not the way a stepping rule does?

In [When tissue's own inertia matters](inertia.md) the wobble of a block of muscle died under backward Euler and rang for ever under the trapezoidal rule, and neither had anything to do with the tissue. A simulator that is to show a belly settling after a fast stop needs the tissue's own loss, measured, in its equations, and an integrator that adds as little as possible to it.

By the end you will be able to turn a measured decay into a damping ratio and back, say which physical mechanisms lose energy at the wobble's frequencies, write the simplest viscous law and its damping ratio, say how the simulator's arm makes its loss the same at every frequency, and tell physical damping from numerical damping in a run.

## Three names for one quantity

Strike a bell and listen: each ring is a little quieter than the last, by the same fraction. A vibration whose amplitude falls by a fixed fraction each period is damped, in the sense of [Energy and work](../rigid/energy.md): something takes its energy away. Three numbers describe how fast, and each can be turned into the others.

- The **amplitude kept per period**: the ratio of one peak to the peak a period later.
- The **logarithmic decrement** $\delta$: the natural logarithm of one peak divided by the next, $\delta = \ln(a_n / a_{n+1})$. The amplitude kept per period is $e^{-\delta}$.
- The **damping ratio** $\zeta$: the damping of one mode as a fraction of the least damping that would stop it vibrating at all. A swing with $\zeta$ between 0 and 1 has $\delta = 2\pi\zeta/\sqrt{1 - \zeta^2}$, and so $\zeta = \delta/\sqrt{4\pi^2 + \delta^2}$.

That the last two formulas undo each other exactly is among the [proved properties](../appendix/proofs.md). A material tested by shaking it at a steady frequency gives a fourth number, the **loss tangent** $\tan\delta_m$: the ratio of the part of its stress that follows the rate of deformation to the part that follows the deformation itself. For light damping a mode of such a material has $\zeta \approx \tfrac12\tan\delta_m$.

## How much tissue loses

No one has measured the damping of the whole soft tissue of the arm. The measurements there are:

- **The forearm after impacts.** The motion died in "two small oscillations after rebound", which was not quantified further ([Pain and Challis 2002](../appendix/sources.md#pain2002)).
- **The relaxed biceps, tapped.** A hand-held probe pressed on the belly of the biceps of 21 young men and gave it short impulses. The belly vibrated at 14.8 ± 0.9 Hz with a logarithmic decrement of 1.06 ± 0.12 ([Mooney, Warner and Stokes 2013](../appendix/sources.md#mooney2013)). By the formula above that is $\zeta = 1.06/\sqrt{4\pi^2 + 1.06^2} = 0.17$, and $e^{-1.06} = 0.35$ of the amplitude kept per period. The probe's own mass moves with the tissue, so this is tissue and probe together.
- **The thigh, shaken inside a scanner.** Magnetic resonance elastography of the quadriceps of four men at 25–62.5 Hz fitted a law whose loss tangent is the same at every frequency, 0.40–0.49 ([Klatt et al. 2009](../appendix/sources.md#klatt2009ismrm)), so $\zeta \approx 0.20$–$0.25$.
- **Fat.** Subcutaneous fat has a loss tangent of about 0.34–0.38 from its measured phase angle and relaxation ([Geerligs 2010](../appendix/sources.md#geerligs2010)).
- **The legs.** Soft-tissue compartments of the leg, shaken by a platform, rang near 10–16 Hz and were "strongly damped with typically no more than a couple of cycles", more so when the muscles were active ([Wakeling, Nigg and Rozitis 2002](../appendix/sources.md#wakeling2002)).

Taken together, relaxed arm tissue at 10–15 Hz has a damping ratio of about 0.15–0.25, which keeps 0.20–0.38 of the amplitude per period: two or three visible swings, as the forearm showed. This is a judgement across different measures and different people. The simulator takes the lower end, $\zeta = 0.16$ at 13.4 Hz, the arm's own tapped biceps less a share of its decay that goes out as waves into the tissue round the probe rather than into heat; the thigh's elastography would put it higher. It will change as better measurements are read.

## Where the energy goes

A mechanism dissipates a vibration of angular frequency $\omega$ most when its own time scale $\tau$ is near $1/\omega$: much slower and it does not move during a swing, much faster and it follows without lag. At 13.4 Hz, $1/\omega = 1/(2\pi \times 13.4) = 11.9$ ms. So the question for each mechanism is what it does at times near 12 ms.

- **The muscle's fibres and its connective matrix.** Resting fibre bundles of the rat relax with a time of 11–44 ms at 10 °C, inside the band, and from something other than the cross-bridges ([Mutungi and Ranatunga 1996](../appendix/sources.md#mutungi-ranatunga-1996)). The elastography loss above belongs to fibres and matrix together. Together they are the main loss of a belly's sideways wobble, which shears it.
- **Fat** loses about as much, by the loss tangent above.
- **Tendon** loses little: about 7 % of the energy put in each cycle, at 0.22–11 Hz ([Ker 1981](../appendix/sources.md#ker1981)), a loss tangent near 0.045.
- **Fluid flowing through the tissue** is far too slow over a belly's centimetres: muscle's measured permeability ([Nudel, Hadas and deBotton 2019](../appendix/sources.md#nudel2019)) puts the time for fluid to drain over a centimetre at about a minute or more, with a modulus assumed for the drained tissue. At wobble frequencies the fluid has no time to move, which is why the tissue behaves as nearly incompressible.
- **Slow relaxation**, measured over seconds to minutes, is the wrong band: a law fitted with time constants of 0.6–300 s ([Van Loocke, Lyons and Simms 2008](../appendix/sources.md#vanloocke2008)) is frozen during a 75 ms swing and damps nothing.

## The viscous law

The simulator gives the shape-changing part of the tissue a **viscous stress** in proportion to how fast it changes shape:

$$ \sigma_v = 2\,\eta\,\operatorname{dev}(d) $$

In words: the stress $\sigma_v$, in Pa, is twice the **viscosity** $\eta$, in Pa·s, times the shape-changing part (the deviatoric part, $\operatorname{dev}$) of the rate of deformation $d$, in 1/s. The elastic stress and this one act side by side, a spring and a dashpot in parallel: the **Kelvin–Voigt law**.

Its damping ratio follows from one shear mode. In shear the elastic stress is $\mu\gamma$ and the viscous one $\eta\dot\gamma$, for shear $\gamma$, so the mode behaves like a mass on a spring $k$ with a damper $c = (\eta/\mu)\,k$. That oscillator's damping ratio is $\zeta = c/(2 m \omega) = c\,\omega/(2k)$, with $\omega^2 = k/m$. So

$$ \zeta = \frac{\eta\,\omega}{2\mu} $$

In words: the damping ratio grows with the viscosity and with the frequency, and falls with the stiffness. Asking for $\zeta = 0.16$ at 13.4 Hz with $\mu = 5.23$ kPa gives $\eta = \zeta\mu/(\pi f) = 0.16 \times 5230/(\pi \times 13.4) = 20$ Pa·s, the simulator's value for muscle when it uses this law.

Three choices make the law fit the rest of the simulator.

- **The rate is taken from Green strain.** The **Green strain** of a piece of tissue is $\tfrac12(F^\mathsf{T}F - I)$, built from its [deformation gradient](../tissue/deformation.md) $F$; it is zero in the reference shape and measures stretch in every direction at once. It does not change when the piece is turned without changing shape, because $(QF)^\mathsf{T}(QF) = F^\mathsf{T}F$ for a rotation $Q$, a [proved property](../appendix/proofs.md). So a rigid motion of any size, the forearm's tissue carried round the elbow, is never damped. The common alternative, **Rayleigh damping**, a damper in proportion to the mass and the stiffness, fails this: its mass part brakes a rigid motion, as if the arm moved through syrup, and its misuse is a known source of spurious forces ([Hall 2006](../appendix/sources.md#hall2006-rayleigh)).
- **Only the shape change is damped.** The volume of the model's tissue is held nearly constant by a stiff penalty, which is a numerical device. Its fast vibrations are left to the integrator.
- **Each step is still one minimisation.** Over a step the rate is the change of strain over the step, and the law becomes a **dissipation potential**: a term, quadratic in the step's change of strain, added to the step's incremental potential like the inertia term. Its metric is frozen at the step's start, as [Brown et al. 2018](../appendix/sources.md#brown2018-dissipative) freeze theirs. The quantity it charges, $\operatorname{tr}(M^2) - (\operatorname{tr}M)^2/3$ for a symmetric matrix $M$, is never negative, so the term can only remove energy; this too is [proved](../appendix/proofs.md).

The law has a price. Its loss grows with frequency, while tissue's measured loss tangent hardly changes from 25 to 62.5 Hz. Tuned to the 13 Hz wobble, it reaches $\zeta = 1$, the end of vibration, at $f = \mu/(\pi\eta) = 83$ Hz, and so overdamps the faster modes of the belly. A law with several relaxation times can hold the loss steady across the band, at the cost of history kept at every point.

## A loss that is the same at every frequency

A law of that kind is what the simulator's arm uses for its muscles. Its ground substance is a spring that holds when loaded slowly, with a shear modulus of 448 Pa, in parallel with seven branches, each a spring and a damper in series: a **Maxwell element**, whose spring's stress relaxes away with a time of its own. The times run from a tenth of a millisecond to a hundred seconds, about one in every decade, and the branches' stiffnesses are set so that the loss tangent is about 0.33 at every frequency from 0.01 to 800 Hz. Shaken at 300 Hz, as the shear waves of elastography shake it, all the branches are stiff and the modulus is 5.3 kPa, the value of the earlier chapters; held, they relax and only the 448 Pa remains. A law built of such branches is a **Prony series**. One use of it at a trial's own rate: the probe of [Skin, fat and the bursae](../arm/skin-and-fat.md) presses the arm over about a second (1.0 to 1.1 s), as the trials did, and the series relaxes through that ramp. Held to a single elastic stand-in, the same block reads 1.2 to 1.3 times more compliant than the run at the trial's rate (soft-tissue round ST5).

Each branch is linear in the shape-changing part of the Green strain, so it has an exact stored energy at any strain, never negative, and a loss that is never negative; within a step its stress is updated by the exact solution of a Maxwell element, and the step stays one minimisation. In the muscles the ground substance is also stiffer along the fibres than across them, by the ratios of [Fibres in three dimensions](../tissue/fibres.md). The tendons take the same kind of law on their fibres, five branches set to tendon's loss tangent of 0.045 ([Ker 1981](../appendix/sources.md#ker1981)), and the Voigt law above on their ground substance only.

The 32 mm block of relaxed muscle made of this material rings at 9.5 Hz, not 12.5 Hz, because at its own frequency the material is softer than the 5.23 kPa of the fast waves, and it keeps 0.35 of its amplitude a period, a damping ratio near half the loss tangent, as the formula of the first section says. The Voigt law, with its one number, remains the simpler way to give a body a measured decay at one frequency, and it is the law of the laboratory below.

## Physical damping and numerical damping

Under backward Euler the material's loss and the rule's loss add. Under the trapezoidal and Bossak rules the rule adds almost nothing to a resolved wobble, and the decay is the material's.

The simulator offers two ways of taking the rate over a step. The backward difference, the change of strain divided by the step, is first order: its force acts at the step's mean speed, half a step late. With the trapezoidal and Bossak rules the strain can be advanced by the same rule as the nodes, which is second order. On the 32 mm block of relaxed muscle with $\eta = 20$ Pa·s, the amplitude kept per period was:

| Integrator | 2.5 ms | 5 ms | 10 ms |
|---|---|---|---|
| Bossak, $\rho_\infty = 0.5$ | 0.374 | 0.383 | 0.384 |
| Trapezoidal rule | 0.372 | 0.379 | 0.408 |
| Backward Euler | 0.195 | 0.107 | 0.041 |

Bossak and the trapezoidal rule give the law's damping at every step, to within the rule's own second-order error at 10 ms, where a period has only eight steps. Backward Euler damps twice, once for the tissue and once for itself, and its answer depends on the step by a factor of five. Without the viscosity, backward Euler at 5 ms keeps 0.29 a period on this block, close to what tissue does, by coincidence: at 2.5 ms it keeps 0.53, at 10 ms 0.09.

On the arm the second-order rate made some steps of a fast curl very slow, because it carries the strain rate from step to step and amplified tiny jumps of a few points. The backward-difference rate has no such history. With it and $\eta = 25$ Pa·s, the fast curl of 1 kg through 90° in 0.3 s ran with damping at 21.7 Newton iterations a solve, against 37.5 without, and the bellies' swing past the shape of a massless tissue at the stop fell from 28.4 mm to 9.5 mm; over the curl the viscosity dissipated 0.43 J. With 20 Pa·s the swing was 10.5 mm, at 21.0 iterations a solve, and with the relaxing branches of the arm's present material 7.7 mm.

## A worked example

The 32 mm block, $\eta = 20$ Pa·s, $\mu = 5230$ Pa, Bossak with $\rho_\infty = 0.5$ at 5 ms. The block rings at a damped frequency of 12.51 Hz, $\omega_d = 78.6$ rad/s. The undamped frequency is $\omega = \omega_d/\sqrt{1 - \zeta^2}$, which with $\zeta$ near 0.15 is 79.5 rad/s. Then

- the law's damping ratio is $\zeta = \eta\omega/(2\mu) = 20 \times 79.5/(2 \times 5230) = 0.152$;
- the decrement is $\delta = 2\pi \times 0.152/\sqrt{1 - 0.152^2} = 0.966$;
- the amplitude kept per period is $e^{-0.966} = 0.381$.

The simulated block keeps 0.383.

## Try it: a block of muscle that loses energy

The lab is the block of the worked example, let go after a sideways weight of 1 g bent it.

<kenoma-lab name="damped-wobble"></kenoma-lab>

1. **Check the worked example.** Press **Play** with the defaults. The amplitude kept per period reads 0.383 and the measured damping ratio 0.151, against the law's 0.152.
2. **Change the step.** Try 2.5 ms and 10 ms: 0.374 and 0.384. The decay stays the material's.
3. **Predict, then check.** Choose backward Euler at 5 ms. Will the block keep more or less than 0.38? Much less: 0.107, and a measured damping ratio of 0.34 against the law's 0.15. The integrator's line of energy lost is larger than the viscous line.
4. **Take the viscosity away.** Set $\eta$ to 0 with backward Euler at 5 ms: 0.29 a period, close to the tissue's, from the rule alone. Then choose Bossak: 0.96.
5. **Double it.** Set $\eta$ to 40 Pa·s with Bossak. The law's damping ratio doubles, to 0.30; the block measures 0.30 and keeps 0.14 of its amplitude a period. Little is left after two swings.

## Check against measurement

With $\eta = 20$ Pa·s the block rings at 11.6–12.8 Hz with $\zeta \approx 0.15$, under the trapezoidal and Bossak rules at every step. The frequency lies inside what was measured on the forearm, 13.4 ± 2.2 Hz ([Pain and Challis 2002](../appendix/sources.md#pain2002)), and the damping ratio at the lower edge of the 0.15–0.25 that the biceps and thigh measurements support. The same block of the arm's relaxing material rings lower, at 9.5 Hz, below that spread. Neither is a test of a real belly, whose shape, neighbours and attachments differ.

## What this model leaves out

- **A loss that does not grow with frequency, in the laboratory.** Measured tissue loses about the same fraction at every frequency of the band; the Voigt law's loss grows in proportion to it. The arm's relaxing branches keep it steady; the laboratory keeps the one-number law.
- **Which frequency the modulus stands for.** The shear modulus used comes from shear-wave elastography, whose waves are much faster than a wobble; the arm's relaxing law takes it as the 300 Hz value, and that choice is not settled.
- **Activation.** Active muscle rings faster and its compartments are damped more ([Wakeling, Nigg and Rozitis 2002](../appendix/sources.md#wakeling2002)); the viscosity is kept as for relaxed muscle.
- **Fat as its own body.** The arm has no body of fat; its loss tangent, about 0.36, is ready for one.
- **Sliding between layers**, which loses energy by friction where muscles slide on one another.
- **Where the energy goes in a whole run.** That is the next chapter.

## Summary

- The amplitude kept per period $e^{-\delta}$, the decrement $\delta$ and the damping ratio $\zeta = \delta/\sqrt{4\pi^2 + \delta^2}$ are one quantity in three forms.
- Relaxed arm tissue at 10–15 Hz has $\zeta \approx 0.15$–$0.25$: two or three swings. The loss is mostly in the fibres and matrix of muscle, and in fat; fluid flow and slow relaxation are too slow, tendon loses little.
- The Kelvin–Voigt law, $\sigma_v = 2\eta\operatorname{dev}(d)$ on Green strain, gives $\zeta = \eta\omega/(2\mu)$, never damps a rigid motion and keeps each step one minimisation; $\eta = 20$ Pa·s gives $\zeta = 0.16$ at 13.4 Hz.
- The simulator's arm gives its muscles a Prony series instead, seven relaxing branches with a loss tangent near 0.33 at every frequency, and its tendons' fibres five branches with tendon's 0.045.
- With the trapezoidal or Bossak rule the decay is the law's at every step; backward Euler adds its own and makes the decay a property of the step.

**Next:** with energy put in, stored and lost in so many places, how can a run show that every joule is accounted for? [Keeping the books on energy](energy-ledger.md).
