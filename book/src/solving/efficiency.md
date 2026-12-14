# Making the solver efficient

**The question.** The 2 kg curl of the whole arm takes tens of thousands of Newton iterations, and each one assembles a matrix of about twelve thousand unknowns and factorises it at least once. What makes that affordable, why does none of it change the answer, and which ideas that should have helped did not?

[From the equations to the code](equations-to-code.md) sorted the solver into exact rewritings, path choices and approximations. Every speed-up on this page belongs to the first two kinds. It may change how a balance is reached; it may not change the test a balance must pass. A speed-up that changes the path is then judged as [When two runs disagree](two-runs.md) describes, against the default's own spread.

By the end you will be able to say:

- what sparsity, reuse, keeping data on the graphics card and predicting the next shape each save;
- why each leaves the answer alone;
- what was tried and measured to be no faster, with the numbers;
- where an iteration's time goes now, and how fast the solver is, honestly, as of 9 December 2026.

**How cost is counted.** The machine was shared with other work throughout, at a CPU power limit of 45 W since 28 November 2026. Wall times taken under different loads do not compare, so cost is first counted in units of work. An **iteration** is one Newton step. An **assembly** builds the stiffness and forces. A **factorisation** prepares the matrix to be solved. A **line-search trial** tries one length of step. An **analysis** works out the shape of a factor before any number is put in it. Times are quoted with the round that measured them, and compared only between runs made one after the other.

## Where a curl's work goes

Lane SOLVE1 counted the default curl's work on 1–2 December 2026, before its own change (`reports/solve1-fewer-iterations.md`, section 1):

| The 2 kg curl, old default | CPU | GPU |
|---|---|---|
| Newton iterations | 19,602 | 17,378 |
| Assemblies | 20,657 | 18,320 |
| Factorisations (per iteration) | 42,782 (2.18) | 38,222 (2.20) |
| Line-search trials (per iteration) | 63,251 (3.2) | 60,181 (3.5) |
| Analyses | 5,155 | 1,854 |

Three findings from that profile set the plan for everything below.

- **A fifth of the steps took more than half the work.** The 72 steps of the fast part of the curl, where the bones move 2 to 4 mm in 5 ms, took 9,573 iterations, 55 % of the curl's.
- **Many factorisations are tries that fail.** 57 % of the shifted factorisations failed and were made again with a larger shift.
- **Many trials buy nothing.** 16 % of the iterations accepted a step under 0.01 of its full length and left the force where it was; they used 55 % of the trials.

## Sparsity: only the neighbours

The force on a corner depends only on the bricks that touch it, so each row of the stiffness has at most 27 blocks of 3 × 3 numbers: itself and 26 neighbours ([Solving many equations at once](linear-systems.md)). The code stores the matrix as those blocks and nothing else. On the curl's first balance that is about 990,000 stored numbers for 11,844 unknowns, where a full matrix would have 140 million entries (**derived**: 11,844², from lane GPU1, `reports/gpu1-cuda-solver.md`, section 2.2).

Elimination fills in, and the order decides how much. The CPU uses faer's default, approximate minimum degree ([faer 0.24](../appendix/sources.md#faer-0.24)). An order by cutting planes, nested dissection, was measured on the arm and made factors with 2.1 to 3.8 times as many entries, 5.8 times slower to factorise, because a plane across the arm cuts every body lying side by side ([Solving many equations at once](linear-systems.md#fill-in-in-three-dimensions)).

**Why the answer is unchanged.** Storing only the entries that are not zero, and eliminating in any order, gives the same solution to rounding: a residual of about 10⁻¹³ of the right-hand side (GPU1, section 2.2).

## Reuse: do the expensive part once

A sparse factorisation has two parts. The **analysis** chooses the order and works out where every entry of the factor will lie; it depends only on which entries are not zero, the **pattern**. The numeric factorisation then fills in the numbers. On the graphics card, choosing an order for the curl's matrix took about 80 ms, and analysing in an order already chosen about 4 ms (GPU1, section 1.3). Several kinds of reuse follow.

- **One analysis per pattern.** While the pattern is unchanged, every factorisation reuses its analysis. Contact changes the pattern: when a muscle point starts to press on another body, new blocks join two bodies. On the curl the CPU analysed afresh 5,155 times, about once in four iterations (SOLVE1, section 1.2).
- **Covering patterns (GPU).** A new pattern is laid out to include the blocks the last one had as well as its own. It then serves every later matrix it covers, the missing entries stored as explicit zeros. On the curl's first balance this halved the analyses, 173 to 83 (GPU1, section 1.3).
- **Lent orders (GPU).** A new pattern borrows the last one's elimination order while the factor it gives stays within 1.2 times the entries it had where the order was chosen (GPU1, section 1.3).
- **One shifted matrix kept per iteration (GPU).** Each try of the shift used to copy the whole stiffness and send it to the card; now the unshifted matrix is kept there once per iteration and each try adds its own shift there. The shifted values are the host's to the last digit (lane GPU2, `reports/gpu2-cuda-assembly.md`, section 1.3).

**One pattern a time step (GPU, built, off).** Lane GPU5 (`reports/gpu5-blocks-and-tolerance.md`, section 2) built two options. One lays out, ahead of time, the blocks of every contact point within 1 mm of pressing. The other lets the searches of a step share one pattern. Together, on the curl's setup and first 12 steps, they took the layouts from 318 to 103 and the analyses on the card from 524 to 189. The linear algebra's time per iteration fell from 49.8 to 38.2 ms. They stay off until a whole curl has been compared with the CPU's spread, because a pattern with more explicit zeros changes the factor's rounding and so the path.

**Why the answer is unchanged.** An analysis decides where numbers go, not what they are. An explicit zero adds nothing. A borrowed order is another order, which changes rounding only.

## Keeping the data on the card

On the CUDA back end the matrix is built on the graphics card ([Two back ends: CPU and CUDA](back-ends.md)). At first it then travelled: about 12.6 MB back to the CPU after each assembly, and about 9 MB out again for each factorisation (GPU2, section 5). Lane GPU3 kept it on the card (`reports/gpu3-device-resident.md`, sections 1–2): the factorisation picks its entries out of the card's copy, and the search's own uses of the matrix run there too (its product with a vector, its largest diagonal entry, its shifts).

| Per Newton iteration, the curl's setup and 12 steps | Before | After |
|---|---|---|
| Copied back to the CPU (GPU3) | 21.1 MB | 6.6 MB |
| Copied to the card (GPU3) | 20.8 MB | 18.9 MB |
| Copied back, blocks between bodies kept on the card (GPU5, a later model) | 18.7 MB | 14.6 MB |
| Copied back, the Prony and viscosity forces summed per node on the card (GPU9, a later model) | 15.1 MB | 7.4 MB |

**What it saved in time: almost nothing.** GPU3's time per iteration moved from 150, 181 and 220 ms to 151, 179 and 216 ms on the three phases of the run (section 2). GPU5's took the host's work on the blocks down by about 3.5 ms, under 1 % of an iteration (section 1.4). The bus moves 20 MB in a few milliseconds, so the copies were never the cost (**judgement**, GPU3 and GPU5). GPU9 found the same: halving the bytes copied back saved no time beyond the runs' scatter until the serial work around the copies went too (GPU9, section 3).

**Why the answer is unchanged.** Each operation on the card was written to add the same numbers in the same order as the CPU. The curl's first 12 steps wrote the same 28 state files, to the last digit, with and without each change (GPU3, section 4.2; GPU5, section 1.3).

## Predicting the next shape

A search costs less the closer it starts to its answer.

- **Extrapolation.** Each step starts with every free node moved on as in the step before ([Tissue and skeleton together](coupling.md#what-a-step-costs)).
- **The tangent prediction for carried moves** (default since SOLVE1). Where that start fails, the bones' move is carried in with the free nodes moved by the tangent of the stiffness ([Fast methods and what they converge to](fast-methods.md#carrying-the-free-corners-with-the-bones)).

  | The 2 kg curl | Old default | With the tangent prediction | Ratio |
  |---|---|---|---|
  | CPU, iterations (two pairs of runs) | 19,602; 17,782 | 14,505; 12,538 | 0.74; 0.71 |
  | GPU, iterations | 17,378 | 12,803 | 0.74 |
  | Steps that needed halves | 72 | 23 | |

- **The energy test near a balance.** Stopping once a step promises less than 10⁻⁶ J, below 1 N, saved a third of the Newton steps of the curl's first 12 time steps, for answers within 0.0001° and 0.004 N·m of the force test's ([Steps near a saddle](saddles.md#what-the-arms-searches-do)). This one is an approximation, and [From the equations to the code](equations-to-code.md#when-a-search-stops-the-tolerances) gives its bound.

**Why the answer is unchanged.** A prediction changes where a search starts. Every search still ends at the same test. Because the arm can balance in more than one shape, a new start can end in another balance of the same test, so SOLVE1 judged the tangent prediction on six whole curls before making it the default (SOLVE1, section 3).

## Many threads, one order

The CPU back end assembles bricks on eight threads (the runs used `RAYON_NUM_THREADS=8`); in GPU1's measurement the contact between bodies still ran on one thread (section 1.2). On the CUDA back end the CPU's remaining terms run in groups side by side (GPU2, section 1.1). Each thread forms its own part, and the parts are added in a fixed order. So the result does not depend on which thread finished first: three CPU runs of the curl's setup and first 12 steps were identical to the last digit (GPU1, introduction).

## What was tried and did not help

Each of these was built, measured and left off. A speed-up is adopted only when it beats the run-to-run scatter of the counts, about ±10 % between curls that differ by nothing physical (SOLVE1, section 2.1).

| Idea | What was measured | Round |
|---|---|---|
| **32-bit factor, refined in 64 bits** (mixed precision) | The 32-bit factorisation was 1.68 times faster (9.6 against 16.1 ms), but each solve needed 5.2 refinement steps on average and 13 % fell back to a 64-bit factor, so solves took 10.2 ms against 1.2. The setup and 12 steps took 578 s against 297 s: **about twice as slow.** | GPU3, section 5 |
| **Reusing a factor for a step or two** (chord steps) | 5,220 chord steps were added to the curl, and no assembly or factorisation was saved (13,704 assemblies against 13,807). | SOLVE1, section 2.4 |
| **Raising the shift sixteenfold instead of halving a poor step** (`lm-retry`) | Line-search trials fell by 26 %, but the curl took 13,106 iterations against 12,803 and 8 % more factorisations: about 1 % net, inside the scatter. | SOLVE1, section 2.2 |
| **Searching the halfway shapes of a carried move only to 1 N** (`carry-loose`) | 13,942 iterations against 12,803: inside the scatter. | SOLVE1, section 2.3 |
| A 32-bit factor on the card, on saved matrices | 1.3 times faster, with refinement still to pay. | GPU1, section 1.3 |
| Remembering the last shift that worked | 0.74 of the modelled time over 12 steps; 1.17 times *slower* over the whole curl. | round P3, in [Fast methods](fast-methods.md#the-simulators-own-speed-ups) |
| Letting time steps grow where the motion is slow | 22 % fewer steps, 13 % more Newton steps; 1.17 times slower. | round P3, same table |
| A pattern that anticipates new contact blocks' neighbours | No fewer patterns (254 against 245), 30 % more blocks laid out. | GPU3, section 1.3 |
| Multigrid steps instead of the factorisation | Four times the factorisation's time on the first balance, ending in another balance. | [Fast methods](fast-methods.md#carrying-the-free-corners-with-the-bones) |
| **The bricks' stiffness formed in 32 bits on the card** (`KENOMA_CUDA_BRICKS=single`), the forces and energy still in 64 | The bricks' kernel took 0.70 against 1.18 ms, the Prony laws' 1.48 against 1.45 ms, and the less exact matrix took 4 % more iterations over the setup and 12 steps (1,838 against 1,766): **no gain.** | GPU7, section 4 |
| **The Prony term's scaled fibre laws on the card** (`KENOMA_CUDA_PRONY_FIBRES=device`) | It removes 5.5 GB copied up and 2.1 GB back over the setup and 12 steps. But the card's `exp` differs from the CPU's in the last place, so the path changes: 1,618 iterations against 1,572, step 12 0.0005° from the default. Its one run, at a higher load, could show no gain: **left off.** | GPU9, section 4 |
| **Solving the nodes of nearly empty bricks on their own at every trial** (`relax=F`, nonlinear elimination) | The nodes held only by bricks filled less than 2 % were moved, at every shape the line search tried, to where their own bricks balance them. Those small problems leave out the contact, damping and inertia that also act on the nodes, so the first balance failed outright; kept within the step's own move and with the plain shape tried as well, it still needed more iterations than the default: **left off.** | SOLVE3, section 4.1 |
| A tendon's taut stiffness used just below its slack length (an experiment) | The forces and the balance are unchanged, only the matrix. Within 0.5 % below slack: the first balance took 435 iterations against 356, the turn 428 against 553, and the second step of the 12 stalled: **not kept.** | SOLVE3, section 4.2 |
| **A different smallest weight for nearly empty cubes** (`BodySettings::min_fill`, the finite cell method's α; 0.02 by default) | The 12 steps on the card with the internal tendons' new force: 1,129 iterations at 0.005, 664 at 0.01, 499 at 0.02, 493 at 0.05 and 496 at 0.1. Above 0.02 nothing is saved and step 12 moves by up to 0.017°, because the added weight is tissue the cubes do not hold: **left at 0.02.** | T26, section 7.4 |
| **A stronger bound before the shift ladder** (`KENOMA_SHIFT_STEPS`, `KENOMA_SHIFT_AFTER_FAILURE`: more of its eigenvalue steps, before the ladder or after a failed shift) | Forty steps would rule out 733 of the 946 failed factorisations of the setup and 12 steps, none beyond the shift taken, but a step costs about 1.7 ms on the card and a failed factorisation 15.7 ms. With 8–20 steps, or 4–16 more after a failure, 70–185 fewer failures saved 0.8–3.1 s and the added solves cost 2.0–7.1 s, the result unchanged to the bit: **no gain.** | GPU8, section 2 |

**Why 32 bits did not pay.** A refined solve gains digits only while the matrix's **condition number** times the 32-bit rounding error, 6 × 10⁻⁸, is below one; refinement of this kind is guaranteed to converge only up to a condition number of about 10⁸ ([Carson and Higham 2018, Table 9.1](../appendix/sources.md#carson-higham-2018)). Estimated on 27 of the curl's own matrices, the condition numbers ran from 1.0 × 10⁴ to 2.4 × 10⁹, with a median of 6.6 × 10⁶ (GPU3, section 3). Half the matrices sit near the limit and the worst far beyond it. A 16-bit format, with a rounding error of about 10⁻³, cannot serve at all.

**Why chord steps did not pay.** A chord step reuses the last factor with new forces. After a step that has halved the force, such a step seldom halves it again on these matrices, so the full Newton step is still needed and the chord step is added, not substituted (**judgement**, SOLVE1, section 2.4).

## Where the time goes now

Lane GPU5 measured an iteration's parts on the curl's setup and first 12 steps on 2–3 December 2026, on the model with ten tissue bodies (section 5.1):

| Per Newton iteration of the 12 steps | CPU | CUDA back end |
|---|---|---|
| Whole iteration | 587 ms | 386–409 ms |
| Assembly, each | 213 ms | 160–187 ms |
| Line-search trial, each | 36.5 ms | 16.4–17.4 ms |
| Factorisations | 81 ms (2.19 of 37 ms) | 37–40 ms (2.19 of about 18 ms) |
| The CPU's own terms on the CUDA path, above all the sliding interfaces | | 132–164 ms |
| The card's brick and Prony responses | | 77–80 ms |

On the CUDA back end the largest part was not on the card at all. The interfaces between muscles took 25.5 s of the 26.3 s of the CPU's terms on the first balance, about 97 % (GPU5, section 5.2): a third of a GPU iteration, more than everything on the card together. Round GPU6 found that third was a single sliding interface on held pairings, whose time eight threads could not share, and moved every interface law on held pairings to the card (GPU6, sections 1 and 2). On the same setup and 12 steps an iteration of the steps then took 251 ms against 389 ms just before, and the CPU's terms 8 % of the run instead of 41 % (GPU6, section 4). [Two back ends: CPU and CUDA](back-ends.md) follows it further.

## The speed so far

Every figure below was measured at 45 W on a shared machine, each CPU and GPU pair one after the other. Ratios of time per iteration are the fairer comparison, because two runs of the same curl take different paths and so different numbers of iterations.

| Date, round | What changed | Time per iteration, CPU against CUDA | Whole curl or run, CPU against CUDA |
|---|---|---|---|
| 30 Nov, GPU1 | Factorisation on the card | 460 against 260 ms, one balance (1.8×) | curl's steps 8,929 against 8,616 s (1.04×) |
| 30 Nov–1 Dec, GPU2 | Bricks and assembly on the card | 440 against 212 ms (2.1×) | 9,902 against 3,940 s (2.5×) |
| 1 Dec, GPU3 | Matrix kept on the card; fibre laws there | 385 against 208 ms (1.85×) | 6,851 against 4,195 s (1.6×) |
| 1 Dec, GPU4 | Contact on the card | 351 against 193 ms (1.8×) | 7,529 against 4,087 s |
| 2 Dec, SOLVE1 | Tangent prediction: 0.71–0.74 of the iterations on both back ends | | CPU steps 8,070 → 5,712 s on average (0.71); GPU 3,440 → 2,776 s (0.81) |
| 3 Dec, GPU5 | Blocks between bodies kept on the card; ten bodies | 587 against 386–409 ms, 12 steps (1.4–1.5×) | |
| 3 Dec, SOLVE2 | Shifts that cannot factorise skipped (`shift-certify`, off); trials without the material stiffness | 0.76 of the factorisations on the CPU, the same iterations | |
| 3 Dec, GPU6 | The interfaces on held pairings on the card | 587 (GPU5's CPU run) against 251 ms, 12 steps (2.3×) | setup and 12 steps, GPU: 670 → 399 s |
| 9 Dec, GPU7 | Brick kernels sharing a brick's work; the viscosity on the card; the contact list merged; `shift-certify` on | 648 against 160 ms, the whole curl (4.05×) | curl's steps 9,711 against 2,257 s (**4.3×**) |
| 10 Dec, GPU8 | The CPU's planes and pressure updates cut; only the contact list's changed parts copied; the failed factorisations measured | 211 ms an iteration on the card at a load of 13–22 (GPU7: 160 ms at 3–12), the same path to the bit | setup and 12 steps, three interleaved pairs: median 0.94 of the time before; the curl's planes and updates 275 → 101 s |
| 12 Dec, GPU9 | The Prony and viscosity node sums, the volume ratios and the aggregates' vectors formed on the card; the bodies' pattern kept; the bytes copied back halved | 131 → 124 ms an iteration on the card at a load of 3–4, the same path to the bit | setup and 12 steps, four interleaved pairs: median 0.92 of the time before |
| 12 Dec, T26 | The internal tendons' force from the fibres that have ended, over the tendon's whole cross-section (a model change; the curl recorded again) | 12 steps: CPU 889 → 427 iterations, card 767 → 499 | setup and 12 steps, three interleaved pairs each: the card's 12 steps a median 0.69 of the time, the CPU's 0.36 at a scattered load (0.21–0.83); the CPU's whole curl 14,984 → 10,436 iterations, its steps 9,711 → 8,803 s |
| 13 Dec, T27 | The tendon tissue's own law, from measured human tendon (a model change, the default; the curl recorded again) | 12 steps: CPU 427 → 449 iterations, card 499 → 525; factorisations 760 → 746 and 885 → 845 | setup and 12 steps, three interleaved pairs each: the turn to 20° 0.65–0.69 of the iterations; the moves to 88° and 103° 0.76 and 0.87; the CPU's whole curl 10,436 → 8,401 iterations (0.80) |

So, honestly: **as of 9 December 2026 the CUDA back end runs the whole default curl 4.3 times as fast as the CPU, and the tangent prediction and the skipped shifts, with the measured shoulder origins since, brought the CPU's own curl from 24,403 to 14,984 iterations.** The ten times the owner asked for has not been reached. Ten times needs an iteration of about 65 ms; on the card the kernels take about 38 ms an iteration, the factorisations about 26 and the CPU's phases between them about 40 (GPU7, section 8). No one of them now dominates, so the next factor needs all three. Round GPU8 (10 December) took the CPU's planes and pressure updates from about 19 to 7 ms an iteration of the curl without changing a bit of its path. It also found that a failed factorisation on the card costs as much as a good one, and that a stronger bound to skip it costs more than it saves (GPU8, sections 2 and 6). Round GPU9 (11–12 December) halved what the card sends back and took about 8 % off a run of the setup and 12 steps. On a quiet machine an iteration took 124 ms, still about twice the 65 ms that ten times needs (GPU9, section 3).

The model grew between rounds (a tenth body, a fascia, a filler, the forearm freed), and each base's CPU run was made at its own load. So the rows are a history of the solver on a changing arm, not one curve.

## Skipping work that cannot change the answer

Round SOLVE2 (3 December 2026) took out two kinds of wasted work without changing a single bit of the result. Both were checked the same way: the curl's setup and first 12 steps on the CPU wrote the same 28 state files, byte for byte, as before.

- **Shifts that cannot factorise.** Half the shifted factorisations failed (2,251 of 4,562 over the setup and 12 steps). Which shift works is decided by the stiffness's lowest eigenvalue, and a cheap upper bound on it (a Rayleigh quotient, improved by a few preconditioned steps from the last iteration's estimate) proves most of the failing shifts too small before they are tried. The option `shift-certify` made 3,474 factorisations against 4,562 (0.76) and 1,163 failed ones against 2,251; in the 12 steps of the curl 0.69 of the factorisations. The bound costs about three solves and four matrix products an iteration, so on the CPU the time saved is smaller than the count (the 12 steps' factorisation time 71–63 s against 89 s). It was off until it had been timed on the card; round GPU7 made it the default (9 December 2026), the curl's setup and 12 steps on the card ending at the same angle and moment to every printed digit as without it.
- **Stiffnesses nobody reads.** A line-search trial needs only the energy and the forces, yet every material point still formed its 9 × 9 stiffness and threw it away. The material laws now form it only when asked; the card's kernels already did.

A profile of the CPU's evaluations (`KENOMA_TERM_PROFILE=1`) shows where an assembly's time goes on the first balance: the twenty sliding interfaces between muscles 41 % (4.65 ms each with their stiffness, 0.23 ms without), the bricks 18 %, the Prony matrix 12 %, everything else together under a third. The interfaces are the next target on the CPU; on the card, round GPU6 moved those on held pairings (above) (SOLVE2, section 3).

## Why the searches creep

Round SOLVE3 (12 December 2026) asked where the iterations go rather than how to make each one cheaper. In the 12 steps on the CPU, 545 of 889 iterations moved no node more than 0.1 mm and left the largest force where it was. 228 iterations accepted less than 1/128 of their step, and they used two thirds of the line search's trials (SOLVE3, section 2). The factorisations are not where most of this goes: never failing one would save at most about 4 % of the CPU's time and 7 % of the card's.

A new check compares the forces with the energy's slope, and the stiffness with the forces' slope, along each Newton step, part by part (`KENOMA_CONSISTENCY`). The assembled derivatives are right to a median 3 × 10⁻⁸. But on the scale of a micrometre the energy is not smooth in a few bricks, and one dominates. It is a brick of the brachialis's internal tendon that is filled 0.002 % (counted as 2 %, the smallest weight). Its tendon has a reference stress of 315 GPa, against at most 96 MPa in every other tendon brick of the arm. The tendon carries nothing below its slack length and is very stiff above it, and this brick's points sit at slack. In 86 of the 105 checks where the system's curvature a micrometre along the step was off by more than 1 %, the brachialis was the cause (SOLVE3, section 3).

The stress is the muscle's peak force over the internal tendon's cross-section in each station, and that station's cross-section is a sliver. A switch of the builder capped it (`BodySettings::internal_tendon_stress_cap`, off; removed in round T26, below). At 10⁸ Pa it touches only that brick and one other of the brachialis (853 MPa), and in three interleaved pairs of the setup and 12 steps on each back end the 12 steps took 0.63 of the iterations and a third of the line search's trials on the card (481 against 767), and half the iterations and a fifth of the trials (439 against 889) on the CPU. The card's 12 steps took a median 0.72 of their time. Step 12 moved by about a thousandth of a degree, but that is more than the two back ends differ by, and the surface moved up to 2.5 mm (SOLVE3, section 4.3). Bounding the stress changes the arm's answers, so it is a modelling decision, put to the owner, not a solver change (SOLVE3, section 6). Two solver remedies were tried and left off (the table above).

The owner chose neither a cap nor a floor, and the cap's switch was removed: with the force below it binds nowhere. Round T26 (12 December 2026) found the stress was wrong for two reasons, and corrected both ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles)):

- **The force.** In a pennate muscle the fibres end on the tendon one after another, so the tendon carries little near its tip and the whole force only where it leaves the belly. Each station's force is now that of the fibres that have ended before it, traced through the model's own fibre field.
- **The cross-section.** The sliver brick lay where the internal tendon joins the tendon of insertion, and whole cubes of both reach across that station. The cross-section now counts all the tendon tissue in the station's slab.

The largest internal-tendon stress is now 10.9 MPa. In three interleaved pairs of the setup and 12 steps on each back end, the 12 steps took **0.65 of the iterations and 0.30 of the line-search trials on the card** (499 against 767; 1,050 against 3,453), and **0.48 of the iterations and 0.22 of the trials on the CPU** (427 against 889; 1,012 against 4,581) (T26, section 5.2). Step 12 moved by about a thousandth of a degree and a hundredth of a newton-metre, as the cap had moved it. The diagnostic now flags 37 of 411 checks instead of 105 of 600, and the brachialis is never the part most off; the sliding interfaces between muscles are, in 29 of the 37. It is the default, and the curl was recorded again with it on the CPU: the whole curl took 10,436 Newton iterations against GPU7's 14,984 (0.70), and its steps 8,803 s against 9,711, on a busier machine. Its factorisations fell from 24,677 to 18,161 (0.74). Part of that is the curl itself changing, not only the solver: the bodies pull harder to give the same elbow moment, and the path strays further from the target late in the move (T26, section 8). The same curl with the old rule, on the same code and binary, took GPU7's 14,984 iterations and 24,677 factorisations exactly, so these ratios compare like with like. Its steps took 13,390 s, on a machine busier than for either earlier run. The card was not run on the whole curl again.

**A stiffness that does not depend on force** (round T27, the default since 13 December 2026). The tendon law above set a station's stiffness from its force over its area. Round T27 gave the tendon tissue the law measured in human tendon instead ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles)); `TISSUE_TENDON_LAW=force` switches back.
- **Cost.** In three interleaved pairs on each back end, the 12 steps took 5 % more iterations and 2–5 % fewer factorisations, and the turn to 20° took 0.65–0.69 of the iterations.
- **The diagnostic.** It flags 28 of 363 checks (7.7 %, against 9.0 %).
- **ECRL's insertion brick.** The long radial extensor's 95.8 MPa insertion brick is no longer the most frequent place where a rejected step's excess sits.
- **The whole curl.** Recorded again with it on the CPU, the curl took 8,401 Newton iterations against T26's 10,436 (0.80) and 15,655 factorisations against 18,161 (0.86); its steps took 3,666 s, with less other work on the machine than T26's 8,803 s. Part of that is the curl itself changing: the path strays less late in the move (1.53° against 3.34°) and the hold needs less activation (T27, section 9).

**The nearly empty cubes.** 681 of the arm's 4,641 cubes hold less than 2 % tissue and are weighted as if they held 2 %. That floor adds 0.49 % to the bodies' tissue, and it sets the stiffness of every node that only such cubes hold. In the rejected steps, the brick whose energy rose most was filled less than 2 % in 103 of 164 cases (T26, section 7). The floor was tried as a setting (`BodySettings::min_fill`) on the card. At 0.5 % the 12 steps took 2.3 times the iterations, and at 1 % 1.3 times. At 5 % and 10 % they took no fewer (493 and 496 against 499), and step 12 moved by up to 0.017°, because the added weight is tissue that is not there. So 2 % stays. Tying the outer corners to whole cubes beside them, the method already in use, reaches only 64 % of the cubes in these thin muscles. A penalty on the gradient's jump across the faces of cut cubes, the **ghost penalty**, is the remedy not yet tried.

## What this page leaves out

- **A quiet machine.** Every wall time here was taken while other work ran. Counts compare across rounds; seconds compare only within a row.
- **The looser force tolerance.** Proposed by SOLVE1 and listed by GPU5 with its five curls, it has not been measured (GPU5, section 3).
- **The covering options, settled.** GPU5's one-pattern-a-step options were run on one whole curl in GPU7 (section 7): they saved about 6 % of the run, less than two runs' paths differ by, and the hold ended further from the CPU's than any two CPU runs had. They stay off; several runs each way would be needed to say more.
- **Several runs at once on one card.** Independent runs could share the card, each with its own threads (GPU2, section 5, item 6); not built.

## Summary

- Every speed-up is an exact rewriting or a path choice: it may change how a balance is reached, never the test it must pass.
- Sparsity keeps about a million of 140 million possible numbers; the elimination order keeps fill-in low; reusing analyses, orders and shifted matrices avoids repeating the expensive part.
- Keeping the matrix and the blocks between bodies on the card cut what is copied back from 21 to under 7 MB an iteration, and saved almost no time: the copies were never the cost.
- The tangent prediction for carried moves cut the curl's iterations, assemblies and factorisations by about a quarter on both back ends.
- 32-bit factors refined in 64 bits made the run about twice as slow, because the curl's matrices have condition numbers up to 2.4 × 10⁹. Chord steps, a larger-shift retry and loose intermediate searches saved nothing the scatter could not explain.
- As of 3 December 2026 the CUDA back end is 1.4–2.3 times as fast per iteration. The CPU's sliding interfaces, a third of a GPU iteration after GPU5, are on the card since GPU6; the card is busy about two thirds of the time.
- As of 12 December 2026 the internal tendons carry the force of the fibres that have ended on them, over their whole cross-section; the 315 GPa brick is gone, and the 12 steps take about half the CPU's iterations and two thirds of the card's (round T26). The CPU's whole curl took 10,436 iterations, against 14,984 before.
- On 13 December 2026 (round T27) the tendon tissue got a law of its own, from measured human tendon, and it is the default. Its stiffness does not depend on the force a station carries. It costs about the same in the 12 steps (5 % more iterations, 2–5 % fewer factorisations) and less in the setup and the large moves (0.65–0.87 of the iterations); the CPU's whole curl took 8,401 iterations, against 10,436 before. The consistency diagnostic flags 28 of 363 checks with it (37 of 411 without).
- As of 9 December 2026 the whole default curl runs 4.3 times as fast on the card (2,257 against 9,711 s for its steps), with the same claim and contact checks. Forming the stiffness in 32 bits and the covering options were measured and left off.
- On 10–11 December 2026 (round GPU8) the planes and pressure updates took a third of their time on the same path, bit for bit, and a run of the setup and 12 steps about 0.94 of its time. A longer bound against failed factorisations was measured and left off: on the card a failed factorisation costs as much as a good one, and the bound's steps cost more than they saved.
- On 11–12 December 2026 (round GPU9) the Prony and viscosity forces were summed per node on the card, in the CPU's order, and each system's pattern was made from a kept pattern of the bodies. The bytes copied back halved on the same path, bit for bit, and a run of the setup and 12 steps took about 0.92 of its time.
- On 12 December 2026 (round SOLVE3) the creeping iterations were traced to a few nearly empty surface bricks, above all one internal-tendon brick of the brachialis with a reference stress of 315 GPa. Eliminating such bricks' nodes at every trial, and stiffening tendons just below slack, were measured and left off. Capping that tendon's stress cut the card's iterations by a third, but it changes the model: a question for the owner, the switch off.

**Next:** what runs on the CPU and what on the card, how the data moves between them, and how a run on the card is judged: [Two back ends: CPU and CUDA](back-ends.md).
