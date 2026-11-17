# P6: internal stress in the tissue, computed and shown

Round P6, 2026-11-17. Branch `worktree-agent-af6cf024879b6c951`, from `feature/accurate-arm-baseline` at `ec145f38`. Follows r12c §4 ("Internal stress output") and r12a §6.

## Summary

- **Built:** a stress-recovery module in `biomech` (`tissue/stress.rs`), an optional stress channel for the arm's runs (`biomech_arm::tissue_stress`, a companion file to the `.kenrun` recording), a teaching lab `stress-inside` that both viewers draw, field colouring with a legend in the desktop renderer and in the book's lab viewer, and a new web viewer of the 2 kg curl coloured by stress.
- **Nothing in the solver changed.** Stress is computed afterwards from the shape found. The stress channel is off unless `TISSUE_STRESS_OUT` names a file; with it on, the recorder only reads the tissue's state (shared references), so the run cannot change; a paired bit-for-bit comparison of the curl with and without it was not run (§3).
- **Verification:** patch tests on a distorted mesh, closed-form simple shear and uniaxial stress, fibre stress against the fibre law, a balance check through a cut on a bent bar and on the lab's block, objectivity, file round trips. All pass. Measured: the moment of the recovered stress through a cut of a bent bar is within 0.13 % of the load's with the extended pressure patch (2.85 % with plain averaging, 7.45 % with averaging for everything).
- **Sanity numbers from the 2 kg curl:** mean nominal active fibre stress per unit activation 300–550 kPa in the four flexors (model σ₀ 508 kPa per physiological cross-section; measured whole-muscle median 268 kPa, IQR 200–430, elbow flexors 534 kPa, `persad2024`); tendon mean nominal stress 0.15–3.2 MPa, its 95th percentile up to 13–55 MPa in small end stations; contact pressures are point spikes of 0.1–7 MPa on 1–18 vertices per body. Details and caveats in §3.
- **Export size:** the stress file of the 2 kg curl is 3.99 MB (35 frames, 9,578 vertices, 11 channels; the `.kenrun` is 2.02 MB). The web export grows from 2.35 MB to 6.06 MB binary plus 0.47 MB JSON (8.08 MB as base64), inside `curl_export`'s 8 MB budget for binary + JSON.
- **Decisions for the owner** are listed at the end.

## 1. What was built

### 1.1 `crates/biomech/src/tissue/stress.rs`

Every quantity is a stress in pascals; `Quantity::definition` gives each one's definition in a sentence, and the viewers show it.

| Quantity (key) | Definition | Scale |
|---|---|---|
| Fibre stress, active (`fibre_active`) | Cauchy tension of the active part of the fibre law, λ̄ w′_act / J | sequential |
| Fibre stress, passive (`fibre_passive`) | Cauchy tension of the fibre law at zero activation, λ̄ w′(λ̄, 0) / J (in tendon, the tendon's fibres) | sequential |
| Fibre stress, active + passive (`fibre_total`) | λ̄ w′ / J | sequential |
| Pressure (`pressure`) | −tr σ / 3 = −κ ln θ / θ, positive in compression | diverging |
| Shear stress along the fibres (`fibre_shear`) | ‖σ a − (a·σ a) a‖ | sequential |
| Normal stress along the fibres (`fibre_normal`) | a·σ a, pressure and ground substance included | diverging |
| Largest / smallest principal stress (`principal_max`, `principal_min`) | eigenvalues of σ; directions by `stress::principal` | diverging |
| von Mises (secondary) (`von_mises`) | √(3/2 s:s); ignores pressure and fibres | sequential |
| Recovery error (`zz_error`) | √(η_e²/V_e), the Zienkiewicz–Zhu indicator as an RMS stress per brick, averaged to nodes | sequential |

Besides the drawable quantities each Gauss point carries the **nominal** active and passive fibre stress w′ (force per unit reference area across the fibres), the measure a specific tension is given in; the checks below use it.

How the stress is formed (all from the shape the solver found, with the same law; with the fibre history of the last step when the run was a time step, so the force–velocity factor is the one the solver used):

1. **Raw.** At each Gauss point, σ = J⁻¹ P_iso Fᵀ + U′(θ) I, P_iso from `isochoric_response`, U′(θ) = κ ln θ / θ one value per brick (mean dilatation). The fibre part of σ is t (a⊗a − I/3) with t = λ̄ w′/J; t is split into the law's value at zero activation (passive) and the rest (active).
2. **Pressure to the nodes.** Tissue-weighted average of the bricks' pressures (cancels the Q1/P0 checkerboard at interior nodes exactly; tested). At nodes with fewer than eight bricks (the boundary) the average sits half a brick inside, so there the patch is extended inward (bricks sharing a node with the node's bricks) and a linear fit to their centre values is evaluated at the node (`PressureRecovery::Extended`, the default). It is linear in the data and only touches boundary nodes.
3. **Deviator, fibre tensions and fibre direction to the nodes.** Superconvergent patch recovery (`zienkiewicz-zhu-1992`): a linear polynomial in reference coordinates fitted by weighted least squares to the Gauss-point values of the bricks around the node, weights = tissue volume of each point, points whose eighth holds under 2 % tissue left out unless nothing else is there (r12a §6). Sampling at the 2×2×2 Gauss points, not only at brick centres, so that a node with one brick still has a fit (judgement; the brick centres are the superconvergent points of a trilinear cube). Because the fit is linear in the data, the weights are computed once per body (`Recovery::new`) and each frame is a sparse sum.
4. **Error indicator.** η_e² = Σ_g V_g ‖σ*(X_g) − σ_h(X_g)‖², reported per brick as an RMS stress, per node as the tissue-weighted mean of its bricks', and per body as √(Σ η²)/√(Σ∫‖σ*‖²). It includes the checkerboard of the raw pressure, which is also reported separately (each brick's pressure less its corners' mean).
5. **Surface.** Nodal values interpolated trilinearly to each embedded surface vertex (`stress::at_points`).

`RecoveryMethod::Average` (plain tissue-weighted average for everything) is kept for comparison; the lab offers it and the raw per-brick values.

Small additions to shared files: `Brick::gauss_points` and `Solid::brick_and_material` (`pub(super)` accessors); `CoupledTissue::earlier_positions` (the shape the last step began from, for the fibre history) and `CoupledTissue::contact_pressures` (per surface vertex, bone and muscle–muscle, `max(0, λ − k g)` exactly as the augmented-Lagrangian update computes it, including held planes).

### 1.2 Recording: `crates/biomech_arm/src/tissue_stress.rs`

- `StressRecorder::new(&TissueArm)` builds the recovery operators once; `frame(...)` returns per body eleven channels at every surface vertex (the nine recorded quantities, `fibre_total` left out as the sum of two others, and the two contact pressures) and a `BodySummary` of doubles for checks: specific tension of the laws, nominal active fibre stress (mean, p95, max) over muscle Gauss points, nominal passive, tendon nominal stress (mean, p95, max) over tendon Gauss points, nodal pressure percentiles, contact pressures (max, p95, vertices touching), ZZ relative, checkerboard RMS.
- File `KENSTRS\0`, version 1: JSON header (bodies, channels with unit and definition, frame times, the per-frame summaries, a sentence on the recovery), then per frame, body and channel `f32 low, f32 high` and one byte per vertex. One byte is enough for a colour map; the summaries keep full precision.
- **Toggle:** `TISSUE_STRESS_OUT=<file>` in `tissue_lift.rs`'s curl. Unset, nothing is built or computed. The existing recording, its format and every existing test are unchanged.
- Size for the 2 kg curl: 3,991,158 bytes for 35 frames (header 276 kB with the summaries; 11 × 9,578 bytes + 9 × 11 × 8 bytes of ranges a frame), computed in 6.7 s over the whole run (0.2 s a frame; the run took 5,791 s on a machine with load average 60–90).

### 1.3 Display

**Desktop (`kenoma_desktop`).**
- `scene3d`: every mesh now has a per-vertex colour buffer (white unless set) multiplied with the draw colour in the lit shader; `Renderer::set_mesh_colors`. Unit shapes bind a white buffer, so every existing drawing is unchanged.
- `lab_scene`/`viewport`: new scene items `Item::Field` (a surface with one sRGB colour per vertex) and `Item::Legend` (title, unit, min, max, sampled colours), drawn as a coloured mesh and as a key with a gradient bar and three numbers at the view's right edge.
- The new lab **`stress-inside`** ("The stress inside a muscle"): a 60 × 20 × 20 mm block of muscle (192 bricks, fibres along it), clamped at both ends, activated, pressed on its belly by a pad. Controls: activation, load, κ/μ (10–2000), quantity picker (all ten quantities), recovery (patch / averaged / raw per brick), cut (none / across the fibres / lengthwise through the middle) and its position, colour range automatic or fixed with its largest value. Principal directions are drawn as short lines on the cut for the principal stresses. Readouts include the pull through the cut plane from the recovered stress against the solver's pull on the clamp (within ±4 % on every plane of the default state; tested at 5 %), the mean nominal active fibre stress against σ₀ a, the ZZ relative error and the checkerboard RMS.
- Colour maps (`view::ColourMap`, one owner for both viewers): viridis for one-signed quantities, Moreland's cool–warm, centred on zero, for signed ones. Automatic range: data min/max (one sign) or ± the largest magnitude (signed). Tested: viridis's luminance rises monotonically; cool–warm is lightest at zero.
- Screenshots: desktop, `/tmp/claude-1000/-media-jeremy-OrangeCream-Linux-Software-repos-owned-graphics-3d-Kenoma/adb6303d-7943-469d-974b-ae10e84f1c93/scratchpad/shots/stress-inside-*.png` (fibre active, pressure raw and recovered on the lengthwise cut, largest principal stress on a cut across with directions, recovery error, fibre shear at κ/μ = 10); book viewer, `/tmp/claude-1000/-media-jeremy-OrangeCream-Linux-Software-repos-owned-graphics-3d-Kenoma/adb6303d-7943-469d-974b-ae10e84f1c93/scratchpad/labcheck-stress/stress-inside.png`; web viewer, `/tmp/claude-1000/-media-jeremy-OrangeCream-Linux-Software-repos-owned-graphics-3d-Kenoma/adb6303d-7943-469d-974b-ae10e84f1c93/scratchpad/shots/web-viewer-stress.png`.

**Book lab viewer (`book/src/labs/lab.js`, `lab.css`).** Draws `field` items with vertex colours (converted to linear light, as the desktop does) and `legend` items as an HTML key at the view's right edge. The lab is not placed in a chapter (chapters are not to be rewritten in this round); `book-pass-numbers.md` proposes where.

**Web viewer of the curl** (not published; the lead publishes): `viewer-stress/elbow-curl-stress.html` in the session scratchpad, reading `curl.json` and `curl.b64.txt` made by `curl_export.rs` with `CURL_STRESS` set. Measure picker (the eleven channels and activation), range automatic per frame, automatic over the run, or fixed in kPa; a key with units; each measure's definition under the controls; pointing at a muscle reads the value at the nearest vertex; a per-muscle table of activation, pull, mean and p95 nominal active fibre stress, tendon p95, contact max and the shown measure's surface maximum.

## 2. Verification

| Claim | Evidence | Result |
|---|---|---|
| Recovery reproduces a homogeneous state exactly on a distorted mesh (patch test), both methods; ZZ = 0; no checkerboard | `a_homogeneous_deformation_is_recovered_exactly_on_a_distorted_mesh` | pass (1e-8) |
| Patch recovery reproduces a linear field at every node, boundary included; averaging does not | `patch_recovery_reproduces_a_linear_field_at_every_node` | pass (1e-9) |
| Averaging cancels a checkerboard pressure at interior nodes | `averaging_to_the_nodes_removes_a_checkerboard_pressure` | pass (exact) |
| Simple shear: σ_xy = μγ, σ_xx = 2μγ²/3, σ_yy = σ_zz = −μγ²/3, p = 0, principal values | `simple_shear_gives_the_closed_form_stress` | pass (1e-9 μ) |
| Uniaxial bar (solved, κ = 1000 μ): σ_xx = μ(λ² − 1/λ), lateral stress 0 | `a_bar_pulled_along_its_length_has_the_closed_form_axial_stress` | pass (0.5 %) |
| Fibre stress equals the fibre law: nominal active σ₀ a f_act(λ), Cauchy λ× that, passive, direction, no fibre shear | `fibre_stress_is_the_fibre_law_along_the_stretched_fibres` | pass (1e-9) |
| Objectivity: σ(RF) = R σ Rᵀ, fibre tension unchanged | `stress_turns_with_the_body` | pass |
| Balance through a cut of a clamped bar under an end load (4×4×16 bricks, κ = 1000 μ): shear force and moment of the recovered traction against the load | `the_recovered_stress_through_a_cut_balances_the_load` | patch + extended pressure: shear 0.85 %, moment 0.13 %; patch + averaged pressure: 0.85 %, 2.85 %; averaged throughout: 0.02 %, 7.45 % |
| Balance in the lab (active, pressed muscle block): pull through every node plane from recovered stress against the solver's clamp reaction (54.05 N) | `the_recovered_pull_through_a_cut_is_the_clamp_s_pull` | 52.9–56.1 N on the 11 planes (−2.1 % to +3.8 %) |
| Every quantity × recovery × cut draws a coloured surface and a legend | `every_quantity_recovery_and_cut_draws_a_coloured_surface` | pass |
| Stress file survives writing and reading; damaged files refused | `tissue_stress` unit tests | pass |
| Colour maps: ends, NaN, viridis luminance monotone, cool–warm lightest at zero | `the_colour_maps_run_end_to_end_and_viridis_brightens_steadily` | pass |
| Desktop draws the lab (GPU, headless) | `kenoma --screenshot stress-inside …` | images, §1.3 |

**Refinement (locking along fibres, `karabelas2022`).** `measure_fibre_stress_under_refinement` (ignored; 16 s): a clamped bar bent by an end load, tendon-law fibres along it 10× and 300× as stiff as the ground substance, 1, 2, 4, 8 bricks across. Fibre tension halfway along (kPa) and tip deflection (mm):

| bricks across | 10×: deflection | 10×: fibre tension | 300×: deflection | 300×: fibre tension | ZZ (10× / 300×) |
|---|---|---|---|---|---|
| 1 | 4.381 | 0.033 | 3.917 | 0.038 | 0.65 / 0.76 |
| 2 | 2.118 | 0.065 | 1.801 | 0.079 | 0.55 / 0.66 |
| 4 | 1.934 | 0.085 | 1.491 | 0.165 | 0.33 / 0.51 |
| 8 | 1.894 | 0.094 | 1.357 | 0.299 | 0.20 / 0.41 |

With moderately stiff fibres the fibre stress settles (10 % change from 4 to 8 across); with very stiff fibres that carry no compression (a tendon in bending) it is still doubling at 8 bricks across, and the ZZ indicator stays high and says so. That is the regime Karabelas et al. warn about. Fibre stress in thin tendon parts of the arm's bodies (one or two cubes across) should therefore not be read as converged; the error map flags them.

**Refinement on the arm (static pose only, r12c §4.3 item 6).** `crates/biomech_arm/tests/tissue_stress.rs` `measure_stress_under_refinement` (ignored): the tissue elbow at its atlas angle (11.9°), flexors brought to 0.3 activation, the others at rest, solved on 8 mm (3,445 cubes, 292 s) and 6 mm (6,704 cubes, 526 s) lattices, stress summarised with the 2 % floor. The 4 mm lattice was not run (r12c estimates the curl at 5 h; a static state would be about 30 min on an idle machine).

| body | mean nominal active fibre stress, 8 → 6 mm (kPa) | its p95 | tendon mean nominal (kPa) | tendon p95 (kPa) | contact on bone, max (kPa) | checkerboard RMS (kPa) | ZZ relative |
|---|---|---|---|---|---|---|---|
| biceps long | 186.8 → 182.0 (−3 %) | 490 → 397 | 2118 → 2334 | 7726 → 10267 | 238 → 200 | 423 → 396 | 0.66 → 0.59 |
| biceps short | 111.7 → 121.9 (+9 %) | 247 → 303 | 707 → 821 | 5577 → 5401 | 0 → 0 | 139 → 315 | 0.65 → 0.74 |
| brachialis | 144.9 → 146.6 (+1 %) | 263 → 252 | 934 → 1172 | 3494 → 5808 | 8453 → 3159 | 613 → 791 | 1.63 → 1.80 |
| brachioradialis | 90.2 → 85.9 (−5 %) | 228 → 203 | 1756 → 1786 | 12339 → 11659 | 109 → 306 | 268 → 457 | 0.56 → 0.76 |
| triceps lateral (at rest) | 7.9 → 6.7 | 23 → 21 | 86 → 96 | 547 → 814 | 0 → 0 | 285 → 110 | 4.28 → 2.10 |

What holds still: each flexor's mean active fibre stress (within 1–9 %) and the tendon means of biceps long and brachioradialis (within 2–10 %). What does not: the 95th percentiles of fibre stress (±20 %), the tendon percentiles and brachialis's tendon mean (+25 %), the contact peaks (brachialis's falls from 8.5 to 3.2 MPa), and the checkerboard, which does not fall with the cube size. So at 8 mm the body-averaged fibre stress can be trusted to about 10 %, and the local picture (hot spots, tendon ends, contact) cannot; the ZZ map marks the same places. The per-unit-activation means here (biceps long 0.62 MPa, brachialis 0.48, biceps short 0.37, brachioradialis 0.30 at 11.9°, where the long head's fibres are long) agree with the curl's.

## 3. The 2 kg curl with stresses: sanity checks against data

**The run.** `tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight` with `TISSUE_STRESS_OUT` and `TISSUE_RECORDING_OUT` set (the committed recording left alone), `--profile measure`, 8 threads, on a machine shared with four other agents (load average 60–90, so the run took 5,791 s instead of about 16 min). It met A8 as before: peak 110.1°, end within 0.05° of 110°, largest drift 1.62°; contact into bone 0.39 mm; energy account closes to 0.0001 J on the skeleton. Its recording is 2,015,258 bytes and differs from the committed `elbow-curl.kenrun` (position-encoding origin 7 µm apart, so the shapes differ slightly). Whether that is the branch's code since the recording was made or anything else was not established: a paired run without the stress recorder on the same code was not made (another 1.5 h on this machine). The recorder cannot change the run by construction (it takes the tissue by shared reference and writes nothing back), but that claim is not verified by a bit-for-bit comparison. The stress files: `<scratchpad>/stress-run/elbow-curl.kenstress` and `.kenrun`, not committed (owner decision below).

The summaries below are the run's own (`BodySummary`, in the stress file's header). They were taken before the 2 % tissue floor was applied to the summaries (`Recovery::counts`, added after the run), so their 95th percentiles and maxima include Gauss points in nearly empty eighths of cut cubes; their means are tissue-weighted and barely affected. §2's static refinement state uses the floor.

**Fibre stress against specific tension.** The model's specific tension is 50.8 N/cm² = 508 kPa per physiological cross-section (`models/arm/tissue.json`). Spread over each body's own cross-sections (`BellyFibre::peak_stress` = F₀/A of the station), the laws' peak stresses are 0.56–1.18 MPa. The measure comparable with a specific tension is the nominal active fibre stress w′_act per unit activation:

| body | σ₀ of its laws (kPa) | peak mean nominal active fibre stress (kPa), at | activation then | mean ÷ activation over frames with a > 0.1 (kPa) |
|---|---|---|---|---|
| biceps long | 895 | 349 at 0.35 s | 0.53 | 392–954 |
| biceps short | 630 | 181 at 0.60 s | 0.48 | 296–730 |
| brachialis | 682 | 254 at 1.50 s | 0.46 | 451–551 |
| brachioradialis | 631 | 274 at 1.50 s | 0.52 | 307–533 |
| ext. carpi radialis longus | 1028 | 162 at 1.55 s | 0.19 | 729–966 |

Mean nominal active stress per unit activation in the flexors is mostly 300–550 kPa, the upper values early in the lift, when the fibres are near optimal length and the force–velocity factor is near one. That is what the model's 508 kPa and its force–length and force–velocity curves give. Against measurements: the quality-weighted median of whole human muscle in vivo is 26.8 N/cm² (IQR 20–43; `persad2024`), the elbow-flexor group median 53.4 N/cm² (same review). The brief's 0.2–0.35 MPa band is the general median; the model sits above it and near the elbow-flexor median, as its 50.8 N/cm² was fitted to elbow moments. Locally (p95, unfiltered) the fibre stress reaches 0.4–0.9 MPa, and single points 1–3 MPa, at the ends and where the bodies press on bone: those are where the ZZ map is brightest.

**Tendon stress.** Tendon cubes' nominal stress (force per reference cross-section of the tendon station): body means at most 0.15–3.2 MPa over the run (biceps long 3.2, brachioradialis 2.3, extensor carpi radialis longus 1.9, triceps lateral 1.8, biceps short 1.0, brachialis 0.9 MPa); 95th percentiles 2–55 MPa. A 2 kg curl at half activation pulls 50–130 N on these muscles, which over a distal biceps tendon of a few tens of mm² is a few MPa: the means are of that order. Measured tendons work at up to about 30 MPa and more in life (`bennett1986`, in the registry's tendon table), and the biceps tendon's tangent modulus is 421 MPa (`mcgough1996`). The high percentiles come from the smallest tendon stations, where the area the law divides by is a few cubes, and from cut cubes; they should not be read as tendon stress until the tendon parts are resolved (§2's refinement).

**Pressure.** The recovered pressure (−tr σ/3) runs from −2.3 MPa (tension, 5th percentile, biceps long) to +0.9 MPa. This is not the intramuscular fluid pressure that is measured with catheters (`korner1984-imp` in r12c; tens of kPa, rising with force): the model has no fluid phase, and in a fibre-reinforced, nearly incompressible solid a fibre tension t puts −t/3 into the pressure (the fibre stress is deviatoric, §1.1). Comparing with intramuscular pressure needs a biphasic model or a different measure (the lateral normal stress). The checkerboard part of the raw pressure is large in the arm, RMS 60 kPa–1.4 MPa per body (largest in triceps lateral and brachialis): at κ/μ as in the tissue definition and with many cut cubes, Q1/P0 checkerboarding is real here, and the averaged pressure, not the brick values, is what should be shown (r12c §4.2).

**Contact pressures** (straight from the solver, `max(0, λ − k g)` at each surface vertex). Bone contact is concentrated on 1–14 vertices per body at any frame, with peaks of 0.1–7.3 MPa (brachialis on the humerus 7.3 MPa at 11 vertices; pronator teres 3.4 MPa); muscle-on-muscle up to 3.1 MPa (brachioradialis, 13 vertices). These are point pressures of a penalty contact on vertices about 2–4 mm apart. They balance the right forces (the run's energy account closes), but as a pressure field they are not resolved: MPa-level spikes on a few vertices stand for a contact patch the surface cannot represent. Physiological interface pressures between muscle and bone are not in the registry; this is a finding for the contact work (finer contact sampling, or showing the contact force per area patch), not a check passed.

**Error indicator.** Relative ZZ indicators per body (median over frames, unfiltered) 0.65–5.7. Values above one mean the raw stress inside bricks differs from the smooth field by more than the field's own size, which happens where a few points carry very large stress (cut eighths, attachment edges, contact spikes). With the 2 % floor the static state of §2 gives 0.56–0.92 for most bodies, 1.6–1.8 for brachialis and 2–5 for the resting triceps heads (whose stress is small, so its relative error is large). Either way, the map is the place to look before trusting any stress picture of the arm at 8 mm.

## 4. Sources

Registry ids used: `bonet-wood-2008`, `holzapfel2000`, `nagtegaal1974`, `simo1985`, `blemker-delp-2005` (the lab's sources), `persad2024`, `bennett1986`, `mcgough1996` (the checks). The model's 50.8 N/cm² is the tissue definition's own constant (`models/arm/tissue.json`). `korner1984-imp` is cited as r12c cites it; it was not found in the registry. Not in the registry (cited by r12c or here; to be registered by the registry's owner):

| id | Citation | Used for |
|---|---|---|
| zienkiewicz-zhu-1992 | Zienkiewicz OC, Zhu JZ (1992). The superconvergent patch recovery and a posteriori error estimates. Part 1: The recovery technique. Int J Numer Methods Eng 33(7):1331–1364. doi:10.1002/nme.1620330702 | patch recovery |
| zienkiewicz-zhu-1987 | Zienkiewicz OC, Zhu JZ (1987). A simple error estimator and adaptive procedure for practical engineering analysis. Int J Numer Methods Eng 24(2):337–357. doi:10.1002/nme.1620240206 | the error indicator |
| sani1981 | Sani RL, Gresho PM, Lee RL, Griffiths DF (1981). The cause and cure (?) of the spurious pressures generated by certain FEM solutions of the incompressible Navier–Stokes equations. Int J Numer Methods Fluids 1(1):17–43 | checkerboard pressure |
| karabelas2022 | Karabelas E et al. (2022), as cited in r12c §4.3 (Q1/P0 with an anisotropic split converging to a lower value); the bibliographic details are r12c's | locking along fibres |
| moreland2009 | Moreland K (2009). Diverging color maps for scientific visualization. In: Advances in Visual Computing (ISVC 2009), LNCS 5876, 92–103. doi:10.1007/978-3-642-10520-3_9 | the diverging map |
| vanderwalt-smith-2015 | van der Walt S, Smith N (2015). A better default colormap for Matplotlib (viridis). SciPy 2015 talk; matplotlib `_cm_listed.py` | the sequential map |

## 5. Owner decisions

1. **Default quantity.** Active fibre stress (the Cauchy tension of the active fibres), with fibre stress passive (tendon load) second and pressure third. Von Mises is listed, labelled secondary, last but one. Alternative: the total fibre tension.
2. **Colour maps.** Viridis for one-signed quantities, Moreland's cool–warm centred on zero for signed ones (pressure, normal stress along the fibres, principal stresses). Both perceptually uniform and readable with red–green colour blindness; cool–warm's red–blue poles are not ideal for tritanopes (judgement). Alternative: Crameri's scientific maps (batlow / vik), which would need their tables added.
3. **Default range.** Desktop lab: automatic (min–max, or ± largest magnitude) with a fixed option. Web viewer: automatic over the whole run between the 1st and 99th percentiles, because a few hot spots otherwise take the whole scale; whole-run min–max and fixed are offered. Which should be the default everywhere?
4. **Pressure at the boundary.** The default extends the pressure patch inward at boundary nodes (0.13 % against 2.85 % moment error in the balance test). r12c asked for plain averaging; plain averaging is kept as an option. Keep the extension?
5. **Commit the stress file?** 3.99 MB beside the 2.02 MB recording. It is regenerated by any curl run with `TISSUE_STRESS_OUT`; not committed here.
6. **The lab in the book.** `stress-inside` is in the desktop list and builds in the book's WASM but is in no chapter (proposal in `book-pass-numbers.md`).
7. **Desktop replay of the arm.** The desktop has no player for `.kenrun` recordings, so the arm's stress is shown in the web viewer and the desktop shows it on the lab's block (with cut planes). A recording player in the desktop workbench is the next step if the owner wants the arm there; the renderer and legend pieces are in place.
8. **Findings that need decisions elsewhere:** contact pressures are vertex spikes of up to 7 MPa (§3); the arm's raw pressure checkerboards strongly; fibre stress in thin tendon parts does not converge at 8 mm (§2). Each argues for local refinement driven by the ZZ map (r12c §5's octree), and the contact one for a pressure-patch output.
