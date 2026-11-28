# Neurovascular lane, round 2: the veins' walls read and pushed in the balance (vessels round 5) and the nerves grounded in their own tissue (nerves round 4)

Lane NV, 2026-11-28. Base `feature/accurate-arm-baseline` at `37d56cb8` (the merged round 1 of this lane). One helper
(branch `worktree-agent-af63f8559fb1fa981`, merged at `48985bbb`) did the nerve items of section 1; it did not fork.

All timings are at the CPU limit of 45 W (raised from 30 W at 09:25 MST on 2026-11-28), with the machine's load at
25–50 from the other lanes; they are not comparable with round 1's 30 W timings. Solver cost is given in counts.
Logs are in `/tmp/nv2-*.log` (not committed). *(judgement)* marks a reading no measurement decides.

**Words used here.**
- *Wall*: the faces of a tissue body that border a vein's channel. *Room*: the channel's cross-section now.
- *Free lumen*: the vein's tube-law lumen at its venous pressure with nothing pressing on it.
- *Held*: a vein whose walls have closed below its free lumen; they then press on it with the tube law's holding
  pressure.
- *Tied outer nodes*: the corners of the cubes a body's surface cuts that belong to no whole cube. In the arm they are
  not unknowns: each follows the whole cubes beside it (`BodySettings::tie_outer_nodes`).
- *Bed ground*: what a nerve's bed grips against.

---

## Summary

1. **Nerves: the bed's ground is the tissue the nerve is embedded in** (lead's decision 1; helper).
   - A table by nerve and stretch (`nerves/embedding.rs`, sourced from `gray1918`'s neurology pages): the median
     nerve within pronator teres, the radial nerve within triceps in the spiral groove, the septa and the lacertus
     elsewhere, the stations where no structure is in the model.
   - Offsets on the recorded curl are now −8.7 to +9.2 mm (round 3's rule: −68.8 to +32.1). Every measured nerve
     comparison is unchanged, because all of them run on bone frames.
2. **`mihata2025` is asserted with the septal stretch opened** (lead's decision 2). **It fails: +6.30 % against
   9.3 ± 2.6 % (band 6.7–11.9).** The band is not loosened. The variant with the bed intact (+7.03 %) passes.
3. **The walls' recovered traction does not go to nil as the cubes shrink, and the cause is found** (decision 3).
   - In the arm, the free walls' rms traction is 196, 323 and 230 mmHg on 8, 6 and 4 mm cubes.
   - Against Lamé's closed form for a channel through a tube, a free channel wall's error falls to 0.15 of the load
     on 0.75 mm cubes when the outer nodes are unknowns. With them tied, as the arm's are, it stays at 0.36–0.43 of
     the load from 1.5 mm down. **The ties, not the cube size, keep the recovered stress at a wall from converging.**
   - So the vein's pressure is now read as the wall's contact force itself: the pressure of the channel term
     (item 4). The walls' recovered traction stays a diagnostic.
4. **The room is measured in the vein's carrying bone's frame**, and the two-way coupling is **a term of the
   balance**, not a dead load (decisions 3 and 4).
   - The term is `biomech::tissue::coupled::WallChannel` with `biomech::vessel::channel::HeldVein`. The vein stores
     `L ∫ p dA`; its force on the walls and its consistent stiffness come from that energy.
   - It is booked in the energy ledger with the contact. What the ledger leaves unaccounted is the unbalanced
     force's work to 1e-16 J in every two-way balance in the arm, and to 1e-18 J in a unit case that converges in
     3 Newton iterations.
   - In P20's files: `coupled.rs` (+15/−11 lines, replacing round 1's node-load hook) and `coupled/ledger.rs`
     (+7/−1 lines). The new code is in a new file, `coupled/channels.rs`, and `coupled/node_loads.rs` is removed.
5. **Re-tests.**
   - Resting lumen: 2.82 mm (2.7 ± 0.75, `shima1992`). **Pass.**
   - Hanging distension: +30.9 % (27.2–41.8 %, `cappelletti2022`). **Pass.**
   - Contraction: at 0.30, 3 brachial stations are held, at up to 11.0 mmHg upright and 17.3 mmHg supine.
   - The `vedsted2006` lead is not like for like: the brachial veins lie outside the muscles. Its like-for-like
     reading, the pressure inside biceps, is printed but is not readable either (section 3.4).
   - Two way (section 3.5): the push opens the held brachial pair by 0.01–0.02 % of volume; round 1's drift was the elbow's own creep. The curl-angle sweep was stopped after 12° (section 3.6). **Workspace tests and the generator, book and lab checks were not run** (wind-down, section 4).

---

## 1. Nerves (helper; nerves round 4)

### 1.1 The ground by stretch (`crates/biomech_arm/src/nerves/embedding.rs`, new; `ground.rs`)

`TissueBinding::new` now takes the bodies' names, and binds each gripped node only to the ground its stretch is
embedded in. Round 3's rule is kept for comparison as `TissueBinding::to_any_body`. Each row is sourced to `gray1918`
(public domain, read in full in the local archive.org text) unless stated.

| Nerve | Stretch | Ground | Source |
|---|---|---|---|
| Median | root → bicipital groove | stations | p. 938 |
| | groove → above the elbow | medial septum | pp. 442, 589, 938; `buenogracia2022` (slides independently of biceps) |
| | above the elbow → pronator teres heads | lacertus | p. 938 |
| | between the pronator teres heads → FDS arch | **within `pronator_teres`** | pp. 446, 938 |
| | FDS arch → end | stations | |
| Anterior interosseous | all | stations | |
| Ulnar | root → upper arm | stations | pp. 939–940 |
| | upper arm → Struthers | medial septum | p. 940; `won2011` |
| | Struthers → cubital tunnel | medial septum (on the medial head of triceps, not within it) | p. 941; `ferremartinez2023`; `patra2026` |
| | cubital tunnel → end | stations (FCU is not a body) | |
| Radial | root → spiral groove | stations | p. 943 |
| | spiral groove → lateral septum | **within `triceps_lateral` + `triceps_medial`** | pp. 943–944 |
| | lateral septum → division | lateral septum | pp. 442, 943; `tubbs2009`; `pirri2026` |
| Posterior interosseous | all | stations (supinator is not a body) | |
| Superficial radial | all | stations (it runs beneath brachioradialis, not within it) | p. 944 |
| Musculocutaneous | all | stations (coracobrachialis is not a body; the nerve runs between biceps and brachialis) | p. 935 |
| Axillary | all | stations | p. 934 |

- **The fascial grounds are carried by the bones (derived).** The recording keeps only the nine bodies' surfaces, not
  the membranes' nodes. In the model the septa are bound to the humerus, the sleeve slides on the bodies without
  friction, and the lacertus and forearm fascia are off by default.
- **Nodes bound to a body, now against round 3's rule** (gripped nodes in brackets): median 8 / 141 (851), ulnar
  0 / 47 (805), radial 69 / 128 (475), posterior interosseous 0 / 16 (90), superficial radial 0 / 61 (209),
  musculocutaneous 0 / 74 (427).
  - Only 8 of the 33 nodes in the pronator-teres stretch are within reach of that body.
  - The radial nodes all reach `triceps_lateral`; none reaches `triceps_medial`.
- **Ground offsets on the recorded curl** (`elbow-curl.kenrun`): all lines **−8.66 to +9.22 mm** (median −8.66 to
  +1.93, radial −0.02 to +9.22, the others 0).
  - Round 3's rule gives −68.75 to +32.07 mm on this recording. Round 1's −61 to +31 mm was on the older recording.
- **The living bed against bone frames:** excursions now differ by at most 0.003 mm (was 0.26); peak strains are
  unchanged.

### 1.2 The measured comparisons, re-run (`tests/nerves.rs`, measure profile, all included)

| Comparison | Model | Measured | Result |
|---|---|---|---|
| `tomazin2026` | 3.81 mm | 3.8 ± 1.2 | pass, unchanged |
| `dilley2003`, upper arm | 5.17 mm | ≤ 10.4 | pass, unchanged |
| `dilley2003`, wrist | +1.03 % | 1.1 ± 0.2 (SEM) | pass, unchanged |
| `novak2012` | 7.12 / 1.16 mm | 7 ± 3 / 2 ± 2 | pass, unchanged |
| **`mihata2025`, septal stretch opened (now asserted)** | **+6.30 %** | **9.3 ± 2.6 (SD; 7 fresh-frozen, 2 F 5 M, 66.4 ± 1.6 y)** | **FAIL** |

- These are set motions on bone frames, so the change of binding cannot move them. The printed comparisons are
  identical before and after: `nagashima2021`, `nagashima2022`, the Wright series, `kleinrensink1995`, `dilley2007`.
- **Mihata variants printed beside the assertion:**
  - bed intact: +7.03 % (round 3's assertion, a pass);
  - cut at the upper arm: +7.22 %;
  - opened, with the forearm at −85° and the wrist at −79° (Table 3's footnote; the angles are the helper's
    judgement): +6.39 %;
  - opened with a 60 mm gauge: +6.30 %.
- **Why it fails (judgement):** opening the bed lets the ulnar line take up its slack along the exposed septal
  stretch, so less of the elbow's flexion strains the cubital segment. The fix would lie in the cadaver bed (it is
  calibrated on embalmed specimens, `kleinrensink1995`, against Mihata's fresh-frozen ones) or in the bed's shape, not
  in the binding.

Tests: the `biomech_arm` library 71/71 (all 14 nerve unit tests), the `nerves` binary 13/14 (the failure is the
assertion above); 56 s at 45 W.

## 2. The walls' traction as the cubes shrink (the lead's convergence table)

### 2.1 In the arm (`measure_the_wall_traction_as_the_walls_cubes_shrink`, `tests/veins.rs`)

The five walled bodies (biceps short head, brachialis, brachioradialis, ECRL, pronator teres) are on cubes of their
own (lane T's `cube_edge`); the others stay on 8 mm. The state is static at rest (every body at 0.02), the arm
hanging, with the walls' faces free (one way). The traction must be nil.

| Walled bodies' cubes | Their nodes | Faces' traction rms (mmHg) | Its pressure part | Its deviator part | Stations' mean traction | Faces' extremes | Stations held | Counts (iterations / factorisations / line-search trials) | Time |
|---|---|---|---|---|---|---|---|---|---|
| 8 mm | 3,674 | 196.3 | 297.8 | 220.9 | −764 to +380 | −947 to +466 | 0 | 425 / 858 / 1,014 | 327 s |
| 6 mm | 6,489 | 322.6 | 422.9 | 274.0 | −1,239 to +636 | −1,350 to +855 | 0 | 1,136 / 2,290 / 4,261 | 1,311 s |
| 4 mm | 15,565 | 229.8 | 311.8 | 251.2 | −1,051 to +507 | −1,353 to +808 | 0 | 707 / 1,438 / 2,809 | 1,601 s |

- **It does not converge.** Both parts are of hundreds of mmHg at every size, and they partly cancel.
- A channel is 2–4 mm across, so even the 4 mm cubes do not resolve it. Finer cubes for the five bodies would cost
  several times the 4 mm run (whose start alone was 707 iterations).

### 2.2 Against a closed form (`biomech/tests/tissue_channel_walls.rs`, new)

**The case.** A channel 7 mm across through a tube of the muscles' ground substance 24 mm across and 6 mm long, in
plane strain. The ground substance has μ 5,230 Pa (`eby2015`) and K 1e8 Pa (`tissue-spec.toml`).

- The tube is built as the arm's bodies are: laid over a lattice from its surface (the channel's wall cuts the
  cubes), with each cube's energy taken over the tissue it holds.
- One surface is pressed by p = 100 Pa, through the same face-to-node forces the channel term gives.
- By Lamé's solution the normal traction is p on the pressed surface and nil on the other.

**Error of the recovered traction on the free channel wall, over the load** (the outside pressed), by recovery: the
default patch recovery with the extended pressure, plain averages, and the patch without the points of half-empty
cubes.

| Cubes (mm) | Nodes | Tied: patch | Tied: averages | Tied: patch, floor 0.5 | Untied: patch | Untied: averages | Untied: patch, floor 0.5 |
|---|---|---|---|---|---|---|---|
| 3 | 231 | 1.568 | 1.673 | 1.578 | 1.567 | 1.670 | 1.577 |
| 2 | 624 | 0.586 | 0.639 | 0.586 | 0.582 | 0.632 | 0.582 |
| 1.5 | 1,260 | 0.425 | 0.529 | 0.470 | 0.355 | 0.474 | 0.410 |
| 1 | 3,640 | 0.395 | 0.483 | 0.430 | 0.208 | 0.305 | 0.237 |
| 0.75 | 7,956 | 0.357 | 0.415 | 0.388 | **0.146** | 0.234 | 0.174 |

- **Untied, the error falls with every refinement**, by about h^1.4 (0.58, 0.36, 0.21, 0.15). The outside
  (a large convex surface), free, reads under 0.05 of the load, tied or not.
- **Tied, it stalls at 0.36–0.43 of the load** from 1.5 mm down. The pressed wall behaves the same: 0.36 against
  0.15.
- The default recovery is the best of the three. Excluding the half-empty cubes' points does not help.
- **Asserted** (`measure_the_traction_on_a_channels_wall_as_the_cubes_shrink`, ignored, 26 s): untied, the error
  falls from 2 mm cubes down and is under 0.2 on 0.75 mm; tied, it is more than twice that.
- **Why (judgement):** a tied outer node follows the whole cubes beside it, so the field in the cut cubes is the
  inner field carried out. The surface cannot take the stress its boundary condition demands. The ties are the
  tissue lane's choice (on in `BodySettings::with_spacing`) and are not this lane's to remove. A recovery that
  knows the ties (fitting only the whole cubes and imposing the surface's traction) is a candidate for the stress
  owner.
- **What this changes.** No lattice the arm can afford makes the walls' recovered stress a reading. The vein's
  pressure is therefore the wall's contact force itself: the channel term's pressure (section 3). By equilibrium
  that is the traction on the wall, up to the solver's tolerance.

## 3. The veins (vessels round 5)

### 3.1 The room in the carrying bone's frame (`biomech::tissue::coupled::WallChannel`)

- A channel's room is `π (r + sheath)²` in the resting balance, less the walls' movement onto the channel since
  then (each face's movement along its normal then, times its area then, over the station's length).
  - The movement is measured in the frame of the vein's carrying bone (`biomech_arm::veins::carrying_bone`): the
    humerus for the brachial pair, the radius and the ulna for the forearm pairs.
  - This is affine in the nodes' positions for a given pose: `A = base + Σ gₙ · Rᵀ(xₙ − o)`.
- **Bones (judgement, sourced in part).** The brachial veins run with the artery in the medial bicipital groove along
  the medial septum, which is fixed to the humerus (`gray1918`; `volume-rules.toml`). Which bone holds a forearm
  vein's bed is a judgement.
- **What it fixes.** Round 1's room was measured against the world, so a forearm body turning with the forearm read
  as a squeeze. A body that moves with the carrying bone now leaves the room as it was. The humerus does not move in
  the elbow's runs, so the brachial readings are the same as round 1's.
- The reading is made in `WallReader::settle`, which takes the resting balance as the channels' measured shape, as in
  round 1. `WallReader::read` now takes the skeleton's pose. A reader that is not settled is an error.

### 3.2 The vein as a term of the balance (`HeldVein`, `coupled/channels.rs`)

- **The law** (`biomech::vessel::channel::HeldVein`, `ChannelLaw`).
  - The vein presses nothing while the room is at least its free lumen.
  - Closed below that, it presses with `holding_pressure` (the venous pressure less the tube law's transmural
    pressure at the room's share), down to the shut lumen (a tenth of the law's zero-pressure area,
    `thalhammer2007`), below which the pressure stays.
  - Its stored energy is `Φ(A) = ∫_A^{A_free} p da`, in closed form through the tube law's transmural pressure:
    `Φ = c [F(t_free) − F(t) − (P_v − t) a(t)] + c (P_v − t_free) a(t_free)`, with `F(t) = ∫₀ᵗ a(s) ds` (tanh and
    power branches integrated).
  - Unit test: `a_held_veins_energy_is_its_pressures_integral`. The pressure equals `holding_pressure` to 1e-6; the
    central-difference derivatives match the pressure to 1e-4 and the slope to 1e-3.
- **The term** (`ChannelTerm`, an `EnergyTerm`).
  - Energy `L Φ(A(x))`; force `L p R g` on each wall node (away from the channel); stiffness `−L p′(A) (Rg)(Rg)ᵀ`.
  - The stiffness is positive semi-definite, because the pressure falls as the room grows. It is the force's exact
    derivative, the Newton tangent included, since A is affine in x.
  - Couplings are declared as the tendon lines' are, and the factorisations are reset when the channels are set.
  - Unit test: `a_channels_force_and_stiffness_are_its_energys_derivatives`.
- **Converges and is booked** (`a_channel_pushes_on_its_wall_within_the_balance_and_the_ledger_books_it`, not
  ignored, 0.02 s).
  - The case: a 32 mm block whose top is a channel's wall, with a spring law pressing 50–120 Pa.
  - The balance takes **3 Newton iterations**, and the wall moves away from the channel.
  - The ledger's contact line equals the channel's energy to 1e-12. Its change equals the channel's to 1e-9. The
    unaccounted line equals minus the unbalanced force's work to 1e-18 J.
- **The ledger.** The channels are a stored energy of the shape and the carrying link's pose. They are added to
  `contact_of`, so the ledger splits their change as it splits the contact's: the tissue's share along the step's
  path, and the rest the link's work. The push on the carrying link is not passed to the skeleton (a fraction of a
  newton, judgement; documented).
- **P20's files, exactly** (for the lead):
  - `crates/biomech/src/tissue/coupled.rs` (+15/−11):
    - `mod channels` and its `pub use`, replacing `mod node_loads`;
    - the `channels` field, replacing `node_loads`, and its init;
    - the `GroupTerms::channels` entry and its fill, `self.group_channels(group, kinematics)?`;
    - the loop in `system_with`;
    - a new error variant, `CoupledError::ChannelAcrossGroups`.
  - `crates/biomech/src/tissue/coupled/ledger.rs` (+7/−1): the channels added to `contact_of`'s second sum, and the
    `contact` field's doc.
  - New: `coupled/channels.rs`. Removed: `coupled/node_loads.rs` (round 1's dead load; nothing else used it).
  - With no channel set, the solves are those of before, bit for bit: there is no term and no coupling.

### 3.3 Resting lumen and distension, re-tested (`measure_the_deep_veins_on_their_channel_walls`, asserted)

| Target | Model | Measured | Result |
|---|---|---|---|
| Resting lumen, the brachial pair at site A′, supine, arm at heart level | 2.82 mm (medial 2.83, no wall; lateral 2.82, room 12.18 mm²) | 2.7 ± 0.75 mm (`shima1992`, 59 cadaver sides) | **pass** |
| Distension with the arm hanging, supine, same stations | +30.9 % (+31.0, +30.9) | between +27.2 % and +41.8 % (`cappelletti2022`, 30 adults; a transfer from the superficial veins) | **pass** |

- Upright and hanging, no station is held at 0.02 or 0.15. The rooms are 1.21–3.12 times the free lumen.
- Run: 1,423 s for three states (0.02, 0.15, 0.30) at 45 W, load about 30.

### 3.4 Contraction and the `vedsted2006` lead (printed)

- **Flexors at 0.30, upright, hanging, one way.** The walls close on 3 of 39 brachial wall stations, to 0.81 of the
  free lumen: 1 medial station at up to 8.1 mmHg and 2 lateral ones at up to 11.0 mmHg. Volume ratios: 1.134 and
  1.156 (1.140 and 1.162 at rest). No forearm station is held.
  - Round 1 found 3 stations at up to 4.8 and 10.3 mmHg.
- **The lead is not like for like.**
  - `vedsted2006` (abstract) measured the pressure inside biceps by catheter: 30–42 mmHg at 10–20 % MVC.
  - The brachial veins lie outside the muscles, in the medial bicipital groove (`gray1918`), so what presses them is
    not an intramuscular pressure.
  - A held vein's pressure is bounded by its venous pressure plus 2.6 mmHg (the shut lumen). Upright at site A′ that
    is about 30 mmHg, which is in vedsted's range by coincidence, not by mechanism.
- **The like-for-like reading, printed: the pressure inside the bodies.** This is `−tr σ/3` of their full cubes, the
  bricks' volume law (the stress module's `p = −κ ln θ/θ`).

| Flexors | Biceps long: mean (10th / 50th / 90th percentile) | Biceps short | Brachialis |
|---|---|---|---|
| 0.02 | −170 (−660 / −144 / +284) | −155 (−539 / −194 / +348) | +152 (−1,431 / +663 / +1,328) |
| 0.15 | −367 (−1,138 / −325 / +252) | −314 (−1,387 / −118 / +787) | +170 (−2,230 / +402 / +2,473) |
| 0.30 | −576 (−1,646 / −634 / +660) | −983 (−3,934 / −584 / +1,443) | +43 (−3,667 / −366 / +3,698) |

(mmHg)

- **Not a reading either.**
  - Single bricks scatter by thousands of mmHg: the Q1/P0 bricks' pressure checkerboard, near incompressibility.
  - The bodies' means are negative and grow more negative with activation. In the decoupled law the fibres' stress
    is deviatoric, `t (a⊗a − I/3)`, so a straight fibre in tension balances its free sides with `p ≈ −t/3`: suction,
    not the rise in pressure a curved, contracting muscle shows.
  - Reading an intramuscular pressure needs the fluid phase (or a curvature reading) the model does not have
    *(judgement)*. Data request: a deep-vein ultrasound during contraction (round 3's), now joined by the full text
    of `vedsted2006`.

### 3.5 Two way, static (`measure_the_deep_veins_pushing_on_their_walls`)

The state is flexors at 0.30, supine, the arm hanging, on the volume's bodies at 8 mm. One way, 3 brachial stations
are held, the largest at 17.30 mmHg.

**The drift round 1 saw is the tissue's own creep, not the veins.**
- The elbow's solves are time steps of 10 ms with the fibres' rate laws. A static state reached by them still creeps.
- One more one-way step of the same state closes the brachial pair by 0.15 % and 0.11 % of their volume and raises
  the held pressure to 18.51 mmHg. A further one does so again: −0.16 % and −0.28 %, to 19.98 mmHg.
- Round 1's four two-way passes rose 17.0 → 23.0 mmHg in the same way.
- A static balance with the fibres held still (`CoupledTissue::hold`) does not converge from this state: 2.48 N is
  left after 400 iterations.
- So the veins' push is measured as a pair: the same step from the same shape (`TissueShape`), one way and then two
  way.

| Force tolerance | One way: largest held pressure | Two way: largest held pressure (the channels' own) | The push alone: brachial pair's volume, two way less one way (of reference) | Ledger: unaccounted less the unbalanced force's work | Counts, one way / two way (iterations; factorisations; line-search trials) |
|---|---|---|---|---|---|
| 10 mN | 18.51 mmHg | 18.41 (18.42) mmHg | +0.018 %, +0.013 % | +1e-16 J, −1e-16 J | 334; 630; 694 / 185; 349; 375 |
| 5 mN | 19.66 mmHg | 19.61 (19.61) mmHg | +0.022 %, +0.009 % | +8e-17 J, +9e-17 J | 187; 359; 368 / 198; 377; 397 |

- **The push has the right sign and is small.** The held veins press their walls back by about 0.1 mmHg less than
  one way leaves them, and open the pair by 0.01–0.02 % of their volume. The forearm pairs do not change (nothing is
  held there).
  - Round 1 estimated the push as about 0.07 N a held station (*our arithmetic*: 2.4 kPa on about 30 mm²), a few mN
    a node. The pair shows how little that moves walls that the bodies and the fascia behind them hold in place
    *(judgement: which of them holds most was not separated)*.
- **Converged in the integral, not station by station.** The push on the pair's volume agrees between 10 and 5 mN to 0.004 % of the volume, but a pair of steps differs at single stations by a few per cent of room either way (section 3.6), so the push is not resolved station by station at these tolerances. It is reached in one
  balance whose cost is that of a one-way step: 185 and 198 iterations against 334 and 187.
  - The term adds a dense block per held station (its wall's nodes) to the factorisation. The count of factorisations
    does not rise.
- **Booked.** In every balance, one way and two way, the ledger's unaccounted line equals minus the unbalanced
  force's work (its `newton` line) to 1e-16 J. The channels' energy is in the contact line.
  - The unbalanced work itself is ±1–2e-2 J a balance at 10 mN (±1e-2 at 5 mN), the same one way and two way: it is
    the tissue's tolerance, not the veins'.
- Run time 2,231 s at 45 W, load about 30: 1,521 s to the state, then 130–260 s a step.

### 3.6 Through the curl's angles (`measure_the_deep_veins_through_the_curls_angles`): stopped after 12°

The run was stopped by its PID after 49 minutes, on the coordinator's wind-down, while it was turning to 60°. Only
the 12° state was measured (upright, hanging, merged base `a379fbce`).

- **At rest, one way:** no station is held. The rooms are 1.20–3.06 times the free lumen. The brachial pair's
  volumes are 1.140 and 1.162, the same as section 3.3.
- **Flexors at 0.30, one way:** 1 medial station (up to 4.6 mmHg) and 2 lateral ones (up to 5.3 mmHg) are held.
  - One more step creeps to 6.4 and 8.2 mmHg (section 3.5's creep).
  - Section 3.4's 8.1 and 11.0 mmHg came after the state was reached through 0.15, so the path differs.
- **Two way, the same step:** the medial station is at 6.3 mmHg and the lateral ones at up to 9.5 mmHg.
  - The held stations' rooms differ from the one-way step's by +0.35 %, −4.52 % and −2.93 %.
  - A lateral radial station that was not held at the start is held two way, at 17.4 mmHg.
  - **Station by station, the two balances differ by more than the push.** The push is a few mN a node against the
    10 mN tolerance, and the contact balance is not unique at that tolerance. Integrated over a vein (section 3.5),
    the difference is 0.01–0.02 %.
  - **So the push is not resolved station by station at 10 mN; only its integral is.**
- **Not measured:** 60° and 110°, where the forearm pairs' bone-frame room is tested in motion. To resume, run the
  test with `VEIN_ANGLES=60,110` (about 1.5 h at 45 W, load about 30). It settles at 12° first.

### 3.7 Default and toggle

- `veins=channels` (one way, the room in the bone's frame) stays the **default**.
- `veins=two-way` stays **staged**: measured in static states, and not yet in the curl's steps. `TissueElbow::follow`
  hands its callback `&Self`, so a run cannot set the channels between steps without a change to the tissue lane's
  `tissue_elbow.rs`.
- A run with the veins one way is the same, bit for bit, as one without.

## 4. Checks

All are on the branch after merging the working branch at `a379fbce`, unless stated. The coordinator's wind-down
came before the final runs.

- **Workspace tests: NOT RUN** (skipped on the coordinator's instruction). The base has about 31 failures.
  - This lane adds one known failure: `nerves` `mihata2025`, the assertion of section 1.2 (6.30 % against 9.3 ± 2.6).
- **Run and passing** (before the last merge, except where stated):
  - `biomech` library channel tests 5/5, including `a_channels_force_and_stiffness_are_its_energys_derivatives` and
    `a_held_veins_energy_is_its_pressures_integral`;
  - `tissue_channel_walls`: the term test (not ignored), and the closed-form measurement (ignored, run: pass);
  - the `biomech_arm` library 71/71;
  - `nerves` 13/14 (helper; the failure above);
  - `veins`: the channel-wall measurement (asserted, pass), the two-way and convergence measurements (printed).
- **Clippy** (`biomech`, `biomech_arm`, all targets, after the merge): clean, once a type-complexity warning in
  `walls.rs` was fixed (`StationIndex`).
- **rustfmt** on this lane's files only. `coupled.rs` and `ledger.rs` were left unformatted, being P20's.
- **`python3 tools/book/sources.py check`:** 2,227 sources ok (after the merge).
- **Not run (wind-down):** `arm_builder --check`, `--volume --check`, `arm_volume --check`, `./book/build.sh`,
  `node tools/labcheck/labcheck.mjs`.
  - This lane changes no generator input: no volume rule, no `tissue-volume.json`, no `arm.json`.
  - The merge brought only the R26b rule-text change in `tissue-volume.json`. No book or lab file is touched.
- **Not touched:** proofs.
- **To resume:**
  - run the workspace tests in the measure profile;
  - run the generator checks, the book and labcheck;
  - run the sweep's remaining angles;
  - fix the two-way measurement's per-station room print. It is fixed in source but was not re-run: section 3.5's
    held rooms column was misaligned in that run and is not quoted.

## 5. For the lead and the owner

1. **`mihata2025` fails as decided** (6.30 % against 9.3 ± 2.6). Should the failing assertion be merged as it stands
   (the owner's rule: never loosen)? The helper's other questions:
   - Should the wrist-extended, supinated variant (6.39 %, Table 3's own condition, angles judged) be the asserted
     one?
   - Should the cadaver bed get a fresh-frozen calibration? It is `kleinrensink1995`'s, from embalmed specimens.
   - The triceps lateral head now drags the radial nerve up to 9.2 mm on the curl, where it lies in the groove
     against bone. Is that plausible, or is the groove's floor (the humerus) the better ground?
   - Only 8 of the 33 nodes in the pronator-teres stretch reach that body. Should the body's head (humeral or ulnar)
     be checked against the nerve's course?
   - The fascial grounds are carried by the bones because the recording does not keep the membranes' nodes. Should
     the recording format carry them (the tissue lane's)?
2. **For P20 (solver owner): exactly what was touched.**
   - `coupled.rs` +15/−11: round 1's node-load hook is replaced by the channels hook at the same six places, plus
     one error variant.
   - `coupled/ledger.rs` +7/−1: the channels are added to `contact_of`.
   - New `coupled/channels.rs`; `coupled/node_loads.rs` removed.
   - No change to `economy.rs`, `newton.rs` or `near_balance.rs`.
3. **For the stress owner (`biomech::tissue::stress`, judgement).** With the outer nodes tied, the recovered stress
   at a cut surface does not converge (section 2.2), in any body, not only at the veins' walls. A tie-aware recovery
   is open: fit the whole cubes only and impose the surface's traction. This bears on every chapter that shows stress
   at a surface.
4. **The two-way term in the curl.** `TissueElbow::follow` hands its callback `&Self`, so a run cannot set the
   channels between steps. A `&mut Self` callback, or a hook that updates the channels' venous pressures each step,
   in `tissue_elbow.rs` (the tissue lane's) would let `veins=two-way` run in the curl. On this round's evidence it
   would change the curl by little (the push moves a held vein by 0.01–0.02 %).
5. **Static states creep.** The elbow's by-hand solves are time steps, and a state reached by them still moves by
   0.1–0.3 % of the veins' volume a step. A static balance with the fibres held still does not converge from such a
   state (2.48 N left after 400 iterations). Measurements that compare states should pair their steps, as section 3.5
   does.
6. **Data requests:** the full text of `vedsted2006` (catheter site and posture); a deep-vein ultrasound of the
   brachial veins during an isometric curl (round 3's request); Mihata's fresh-frozen bed (nerve excursion with the
   septum intact and opened).

## Sources

No new source. The ids used:
- veins: `shima1992`, `cappelletti2022`, `oue2017`, `shoemaker1999`, `thalhammer2007`, `wiig1983`, `vedsted2006`,
  `eby2015`, `gray1918`;
- nerves (helper): `gray1918`, `mihata2025`, `buenogracia2022`, `won2011`, `ferremartinez2023`, `patra2026`,
  `tubbs2009`, `pirri2026`, `tomazin2026`, `dilley2003`, `novak2012`, `kleinrensink1995`.
- The helper updated the notes of `gray1918` (neurology pages, read in full, public domain), `mihata2025` (methods and
  Table 3 re-read in the Europe PMC full text) and `buenogracia2022` in `reference/sources/muscle-anatomy.toml` and
  `nerves.toml`.

**Register:** no new constant.
- `carrying_bone` is a judgement per vein, documented in code.
- The shut lumen and the tube law are round 3's.
