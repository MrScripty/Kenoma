# Solving many equations at once

**The question.** A muscle cut into bricks has thousands of corners, and every one of them moves in every Newton step. How are thousands of equations solved together, and why does soft tissue make them slow?

[Finding the shape that balances](../tissue/equilibrium.md) reduced a deformable body to a loop: guess a shape, work out the unbalanced force on every corner, and solve for the move that would cancel it if every force changed in simple proportion to the moves. That last instruction hides almost all the computing time of a tissue simulation. This chapter opens it up.

By the end you will be able to solve a pair of equations three ways by hand, say why the equations of a body of bricks are mostly zeros, predict how the work of an iterative solver grows as tissue is made harder to squeeze, and say which solver the simulator uses where.

## The equations

Each Newton step asks for the solution of

$$ K\,d = b $$

Here $d$ is the list of unknowns, the move of every free corner along x, y and z, in metres. The list $b$ holds the unbalanced force on each of those coordinates, in newtons. The matrix $K$ is the stiffness matrix of [Finding the shape that balances](../tissue/equilibrium.md): its entry in row $i$ and column $j$ says how much the force on coordinate $i$ changes for each metre that coordinate $j$ moves, in newtons per metre. In words: find the moves that, through the stiffness of the body, produce exactly the forces that are missing.

These are **linear equations**: each unknown appears multiplied by a fixed number, and nothing is squared or put through a curve. A block of 8 × 8 × 16 bricks has 1377 corners. With three of its faces resting against smooth surfaces, as in the second laboratory below, it has 3744 unknowns, and so 3744 equations.

The matrix has two properties that every method below leans on.

**It is sparse.** A **sparse matrix** is one in which almost every entry is zero ([Driscoll and Braun, section 8.1](../appendix/sources.md#driscoll-braun-fnc)). The force on a corner depends only on the bricks that touch it, so its equations mention only that corner and the corners it shares a brick with: itself and at most 26 neighbours. Each row of $K$ therefore has at most $27 \times 3 = 81$ entries that are not zero, out of 3744. Each corner talks only to its neighbours, however large the body.

**It is symmetric, and at a balance it is positive definite.** A **symmetric matrix** is one whose entry in row $i$, column $j$ equals its entry in row $j$, column $i$. Here that says the force on corner $i$ from moving corner $j$ equals the force on $j$ from moving $i$, and it holds because both come from one [stored energy](../tissue/stored-energy.md). A symmetric matrix is **positive definite** when every possible move $d$ costs energy: the [dot product](../math/vectors.md) $d \cdot K d$, taken over all the entries of the two lists, is positive ([Driscoll and Braun, section 2.9](../appendix/sources.md#driscoll-braun-fnc)). A body at a stable balance has this property: pushing it any way at all stores energy.

## Solving by elimination

The method learned at school is **elimination**: use one equation to remove one unknown from all the others, repeat until one equation in one unknown is left, then work backward. Its cost for a full matrix of $n$ equations is about $\tfrac{2}{3}n^3$ multiplications and additions ([Driscoll and Braun, theorem 2.5.9](../appendix/sources.md#driscoll-braun-fnc)), and about half that when the matrix is symmetric and positive definite, where the method is called **Cholesky factorisation** ([Driscoll and Braun, section 2.9](../appendix/sources.md#driscoll-braun-fnc)). A **factorisation** is an elimination carried out once and kept, so that the same matrix can be used again with a new right-hand side for little further work.

For 3744 unknowns, a third of $n^3$ is $1.7 \times 10^{10}$ operations. Make the bricks half the size and there are eight times as many unknowns and 512 times the work. A full matrix is hopeless.

A sparse one is not, because eliminating an unknown changes only the equations that mention it. Picture a chain of beads on a string, each tied to the next. The first bead appears in two equations, its own and its neighbour's. Removing it changes one equation and creates no new tie. So does removing the second, and the whole chain is done in a number of operations in proportion to its length and not to its cube. The factors of a matrix whose entries lie in a narrow band about the diagonal stay inside that band, and the work is in proportion to the number of equations times the square of the band's width ([Driscoll and Braun, section 2.9](../appendix/sources.md#driscoll-braun-fnc)).

The danger is the opposite case. Take a hub tied to four beads that are not tied to each other. Eliminate the hub first, and its equation is added into all four of the others: each bead's equation now mentions every other bead, and twelve entries that were zero no longer are. Eliminate the four beads first and the hub last, and no new entry appears at all. New entries made by elimination are called **fill-in** ([Driscoll and Braun, section 8.1](../appendix/sources.md#driscoll-braun-fnc)), and the factors of a sparse matrix usually have many more entries than the matrix itself ([Shewchuk 1994, section 1](../appendix/sources.md#shewchuk-1994)). How many depends on the order in which the unknowns are removed.

A sparse factorisation therefore begins by choosing its order. The library the simulator uses on the desktop picks, at each stage, an unknown with few remaining ties ([faer, the default ordering of its sparse Cholesky factorisation](../appendix/sources.md#faer-0.24)). For the block of 3744 unknowns the whole solve then takes about three hundredths of a second on a desktop computer. The other common order, nested dissection, cuts the mesh in two by a plane, orders each half the same way, and removes the plane's unknowns last. On the nine slender bodies of the arm built of tissue it gave factors with 2.1 to 3.8 times as many entries and took 5.8 times as long to factorise: a plane across the arm cuts through every body lying side by side, and its unknowns become one dense block.

Cholesky factorisation has one more use. It breaks down, by meeting the square root of a negative number, exactly when the matrix is not positive definite ([Driscoll and Braun, section 2.9](../appendix/sources.md#driscoll-braun-fnc)). The simulator treats that failure as information: the present shape is not near a stable balance, and the Newton step needs the care described in [Finding the shape that balances](../tissue/equilibrium.md).

## Fill-in in three dimensions

A chain of beads makes no fill-in in any order that follows the chain. A block of bricks is not a chain, and however its unknowns are ordered, elimination fills in. How much decides how small the bricks can be made.

Here is one good order, worked out for a cube of corners, $n$ along each edge, so $N = n^3$ corners in all. Cut the cube in half by the plane of corners across its middle, $n^2$ of them, and number those corners last. Nothing in one half touches the other half except through the plane, so the two halves can be eliminated without ever creating an entry that ties them together. Do the same inside each half, and inside each quarter, and so on. This order is called **nested dissection**, and its cutting planes are its **separators**. It was devised for meshes of squares ([George 1973, abstract](../appendix/sources.md#george1973-nested-dissection)) and later generalised to other meshes (Lipton, Rose and Tarjan, [listed as a lead](../appendix/sources.md#lipton1979-nested-dissection); only their paper's bibliographic record was checked for this book).

The work is set by the first plane. By the time its $n^2$ corners are reached, eliminating the two halves has tied every one of them to every other, so their equations form a full matrix of $n^2$ rows. A full matrix of $n^2$ rows costs about a third of $(n^2)^3$ operations to factorise and keeps about half of $(n^2)^2$ entries:

$$ \text{work} \approx \tfrac13\,n^6 = \tfrac13\,N^2, \qquad \text{memory} \approx \tfrac12\,n^4 = \tfrac12\,N^{4/3} $$

In words: **for a block of bricks, the work of factorisation grows as the square of the number of unknowns, and its memory as the four-thirds power.** The planes that cut the two halves add less: each has half as many corners as the first, and so an eighth of its work, and there are only two of them. Each later round adds less again. For a mesh of squares the same argument gives a separator of $n$ corners and work in proportion to $n^3$, the result George found. In three dimensions the separators are planes, not lines, which is why a block fills in so much more than a sheet.

Making the bricks half the size puts eight times as many unknowns in the same body. The work of building the matrix, one brick at a time, grows eightfold too; the work of factorising it grows about 64-fold.

The simulator was timed on a block of muscle 40 × 40 × 200 mm, about the size and slenderness of the biceps, held at both ends, on one thread of a desktop computer, with its own factorisation:

| Brick size | Free coordinates | Building the exact stiffness | Factorising and solving |
|---|---|---|---|
| 8 mm | 2,592 | 0.010 s | 0.0046 s |
| 6 mm | 6,144 | 0.020 s | 0.028 s |
| 5 mm | 9,477 | 0.032 s | 0.056 s |
| 4 mm | 17,787 | 0.061 s | 0.30 s |
| 3 mm | 38,808 | 0.155 s | 1.48 s |
| 2 mm | 130,977 | 0.52 s | 29.4 s |

From 8 to 4 mm the unknowns grew 6.9 times and the factorisation 64 times; from 4 to 2 mm, 7.4 and 99 times. Building the matrix grew 6 and 8.5 times. Measured, the factorisation grows as the 2.2th to 2.3th power of the unknowns, a little faster than the square; the default order is chosen one unknown at a time, not by planes. At 8 mm factorising takes 30 % of the time of building the matrix and factorising it; at 2 mm it takes 95 %.

Scaled from the same measurements, the curl of a 2 kg weight with the whole arm, which takes about 17 minutes on eight threads with bricks of 8 mm, would take about an hour and a half on bricks of 5 mm, about 5 hours on 4 mm, about 21 hours on 3 mm and about two weeks on 2 mm, with the factor needing about 14 GB of memory at 2 mm. These are estimates: they assume each step takes as many Newton steps as now. Below about 5 mm the factorisation decides the cost, and that is why the direct solver runs out there.

The simulator's desktop solver can also eliminate in a nested-dissection order of its own, made by cutting the arm with planes. On the arm's bodies at 8 mm it made factors with 2.1 to 3.8 times as many entries as the default order, and took 5.8 times as long to factorise. The arm is not a cube: it is nine slender bodies side by side, which the default order eliminates along their length with little fill, while a plane across the arm cuts through every body at once. Nested dissection pays on large, compact blocks.

## Solving by repeated improvement

The other family of methods never touches the matrix except to multiply it by a list of numbers, which for a sparse matrix is cheap and creates no fill-in. They start from a guess and improve it.

The idea rests on the energy. Among all moves $d$, the solution of $K d = b$ is the one that makes

$$ E(d) = \tfrac{1}{2}\,d \cdot K d - b \cdot d $$

as small as possible. In words: half the energy stored by the move, less the work the forces do through it. For a positive definite $K$ this function is a bowl, its [gradient](../math/derivatives.md), the uphill direction, is $K d - b$, and the solution is its lowest point, where the gradient is zero ([Shewchuk 1994, section 3](../appendix/sources.md#shewchuk-1994)). So the downhill direction is

$$ r = b - K d $$

In words: the **residual** $r$ is what is left of the right-hand side after the present guess has been put into the equations. It is zero at the solution, and everywhere else it points downhill.

**Steepest descent** moves from the guess along the residual to the lowest point on that line, and repeats from there. To find how far to go, write the new guess as $d + \alpha r$, with $\alpha$ the unknown distance, and multiply out, using the symmetry of $K$ and $K d - b = -r$:

$$ E(d + \alpha r) = E(d) - \alpha\,(r \cdot r) + \tfrac{1}{2}\alpha^2\,(r \cdot K r) $$

This is a parabola in $\alpha$, and it is lowest where its slope, $-(r \cdot r) + \alpha\,(r \cdot K r)$, is zero:

$$ \alpha = \frac{r \cdot r}{r \cdot K r} $$

In words: go a distance equal to the squared length of the residual divided by the curvature of the bowl along it ([Shewchuk 1994, section 4](../appendix/sources.md#shewchuk-1994)).

**Conjugate gradients** take the same first step. From then on each step goes along the residual with a part of the previous direction $p$ mixed back in:

$$ p_\text{new} = r_\text{new} + \beta\,p, \qquad \beta = \frac{r_\text{new} \cdot r_\text{new}}{r \cdot r}, \qquad \alpha = \frac{r_\text{new} \cdot r_\text{new}}{p_\text{new} \cdot K p_\text{new}} $$

In words: the new direction is the new downhill direction plus a share of the old one, and the share is the ratio of the squared lengths of the new and old residuals ([Shewchuk 1994, section 8](../appendix/sources.md#shewchuk-1994)). The mixing is chosen so that a move along the new direction leaves the slope along every earlier direction at zero. Directions related in this way are called **conjugate**. Nothing gained by an earlier step is then undone by a later one, and with $n$ unknowns the solution is reached in at most $n$ steps ([Hestenes and Stiefel 1952](../appendix/sources.md#hestenes-stiefel-1952)).

## A worked example

Two equations in two unknowns:

$$ 5x + 4y = 1.8 \qquad\qquad 4x + 5y = 0 $$

In the notation above, $K$ has the rows $(5,\ 4)$ and $(4,\ 5)$, $b$ is $(1.8,\ 0)$ and $d$ is $(x,\ y)$.

**By elimination.** Subtract $\tfrac{4}{5}$ of the first equation from the second. That removes $x$ and leaves $(5 - 3.2)\,y = -1.44$, so $y = -0.8$. Put this into the first: $5x = 1.8 + 3.2 = 5$, so $x = 1$.

**By steepest descent**, from the guess $(0, 0)$.

| Step | Residual $r$ | $K r$ | $r \cdot r$ | $r \cdot K r$ | $\alpha$ | New guess |
|---|---|---|---|---|---|---|
| 1 | $(1.8,\ 0)$ | $(9,\ 7.2)$ | 3.24 | 16.2 | 0.2 | $(0.36,\ 0)$ |
| 2 | $(0,\ -1.44)$ | $(-5.76,\ -7.2)$ | 2.0736 | 10.368 | 0.2 | $(0.36,\ -0.288)$ |
| 3 | $(1.152,\ 0)$ | $(5.76,\ 4.608)$ | 1.3271 | 6.6355 | 0.2 | $(0.5904,\ -0.288)$ |

To check a row: at the guess $(0.36, 0)$ the first equation gives $5 \times 0.36 = 1.8$, so nothing is left of it, and the second gives $4 \times 0.36 = 1.44$ where 0 was wanted, so the residual is $(0, -1.44)$.

The path is a staircase, each step at right angles to the last, and each residual is 0.8 times the one before: 1.8, 1.44, 1.152. To shrink the residual a millionfold takes 62 steps, for two unknowns.

**By conjugate gradients.** Step 1 is the same and ends at $(0.36, 0)$ with the residual $(0, -1.44)$. Then

$$ \beta = \frac{2.0736}{3.24} = 0.64, \qquad p = (0,\ -1.44) + 0.64 \times (1.8,\ 0) = (1.152,\ -1.44) $$

$$ K p = (5 \times 1.152 - 4 \times 1.44,\ \ 4 \times 1.152 - 5 \times 1.44) = (0,\ -2.592), \qquad \alpha = \frac{2.0736}{1.44 \times 2.592} = 0.5556 $$

and the new guess is $(0.36 + 0.5556 \times 1.152,\ \ -0.5556 \times 1.44) = (1,\ -0.8)$. Two unknowns, two steps, and the answer is exact.

## Why some bowls are slow

The bowl of the worked example is a valley. Along the direction $(1, 1)$ it is steep: $K$ turns $(1, 1)$ into $(9, 9)$, nine times itself. Along $(1, -1)$ it is shallow: $K$ turns $(1, -1)$ into $(1, -1)$, once itself. The **condition number** of a symmetric positive definite matrix, written $\kappa$, is the ratio of its bowl's greatest curvature to its least ([Shewchuk 1994, section 6.2](../appendix/sources.md#shewchuk-1994)). Here it is 9.

Steepest descent in a valley bounces from wall to wall and makes little way along the floor. From the worst starting point, every step leaves the fraction

$$ \frac{\kappa - 1}{\kappa + 1} $$

of the error ([Shewchuk 1994, equations 27 and 28](../appendix/sources.md#shewchuk-1994)). In words: a round bowl, $\kappa = 1$, is finished in one step, and the narrower the valley the nearer this fraction is to 1. The worked example started from such a point, and $8 \div 10$ is the 0.8 found there. For large $\kappa$ the number of steps needed grows in proportion to $\kappa$.

Conjugate gradients do better. After $i$ steps the error is at most

$$ 2\left(\frac{\sqrt\kappa - 1}{\sqrt\kappa + 1}\right)^{i} $$

times what it was at the start ([Shewchuk 1994, equation 52](../appendix/sources.md#shewchuk-1994)). In words: the same formula with the square root of the condition number in place of the condition number, so the steps needed grow as $\sqrt\kappa$ ([Driscoll and Braun, observation 8.6.7](../appendix/sources.md#driscoll-braun-fnc)). For $\kappa = 10\,000$ and a millionfold reduction, the two limits are about 69 000 steps for steepest descent and about 730 for conjugate gradients ([Shewchuk 1994, section 10](../appendix/sources.md#shewchuk-1994)). That is a great improvement, and it is still a number that grows with $\kappa$.

## Why tissue is slow

[Tissue keeps its volume](../tissue/volume.md): its bulk modulus, the stiffness against a change of volume, is tens of thousands of times its shear modulus, the stiffness against a change of shape. Seen as a bowl, a move of the corners that squeezes a brick climbs a wall set by the bulk modulus, and a move that only changes its shape runs along a floor set by the shear modulus. The harder the tissue is to squeeze, the narrower the valley, the larger the condition number, and the more steps an iterative solver takes.

The block of 3744 unknowns shows it. The same gentle pull was solved for with three values of the bulk modulus, by conjugate gradients, run until a hundred-millionth of the residual was left, and by sparse Cholesky factorisation. The times are for one desktop computer and matter only in proportion to each other.

| Bulk modulus ÷ shear modulus | Conjugate-gradient iterations | Conjugate gradients | Factorisation |
|---|---|---|---|
| 1 | 86 | 30 ms | 29 ms |
| 100 | 485 | 143 ms | 27 ms |
| 31 623 | 1971 | 595 ms | 29 ms |

Factorisation does the same arithmetic whatever the numbers in the matrix are. Conjugate gradients take 23 times as many iterations for tissue about as hard to squeeze as muscle as for tissue that squeezes as easily as it shears.

## Preconditioning

A **preconditioner** is a cheap, rough solve applied to the residual in every step of an iterative method, which has the effect of reshaping the bowl into a rounder one ([Shewchuk 1994, section 12](../appendix/sources.md#shewchuk-1994)). The simplest divides each equation by its own diagonal entry ([Driscoll and Braun, section 8.8](../appendix/sources.md#driscoll-braun-fnc)). The simulator's goes one better and solves, for each corner, the three equations of that corner alone, ignoring its neighbours.

This evens out differences between corners, such as a small brick beside a large one or soft tissue beside stiff. It does nothing for the wall and the floor of the valley, because squeezing a brick is a matter of how neighbouring corners move together, and that is exactly what the preconditioner ignores. A perfect preconditioner would be the matrix itself, which is the problem we started with ([Shewchuk 1994, section 12](../appendix/sources.md#shewchuk-1994)).

In the worked example both diagonal entries are 5, so the preconditioner divides everything by 5. Scaling the whole problem by a constant changes none of the steps, which is why the simulator's solver walks the same path as the hand calculation.

## Which solver the simulator uses

On the desktop, every Newton step of a deformable body is solved by sparse Cholesky factorisation. Its work does not depend on the bulk modulus, and its failure reports that the matrix is not positive definite.

In the browser, where the laboratories of this book run, that library is not built in, and the same step is solved by conjugate gradients with the corner-by-corner preconditioner. The bodies in the laboratories are small enough for this to be quick.

### On the CPU or on the GPU

A desktop build can also factorise on an NVIDIA graphics card. The factorisation is the same sparse Cholesky, in the same 64-bit numbers, done by NVIDIA's cuDSS library instead of faer ([cuDSS 1.0](../appendix/sources.md#cudss-1.0); [faer](../appendix/sources.md#faer-0.24)). It is a **solver back end**: a choice of where the same arithmetic runs. The desktop application offers it in its header, beside the theme, when the card and the library are there, and `KENOMA_SOLVER=cuda` chooses it for a run without a window. Small systems, such as the laboratories', stay on the CPU, where the card's fixed cost per call is larger than the whole job.

Two things must stay the same for the choice to be safe.

- **The test of positive definiteness.** The search on a saddle needs to know when the matrix is not positive definite ([Steps near a saddle](saddles.md)). A Cholesky factorisation finds out by meeting a pivot that is not positive, on either device. The card says where it stopped, and the back end passes that on as a failure, exactly as the CPU does.
- **The precision.** A graphics card for games does 64-bit arithmetic at about a sixtieth of its 32-bit rate: measured on the machine this book was written on, 0.75 against 46 trillion operations a second. The back end still factorises in 64 bits. A 32-bit factor of a matrix whose bulk modulus is ten thousand times its shear modulus can meet a pivot that is not positive where the 64-bit one does not, and that would change which steps the search takes.

The two devices still do not give the same numbers to the last digit. Each eliminates the unknowns in its own order and adds the pieces of each sum in its own order, so their steps differ by rounding, about one part in $10^{13}$. A single solve cannot tell. A whole curl can: [When two runs disagree](two-runs.md) shows that a change that small sends the search down a different path to a different balance of the same test. So a run on the card is judged the way any change of the solver's path is judged, against the spread of the CPU's own runs, not frame by frame.

[Two back ends: CPU and CUDA](back-ends.md) gathers what runs where today, what crosses between the two, and which numbers agree to the last digit.

### Building the matrix on the card

Factorising is only half of a Newton step on the arm. Before it the matrix has to be built. Each of the arm's 3,424 bricks has a 24 × 24 block of second derivatives, worked out at its eight sample points from the tissue's law and its fibres; the blocks are added into the matrix, and the rows of the nodes that follow other nodes are folded onto the nodes they follow. On the CPU this took as long as the factorisation, and the trial shapes of each line search (forces only) half as long again.

The card now does that too. Each brick gets 64 of the card's threads, one for each pair of its corners, and every sum is formed in a fixed order, so a run on the card repeats exactly. Two things stayed on the CPU at first (lane GPU2); both have since moved to the card, as the next two subsections tell. The fibre laws, a muscle's force–length curve and its rate law, are a function of one number at each sample point, its fibre stretch: the card works out the stretches, the CPU evaluates the laws with the same code as before, and the card uses the results. The contact between bodies, which must find where each point of one muscle lies in the bricks of another, also stays on the CPU, spread over its threads. For one evaluation of the arm's matrix the card agrees with the CPU to a few parts in $10^{16}$ of the largest entry.

Measured on the default curl with 2 kg, on the machine this book was written on, the whole run took 3,940 s with the card against 9,902 s on the CPU alone, and a Newton iteration 0.21 s against 0.44 s: about twice as fast, not the ten times that was asked for. What is left is spread over many pieces of a few milliseconds each, none of them dominant: the factorisations themselves, the contact between bodies and the fibre laws on the CPU, and the copies between the two. The run on the card follows a different path to the same balances, as any change of the solver's arithmetic does ([When two runs disagree](two-runs.md)), and is judged the same way.

### Keeping the matrix on the card

Built on the card, the matrix still travelled: about 12.6 MB back to the CPU after every assembly, and its lower half, about 9 MB, out to the card again to be factorised. Now it stays where it was built. The factorisation picks its entries out of the card's copy through a map made once for each pattern, and only the blocks that contact between bodies adds, which the CPU works out, cross over. The few blocks of the matrix that such contact reaches inside its pattern are copied back, have the CPU's pieces added in the order the CPU always added them, and are written again. Nothing else changes, so the card's matrix is the same, digit for digit, as before: the curl's first 12 steps give the same states to the last digit either way. The other things the search does with the matrix (multiplying it by a vector, finding its largest diagonal entry, adding to its diagonal) are done on the card too, again to the same digits.

Two more jobs moved to the card with it. The bricks' forces are added up into each corner's force there, in the order the CPU added them, so only one force per corner comes back instead of 24 numbers per brick. And the fibre laws of the arm's muscle bellies and tendons, the force–length curves, the force–velocity law and the work integrals, are worked out at every sample point on the card, from the same formulas in the same order; the card's exponential and logarithm can differ from the CPU's in the last digit, so these values, unlike the rest, agree to that digit and not always beyond it.

On the curl's first 12 steps all this cut what comes back from the card each Newton iteration from about 21 MB to under 7 MB. The time per iteration hardly moved, because the copies took only a few milliseconds; the time is in the work itself. What still crosses each iteration is what the CPU still computes, above all the contact between bodies (about 9 MB a step out to the card).

### Contact on the card

After the matrix moved, the largest job left on the CPU was contact: the arm's muscles against its bones, against each other, and the tethers of loose tissue between them. On the curl's first steps each evaluation read about 51,600 surface points against the bones' distance grids and 9,300 points of one muscle against the planes of another, of which only about 60 and 200 actually press, plus about 900 tethered points, which always pull. Those three kinds of term now run on the card too.

The card finds every point's gap, pressure and energy, and sends back one byte per point: does it press? The CPU then lists the pressing points with the nodes each one reaches (a small list, a few hundred points), and the card adds up each node's force and each block of the matrix from those points, in the order the CPU always added them. For the bones and the muscles kept apart, a term's energy, forces and matrix blocks are then the CPU's to the last digit; for the tethers, whose law uses the hyperbolic tangent and a logarithm, to the last digit of those functions, as for the fibre laws. The blocks that fall inside the matrix's pattern stay on the card and are added there; the ones that join two bodies, outside it, still come back to the CPU, because that is where the factorisation's patterns are worked out.

Measured on the curl's first 12 steps (the same machine, under the same load from other jobs), assembling the matrix took 40 to 54 ms instead of 70 to 83, and a Newton iteration 148 to 209 ms instead of 174 to 272: about 10 to 25 per cent less. What comes back to the CPU each iteration grew by about 5 MB (the blocks between bodies), and what goes out shrank by about 1 MB. On the whole curl with 2 kg a Newton iteration took 0.19 s on the card against 0.35 s on the CPU alone: still under twice as fast, not the ten times asked for. The run on the card again follows a different path to the same balances, as any change of arithmetic does, and is judged against the CPU's own spread; it lies within it but for the shape of the surfaces, which differ by up to 18 mm at one point against 12 mm between two CPU runs.

### Thirty-two bits after all?

A factor in 32-bit numbers is cheaper to compute, and the search does not need its steps to the last digit: Newton's method corrects an inexact step at the next iteration, as long as the forces it is driven by are exact. So the matrix and the forces can stay in 64 bits while the factor alone is made in 32, each solve then being **refined**: the 64-bit matrix measures how far the 32-bit answer misses, and the 32-bit factor corrects the miss. Each correction gains digits only while the matrix's **condition number**, the ratio of its largest to its smallest stretch, times the 32-bit rounding error, $6 \times 10^{-8}$, is below one: refinement of this kind is guaranteed to converge for condition numbers up to about $10^8$ ([Carson and Higham 2018, Table 9.1](../appendix/sources.md#carson-higham-2018)).

Estimated on the curl's own matrices (Lanczos's method, 27 matrices of the setup and first steps), the condition numbers run from $10^4$ to $2 \times 10^9$, about $10^7$ in the middle; scaled so that every diagonal entry is one, from $10^4$ to $5 \times 10^6$. So the refinement works, but slowly: 5 to 6 corrections a solve on average, and one solve in eight or so does not settle in ten and is done again with a 64-bit factor. Measured on the card, the 32-bit factorisation was 1.7 times quicker, but the solves became nine times slower, and the curl's first steps took longer, not shorter. The 64-bit factor stays the default; the mixed one is an option to measure with, not a speed-up.

### The blocks between bodies, and one pattern a step

Two things still went back and forth after contact moved to the card (lane GPU5). The first was the blocks that join two bodies. Where two muscles press on each other, the matrix gains a block between a node of one and a node of the other. Such a block lies outside the pattern the matrix was built with, and there were about 80,000 of them an assembly on the curl, some from the contact on the card, some from the CPU's remaining terms. They came back to the CPU, and every factorisation sent them out again. Now the CPU's few go out once and are added to the contact's on the card, in the order the CPU would have added them. The factorisation and the product with a vector read them there. The matrix is again the same to the last digit: the curl's first 12 steps give the same states as before, file for file. What this saved was small, about 4 MB back and 3 MB out each Newton iteration and under one per cent of its time, because the copies were never the slow part.

The second was the **symbolic analysis**: working out where a factor's entries fall, for each new arrangement of blocks. Contact presses new points every few iterations, and each new block between bodies meant a new arrangement, about ten analyses a time step. Two options cut that to about two on the curl's first 12 steps:

- **Candidates.** The card already measures every contact point's gap. It can also flag the points within 1 mm of pressing, so that the pattern made for a step includes the blocks those points would add, and most of the step's later matrices fit it.
- **Sharing.** A pattern can be kept for the next search of the same bodies, and for the prediction of the bound nodes' move, which otherwise analyses afresh each time.

The patterns are a few per cent larger, so each factorisation does a little more work. The analyses and factorisations together took about a quarter less time an iteration, about 3 % of the whole. The factor also rounds differently, so the run takes another path to the same balances ([When two runs disagree](two-runs.md)). Round GPU7 compared one whole curl with them against the CPU's own spread: they saved about 6 % of the run, less than two runs' paths differ by, and the hold ended further from the CPU's than any two CPU runs had. Both stay options, off by default.

On the card, an iteration of the curl was then bounded by the CPU's own share, not the card's. Over the first 12 steps the CPU still spent about 130–160 ms of each 365–410 ms iteration on the terms it evaluates itself, above all the sliding interfaces between muscles. During a curl the card was busy only 7–26 % of the time, while one CPU thread was busy for about half of it (GPU5, 3 December 2026). Round GPU6 moved those interfaces to the card, and rounds GPU7 to GPU9 the next pieces. On 9 December the whole curl ran 4.3 times as fast on the card as on the CPU; ten times is still not reached ([Making the solver efficient](efficiency.md#the-speed-so-far)).

## Try it: two ways down a bowl

The lab draws the bowl of the worked example from above. The rings are curves of equal height, and both methods start at $(0, 0)$. Each press of **Step** takes one step of each.

<kenoma-lab name="descent-paths"></kenoma-lab>

1. **Check the worked example.** Press **Step** once: both methods are at $(0.36, 0)$ and 0.8 of the residual is left. Press again: steepest descent is at $(0.36, -0.288)$ with 0.64 left, and conjugate gradients are at $(1, -0.8)$ with nothing left. A third press takes steepest descent to $(0.5904, -0.288)$. The readouts say it needs 62 steps in all.
2. **Predict, then check.** Set the narrowness to 1, a round bowl. How many steps will each method need? One: the residual points straight at the lowest point.
3. **Predict, then check.** Set the narrowness to 99. What fraction of the residual will each steepest-descent step leave, and how many steps does it need? The fraction is $98 \div 100$, and it needs 684 steps. Conjugate gradients still need two.
4. **Read the last plot.** The steps steepest descent needs rise in a straight line with the narrowness, about seven steps for each unit. The measured points lie on the formula.

## Try it: harder to squeeze, slower to solve

A block of tissue stands on a smooth table against two smooth walls and is pulled gently upward. Each press of **Step** multiplies its bulk modulus by about 3.2, so that two presses multiply it by ten, and solves the linear equations of the first Newton step again by conjugate gradients. Factorisation is not available in the browser; its behaviour is the right-hand column of the table above.

<kenoma-lab name="tissue-iterations"></kenoma-lab>

1. **Start.** With the bulk modulus equal to the shear modulus, the 264 unknowns take 33 iterations. The block stretches by 1.481 mm and its volume grows by 2.78 %.
2. **A hundred times harder to squeeze.** Press **Step** four times. The count is 108, the stretch 1.115 mm and the change of volume 0.028 %.
3. **Predict, then check.** Where is the stretch heading? Toward the dashed line, 1.111 mm, the stretch of tissue whose volume cannot change at all. Press **Play** to the end, where the bulk modulus is 100 000 times the shear modulus: 257 iterations.
4. **Fewer bricks.** Choose 2 × 2 × 4 bricks and run again. There are 96 unknowns, and at the end conjugate gradients take 129 iterations to find them. With exact arithmetic they could not need more than 96; the rounding of the computer's numbers slowly spoils the relation between the directions ([Shewchuk 1994, section 9](../appendix/sources.md#shewchuk-1994)).
5. **More bricks.** Choose 4 × 4 × 8 bricks: 560 unknowns, 44 iterations at the start and 452 at the end.

## What this model leaves out

- **Stronger preconditioners.** There are preconditioners that look further than one corner, such as a factorisation with its fill-in thrown away ([Driscoll and Braun, section 8.8](../appendix/sources.md#driscoll-braun-fnc)). The simulator's one stronger preconditioner, a multigrid, is in [Pressure as an unknown, and multigrid](multigrid.md); where iteration would be slow it factorises.
- **Bodies too large to factorise.** For a large enough body the factors, with all their fill-in, no longer fit in the computer's memory, and iteration is the only way left ([Shewchuk 1994, section 1](../appendix/sources.md#shewchuk-1994)). The bodies of this book are far smaller: [Pressure as an unknown, and multigrid](multigrid.md) measures where the factorisation stops paying, with bricks between 3 and 2 mm on a block and, by estimate, 2.5 to 3 mm on the arm.
- **Tissue tied to a moving skeleton.** Here the body stood alone. How its equations are joined to those of the skeleton is the subject of [Tissue and skeleton together](coupling.md).
- **Shapes far from balance.** There the matrix may fail to be positive definite and the bowl is no longer a bowl. What the simulator does then is the subject of [Steps near a saddle](saddles.md).

## Summary

- Each Newton step of a deformable body solves $K d = b$. The matrix is sparse, because each corner shares bricks with at most 26 others, and symmetric, because the forces come from one energy.
- Elimination, kept as a factorisation, costs the same whatever the stiffnesses are. For a sparse matrix its cost is set by fill-in, and so by the order in which unknowns are removed. On a block of bricks even a good order makes the work grow as the square of the unknowns: halving the bricks multiplies it by 64 to 100.
- Solving $K d = b$ is finding the bottom of a bowl. Steepest descent zigzags and needs steps in proportion to the condition number; conjugate gradients need steps in proportion to its square root.
- Tissue that hardly changes volume makes the bowl a narrow valley, and a corner-by-corner preconditioner does not widen it.
- The simulator factorises on the desktop, on the CPU or, where one is present, on an NVIDIA graphics card in the same 64-bit precision, which can also build the matrix and keep it there between the steps; it uses preconditioned conjugate gradients in the browser.

**Next:** a stiffness matrix that is not positive definite, and what Newton's method should do with it: [Steps near a saddle](saddles.md).
