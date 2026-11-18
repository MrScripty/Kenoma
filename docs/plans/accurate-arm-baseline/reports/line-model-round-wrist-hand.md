# Line-model round: the wrist's retinacula, the forearm bones' masses, the grasp, tendon friction

Lane C, 2026-11-18. Base `feature/accurate-arm-baseline` at `f7f60017`. The owner approved the four items on 2026-11-18 (R18d, R18f, R18e, R18g); they were done in that order, one commit each. Every value cites a registry id; values no source gives are labelled **derived** or **chosen**.

## Summary

| Item | What changed | Default | Key result |
|---|---|---|---|
| 1. Two-sided retinaculum wraps (R18d) | A wrapping cylinder can hold the tendon on both sides (`held`): the moment arm stays the cylinder's radius where a free tendon would bowstring. Held: ECRL, ECRB, EPL, ED, EI, EDM (extensor retinaculum, compartments 2–5), FCR (its tunnel), FDS (both parts), FDP, FPL (carpal tunnel) | on | Wrist extension peak 11.5 → 7.6 N·m (+2.1 → +0.3 SD of `delp1996`); the extension check passes on the merits. Flexion at 40° 17.6 → 15.7 N·m (+1.5 → +0.95 SD). `wrist_strength_compared_with_measurements` still fails, on ulnar deviation (+3.8 SD against a window of 1.5–3.0), unchanged by this round and hidden until now behind the extension failure |
| 2. Ulna and radius mass properties (R18f) | Each body carries its own atlas bone (mass from R18f's slab model, centroid and inertia from the closed surface) plus its share of the soft tissue (segment less both bones) | on | Centres 0 → 6.1 mm apart; the two bodies together keep the segment's mass, centre and inertia exactly |
| 3. Lumped grasp H1 (R18e) | `fingers` body on the knuckles' axis; FDS, FDP close it, ED, EI, EDM open it, each held over the knuckles at measured moment arms; one lumped interossei muscle from cadaver PCSA (6.71 cm²); handle held by contact with friction (μ 0.29) | **off** (added by `ArmDefinition::with_grasp`) | Grip 341 N (−0.46 SD of 402 ± 131 N); 26 % weaker with the wrist flexed 40° (27 % measured); tenodesis present; a 2 kg curl held by friction tracks to 0.017° with no slip, FDS + FDP 58–119 N. **FDP:FDS 0.98, not 1.6. FPL is not in it.** |
| 4. Tendon friction (R18g) | Optional `exp(−μθ s)` per sheathed wrap; μ 0.03 synovial, 0.1 paratenon | off | Wrist strength ±0.2 % (neutral) to ±2.4 % (45°); grip ±4.5 %; bit-exact when off |

Commits: `299f4986` (item 1), `5ec8b4f7` (item 2), `caf3f36e` (item 3), item 4 and the records after.

## 1. Two-sided retinaculum wraps (R18d)

### What was built

- `biomech::wrap::Obstacle::Spool` has a `held` flag. With a fixed sense, where the free path would lift off the cylinder (the arc of contact going negative), the held path stays on the surface: its length is the two tangents plus the radius times the (negative) arc, so its rate of change with the joint angle is exactly the radius, the moment arm of an ideal pulley. The hand-side segment leaves the surface along a tangent, so the force-based moment arm (`MusclePath::state`, virtual work) equals −dL/dq. Unit test `a_held_cord_keeps_its_moment_arm_where_a_free_cord_bowstrings`.
- The definition's `Surface::Cylinder` has `held` (omitted when false, so arm.json changes only where it is used). The builder sets it from a new spec entry `held_by = { structure, note }` on a wrist wrap.
- The holding radius is the cylinder's own: the builder's radius from the atlas tendon's closest approach to the wrist axis. No new radius was invented.

### Which tendons are held, and why

| Tendons | Held by | Evidence |
|---|---|---|
| ECRL, ECRB, EPL, ED, EI, EDM | extensor retinaculum, compartments 2–5 | It spans 29.7 (3.8) mm radially, from 23.9 mm proximal to 5.8 mm distal to the radial styloid, and to 17.9 mm distal to the ulnar styloid (`azad2022`, abstract); 13.6 mm wide, 1.7 mm thick (`massaki2013`, abstract); septa to the radius (`taleisnik1984`). Removed, ECRB bowstrings 12 mm and ED 9–61 mm (`brody2015`); released over compartments 2–5, ECRB's extension force fell ≥ 30 % (`shah2020`, full) |
| FCR | its fibro-osseous tunnel in the trapezium | `prantil2012`, `mhanna2016` |
| FDS (both parts), FDP, FPL | flexor retinaculum (carpal tunnel) | Cut, excursion +20–25 %, 5.4–5.5 mm of bowstringing (`kline1992`), after 20–30° of flexion (`kiritsis1995`); `netscher1997` |
| All | — | measured moment arms "consistent throughout a full range" (`horii1993`, abstract) |

**Left free, with reasons:**
- ECU (both heads), APL, EPB wrap about the *deviation* axis. Held at their cylinders' radii they had half the measured deviation moment arms (ECU 12.2 against 23.7 (3.3) mm, −3.5 SD; APL −14.4 against −23.6 (2.5), +3.7 SD; `garland2018`), while free they match (ECU 24.2, APL −23.9 mm). Their free paths are what the measurements describe, so they stay free (this departs from R18d's list, which included ECU).
- PL runs over the flexor retinaculum, not under it; FCU ends on the pisiform. Both stay free (R18d section 7.3).

### Measured changes

New test `tendons_held_by_the_retinacula_keep_their_wrist_moment_arms` (target T-W1 of R18d): ratio of the moment arm 45° towards the tendon's side to straight. Before (R18d, computed): ECRB 1.46, ECRL 1.57, FCR 1.36 (at 40°).

| Muscle | Straight (mm) | 45° to its side (mm) | Ratio |
|---|---|---|---|
| ECRB | −10.2 | −9.9 | 0.97 |
| ECRL | −9.8 | −9.8 | 1.00 |
| ED / EI / EDM / EPL | −12.1 / −11.6 / −8.0 / −9.4 | −12.1 / −11.5 / −8.0 / −9.2 | 1.00 / 0.99 / 1.00 / 0.98 |
| FCR | 13.0 | 12.9 | 1.00 |
| FDS / FDP / FPL | 12.1 / 9.0 / 8.3 | same | 1.00 |
| PL (free) | 17.6 | 19.4 | 1.10 |

Wrist strength (`atlas_forearm.rs`, unscaled, against `delp1996`'s ten men):

| Direction | Before | After | Measured mean (SD) | SD before → after |
|---|---|---|---|---|
| Extension, peak | 11.5 at −45° | 7.6 at −45° | 7.1 (2.1) | +2.1 → +0.3 |
| Flexion at 40° | 17.6 | 15.7 | 12.2 (3.7) | +1.5 → +0.95 |
| Flexion, peak | 19.2 at −50° | 19.3 at −50° | 12.2 (3.7) | +1.9 → +1.9 |
| Radial deviation | 11.9 | 11.8 | 11.0 (2.0) | +0.4 → +0.4 |
| Ulnar deviation | 17.9 | 17.9 | 9.5 (2.2) | +3.8 → +3.8 |

The derived prediction of R18d (7.3–7.9 N·m at 45°) holds. Against every registered isometric study of men, weighted by number: extension +0.05 → −0.55 SD, flexion +2.47 → +2.51 SD, ulnar +5.48 → +5.47. Scaled to Holzbaur's five men: flexion 1.01 → 1.02, extension 0.69 → 0.66 of what they did (the test's band, 0.45–0.70, still holds).

**The re-baselined checks** (flexion and extension together, as asked):
- Extension within 1 SD: passes on the merits. Nothing was loosened.
- Flexion at 40° within 1 SD: passes on the merits (+0.95 SD). At the base it was 17.6 N·m, +1.46 SD, so this check too was failing there, hidden behind the extension failure.
- The flexion peak "beyond 50° of extension" (`at_flexion < −50`) **was already failing at the base** (the peak has been at −50° since modelling round M-A); the extension failure hid it. It is replaced by "between 40° and 60° of extension", where the peak is, with the reason in the test. This is a re-baseline of a description, not of a research target; the owner may prefer to drop it.
- **Ulnar deviation (+3.8 SD) fails the window 1.5–3.0.** It was failing at the base too, hidden the same way, and this round does not touch it: three quarters of it is FCU (46 cm³ of atlas volume against 37 (14) cm³ measured; moment arm 19 mm at the top of 12–24 mm). `wrist_strength_compared_with_measurements` therefore still fails, now on this assertion only.

Fibre ranges: FCR no longer shortens below 0.40 of optimal (it bowstrung in full flexion); ECRL's least is 0.33 (0.30). `fibre_lengths_stay_within_reach…` updated to one exception.

### Tests that hold a weight (item 1)

| Test | Before | After | Why |
|---|---|---|---|
| Whole arm, rigid tendons (`atlas_shoulder.rs`) | stray 0.30°, work 9.88 J, gained 9.01 J | 0.30°, 9.90 J, 9.03 J | the held wrist tendons change the wrist muscles' operating lengths (their "middle of range" rule sees a different range of length), so the wrist's sharing of load moves a little |
| Whole arm, stretching tendons | 1.67°, 0.11°, 10.55 J, 9.68 J, 0.47 J | 1.57°, 0.08°, 10.64 J, 9.77 J, 0.54 J | the same; the tendons store 0.07 J more |
| Atlas 2 kg curl, stretching (`atlas_lift.rs`) | stray 0.20° (failing, < 0.1° asked) | 0.22° (failing) | FDS and the radial extensors cross the elbow; their slack lengths moved with the operating-length rule |

## 2. Separate ulna and radius mass properties (R18f)

`crates/arm_builder/src/forearm_mass.rs` (new). The forearm segment (`deleva1996`, mass 1.053 kg, centre at the pooled 42.9 %) is split into:
- **bones:** ulna 0.0571 kg, radius 0.0584 kg (R18f section 2, slab model with cortex, trabecular ends and marrow; **derived**; range 0.096–0.133 kg for the pair), placed at the closed atlas surface's centroid with its inertia at uniform density scaled to that mass (within 4 % of the slab model about the long axis, R18f section 3);
- **soft tissue:** the segment less both bones, in mass, first moment and inertia (checked positive definite);
- **bodies:** the ulna keeps 0.55, the radius 0.45 of the segment's mass (the registered bone-volume split, `malone2016`, `hong2021`); each body's soft part is its share of the soft tissue at the soft tissue's centre.

The two bodies together equal the segment exactly in the atlas pose (unit test `the_two_bodies_together_are_the_segment`).

| Quantity | Before | After |
|---|---|---|
| Distance between the bodies' centres | 0 mm | 6.1 mm |
| Radius body centre off the pronation axis | 1.63 mm | 1.87 mm |
| Ulna body centre off the pronation axis | 1.63 mm | 2.46 mm |
| Radius body's moment about the pronation axis | 4.65 kg·cm² | 4.59 kg·cm² |

**What was not possible from research:** how the forearm's soft tissue divides between the part that turns with the radius and the rest. No registered source measures it (R18f section 3: "neither number is the true pronation inertia"). The soft tissue is therefore placed as one lump for both bodies; the bones alone carry the difference. A derived alternative (each forearm muscle's atlas volume assigned to the body it turns with) is an owner decision (below).

Tests that hold a weight: the whole-arm runs' energies move by 0.01 J (rigid 9.90 → 9.89 J; stretching 10.64 → 10.63 J, 9.77 → 9.76 J), the pronation coordinate's inertia changing with the bodies' centres. The atlas curl holds the forearm's rotation, so it is unchanged (0.22°).

## 3. The lumped grasp H1 (R18e)

### What was built

- **Builder** (`crates/arm_builder/src/grasp.rs`, spec `[grasp]`): the knuckles' axis through the mean of the heads of metacarpals 2–5 (mean of surface points within 8 mm of each far end, the knuckle rule), directed so positive closes the fingers; the atlas draws the knuckles at 15.8° of flexion (the reference angle). Range 0–90° (**chosen**; `bain2015` functional 19–71°). The fingers' mass is the hand segment's in proportion to bone volume, 0.283 → 0.112 kg (**derived**; soft tissue assumed to divide as bone). The definition gains an optional `grasp` section (arm.json); `Arm::atlas()` does not apply it.
- **Assembly** (`crates/biomech_arm/src/grasp.rs`, `ArmDefinition::with_grasp`): the hand gives the fingers' mass to a new `fingers` body on the `grasp` joint; FDS (both parts) and FDP (closing) and ED, EI, EDM (opening) keep their first point on the hand and end on the fingers over a **held** pulley at the knuckles whose radius is the measured index MCP moment arm (FDS 12.4, FDP 11.5, extensor 7.4 mm; `lee2015-finger`, full, from `an1979`). Each tendon keeps its length: its end is moved along the fingers until the path in the reference pose is as long as before (EDM, which the atlas ends at the knuckle, takes the difference in its slack length). **With the grasp at its reference angle every other result is unchanged** (test `the_grasp_at_the_drawn_angle_changes_nothing_else`: to 1e-6 for every muscle but the three extensors, whose first point on the hand had to be lifted out of the pulley; ED's deviation pull differs 5.5 % at the straight wrist).
- **Intrinsic actuator:** `interossei`, PCSA 6.71 cm² (`jacobson1992` via `wang2014-lumbrical`, the seven interossei summed; R18e section 1.1; **not** the atlas volumes) × 50.8 N/cm² = 341 N; fibre 25 mm; MCP moment arm 6.6 mm (dorsal interosseus, `lee2015-finger`), held; slack at optimal length in the middle of its range (the M-A rule).
- **Handle and friction:** a 48 mm cylinder (**chosen**, the ARMS dynamometer, `mcfarland2023`) at the `grip` landmark, squeezed along the palm's normal; the fingers meet it at 61° (`hume1990`'s functional MCP posture). `grasping(mass)` carries the object half at the palm's contact and half at the fingers' (where friction holds it). `HandleContact` (a `ForceElement`) pushes the fingers open, 200 N/mm (**chosen**; no measured pad stiffness, R18e 5.2), damped critically on the fingers' inertia about the knuckles (368 N·s/m). Friction at both contacts holds the load across the squeeze while N ≥ load/(2μ), μ = 0.29 (`mcfarland2023`, Table I; secondary). The squeeze acts 33.8 mm from the knuckles' axis.

### Validation (`crates/biomech_arm/tests/grasp.rs`)

| Target | Source | Model | Verdict |
|---|---|---|---|
| Grip strength, self-selected wrist | 402.1 (131.4) N (O'Driscoll 1992 via `mcfarland2023`, secondary) | 341 N at full extension (315 at 30° extension), −0.46 SD | passes (within 1 SD) |
| Wrist moved into flexion | about 27 % weaker (same) | 26 % weaker at 40° flexion | agrees |
| Tenodesis | `knutson2000`, `mcfarland2023` | passive closing moment at the drawn angle 0.00 (60° flexion) → 0.57 N·m (60° extension); the resting angle 0° up to 30° of extension, 90° at 60° | present, but abrupt: no passive moment of the finger joints themselves (`kuo2012`'s capsule curve) is modelled |
| FDP:FDS | ≈ 1.6 (`kursa2005`, abstract; R18e computed) | 0.98 | **not met**: FDP's reason to work harder, the distal joint it alone flexes, is lumped away; needs stage H2 |
| Flexor tension per newton held, 2 kg | 1.5–3.9 (R18e, derived) | 4.24 (statics, squeeze at μ 0.29, least squared activation) | 8 % above the derived band |
| A 2 kg curl held by friction, not welded | — | elbow strays 0.017° (welded: 0.017°); no slip (least margin 1.00 at the motion's largest load); FDS + FDP 58–119 N, interossei 18–35 N, ED 11–15 N; 699 steps in 4.4 s (welded 715 in 3.4 s) | passes |

**Deviations from the approved item:**
- **FPL does not close the lumped grasp.** The thumb is not part of the four-finger body and has no joint; giving FPL a moment arm about the fingers' axis would be anatomically false. It needs its own thumb coordinate (stage H2). *Owner decision.*
- **The grasp is off by default.** Turned on, every arm gains a body and a coordinate; the tissue arm (other lanes' `tissue_arm.rs`), the recordings and the labs read the arm's coordinates, and the whole-arm and curl controllers would need the element-aware controller (below). So `Arm::atlas()` is unchanged and the grasp is added by `with_grasp()`; the curl with the grasp is a new test. *Lead and owner decision to make it the default.*
- **The controller.** `Model::track_ahead` leaves the passive elements out of its inverse dynamics, so it never pushes the fingers into the handle (the object slipped at once). The grasp curl uses `track_coordinates_ahead` with every coordinate tracked, which counts them. Making `track_ahead` count elements would change the other runs' numbers; not done (biomech's controller, not this lane).

### Tests that hold a weight (item 3)

With the grasp off by default, no existing test changes. The tests that hold a weight with the grasp are the new ones above. The welded curl (`atlas_lift.rs`, rigid tendons) and the grasped curl (`grasp.rs`) track the same motion to the same 0.017°; the grasped curl loads the finger flexors (up to 119 N with the forearm near vertical, where the object's weight pulls the fingers open, 58 N at 110°) where the welded curl loads them with nothing.

## 4. Tendon friction (R18g)

- `MusclePath::unit_tension_forces_sliding(skeleton, kinematics, Option<Sliding>)` in `biomech::path`: the tension starts at 1 at the origin (the muscle's end) and past each wrap with a friction coefficient μ is multiplied by `exp(−μ θ s)`, θ the angle between the path's incoming and outgoing directions there, `s` ∈ [−1, 1] (+1 shortening). `None` is the old function exactly (`unit_tension_forces` now calls it with `None`; the factor-1 path multiplies nothing).
- `Surface::Cylinder` has `friction` (omitted when zero). The builder writes `[sheath_friction] synovial = 0.03` on the held wrist wraps and the flexors' knuckle pulleys and `paratenon = 0.1` on the extensors' (R18g section 2.3 composites; `moriya2010`, `amadio2013`, `lin2019`, `sun2008`).
- `biomech_arm::tendon_friction::TendonFriction { enabled, scale }`: off by default; `moment_arms(arm, muscle, q, direction)`.
- **Scope:** a static option. The dynamics (`Model::evaluate`) do not use it yet: that needs each unit's sliding speed in the force evaluation, a change to `biomech::model` (not this lane). The orientation assumes the muscle is at the origin's end, true of every wrist and finger muscle.

| Measure (tests/tendon_friction.rs) | Frictionless | Shortening | Lengthening |
|---|---|---|---|
| Wrist flexion strength, 45° extension | 19.51 N·m | −1.6 % | +1.6 % |
| Wrist extension strength, 45° extension | 8.68 | −1.5 % | +1.5 % |
| Wrist flexion / extension, neutral | 18.41 / 7.57 | −0.2 % | +0.2 % |
| Wrist flexion / extension, 45° flexion | 15.61 / 7.04 | −1.1 / −2.3 % | +1.2 / +2.4 % |
| Closing the grasp (wrist 30° extended, grasp 61°) | 10.73 N·m | −4.4 % | +4.7 % |
| Elbow flexion | — | 0 (no sheathed wrap before the elbow) | 0 |
| Off, every muscle, two poses | — | bit-exact | bit-exact |

These sit inside R18g's 2.3–4.6 % for μ 0.03 over 43–86° of turn. The time cost is one exponential per sheathed wrap per path evaluation; not measured beyond the tests' run times (all under 0.1 s).

## Tests

- `crates/biomech/src/wrap.rs`: new unit test for the held cord.
- `crates/biomech_arm/tests/atlas_forearm.rs`: T-W1 test new; wrist strength, fibre range and every-study comments re-baselined (see section 1).
- `crates/biomech_arm/tests/atlas_shoulder.rs`: quoted whole-arm numbers updated (two steps), and printed before they are checked.
- `crates/biomech_arm/tests/grasp.rs` (6 tests), `crates/biomech_arm/tests/tendon_friction.rs` (3 tests), `crates/arm_builder/src/forearm_mass.rs` (2 unit tests).
- Workspace: 1,135 passed, 11 failed (`kenoma_desktop`'s whole-window render test stopped after ten minutes). The four known failures remain (wrist strength now fails on ulnar deviation only). Six more fail because chapter-quoted numbers moved by a few hundredths with the held wraps (the elbow-crossing wrist muscles' slack lengths follow their operating-length rule): four `arm_part.rs` worked-example tests (elbow bending 55.82 → 55.71 N·m), the real-elbow lab at 60° (280 → 277 N) and the real-elbow curl (fibre work 8.667 → 8.686 J). They mirror chapter text or belong to the real-elbow lane, so they were left failing and listed in `book-pass-numbers.md`; the weight-curl lab's quotes, which its test keeps as model values, were updated.
- Clippy (workspace) clean; `arm_builder --check` and `sources.py check` pass (register entries added for the 22 new spec parameters); `./book/build.sh` built; labcheck 100 laboratories, 0 failed.

## Research scripts pinned to the old arm.json

`tools/research/r18d/r18d_wrist_moment_arms.py` and `tools/research/r18f/r18f_bones.py` check arm.json's sha256 and now stop ("the model has changed; rerun and update"). Their numbers describe the model before this round, as their reports say; they were not changed.

## For the owner

1. **Grasp as the default.** It is validated on grip strength, the wrist-flexion penalty, tenodesis (qualitatively) and holding by friction, and leaves everything else unchanged at its reference angle. Turning it on everywhere needs the lead to coordinate the tissue lane and recordings, and either `track_ahead` counting passive elements or the runs using `track_coordinates_ahead`.
2. **FPL and FDP:FDS** need the thumb and the finger joints (H2). Accept H1 without them, or schedule H2.
3. **The forearm's soft tissue split** between radius and ulna: keep the bone-volume split (registered), or derive it from the muscles' atlas volumes by the body each turns with.
4. **The ulnar-deviation check** in `wrist_strength_compared_with_measurements` fails (+3.8 SD), as it did at the base behind the extension failure. Its cause is FCU's volume and moment arm, outside this round.
5. **The flexion-peak description** (`at_flexion`) was re-baselined from "beyond 50° of extension" (failing at the base) to "40–60° of extension". Keep or drop.
6. **Tendon friction in the dynamics:** wire the option into `Model::evaluate` (biomech) or leave it static.

## New sources

None. Every source cited is in the registry.
