# Making the solver efficient

**The question.** The 2 kg curl of the whole arm takes thousands of Newton iterations: 8,591 in round T30's run of 15 December 2026 (kept as an experiment: it failed its contact check), 8,401 in the committed recording made on 13 December, and 24,403 in the one made on 2 December. Each iteration assembles a matrix of about twelve thousand unknowns and factorises it at least once. What makes that affordable, why does none of it change the answer, and which ideas that should have helped did not?

[From the equations to the code](equations-to-code.md) sorted the solver into exact rewritings, path choices and approximations. Every speed-up on this page belongs to the first two kinds. It may change how a balance is reached; it may not change the test a balance must pass. A speed-up that changes the path is then judged as [When two runs disagree](two-runs.md) describes, against the default's own spread.

By the end you will be able to say:

- what sparsity, reuse, keeping data on the graphics card and predicting the next shape each save;
- why each leaves the answer alone;
- what is on by default today, and which switch turns each part off;
- what was tried and measured to be no faster, with the numbers;
- where an iteration's time goes, and how fast the solver is, honestly, as of 13 December 2026.

**How cost is counted.** The machine was shared with other work throughout, at a CPU power limit of 45 W since 28 November 2026. Wall times taken under different loads do not compare, so cost is first counted in units of work. An **iteration** is one Newton step. An **assembly** builds the stiffness and forces. A **factorisation** prepares the matrix to be solved. A **line-search trial** tries one length of step. An **analysis** works out the shape of a factor before any number is put in it. Times are quoted with the round that measured them, and compared only between runs made one after the other.

Most rounds since 3 December measured a change on the curl's setup and its first 12 time steps, not on the whole curl. Each change was run in **interleaved pairs**: the code before and the code after, in turn, three or four times each, so that a change in the machine's load falls on both sides alike. The counts repeat exactly within each side; the times scatter with the load.

## What is on today

The arm's solver takes a list of **items**, named in the measuring tests' `TISSUE_PATH` (`tissue_defaults.rs`, `DEFAULT_ITEMS`). An item named with a minus sign, such as `-shift-certify`, is dropped. The parts of this page stand as follows on 13 December 2026.

| Part | Today | How to turn it off or change it | Kind | Round |
|---|---|---|---|---|
| Tangent prediction for carried moves | on | item `-predict-carry` | path choice | SOLVE1 |
| Energy test near a balance | on | items `estop=1e-6`, `balance-cap=0.01` | approximation, bounded | P16, P17 |
| Skipping shifts that cannot factorise | on since GPU7 | item `-shift-certify` | exact | SOLVE2, GPU7 |
| No stiffness formed in a line-search trial | always | none | exact | SOLVE2 |
| The back end | the CPU | `KENOMA_SOLVER=cuda`, or the desktop's Solver choice | rounding, then path | GPU1 |
| The card's exact paths: assembly, the resident matrix, contact, interfaces, viscosity, node sums | on when the card is chosen | one `KENOMA_CUDA_…` switch each ([Two back ends](back-ends.md#switching-it-on)) | exact or rounding | GPU2–GPU9 |

Six model settings changed the solver's cost in these rounds. They change the arm, not only the path, so they were adopted on the evidence of measurements and the owner's decision, not on speed:

| Model setting | Today | Switch | Round |
|---|---|---|---|
| The tendon tissue's law | the law measured in human tendon (`ToeLinearTendon`) | `TISSUE_TENDON_LAW=force` (the law before), `measured-internal` | T27 |
| The force an internal tendon carries at each station | the force of the fibres that have ended on it | `TISSUE_TENDON_FORCE=whole` | T26 |
| The smallest weight of a nearly empty cube | 0.02 | `TISSUE_MIN_FILL` | T26 |
| Each cube's share of tissue | exact (lane F1) | `TISSUE_FILL=sampled` | T30 |
| How a fleshy origin is held | at its footprint's surface | `TISSUE_ORIGIN_REACH=off` | T29, the default since T30 |
| How biceps's insertion is held | an anchor over its footprint | `TISSUE_INSERTION=nodes` | T30 |

**Built and left off**, each for a reason below: `lm-retry`, `carry-loose`, `relax=F`, `KENOMA_CUDA_PRECISION=mixed`, `KENOMA_CUDA_BRICKS=single`, `KENOMA_CUDA_PRONY_FIBRES=device`, `KENOMA_CUDA_COVER` and `KENOMA_CUDA_SHARE`, and the longer eigenvalue bound (`KENOMA_SHIFT_STEPS`, `KENOMA_SHIFT_AFTER_FAILURE`). The exact fills of lane F1 were left off until round T30. With the origins bound as before, the triceps' heads held at 120° did not come to rest with them ([A muscle from its surface](../tissue/bodies-from-surfaces.md#the-arms-bodies-exact-fractions)). With the fleshy origins held at their surface they do, and since T30 they are the default with it. In the curl's setup and 12 steps, T30's three defaults together take 1.10 of the iterations on the CPU and 0.99 on the card, and 1.20 and 1.19 of the factorisations (T30, section 7).

**Diagnostics**, which change nothing the solver computes: `KENOMA_TERM_PROFILE=1` (each term's time on the CPU), `KENOMA_CONSISTENCY` (each part's derivatives along a step, below), `KENOMA_CUDA_KERNEL_PROFILE=1` and `KENOMA_CUDA_COPY_PROFILE=1` (each kernel's time and each copy's bytes on the card), and `SOLVER_DUMP` (the state files that the bit-for-bit comparisons read).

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

The second finding was taken up by round SOLVE2 (below). The third, the creeping searches, was traced by round SOLVE3 to a fault in the model's tendons, which rounds T26 and T27 corrected ([Why the searches creep](#why-the-searches-creep)).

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
- **The bodies' share of the pattern kept (GPU, since GPU9).** Every system of a step had made its pattern afresh from every brick. The bodies' part is the same for every system of the same meshes, so it is now made once and kept, and each system adds only its own terms' couplings. The pattern is the same, slot for slot (GPU9, section 1).

**One pattern a time step (GPU, built, off).** Lane GPU5 (`reports/gpu5-blocks-and-tolerance.md`, section 2) built two options. One lays out, ahead of time, the blocks of every contact point within 1 mm of pressing (`KENOMA_CUDA_COVER`). The other lets the searches of a step share one pattern (`KENOMA_CUDA_SHARE`). Together, on the curl's setup and first 12 steps, they took the layouts from 318 to 103 and the analyses on the card from 524 to 189. The linear algebra's time per iteration fell from 49.8 to 38.2 ms. Run on one whole curl in round GPU7 (section 7), they saved about 6 % of the run, less than two runs' paths differ by, and the hold ended 0.19° below the CPU's, further than any two CPU runs had differed there. A pattern with more explicit zeros changes the factor's rounding and so the path, so they stay off.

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

**Why the answer is unchanged.** Each operation on the card was written to add the same numbers in the same order as the CPU. The curl's first 12 steps wrote the same 28 state files, to the last digit, with and without each change (GPU3, section 4.2; GPU5, section 1.3; GPU9, section 2).

## Predicting the next shape

A search costs less the closer it starts to its answer.

- **Extrapolation.** Each step starts with every free node moved on as in the step before ([Tissue and skeleton together](coupling.md#what-a-step-costs)).
- **The tangent prediction for carried moves** (default since SOLVE1). Where that start fails, the bones' move is carried in with the free nodes moved by the tangent of the stiffness ([Fast methods and what they converge to](fast-methods.md#carrying-the-free-corners-with-the-bones)).

  | The 2 kg curl | Old default | With the tangent prediction | Ratio |
  |---|---|---|---|
  | CPU, iterations (two pairs of runs) | 19,602; 17,782 | 14,505; 12,538 | 0.74; 0.71 |
  | GPU, iterations | 17,378 | 12,803 | 0.74 |
  | Steps that needed halves | 72 | 23 | |

- **Mending a prediction** (item `mend-start`, off; round SOLVE4, 24 December 2026). One cube turned inside out used to spoil the prediction for the whole arm, and four in five of those cubes hold almost no tissue (SOLVE1). With this item only such cubes are changed: each is carried along whole by its best-held corners. Moving the arm from 12° to 90°, the searches fell from 492 to 175, the iterations to 0.83 and the factorisations to 0.74 of what they were, and the settled moment changed by 0.1 %. To 110° the iterations fell to 0.77 and the factorisations to 0.70, and the moment changed by 0.7 %, less than the 1.5 % by which two runs of the unmended search differ when nothing physical is changed. It also lets the arm settle with cubes of 6 and 4 mm in brachialis, which failed without it. It is off until it has been checked on the CPU.

- **The energy test near a balance.** Stopping once a step promises less than 10⁻⁶ J, below 1 N, saved a third of the Newton steps of the curl's first 12 time steps, for answers within 0.0001° and 0.004 N·m of the force test's ([Steps near a saddle](saddles.md#what-the-arms-searches-do)). This one is an approximation, and [From the equations to the code](equations-to-code.md#when-a-search-stops-the-tolerances) gives its bound.

**Why the answer is unchanged.** A prediction changes where a search starts. Every search still ends at the same test. Because the arm can balance in more than one shape, a new start can end in another balance of the same test, so SOLVE1 judged the tangent prediction on six whole curls before making it the default (SOLVE1, section 3).

## Skipping work that cannot change the answer

Round SOLVE2 (3 December 2026) took out two kinds of wasted work without changing a single bit of the result. Both were checked the same way: the curl's setup and first 12 steps on the CPU wrote the same 28 state files, byte for byte, as before.

- **Shifts that cannot factorise.** Half the factorisations failed (2,251 of 4,562 over the setup and 12 steps). Which shift works is decided by the stiffness's lowest eigenvalue, and a cheap upper bound on it (a **Rayleigh quotient**, improved by a few preconditioned steps from the last iteration's estimate) proves most of the failing shifts too small before they are tried. The option `shift-certify` made 3,474 factorisations against 4,562 (0.76) and 1,163 failed ones against 2,251; in the 12 steps of the curl 0.69 of the factorisations. The bound costs about three solves and four matrix products an iteration, so on the CPU the time saved is smaller than the count (the 12 steps' factorisation time 71–63 s against 89 s). It was off until it had been timed on the card; round GPU7 made it the default (9 December 2026), the curl's setup and 12 steps on the card ending at the same angle and moment to every printed digit as without it.
- **Stiffnesses nobody reads.** A line-search trial needs only the energy and the forces, yet every material point still formed its 9 × 9 stiffness and threw it away. The material laws now form it only when asked; the card's kernels already did.

A profile of the CPU's evaluations (`KENOMA_TERM_PROFILE=1`) shows where an assembly's time goes on the first balance: the twenty sliding interfaces between muscles 41 % (4.65 ms each with their stiffness, 0.23 ms without), the bricks 18 %, the Prony matrix 12 %, everything else together under a third. The interfaces are the next target on the CPU; on the card, round GPU6 moved those on held pairings ([Two back ends](back-ends.md)) (SOLVE2, section 3).

Round GPU8 later measured how much a stronger bound could still save on the card. There a failed factorisation costs as much as one that succeeds, and every longer bound cost more in solves than it saved (the table below).

## Many threads, one order

The CPU back end assembles bricks on eight threads (the runs used `RAYON_NUM_THREADS=8`); in GPU1's measurement the contact between bodies still ran on one thread (section 1.2). On the CUDA back end the CPU's remaining terms run in groups side by side (GPU2, section 1.1). Each thread forms its own part, and the parts are added in a fixed order. So the result does not depend on which thread finished first: three CPU runs of the curl's setup and first 12 steps were identical to the last digit (GPU1, introduction).

## What was tried and did not help

Each of these was built, measured and left off. A speed-up is adopted only when it beats the run-to-run scatter of the counts, about ±10 % between curls that differ by nothing physical (SOLVE1, section 2.1).

| Idea | What was measured | Round |
|---|---|---|
| **32-bit factor, refined in 64 bits** (mixed precision, `KENOMA_CUDA_PRECISION=mixed`) | The 32-bit factorisation was 1.68 times faster (9.6 against 16.1 ms), but each solve needed 5.2 refinement steps on average and 13 % fell back to a 64-bit factor, so solves took 10.2 ms against 1.2. The setup and 12 steps took 578 s against 297 s: **about twice as slow.** | GPU3, section 5 |
| **Reusing a factor for a step or two** (chord steps) | 5,220 chord steps were added to the curl, and no assembly or factorisation was saved (13,704 assemblies against 13,807). | SOLVE1, section 2.4 |
| **Raising the shift sixteenfold instead of halving a poor step** (`lm-retry`) | Line-search trials fell by 26 %, but the curl took 13,106 iterations against 12,803 and 8 % more factorisations: about 1 % net, inside the scatter. | SOLVE1, section 2.2 |
| **Searching the halfway shapes of a carried move only to 1 N** (`carry-loose`) | 13,942 iterations against 12,803: inside the scatter. | SOLVE1, section 2.3 |
| A 32-bit factor on the card, on saved matrices | 1.3 times faster, with refinement still to pay. | GPU1, section 1.3 |
| Remembering the last shift that worked | 0.74 of the modelled time over 12 steps; 1.17 times *slower* over the whole curl. | round P3, in [Fast methods](fast-methods.md#the-simulators-own-speed-ups) |
| Letting time steps grow where the motion is slow | 22 % fewer steps, 13 % more Newton steps; 1.17 times slower. | round P3, same table |
| A pattern that anticipates new contact blocks' neighbours | No fewer patterns (254 against 245), 30 % more blocks laid out. | GPU3, summary; SOLVE1, section 1.2 |
| Multigrid steps instead of the factorisation | Four times the factorisation's time on the first balance, ending in another balance. | [Fast methods](fast-methods.md#carrying-the-free-corners-with-the-bones) |
| **The bricks' stiffness formed in 32 bits on the card** (`KENOMA_CUDA_BRICKS=single`), the forces and energy still in 64 | The bricks' kernel took 0.70 against 1.18 ms, the Prony laws' 1.48 against 1.45 ms, and the less exact matrix took 4 % more iterations over the setup and 12 steps (1,838 against 1,766): **no gain.** | GPU7, section 4 |
| **One pattern a time step** (`KENOMA_CUDA_COVER`, `KENOMA_CUDA_SHARE`) | About 6 % of a whole curl saved, less than the paths' scatter; the hold 0.19° below the CPU's: **left off.** | GPU7, section 7 |
| **The Prony term's scaled fibre laws on the card** (`KENOMA_CUDA_PRONY_FIBRES=device`) | It removes 5.5 GB copied up and 2.1 GB back over the setup and 12 steps. But the card's `exp` differs from the CPU's in the last place, so the path changes: 1,618 iterations against 1,572, step 12 0.0005° from the default. Its one run, at a higher load, could show no gain: **left off.** | GPU9, section 4 |
| **A stronger bound before the shift ladder** (`KENOMA_SHIFT_STEPS`, `KENOMA_SHIFT_AFTER_FAILURE`: more of its eigenvalue steps, before the ladder or after a failed shift) | Forty steps would rule out 733 of the 946 failed factorisations of the setup and 12 steps, none beyond the shift taken, but a step costs about 1.7 ms on the card and a failed factorisation 15.7 ms. With 8–20 steps, or 4–16 more after a failure, 70–185 fewer failures saved 0.8–3.1 s and the added solves cost 2.0–7.1 s, the result unchanged to the bit: **no gain.** | GPU8, section 2 |
| **Solving the nodes of nearly empty bricks on their own at every trial** (`relax=F`, **nonlinear elimination**) | The nodes held only by bricks filled less than 2 % were moved, at every shape the line search tried, to where their own bricks balance them. Those small problems leave out the contact, damping and inertia that also act on the nodes, so the first balance failed outright; kept within the step's own move and with the plain shape tried as well, it still needed more iterations than the default: **left off.** | SOLVE3, section 4.1 |
| A tendon's taut stiffness used just below its slack length (an experiment) | The forces and the balance are unchanged, only the matrix. Within 0.5 % below slack: the first balance took 435 iterations against 356, the turn 428 against 553, and the second step of the 12 stalled: **not kept.** | SOLVE3, section 4.2 |
| **A different smallest weight for nearly empty cubes** (`BodySettings::min_fill`, the finite cell method's α; 0.02 by default) | The 12 steps on the card with the internal tendons' new force: 1,129 iterations at 0.005, 664 at 0.01, 499 at 0.02, 493 at 0.05 and 496 at 0.1. Above 0.02 nothing is saved and step 12 moves by up to 0.017°, because the added weight is tissue the cubes do not hold: **left at 0.02.** | T26, section 7.4 |

**Why 32 bits did not pay.** A refined solve gains digits only while the matrix's **condition number** times the 32-bit rounding error, 6 × 10⁻⁸, is below one; refinement of this kind is guaranteed to converge only up to a condition number of about 10⁸ ([Carson and Higham 2018, Table 9.1](../appendix/sources.md#carson-higham-2018)). Estimated on 27 of the curl's own matrices, the condition numbers ran from 1.0 × 10⁴ to 2.4 × 10⁹, with a median of 6.6 × 10⁶ (GPU3, section 3). Half the matrices sit near the limit and the worst far beyond it. A 16-bit format, with a rounding error of about 10⁻³, cannot serve at all.

**Why chord steps did not pay.** A chord step reuses the last factor with new forces. After a step that has halved the force, such a step seldom halves it again on these matrices, so the full Newton step is still needed and the chord step is added, not substituted (**judgement**, SOLVE1, section 2.4).

## Why the searches creep

Round SOLVE3 (12 December 2026) asked where the iterations go rather than how to make each one cheaper. In the 12 steps on the CPU, 545 of 889 iterations moved no node more than 0.1 mm and left the largest force where it was. 228 iterations accepted less than 1/128 of their step, and they used two thirds of the line search's trials (SOLVE3, section 2). The factorisations are not where most of this goes: never failing one would save at most about 4 % of the CPU's time and 7 % of the card's.

**A new diagnostic.** A **consistency check** compares the forces with the energy's slope, and the stiffness with the forces' slope, along each Newton step, part by part (`KENOMA_CONSISTENCY`). The assembled derivatives are right to a median 3 × 10⁻⁸. But on the scale of a micrometre the energy is not smooth in a few bricks, and one dominated. It was a brick of the brachialis's internal tendon, filled 0.002 % and counted as 2 %, the smallest weight. Its tendon had a reference stress of 315 GPa, against at most 96 MPa in every tendon brick of the arm but one other of the brachialis. The tendon carries nothing below its slack length and is very stiff above it, and this brick's points sat at slack. In 86 of the 105 checks where the system's curvature a micrometre along the step was off by more than 1 %, the brachialis was the cause (SOLVE3, section 3).

**The cause was in the model, not the solver.** The tendon's stress then was the muscle's whole peak force over the internal tendon's cross-section in each station, and that station's cross-section was a sliver. To size what the brick cost, SOLVE3 built a switch that capped the stress, off by default. At 10⁸ Pa it touched only that brick and one other of the brachialis (853 MPa). In three interleaved pairs on each back end, the 12 steps took 0.63 of the iterations and a third of the line search's trials on the card (481 against 767), and half the iterations and a fifth of the trials (439 against 889) on the CPU. But step 12 moved by about a thousandth of a degree, more than the two back ends differ by, and the surface by up to 2.5 mm (SOLVE3, section 4.3). A cap changes the arm's answers, so it was put to the owner. The owner rejected both a cap and a floor on the cross-section as patches, and the switch was removed in round T26.

**Round T26 (12 December 2026)** found the stress was wrong for two reasons, and corrected both ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles)):

- **The force.** In a **pennate** muscle the fibres end on the tendon one after another, so the tendon carries little near its tip and the whole force only where it leaves the belly. Each station's force is now that of the fibres that have ended before it, traced through the model's own fibre field.
- **The cross-section.** The sliver brick lay where the internal tendon joins the tendon of insertion, and whole cubes of both reach across that station. The cross-section now counts all the tendon tissue in the station's slab.

The largest internal-tendon stress became 10.9 MPa, with no value limited. In three interleaved pairs on each back end, the 12 steps took **0.65 of the iterations and 0.30 of the line-search trials on the card** (499 against 767; 1,050 against 3,453), and **0.48 of the iterations and 0.22 of the trials on the CPU** (427 against 889; 1,012 against 4,581) (T26, section 5.2). Step 12 moved by about a thousandth of a degree and a hundredth of a newton-metre, as the cap had moved it. The diagnostic flagged 37 of 411 checks instead of 105 of 600, and the brachialis was never the part most off; the interfaces between muscles, sliding or touching, were, in 29 of the 37.

The curl was recorded again with T26's rule on the CPU. It took 10,436 Newton iterations against GPU7's 14,984 (0.70), and 18,161 factorisations against 24,677 (0.74); its steps took 8,803 s against 9,711, on a busier machine. Part of that was the curl itself changing: its bodies needed more activation for the same elbow moment, and the path strayed further from the target late in the move (T26, section 8). The same curl with the old rule, on the same code and binary, took GPU7's 14,984 iterations and 24,677 factorisations exactly, so these ratios compare like with like.

**A stiffness that does not depend on force** (round T27, the default since 13 December 2026). Under T26's rule a station's stiffness still followed its force over its area, so stations where few fibres had ended became up to 3.3 times as compliant in the brachialis. Round T27 gave every tendon cube the law measured in human tendon instead ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles)); `TISSUE_TENDON_LAW=force` switches back. T26's force by station is kept, to report each station's stress, but it no longer sets any stiffness.

- **Cost.** In three interleaved pairs on each back end, the 12 steps took 5 % more iterations and 2–5 % fewer factorisations, and the turn to 20° took 0.65–0.69 of the iterations (T27, section 4).
- **The diagnostic.** It flags 28 of 363 checks (7.7 %, against 9.0 %; T27, section 4.1).
- **ECRL's insertion brick.** The long radial extensor's 95.8 MPa insertion brick is no longer the most frequent place where a rejected step's excess sits.
- **The whole curl.** Recorded again with it on the CPU, the curl took 8,401 Newton iterations against T26's 10,436 (0.80) and 15,655 factorisations against 18,161 (0.86); its steps took 3,666 s, with less other work on the machine than T26's 8,803 s. Part of that is the curl itself changing: the path strays less late in the move (1.53° against 3.34°) and the hold needs less activation (T27, section 9).

**The nearly empty cubes.** 681 of the arm's 4,641 cubes hold less than 2 % tissue and are weighted as if they held 2 % (695 of 4,614 with lane F1's exact fills). That floor adds 4.24 cm³, 0.59 % of the bodies' 718.1 cm³ of tissue (4.37 cm³, 0.61 %, with the exact fills). T26 printed 0.49 % of 1,045.8 cm³: its census multiplied the 3 mm cubes of extensor carpi radialis brevis by an 8 mm cube's volume (F1, section 2). The floor sets the stiffness of every node that only such cubes hold. In the rejected steps, the brick whose energy rose most was filled less than 2 % in 103 of 164 cases on T26's model (T26, section 7) and in 69 of 147 under the measured tendon law (T27, section 4.1). The floor was tried as a setting (`BodySettings::min_fill`) on the card. At 0.5 % the 12 steps took 2.3 times the iterations, and at 1 % 1.3 times. At 5 % and 10 % they took no fewer (493 and 496 against 499), and step 12 moved by up to 0.017°, because the added weight is tissue that is not there. So 2 % stays. Tying the outer corners to whole cubes beside them, the method already in use, reaches only 64 % of the arm's cubes, because these muscles are thin. A penalty on the gradient's jump across the faces of cut cubes, the **ghost penalty**, is the remedy not yet tried.

## Where the time goes now

Three measurements, each on the code of its day.

**On 3 December (GPU5), the setup and 12 steps**, on the model with ten tissue bodies (GPU5, section 5.1):

| Per Newton iteration of the 12 steps | CPU | CUDA back end |
|---|---|---|
| Whole iteration | 587 ms | 386–409 ms |
| Assembly, each | 213 ms | 160–187 ms |
| Line-search trial, each | 36.5 ms | 16.4–17.4 ms |
| Factorisations | 81 ms (2.19 of 37 ms) | 37–40 ms (2.19 of about 18 ms) |
| The CPU's own terms on the CUDA path, above all the sliding interfaces | | 132–164 ms |
| The card's brick and Prony responses | | 77–80 ms |

On the CUDA back end the largest part was then not on the card at all. The interfaces between muscles took 25.5 s of the 26.3 s of the CPU's terms on the first balance, about 97 % (GPU5, section 5.2): a third of a GPU iteration. Round GPU6 found that third was a single sliding interface on held pairings, whose time eight threads could not share, and moved every interface law on held pairings to the card (GPU6, sections 1 and 2). An iteration of the 12 steps then took 251 ms against 389 ms just before, and the CPU's terms 8 % of the run instead of 41 % (GPU6, section 4).

**On 9 December (GPU7), the whole curl on the card** (GPU7, section 8):

| Part of the card's curl, 2,367 s in all | Time | Share |
|---|---|---|
| Every kernel on the card | 566 s | 24 % |
| cuDSS: analyses, factorisations and solves | 135, 384 and 61 s | 25 % |
| The CPU's held planes and pressure updates | 109 and 166 s | 12 % |
| The CPU's other phases: the work before the responses, the terms and sums, the contact plans | 147, 96 and 104 s | 15 % |

The card was busy 52 % of the time. Per iteration that is about 38 ms of kernels, 26 ms of factorisations and 40 ms of the CPU's phases between them. No one part dominates, so a further factor needs all three. Round GPU8 then took the planes and pressure updates from 275 to 101 s of the same curl, on the same path to the bit (GPU8, section 6).

**On 12 December (GPU9), the setup and 12 steps on a quiet machine** (GPU9, section 3, the one pair at a load of 3–4): 1,572 iterations in 194.9 s, **124 ms an iteration**. The card's kernels took 58.1 s and cuDSS 63.4 s, of which 15.7 s were failed factorisations; the card was busy 65 % of the time.

## The speed so far

Every figure below was measured at 45 W on a shared machine, each CPU and GPU pair one after the other. Ratios of time per iteration are the fairer comparison, because two runs of the same curl take different paths and so different numbers of iterations. The last two rows are changes to the model, not to the solver; they are here because they changed the counts.

| Date, round | What changed | Time per iteration, CPU against CUDA | Whole curl or run, CPU against CUDA |
|---|---|---|---|
| 30 Nov, GPU1 | Factorisation on the card | 460 against 260 ms, one balance (1.8×) | curl's steps 8,929 against 8,616 s (1.04×) |
| 30 Nov–1 Dec, GPU2 | Bricks and assembly on the card | 440 against 212 ms (2.1×) | 9,902 against 3,940 s (2.5×) |
| 1 Dec, GPU3 | Matrix kept on the card; fibre laws there | 385 against 208 ms (1.85×) | 6,851 against 4,195 s (1.6×) |
| 1 Dec, GPU4 | Contact on the card | 351 against 193 ms (1.8×) | 7,529 against 4,087 s |
| 2 Dec, SOLVE1 | Tangent prediction: 0.71–0.74 of the iterations on both back ends | | CPU steps 8,070 → 5,712 s on average (0.71); GPU 3,440 → 2,776 s (0.81) |
| 3 Dec, GPU5 | Blocks between bodies kept on the card; ten bodies | 587 against 386–409 ms, 12 steps (1.4–1.5×) | |
| 3 Dec, SOLVE2 | Shifts that cannot factorise skipped (`shift-certify`, then off); trials without the material stiffness | 0.76 of the factorisations on the CPU, the same iterations | |
| 3 Dec, GPU6 | The interfaces on held pairings on the card | 587 (GPU5's CPU run) against 251 ms, 12 steps (2.3×) | setup and 12 steps, GPU: 670 → 399 s |
| 9 Dec, GPU7 | Brick kernels sharing a brick's work; the viscosity on the card; the contact list merged; `shift-certify` on | 648 against 160 ms, the whole curl (4.05×) | curl's steps 9,711 against 2,257 s (**4.3×**) |
| 10 Dec, GPU8 | The CPU's planes and pressure updates cut; only the contact list's changed parts copied; the failed factorisations measured | 211 ms an iteration on the card at a load of 13–22 (GPU7: 160 ms at 3–12), the same path to the bit | setup and 12 steps, three interleaved pairs: median 0.94 of the time before; the curl's planes and updates 275 → 101 s |
| 12 Dec, GPU9 | The Prony and viscosity node sums, the volume ratios and the aggregates' vectors formed on the card; the bodies' pattern kept; the bytes copied back halved | 131 → 124 ms an iteration on the card at a load of 3–4, the same path to the bit | setup and 12 steps, four interleaved pairs: median 0.92 of the time before |
| 12 Dec, T26 | The internal tendons' force from the fibres that have ended, over the tendon's whole cross-section (a model change; the curl recorded again) | 12 steps: CPU 889 → 427 iterations, card 767 → 499 | setup and 12 steps, three interleaved pairs each: the card's 12 steps a median 0.69 of the time, the CPU's 0.36 at a scattered load (0.21–0.83); the CPU's whole curl 14,984 → 10,436 iterations, its steps 9,711 → 8,803 s |
| 13 Dec, T27 | The tendon tissue's own law, from measured human tendon (a model change, the default; the curl recorded again) | 12 steps: CPU 427 → 449 iterations, card 499 → 525; factorisations 760 → 746 and 885 → 845 | setup and 12 steps, three interleaved pairs each: the turn to 20° 0.65–0.69 of the iterations; the moves to 88° and 103° 0.76 and 0.87; the CPU's whole curl 10,436 → 8,401 iterations (0.80) |
| 15 Dec, T30 | Fleshy origins at their surface, exact fills and biceps's anchored insertion (model changes, the defaults; the curl run again, failing its contact check, so not committed) | 12 steps: CPU 449 → 495 iterations, card 525 → 520; factorisations 746 → 897 and 845 → 1,007 | interleaved pairs (2 on the CPU, 3 on the card), deterministic; the CPU's whole curl 8,401 → 8,591 iterations (1.02), 15,655 → 16,411 factorisations (1.05) |

So, honestly, as of 15 December 2026:

- **The last whole curl on both back ends** was GPU7's, on 9 December. The card ran the curl's steps in 2,257 s against the CPU's 9,711 s: **4.3 times as fast**, 160 against 648 ms an iteration.
- **Since then the card's code is faster on the same path.** Rounds GPU8 and GPU9 each took a few per cent off the setup and 12 steps (medians 0.94 and 0.92 of the time before), without changing a bit of the answer.
- **The model changed three times since** (T26, T27 and T30), and the curl was run again each time, on the CPU only (T30's run failed its contact check and is kept as an experiment; the committed recording is T27's). On today's model the CPU's curl takes 8,591 iterations (T27's model 8,401), against GPU7's 14,984 and tissue round 23's 24,403. Part of that fall is the solver (the tangent prediction, the skipped shifts) and part the model (the tendons), and the counts do not separate them. The card has not run the whole curl since GPU8 (10 December), so there is no whole-curl ratio on today's model.
- **Ten times, the owner's aim, is not reached.** It needs an iteration of about 65 ms. On a quiet machine an iteration on the card takes 124 ms (GPU9, section 3), with the kernels, the factorisations and the CPU's phases each a large share.

The model grew between rounds (a tenth body, a fascia, a filler, the forearm freed, the tendons' laws), and each base's CPU run was made at its own load. So the rows are a history of the solver on a changing arm, not one curve.

## What this page leaves out

- **A quiet machine.** Every wall time here was taken while other work ran. Counts compare across rounds; seconds compare only within a row.
- **A whole curl on the card on today's model.** The card was last run on the whole curl on GPU8's code and GPU7's model. Rounds since were judged on the setup and 12 steps, or recorded on the CPU only.
- **The looser force tolerance.** Proposed by SOLVE1 and listed by GPU5 with its five curls, it has not been measured (GPU5, section 3).
- **The covering options, settled.** They were run on one whole curl each way (GPU7, section 7); several runs each way would be needed to say more.
- **The ghost penalty.** The one remedy for the nearly empty cubes not yet tried (T26, section 7.4).
- **Several runs at once on one card.** Independent runs could share the card, each with its own threads (GPU2, section 5, item 6); not built.

## Summary

- Every speed-up is an exact rewriting or a path choice: it may change how a balance is reached, never the test it must pass.
- On by default today: the tangent prediction for carried moves, the energy test near a balance, and `shift-certify`, which skips shifts that cannot factorise; trials never form the stiffness. The CUDA back end is chosen with `KENOMA_SOLVER=cuda` or the desktop's Solver choice; each of its exact paths has its own switch.
- Sparsity keeps about a million of 140 million possible numbers; the elimination order keeps fill-in low; reusing analyses, orders, shifted matrices and the bodies' pattern avoids repeating the expensive part.
- Keeping the matrix and the forces on the card cut what is copied back from about 21 MB to about 7 MB an iteration, and saved almost no time: the copies were never the cost.
- The tangent prediction cut the curl's iterations, assemblies and factorisations by about a quarter on both back ends.
- 32-bit factors refined in 64 bits made the run about twice as slow, because the curl's matrices have condition numbers up to 2.4 × 10⁹. Chord steps, a larger-shift retry, loose intermediate searches, a 32-bit stiffness, one pattern a step, a stronger shift bound and nonlinear elimination were measured and left off.
- The searches crept because one internal-tendon brick of the brachialis had a reference stress of 315 GPa, a fault of the model. Round T26 derived each station's force from the fibres that have ended on it, over the tendon's whole cross-section, with no cap or floor; round T27 gave every tendon cube the stiffness measured in human tendon. With both, the 12 steps take about half the CPU's iterations and two thirds of the card's of SOLVE3's base, and the CPU's whole curl 8,401 iterations.
- As of 9 December 2026 (round GPU7) the whole default curl ran 4.3 times as fast on the card (2,257 against 9,711 s for its steps), with the same claim and contact checks. GPU8 and GPU9 took a further few per cent each on the same path. On a quiet machine an iteration takes 124 ms; ten times needs about 65 ms.

**Next:** what runs on the CPU and what on the card, how the data moves between them, and how a run on the card is judged: [Two back ends: CPU and CUDA](back-ends.md).
