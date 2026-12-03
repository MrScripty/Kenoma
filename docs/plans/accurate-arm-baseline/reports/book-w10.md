# Book lane W10: the solver chapters

Written on 3 December 2026 by book lane W10, from `feature/accurate-arm-baseline` at `59b44582` (tissue round 25 merged). No helper was used. Every number written comes from a merged report, from GPU5's finished report on its own branch (below), or from the code's named constants; none was measured by this lane.

**The owner's request (2026-12-03):** "Our book should include a section about the solvers to explain how we make them efficient vs how the math presented in the various chapters of the book work as we are using optimizations and have a different implementation for CUDA and CPU."

## 1. What was written

Three new chapters at the end of the Solving part, after *Fast methods and what they converge to*:

| Chapter | What it covers |
|---|---|
| `solving/equations-to-code.md`, *From the equations to the code* | Sorts every part of the solver into **exact rewritings**, **path choices** and **approximations**. It covers: one minimisation per time step; assembly, with exact forces and the one stiffness formed by differences; the tied outer nodes and $E^\mathsf{T} K E$; sparse Cholesky to 10⁻¹³; the Levenberg–Marquardt shift and its fallbacks; the line search; the force and energy tests with their measured bounds; extrapolation and the tangent prediction; the augmented-Lagrangian contact updates between balances (0.4 mm, tested at 1 mm). It ends with a table giving each part's kind, tolerance and the check that holds it. |
| `solving/efficiency.md`, *Making the solver efficient* | SOLVE1's profile of where the curl's work goes, then each optimisation and why it leaves the answer alone: sparsity and order; reuse of analyses, covering patterns, lent orders and shift bases; resident data; prediction; ordered threads. Next, what was tried and did not help, with numbers: mixed precision about 2× slower (condition numbers to 2.4 × 10⁹), chord steps, `lm-retry`, `carry-loose`, and the older P3 and GPU ideas. Last, where the time goes now (GPU5) and a dated speed history, GPU1 to GPU5 and SOLVE1. |
| `solving/back-ends.md`, *Two back ends: CPU and CUDA* | The two seams, a table of what runs where, and one Newton iteration on the card with the bytes that cross. It covers determinism on each back end and a table of the bit-level and round-off agreements, with the reasons (the card's `tanh`, `exp`, `log1p` and kin, its order of sums, cuDSS's elimination order). Then: judging whole runs against the CPU's own spread (GPU1–GPU4 and SOLVE1, and the contact check's stalls); small and ill-conditioned systems; the `cuda` feature, the installer, `KENOMA_SOLVER` and the GUI choice; practical limits (suspend, memory, the host); and the bottleneck (7–26 % utilisation, the lead's 1–3 %, the sliding interfaces a third of an iteration) with the reports' plan. |

**Cross-links (short pointers only):**
- `solving/fast-methods.md`: its *Next* now leads to the first new chapter. The last new chapter's *Next* goes on to *Even triangles*, as fast-methods' did.
- `solving/linear-systems.md`: one sentence at the end of *On the CPU or on the GPU*.
- `solving/two-runs.md`: one sentence after the graphics-card example.
- `tissue/equilibrium.md`: one *leaves out* bullet.

`coupling.md` was not touched.

**Glossary** (`appendix/glossary/solving.md`): 19 new terms, inserted in place. They are: analysis (of a sparse matrix), bit for bit, chord step, covering pattern, CUDA, device, exact rewriting, fused multiply-add, host, kernel (on a graphics card), mixed precision, path choice, pattern (of a sparse matrix), refinement (iterative), resident (data), sufficient decrease, tangent prediction, unit in the last place, utilisation (of a graphics card).

**`book-pass-numbers.md`:** a section "W10" lists every number in the three chapters with its source (report and section, or code constant).

## 2. Decisions and judgements

- **GPU5 is quoted before it is merged.** The brief's bottleneck figures (the sliding interfaces, the utilisation, the suspend) are in GPU5's report, which was finished and committed on its branch (`worktree-agent-a7328b7053543f6a4`, `9adebddb`) but not merged into `feature/accurate-arm-baseline` when this lane started. The chapters cite it as `reports/gpu5-blocks-and-tolerance.md`. **GPU5 should be merged before or with W10**, or the efficiency and back-end chapters' GPU5 rows read ahead of the branch.
- **The brief's "one host thread at 100 %" was not written.** GPU5 measured the main thread at 14 of 33 minutes of CPU time (about 43 %) and one worker at 8 (about 24 %), and the card at 7–26 % (`nvidia-smi pmon`); "the lead saw 1–3 % at another moment" is GPU5's own sentence. SOLVE1 recorded "one host thread busy throughout, the GPU at 15 %" for the stalled run, which GPU5 judges likely to be a suspend. The chapter quotes these measurements, not the brief's summary.
- **"Sliding interfaces about 35 %"** is written as GPU5 has it: the CPU's terms take 130–165 ms of a 365–410 ms GPU iteration, about a third, and the sliding interfaces are 97 % of those terms on the first balance.
- **Suspend.** GPU5 judges that a CUDA context does not survive a suspend reliably, and advises restarting a long GPU run after one. Tissue round 25's GPU run, however, finished across a night's suspend. Both are written down, and the advice is GPU5's; the chapter does not say that a run always fails.
- **SOLVE1's row in the spread table** is against the one new CPU run that left the others in the settling. The card's new run is 0.89° from it against that run's own 1.06° from its perturbed twin. Its 1.42 N·m and 0.107 of activation are above the CPU pair's 1.16 N·m and 0.067. The text says so, and gives the card's 0.14–0.44° from the old runs.
- **Sources.** Only registered sources are cited: `faer-0.24`, `cudss-1.0`, `nvrtc-13.2`, `cudarc-0.19`, `carson-higham-2018`, `boyd-vandenberghe-2004`, `badia2018-aggregated-unfitted`, `teran2005-quasistatic`, `gast2015-optimization-integrator`, `simo-laursen-1992`, `nike3d-manual-1995`. `nocedal-wright-2006` is registered at read level "registry" only, so the chapters take nothing from it. No source was added.

## 3. Checks

- `python3 tools/book/sources.py check`: **2,677 sources ok**.
- `python3 tools/book/sources.py render` and `mdbook build book`: built, with the base's warnings only (mdbook-katex's version note, the unclosed `<run>` in the generated `appendix/sources.md`, the search index's size).
- The three new pages have no KaTeX errors. Every internal link and anchor in them, and in the four pages with new pointers, resolves in the built HTML (a script over the rendered `href`s).
- The full `./book/build.sh` (WebAssembly; cargo `-j 2`, `nice -n 10`, capped): built, with the same three warnings. `node tools/labcheck/labcheck.mjs`: **113 laboratories, 0 failed**. No laboratory was added or changed.
- No model code, test or proof was touched.

## 4. Proposed laboratory (not built)

**"Same answer, different path."** A small block solved twice with two shifts (100 and 100.001 N/m) and with a 32-bit refined factor. The lab would show three things side by side:

- the residuals at every iteration;
- the step counts;
- the final shapes' difference against the stopping tolerance.

It would let the reader see a path choice change the route and not the test, and see refinement slow down as the condition number rises. It needs the WebAssembly build, so it is left to a labs lane.

## 5. Left for later

- The speed history in `solving/efficiency.md` and the bottleneck section of `solving/back-ends.md` are dated (3 December 2026). GPU6 and SOLVE2 should add rows, not overwrite them.
- When GPU5's covering options are judged on a whole curl, or the looser tolerance is measured, the relevant paragraphs of both chapters need a line.
- No chapter-number test pins these quotes.
