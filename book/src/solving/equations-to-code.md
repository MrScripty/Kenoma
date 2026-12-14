# From the equations to the code

**The question.** The chapters before this one write the arm as mathematics: energy laws, balance equations, contact rules and steps through time. The program does not solve those equations in the form they were written. It minimises one function, folds some unknowns into others, adds stiffness that is not there, shortens its own steps and guesses ahead. What does it actually compute, and why is that the answer the equations ask for?

The short answer is that the program changes how it walks to the answer, and keeps fixed what counts as the answer. Every time step ends at a shape whose unbalanced forces, worked out exactly from the energy, pass a stated test. Most of what the code does differently from the page changes only the walk. A few things change what is solved, and each of those has a tolerance and a check.

By the end you will be able to sort every part of the solver into one of three kinds:

- **exact rewritings**, which give the same answer to the rounding of the arithmetic;
- **path choices**, which change the route to a balance but not the test it must pass;
- **approximations**, which change the answer by a bounded amount.

For each approximation you will be able to name its tolerance and the check that holds it.

Every number on this page is quoted from a round's report, named beside it. The rounds ran between 13 November and 13 December 2026 on models that changed in between, so the numbers show sizes, not today's digits.

## One time step is one minimisation

[Finding the shape that balances](../tissue/equilibrium.md) wrote balance as the lowest point of a potential, $\Pi = E - \sum \mathbf{f}_n \cdot \mathbf{x}_n$. [When tissue's own inertia matters](inertia.md) showed that a time step with mass has the same form, with one more term: a bowl centred where the nodes would coast, as steep as the mass divided by the square of the step. The rules for viscosity, the Prony series and the fibres' speed each add a term built over the step. So the code does not advance the tissue's equations of motion term by term, as a textbook rule for a differential equation would. **It turns each time step into one function of the nodes' positions at the end of the step, and finds that function's lowest point.**

This rewriting is **exact**. The stepping rule's equation for the end of the step and the condition "the gradient of the step's potential is zero" are the same equation; that the lowest point of such a potential obeys Newton's law is among the [proved properties](../appendix/proofs.md), for one coordinate on a spring ([Gast et al. 2015](../appendix/sources.md#gast2015-optimization-integrator)).

The stepping rule itself is an **approximation** of the motion, as every rule in [Stiff equations and implicit steps](stiff-steps.md) is. The arm's tissue is stepped by the Bossak rule with $\rho_\infty = 0.5$ at 5 ms, which removes vibrations too fast for the step on purpose. What it removes is booked as its own line of the [energy ledger](energy-ledger.md), the **numerical loss**. Over the six whole curls of round SOLVE1 (`reports/solve1-fewer-iterations.md`, section 3) that line read 0.75 to 1.58 J, against 12.8 to 13.3 J put in by the muscles.

The skeleton is stepped beside the tissue by velocity Verlet, and the tissue is solved once per step at a pose fixed in advance ([Tissue and skeleton together](coupling.md)). That too is an approximation: the fibres see the speed of the middle of the step, half a step late. The check is the work balance: the skeleton's gain in energy against the work done on it by the tissue, the line muscles and the joint's damping. In every curl of SOLVE1, and of the four GPU rounds before it, it closed to 0.0001 J; in the curls recorded since, to 0.0002 J (GPU7, section 1; T26, section 8; T27, section 9).

## Assembly: the energy, its slope and its curvature

At a trial shape the code works out three things: the potential, its gradient (the unbalanced forces, sign reversed) and its second derivative (the stiffness matrix $K$). This is **assembly**. Each brick is visited at its eight sample points, as [Cutting a body into bricks](../tissue/elements.md) described, and every other term (contact, ties, sheets, interfaces, weight, inertia) adds its own share. The sums are formed in a fixed order, so a run on one machine repeats to the last digit: three CPU runs of the curl's setup and first 12 steps wrote identical files (lane GPU1, `reports/gpu1-cuda-solver.md`).

The forces are the exact derivatives of the energy the chapters write down. That matters more than anything else on this page, because **the forces decide where the search stops.**

The stiffness need not be exact, and in one place it is not. The stiffness of the transversely isotropic part of the muscle matrix's Prony law is formed by central differences of its stress, with a step of 10⁻⁶ (lanes GPU1 and GPU2, `reports/gpu2-cuda-assembly.md`, section 2.1). An inexact stiffness gives a slightly different Newton step. The forces the step is judged by are untouched, so this is a **path choice**, not a change of answer.

## Nodes that follow other nodes: the $E^\mathsf{T} K E$ reduction

A body built [from its surface](../tissue/bodies-from-surfaces.md) has cut bricks at its skin, and many of their corners lie outside the tissue. Left free, they slide and the body loses pull, so the arm **ties** them: each outer corner's position is the trilinear interpolation of a whole brick nearby, carried on outward ([Badia, Verdugo and Martín 2018](../appendix/sources.md#badia2018-aggregated-unfitted); the [aggregate](../accuracy/stress.md) of that brick and its tied cut bricks). In symbols, for an outer node $b$ tied to the corners $a$ of its root brick,

$$ \mathbf{x}_b = \sum_a \varphi_a(\mathbf{X}_b)\,\mathbf{x}_a $$

where $\varphi_a$ are the root brick's weights evaluated at the outer node's reference position $\mathbf{X}_b$. In words: a tied node goes wherever the whole brick beside it, stretched on, would put it.

Collect the free nodes' coordinates in a list $u$. Every node's position is then $x = E\,u$, with $E$ a fixed matrix of these weights (and of ones for the nodes that are free). The search works over $u$ only. By the chain rule, the gradient over $u$ is $E^\mathsf{T} g$ and the stiffness is

$$ K_u = E^\mathsf{T} K\,E $$

In words: forces on a tied node are handed to the corners it follows, in the same shares; and the stiffness between two free corners collects every path by which their moves reach each other through tied nodes. The rule needs no second-derivative term, because $E$ does not change with the shape.

This is an **exact** rewriting. It is the paper's system matrix $E^\mathsf{T} A E$ applied to node positions, and the code's module says where it departs from the paper. Its check is bit-level: a system of several bodies sums each body exactly as the body alone does, to the last digit (`tissue_extension` test); and the GPU's reduction plan is the CPU's, part for part, in the same order (`reports/gpu2-cuda-assembly.md`, section 2.1).

## Solving each step: sparse Cholesky

Each Newton step needs $K_u\,d = -g$ solved ([Solving many equations at once](linear-systems.md)). On the desktop it is solved by sparse **Cholesky factorisation**: by faer on the CPU, in an approximate-minimum-degree order ([faer 0.24](../appendix/sources.md#faer-0.24)), or by NVIDIA's cuDSS on a graphics card ([cuDSS 1.0](../appendix/sources.md#cudss-1.0)). Both work in 64-bit numbers.

Elimination is **exact up to rounding**. Measured on matrices saved from the curl's first balance (11,844 unknowns), each solve left a residual of 1.6 to 6.7 × 10⁻¹³ of the right-hand side, and the two libraries' answers differed by 1.0 to 3.1 × 10⁻¹³ (lane GPU1, section 2.2). The order in which unknowns are eliminated changes only which roundings are made.

The factorisation also answers a yes-or-no question. It fails exactly when the matrix is not positive definite, and both libraries report that failure. The next section depends on it.

In the browser, where the book's laboratories run, the same step is solved by conjugate gradients with a corner-by-corner preconditioner, stopped where they meet a downward curvature. That is a different route to each step, used only for the laboratories' small bodies.

## Shifts that keep the matrix bowl-shaped

Far from a balance the stiffness often curves downward in some direction ([Steps near a saddle](saddles.md)), and a Newton step taken with it can point uphill. The arm's searches therefore never factorise $K$ as it stands. Each iteration solves

$$ (K + \sigma I)\,d = -g, \qquad \sigma = 100\ \text{N/m} \times \frac{|r|}{|r_0|} $$

where $|r|$ is the largest unbalanced force now and $|r_0|$ the largest at the search's start. In words: pretend each coordinate is held by a spring of stiffness $\sigma$, and weaken that spring as the forces shrink. This is a **Levenberg–Marquardt shift** (`lm=100` in `tissue_defaults.rs`).

The steps, as `newton.rs` takes them:

1. **Try a shift.** The first try multiplies $\sigma$ by a quarter of the factor it had to be raised by last time in this search, or by one if that is less.
2. **If the factorisation fails, raise the shift fourfold.** Up to four tries are made.
3. **If all four fail, fall back.** The step is solved with the **repaired stiffness**, each brick's downward curvature set to zero ([Teran et al. 2005](../appendix/sources.md#teran2005-quasistatic)), plus the shift.
4. **Refine the step.** Up to 40 iterations of conjugate gradients on the exact $K$ improve it, stopping at the first downward direction they meet.

The result always points downhill.

This is a **path choice**. The shift changes the matrix the step is solved with, never the forces or the test. As the forces fall the shift falls with them, so the last steps of a search are nearly Newton's own. The balances reached are true minima: of 38 probed on the arm, 36 curved upward in every direction and the other two were flat to within 0.1 N/m (an earlier round, quoted in [Finding the shape that balances](../tissue/equilibrium.md)).

The price is paid in work. On the 2 kg curl, before the skipped shifts below, 57 % of the shifted factorisations failed and were tried again, about 2.2 factorisations an iteration (SOLVE1, section 1.2).

**Skipping shifts that cannot work** (SOLVE2; the item `shift-certify`, on by default since round GPU7, 9 December 2026, and dropped with `-shift-certify`). A shifted matrix $K + \sigma I$ factorises exactly when $\sigma$ is larger than minus the lowest eigenvalue of $K$, so which try succeeds is decided by that one number. Any vector $x$ gives an upper bound on it, the **Rayleigh quotient** $x^\mathsf{T} K x / x^\mathsf{T} x$ ([Golub and Van Loan 2013](../appendix/sources.md#golub-van-loan-2013)). Before factorising, the search improves the last iteration's estimate of the lowest mode with a few cheap steps (each one product with $K$ and one solve with the last factor; [Knyazev 2001](../appendix/sources.md#knyazev-2001)) and skips every shift the bound proves too small, with a margin far above rounding. The shift taken is the same, so the step is the same to the last bit: the setup and 12 steps of the curl wrote the same 28 state files, byte for byte, with 0.76 of the factorisations and half the failed ones (SOLVE2, section 1.3); on the card the same 12 steps ended at the same angle and moment to every printed digit (GPU7, section 2). This is an **exact rewriting**.

## The line search

A Newton step can still overshoot. The code tries the full step, then halves it, up to 40 times, and accepts the first length at which two things hold. The potential must have fallen by at least 10⁻⁴ of what the slope promised for that length, the **sufficient-decrease** test ([Boyd and Vandenberghe 2004, section 9.2](../appendix/sources.md#boyd-vandenberghe-2004)). And no brick may be turned inside out.

Near a balance the potential, a sum of thousands of brick energies of both signs, cannot resolve a change smaller than about 10⁻¹² of its own size. There the step is judged by its slope instead, which is worked out from the forces and keeps its accuracy: the step is accepted when the slope along it has at least halved (`newton.rs`).

The line search is a **path choice**. It decides how far each step goes, not where the walk must end. It does cost work: in SOLVE1's profile of the curl, 16 % of the iterations accepted a step under 0.01 of full length that left the force where it was, and those iterations used 55 % of all line-search trials (section 1.2). Round SOLVE3 traced most of that creeping to the model, not the search: one brick of a tendon far stiffer than tendon, which rounds T26 and T27 corrected ([Why the searches creep](efficiency.md#why-the-searches-creep)).

A trial needs only the energy and the forces, so since round SOLVE2 no trial forms the stiffness. That is an **exact rewriting**: the material laws give the same energy and forces, bit for bit, with or without their stiffness (`material.rs`, `the_response_without_stiffness_is_the_same_bit_for_bit`).

## When a search stops: the tolerances

Here the first **approximation** of the solver proper enters, and it is deliberate. A search stops in one of two ways:

- **The force test.** No free coordinate carries more than 10 mN of unbalanced force.
- **The energy test.** Once the largest unbalanced force is below 1 N, the search may stop when its next step promises to lower the potential by less than 10⁻⁶ J, provided no node is pushed by more than 1 % of the pull of the weakest active muscle (`estop=1e-6`, `balance-cap=0.01`). On the curl that 1 % is about 0.14 to 0.5 N ([Steps near a saddle](saddles.md)).

So the answer of each step is a shape within a stated distance of the exact balance, not the balance itself. How far is that, in what the arm does?

- **Measured on 12 steps.** The default stops about 1 × 10⁻³° of elbow angle from the fully converged path after 12 steps (round P20, quoted in SOLVE1, section 1.3). The energy test's answers lay within 0.0001° and 0.004 N·m of the force test's alone ([Steps near a saddle](saddles.md)).
- **Measured where it stops.** On the curl the energy test ended 394 searches with a median of 50 mN left (90th percentile 134 mN, largest 221 mN; SOLVE1, section 1.3).
- **Against the curl's own spread.** Whole curls that differ only by a change of 10⁻⁵ in the shift lie 0.27 to 0.90° apart (SOLVE1, section 3). The stopping test controls the answer some 300 to 900 times more finely than that (SOLVE1's reading, section 5; **derived** from the two measurements above).

The check that holds the tolerances is the curl's own set of tests ([How the simulator is checked](trust.md)) and, for any change to them, the comparison with the default's spread in [When two runs disagree](two-runs.md). A looser tolerance has been proposed for measurement, not adopted (SOLVE1, section 5); the pair of curls it needs has not yet been run (lane GPU5, `reports/gpu5-blocks-and-tolerance.md`, section 3).

## Guessing ahead between steps

A search starts from a guess. The code moves each free node on as it moved in the last step (it **extrapolates**), and puts the bound nodes where the bones now are. When that guess turns a brick inside out, the step starts again from its own start shape and carries the bones' move in, whole, then in halves, then in quarters if need be; only the search at the end of the full move counts as the step's answer.

Since round SOLVE1 a carried move starts from the **tangent prediction**: with $\Delta$ the bound nodes' move, $r$ the small forces left at the last balance and $K$ the stiffness there,

$$ \delta = -(K + \sigma I)^{-1}\,(r + K\Delta) $$

where $\sigma$ is zero or the smallest of 1, 4, 16, … N/m that factorises. In words: move the free nodes as far as, to first order, the bound nodes' move asks them to, so that the bricks beside the bones move with them instead of being sheared ([Fast methods and what they converge to](fast-methods.md#carrying-the-free-corners-with-the-bones)).

Both are **path choices**: they change where a search starts, and every search still ends at the same test. The answer is not untouched, though, because the arm has more than one balance near some of its shapes. A search that starts elsewhere can end in a different shape that passes the same test. SOLVE1 judged the tangent prediction against the old default's own spread before adopting it, and reported one run of four that left that spread for a quarter of a second in the settling ([When two runs disagree](two-runs.md#adopted-in-round-solve1)).

## Contact: pressures updated between balances

[Tissues that touch](../tissue/contact.md) wrote contact as a penalty: a point that has gone in to depth $d$ is charged $\tfrac12 k A d^2$. A penalty lets something in, so the arm uses an **augmented Lagrangian** ([Simo and Laursen 1992](../appendix/sources.md#simo-laursen-1992); [NIKE3D's manual, p. 2-8](../appendix/sources.md#nike3d-manual-1995); [Barriers that never let surfaces cross](../interfaces/barriers.md)). Each contact point carries a pressure $\lambda$ of its own, and pushes with $\max(0,\ \lambda + k\,d)$.

What the code does in one time step (`coupled.rs`, and lane GPU4, `reports/gpu4-contact-device.md`, section 1.1):

1. **Hold the contact.** A point near a bone reads the bone's smooth distance field. A muscle point that may touch another muscle is held against a plane of that muscle's surface, taken from the shape before the search. Pressures and planes are fixed for the whole search, so the search minimises one smooth function.
2. **Balance.** One search, to the tolerances above.
3. **Read the deepest point.** If any point lies deeper than 0.4 mm (0.05 of the 8 mm cube), set each pressure to the one it pushed with, take the planes again, and balance again.
4. **Stop.** Stop when the deepest point is within 0.4 mm, after 10 updates, or after two updates in a row that bring the deepest point no nearer.

The last rule is there because a point held between two faces of an edge can be pushed back and forth.

This is an **approximation** in two ways. Within a search a neighbouring muscle's surface is a plane, not the surface itself; and the overlap is allowed up to 0.4 mm. The curl's test fails a run if any kept pair of muscles presses more than 1 mm into the other. Across the six runs of SOLVE1 the deepest such point read 0.40 to 0.51 mm (section 3). In earlier rounds single runs read up to 1.30 mm. Lane GPU4 traced every such run to updates that had stalled, on both back ends (section 1).

Changing the pressures between solves also changes the potential, and that can add energy. On an earlier model the updates added 1.74 J in a fast curl ([Barriers that never let surfaces cross](../interfaces/barriers.md)). The energy ledger books it, and its **residual**, the work of the forces left unbalanced, read −0.03 to −0.55 J in SOLVE1's three new-default runs and −0.22 to −1.25 J in the old (section 3).

## The three kinds side by side

| Part of the solver | Kind | Tolerance | The check that holds it |
|---|---|---|---|
| A step as one minimisation | exact | none | [proved](../appendix/proofs.md) for one coordinate |
| The stepping rule (Bossak, 5 ms) | approximation | the step | numerical loss booked in the ledger: 0.75–1.58 J of 12.8–13.3 J (SOLVE1) |
| Skeleton and tissue, one solve a step | approximation | the step | work balance closed to 0.0001 J in every curl (SOLVE1, GPU1–GPU4), 0.0002 J since (GPU7, T26, T27) |
| Forces | exact derivatives | none | the ledger; bit-level tests of each term |
| Stiffness | exact but for one term by differences | none on the answer | path only: judged against the spread |
| $E^\mathsf{T} K E$ | exact | rounding | bit-for-bit sums (`tissue_extension`; GPU2) |
| Sparse Cholesky | exact | rounding: 10⁻¹³ | residuals 1.6–6.7 × 10⁻¹³ (GPU1) |
| Shift and repaired stiffness | path | none on the answer | balances are minima; the spread |
| Skipping shifts the bound rules out (`shift-certify`) | exact | none | 28 state files byte for byte (SOLVE2); every printed digit on the card (GPU7) |
| Line search | path | none on the answer | the spread |
| No stiffness in a line-search trial | exact | none | bit-for-bit test of the material laws (SOLVE2) |
| Stopping test | approximation | 10 mN, or 10⁻⁶ J below 1 N | 1 × 10⁻³° after 12 steps (P20); the spread |
| Extrapolation, tangent prediction | path | none on the answer | judged against the old default's spread (SOLVE1) |
| Contact: held planes, pressure updates | approximation | 0.4 mm, test at 1 mm | contact checks of each curl; the ledger's residual |

"The spread" in this table means the comparison of [When two runs disagree](two-runs.md): a change that only alters the path is judged against how far the default's own runs lie apart when a solver constant is changed by one part in 10⁵.

## What this page leaves out

- **The physics the energy stands for.** Every law on this page is taken as the chapters before wrote it. Whether those laws match the measured arm is the subject of [How the simulator is checked](trust.md) and [Where the model and the measurements disagree](../accuracy/disagreements.md). A change to a law is a change to the model, not to the solver, even when it makes the solver faster: the tendon rounds T26 and T27 cut the curl's iterations by correcting the tendons, and were judged against measured tendon and the owner's decision, not against the spread ([Tendons as bodies](../interfaces/tendon-volumes.md#the-tendons-inside-the-tissue-arms-muscles)).
- **The skeleton's own solver.** The joints, ligaments and cartilage of [Finding the pose where every force balances](../joints/balance.md) have their own search; this page is about the tissue.
- **A calibrated band.** The path choices are judged against a spread measured with two or three runs, not with the 6 to 8 that round P20 asked for. So "within the spread" is a judgement, not a test.
- **The browser's laboratories.** They solve each step by conjugate gradients instead of a factorisation. Their bodies are small, and each laboratory states its own tolerance.

## Summary

- Each time step is turned into one function of the nodes' positions, and its lowest point is found. That rewriting is exact; the stepping rule it comes from is an approximation whose loss the energy ledger books.
- The forces are the exact derivatives of the energy, and they alone decide where a search stops. Anything that changes only the matrix, the step's length or the starting guess changes the path and not the test.
- The reduction to free nodes, $E^\mathsf{T} K E$, and the sparse factorisation are exact to rounding: residuals of about 10⁻¹³. Skipping the shifts a bound proves too small, and trials without the stiffness, are exact to the bit.
- The shift, the repaired stiffness, the line search, the extrapolation and the tangent prediction are path choices. They can lead to a different balance of the same test, so they are judged against the default's own spread.
- The approximations are the stepping rule, the coupling of bone and tissue once a step, the stopping test (10 mN, or 10⁻⁶ J below 1 N) and the contact's held planes and pressure updates (0.4 mm, tested at 1 mm). Each is bounded by a check: the ledger, the work balance, P20's converged path and the curl's contact tests.

**Next:** with what the solver computes settled, how it computes it quickly, and what did not make it quicker: [Making the solver efficient](efficiency.md).
