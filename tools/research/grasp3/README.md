# Grasp round 3: White 2015's Figure 3, digitised

`docs/plans/accurate-arm-baseline/reports/grasp-round3-grip-control.md` (section 2) uses the gain and
the offset of grip force on load force that White 2015 reports only in figures. They come from
`white2015_digitise.py`, which reads the figure's pixels and writes `white2015_fig3.csv`.

**Source.** White O (2015). The brain adjusts grip forces differently according to gravity and
inertia: a parabolic flight experiment. Front Integr Neurosci 9:7. doi:10.3389/fnint.2015.00007,
PMC4324077. CC BY 4.0. Six adults (5 F, 25.3 y), precision grip (thumb and index) on an instrumented
cylinder of 0.235 to 0.733 kg moved 30 cm vertically at 0.66, 1, 1.33 and 1.66 Hz; GF = α LF + β
fitted per 30 s trial. Figure 3A gives α and 3B gives β, means over the six (error bars: SD between
participants, not digitised).

**How to run.** From the repository root, with Python 3 and Pillow:

    python3 -I tools/research/grasp3/white2015_digitise.py > tools/research/grasp3/white2015_fig3.csv

The figure is fetched once from the publisher's image service into `reference/_staging/white2015/`
(git-ignored) and checked by SHA-256 (`0828bc9e…e6a3`, 1973 × 2500 px), so the digitised pixels are
always the same. Takes about 2 s. The calibration and the checks go to standard error.

**Method.**

1. Axes from the tick labels: each run of dark text left of the y axis (and below the x axis) is
   one tick label; its centre is the tick's position. The printed values (A: 1.4 to 0.4; B: 16 to
   −4; x: 1 to 8) are fitted to those positions by least squares (6 and 8 labels; residuals under
   3 px, about 0.005 of gain or 0.1 N).
2. Disks from colour: a pixel within 60 (RGB distance) of a series colour (0.66 Hz blue, 1 Hz red,
   1.33 Hz green, 1.66 Hz magenta) counts. A 15 × 15 window centred on a filled disk holds at least
   60 % of such pixels even where a line of another colour crosses it; the 3 px lines and error bars
   of the same colour do not. The best window in each 18 px neighbourhood is a disk; its centre is
   the score-weighted centroid of the windows within 90 % of the best.
3. Each disk goes to the nearest mass label. The script stops if any of the 64 disks is missing or
   doubled.

**Checks.** The text prints the slope of offset on the mass label per frequency: 0.18, 0.73, 1.14 and
1.41 N per step. The digitised means give 0.25, 0.67, 1.20 and 1.49 (largest difference 0.08 N per
step). The text's slopes are probably fitted to the trials, not the means (judgement). Gain: mean
0.846 over masses 1 to 7, and 1.05 to 1.15 at mass 8, as the text says (stable but for M8).

**Output used by the model** (`crates/biomech_arm/src/grasp/grip.rs`): the offset as one surface
`β = m (a f + b)`, least squares over the 32 means: a = 16.51 N/(kg·Hz), b = −9.38 N/kg, zero below
0.57 Hz, RMS residual 0.98 N. Divided by the mean gain 0.846 it is a load: 19.52 f − 11.08 N per kg.
The model turns that load into squeeze with its own gain, S/(2wμ), so that the offset keeps its size
relative to the load whatever the handle's friction (`flanagan1995`, abstract: slipperier surfaces
raise gain and offset together).
