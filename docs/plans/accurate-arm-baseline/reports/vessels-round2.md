# Vessels round 2: measured sizes, the venae comitantes beside their arteries, and the artery as a rod

Lane V2, 2026-11-27. Base `300a4d70`, merged with `feature/accurate-arm-baseline` at `8efebc42`. It carries out the
owner's decisions of 2026-11-27 on the interim vessel geometry (`reports/vessels-geometry-interim.md`, section 7) and
R18b's plan for arteries as rods (`reports/r18b-vessels.md`, section 6). One helper agent searched the literature on
the venae comitantes and the deep brachial artery.

**Words used here.**
- *Vena comitans* (plural *venae comitantes*): one of the two thin deep veins that run beside a deep artery, one on
  each side, inside one sheath of loose tissue.
- *Outer* diameter: an artery's lumen plus its two walls. The atlas draws arteries at the outer wall (R18b), so
  they are corrected to the measured lumen plus two walls of 0.28 mm (`laurent1994`, abstract; the radial's wall,
  used for the ulnar and deep brachial too, a judgement kept from the interim round).
- *Station*: a cut perpendicular to the centreline every 5 mm; its diameter is the circle of the cut's area.
- *Effective axial force*: the force that governs a pressurised tube in bending: the wall's tension less the blood
  pressure times the lumen area, `N_wall − p A`.
- *Buckling*: a straight rod pushed along its length, or a tube whose effective force becomes compressive, bowing
  sideways once the push exceeds a critical load.

---

## Summary

1. **Sizes corrected where full-text measurements show the mesh is wrong** (`tools/meshes/repair_bp3d_vessels.py`):
   - **Radial and ulnar arteries at the wrist.** They were 2.65 mm (outer) 2 cm above the styloids, against
     3.36 and 3.26 mm measured (`zhang2025`, full, n = 304). They are now opened toward the wrist (a taper: scale 1
     at the origin rising linearly to 1.315 and 1.266 at the wrist end) and measure 3.36 and 3.26 mm there. The
     origin is kept at 3.7 mm, since a single scale would make it too thick.
   - **Deep brachial artery.** It is now 2.86 mm (outer) over its first 10 mm, from 3.42 mm (`vandepol2016`, full,
     n = 28). It is cut and capped 57.6 mm from where it leaves the brachial artery, from 73.1 mm, at the measured
     median length (`przybycien2025`).
     - That length is from an **abstract**: the full text is open access, but our tools could not fetch it. So it
       is an abstract-only input, on the gap list.
     - Three full-text cadaver studies found this round agree with the new calibre: origin 2.5 ± 0.6 mm
       (`sanliturk2024`), 2.7 ± 0.71 mm (`yoshimatsu2023`), and the 2.86 mm of `przybycien2025`.
2. **Left as the owner decided: the axillary and medial brachial veins.** In the owner's words, "only an abstract
   and a preprint" disputed them. The reasons are recorded in the manifest:
   - a single cadaver abstract is a lead, not a model input;
   - vein calibre changes with posture and pressure (R18b 4.2).

   **New this round:** two full-text measurements of one brachial vein now exist, 2.5 ± 0.8 mm (cadaver,
   `shima1992`) and 3.5 ± 0.77 mm (living patients, `decastrosantos2019`). Both are well below the atlas's 5.35 mm.
   That changes the premise of the decision, so it goes back to the owner (section 7).
3. **A second vena comitans has been added beside each deep artery** (`VC_*.obj`, generated tubes):
   - brachial, lateral side: 3.0 mm, the mean of the two full-text values above (derived);
   - radial, lateral side: 1.30 mm, from the measured areas of 147 healthy adults (`leclerc2026`, full);
   - ulnar, medial side: 1.0 mm (`yamakawa2023`). This is **abstract only**; it is the only measurement found.

   Each runs beside its artery over the stretch the atlas's vein accompanies it, and joins the atlas's vein at its
   upper end. The brachial pair also join at the elbow.
4. **The overlapping atlas veins are now separated.** The medial brachial, radial and ulnar veins are rebuilt as
   round tubes, each with its own station areas, along a course beside the artery:
   - medial or lateral of the artery, the side each mostly lay on;
   - a 0.1 mm wall-to-wall gap (judgement: no study measures it);
   - the radial pair at `leclerc2026`'s measured depth.

   Along their courses no vein now enters its artery's tube, except one point of the medial brachial vein 0.06 mm
   inside, 0.04 % of its vertices. Before, the ulnar vein ran through the ulnar artery from z 818 to 1024 mm.
   - What overlaps is left lies within 26 mm of the elbow junction, where the atlas's own course is kept so that
     the veins still meet. Every vein junction of the atlas is kept, and the build stops if one is lost.
   - The radial vein was moved too, though it did not overlap. It lay up to 16 mm from its artery, against
     `leclerc2026`'s "next to the radial artery". This was not on the owner's list, so it is flagged in section 7.
5. **Arteries as buckling rods: built** (`crates/biomech/src/vessel/`, 14 unit tests, not connected to the arm):
   - `wall`: the calibrated fibre law, the GOH tube. It reproduces R18b's inflation numbers.
   - `hydrostatic`: 0.77 mmHg per cm of depth.
   - `rod`: ties at the branch points, a sliding channel and self-contact. Lumen pressure acts as the effective
     axial force `N_wall − p A`.

   At mean pressure, a brachial-sized tube that is taut at its in-situ stretch of 1.2 goes slack at a stretch of
   1.037, not 1.0. So the pressure makes it fold earlier in elbow flexion. Veins remain compressible channels; the
   plan is in section 5.
6. **Reproducible.** `repair_bp3d_vessels.py --check` regenerates all 20 committed files byte for byte. It was run
   twice and takes about 110 s. Unchanged vessels' files are identical to before.

---

## 1. Size corrections

Each is recorded in the file's header and in `manifest.json` (`size_correction`). The comparison rows are in
`comparison_with_measurements`.

| Vessel | Before | After | Measured | Source (read) |
|---|---|---|---|---|
| Radial artery, 2 cm above the styloids (outer) | 2.65 mm | **3.36 mm** | lumen 2.8 ± 0.6 + 2 × 0.28 = 3.36 mm | `zhang2025` (full); wall `laurent1994` (abstract) |
| Ulnar artery, same site | 2.65 mm | **3.26 mm** | lumen 2.7 ± 0.5 + walls = 3.26 mm | same |
| Radial / ulnar origin | 3.7 mm | 3.7 mm (kept) | cadaver 2.95 ± 0.43 mm (`haladaj2018`) | — |
| Deep brachial, first 10 mm (outer) | 3.42 mm | **2.86 mm** | 2.3 ± 0.5 + walls = 2.86 mm (n 28, living, 25 y); cadaver origins 2.5 ± 0.6, 2.7 ± 0.71, 2.86 mm | `vandepol2016` (full); `sanliturk2024`, `yoshimatsu2023` (full); `przybycien2025` (abstract) |
| Deep brachial, length from the brachial artery's tube | 73.1 mm (79.1 whole) | **57.6 mm** (63.6 whole) | median 57.64 mm (1.41–135.16), 25 cadavers | `przybycien2025` (abstract) |

**How.**
- *Taper.* Each vertex moves toward its nearest centreline point by a factor that is 1 at the origin. The factor
  rises linearly in arc length to the wrist end. The end value is iterated until the stations within 5 mm of the
  site's height average the target: 3 passes, within 0.002 mm.
- *Deep brachial.* The tube is scaled by 0.835 toward its centreline. It is then cut by the plane perpendicular to
  the centreline, and the cut is closed with a fan. A vertex is classed by the plane only within 8 mm of the cut,
  so a curving tube is not cut twice.
  - The cut position is iterated until the new centreline measures 57.6 mm from where it leaves the brachial
    artery's tube.
  - The cut removes the part where the atlas ran on as one tube past the division into the middle and radial
    collateral arteries. Those branches are not in the set.

## 2. The venae comitantes

### 2.1 What is measured

| Quantity | Value | Subjects | Source (read) |
|---|---|---|---|
| Radial venae comitantes, area at 2 / 4 / 6 cm above the wrist crease | lateral 1.43 (0.83) / 1.29 (0.85) / 1.25 (0.76) mm²; medial 1.58 (0.98) / 1.35 (0.84) / 1.32 (0.85) mm²; artery 4.23 (1.75) mm² at 2 cm | 147 healthy adults, 63 M 84 F, 34.9 ± 14.4 y, 12 MHz B-mode, minimal probe pressure | `leclerc2026` (full, CC BY 4.0), Table 2 |
| Their position | "identified as circular shapes next to the radial artery", one each side; near walls 0.88 mm (lateral) and 0.40 mm (medial) deeper than the artery's at 2 cm | same | same |
| Radial vena comitans | 1.6 ± 0.5 mm; two radial and two ulnar veins forming two brachial veins in 70.0 % | cadavers (31 bodies, 59 sides) | `shima1992` (full; Japanese text machine-read) |
| Brachial vein (one) | 2.5 ± 0.8 mm | same cadavers | `shima1992` |
| Brachial vein (one) | 3.5 ± 0.77 mm | 10 living haemodialysis patients, duplex | `decastrosantos2019` (full) |
| Brachial vein | median 2.8 mm | 63 healthy volunteers | `kadiwar2021` (preprint, abstract; the R14f lead) |
| Lateral and medial brachial veins uniting as a common brachial vein | 73 % (22/30) | 30 male cadavers | `santos2011` (full) |
| Ulnar venae comitantes | larger 1.2 mm, smaller 1.0 mm; ulnar artery 2.0 mm | 24 living patients, 27–79 y | `yamakawa2023` (abstract) |
| Distance between an arm artery and its venae comitantes | **not found** | — | searches: vein mapping, transposition, flap, PICC and transradial literature (helper) |

### 2.2 How they are placed

- **Side.** Each pair lies medial and lateral of its artery. This is measured for the radial (`leclerc2026`) and
  the brachial (`santos2011`); for the ulnar it is a judgement, by analogy. The atlas's vein keeps the side it
  mostly lay on: the medial brachial and radial veins medial, the ulnar vein lateral. The second vein takes the
  other side.
- **Distance.** The centre distance is the artery's station radius plus the vein's radius plus a 0.1 mm gap. No
  distance has been measured, so this is a judgement: the veins share the artery's sheath and touch it, and the
  0.1 mm keeps the two tubes apart.
- **Depth.** The radial pair use `leclerc2026`'s centre depths behind the artery's centre: +0.39 mm lateral and
  −0.05 mm medial (computed here from Table 2). The others sit level with the artery (judgement).
- **Size.** The atlas veins keep their own station areas; they are rebuilt as round tubes, because translating the
  atlas surface folded it where the vein had strayed far. The second veins take the measured diameter, held
  constant along the vein (judgement; measured at one level only).
- **Junctions.** A moved vein fades back to the atlas's course within 25 mm of each junction. Its own joining ends
  and the points where another vein joins it are held. The second vein turns round the front of the artery over
  its last 25 mm, keeping at least its distance, and runs into the first. The brachial pair unite at both ends
  (`santos2011`); the forearm pairs unite at the elbow.
- **Smoothing.** The course is smoothed over 10 mm. Each point is then pushed back out to the full distance,
  because smoothing a path along a curved artery cuts the inside of the curve.

### 2.3 Result

`manifest.json`, `venae_comitantes_separation` (vertices more than 30 mm from the vein's joining ends):

| Vein | Artery | Smallest gap to the artery's tube | Vertices inside |
|---|---|---|---|
| medial brachial (atlas, moved up to 13.0 mm, median 6.9 mm) | brachial | −0.06 mm | 0.04 % |
| lateral brachial (generated, 3.00 mm) | brachial | +0.04 mm | 0 |
| radial (atlas, moved up to 16.1 mm, median 8.9 mm) | radial | +0.08 mm | 0 |
| lateral radial (generated, 1.30 mm) | radial | +0.08 mm | 0 |
| ulnar (atlas, moved up to 11.8 mm, median 5.0 mm) | ulnar | +0.06 mm | 0 |
| medial ulnar (generated, 1.00 mm) | ulnar | +0.06 mm | 0 |

**What is left, and why.**
- The remaining vein–artery overlaps all lie at the elbow junction, z 1014–1046 mm. The largest is the medial
  brachial vein, 3.9 % of whose vertices lie in the brachial artery's last 26 mm. That is where all six veins and
  three arteries meet and the atlas's course is held.
- Before, the ulnar vein ran through the ulnar artery from z 818 to 1024 mm, and the medial brachial vein through
  the brachial from z 1020 to 1061 mm.
- **Volume.** The rebuilt medial brachial vein is 5.22 cm³ against the atlas's 4.97. Round tubes of the station
  areas fill the flattened atlas sections' ends a little differently.

## 3. Hand-back: what tissue round 18 receives

`models/atlas/bodyparts3d/vessels_interim/centrelines.json` keeps its schema and its keys. It now differs for:
- `FJ2294_radial_artery.obj` and `FJ2310_ulnar_artery.obj`: same course, larger distal station diameters;
- `FJ2277_deep_brachial_artery.obj`: shorter, 63.6 mm against 79.1 mm, and 2.86 mm against 3.42 mm;
- `FJ2341_medial_brachial_vein.obj`, `FJ2296_radial_vein.obj` and `FJ2312_ulnar_vein.obj`: new courses, beside their
  arteries;
- three new keys, `VC_brachial_vein_lateral.obj`, `VC_radial_vein_lateral.obj` and `VC_ulnar_vein_medial.obj`.
  The volume rules do not list them yet. They would be added as `[[gap.bundle]]` rows with `vessel = "VC_…"`.

The other nine entries are byte-identical. The committed `models/arm/volume/arm-surfaces.json` was built from the
old centrelines. So `cargo run -p arm_volume -- --check` would differ until tissue round 18 rebuilds the volume.
This lane did not touch the volume (lead's instruction). The volume rules' note still describes the old
overlaps; that note belongs to the tissue lane.

## 4. The rod model (built): `crates/biomech/src/vessel/`

| Module | What | Tests (all pass) |
|---|---|---|
| `wall` | GOH thin tube (`jadidi2021` young femoral set): stresses, Laplace inflation, distensibility, wall and effective axial force, bending stiffness `E_z π r³ h`; `calibrate_k2` | analytic stresses equal the energy's derivatives; λ_θ 1.49 / 1.25 and distensibility 35.1 / 35.8 ×10⁻³/kPa at λ_z 1.2 / 1.5 (R18b 3.1); k₂ 17.7 for the distal brachial (R18b 3.1); Laplace balance; `N_wall − N_eff = p π r²` and slack above 1; EI rises with stretch |
| `hydrostatic` | `p_heart + ρ g h`, ρ 1050.6 kg/m³ (`trudnowski1974`) | 0.77 mmHg/cm; +38.6 mmHg 50 cm below the heart |
| `rod` | Discrete rod: axial energy from any `AxialLaw` (linear, or the tabulated `TubeAxial`), bending `½ EI φ²/ℓ̄`, ties (pinned nodes), a channel (penalty beyond a clearance from a path), self-contact (penalty between non-neighbouring nodes), FIRE minimisation | gradient equals the energy's finite difference; Euler load within 1 % (elastica correction) and deflection within 5 %; pressure alone buckles a tube held at its length once `pA > π²EI/L²`, not at half that; a midspan tie keeps a tube straight at 3 × the Euler load and buckles it at 5 × (span halved); taut until the slack `L(1 − 1/λ)` is used, buckled beyond (R18b 4.1); the channel holds the fold within its clearance; a brachial-sized calibrated tube at mean pressure, prestretch 1.2, taut straight and folded inside a 3 mm channel once its 100 mm span is shortened by R18b's 45 mm |

**Why pressure is a force on the rod.**
- The pressure's potential is `−pV`, and the lumen volume is `V = A ℓ`. So along the rod it contributes `−pA` to
  the axial force.
- On a bend, that same term pushes outward with `pAκ` per length. Over a bend through φ the resultant is
  `2pA sin(φ/2)`, R18b 3.3's figure (derived).
- This is why a tie that shortens the free span raises the pressure a tube can take before it buckles.

**A number from it (computed here).** Take the k₂ 17.7 wall at mean pressure (93.3 mmHg), on a 2.0 mm mid-radius
tube taut at λ_z 1.2:
- the wall carries 0.30 N, the pressure takes 0.16 N, and 0.14 N of effective tension is left;
- it goes slack at λ_z 1.037. With k₂ 3.54 it would go slack at 1.10.

So the slack the elbow can take up before the artery folds is `L(1 − 1.037/1.2)`, 13.6 % of the span, not R18b's
16.7 %.

The wall-to-radius ratio this fit needs is 0.42–0.54. That is not thin, so the membrane reading is a
simplification carried over from R18b *(judgement)*.

## 5. Plan: arteries as rods and veins as channels (R18b section 6, steps 2 and 3)

**Arteries (the next steps).**
1. **Rest geometry and prestretch.** One rod per artery from `centrelines.json`, with nodes every 2 mm. The
   stress-free length is the atlas length over λ_z. λ_z is unmeasured for the arm: 1.2–1.5 is R18b's judgement;
   the popliteal's age law is `kamenskiy2017`.
2. **Wall.** `GohWall::jadidi2021_young_femoral()` with k₂ calibrated per vessel to the measured distensibility:
   17.7 for the distal brachial. The radial would need k₂ ≈ 340, which says its stiffness is tone and tethering,
   not the passive wall (R18b 3.1). For it, use the relaxed set plus R18b step 4's tone stress, or calibrate to the
   relaxed state.
3. **Pressure.** Use `TubeAxial` at the local pressure, with `hydrostatic::pressure_at_depth` from the heart's
   height in the arm's pose: mean 93 mmHg at heart level, +0.77 mmHg/cm below it.
4. **Ties.** Fix the nodes at the junctions in `manifest.json` (`junctions`) to the tissue's motion. Add the branch
   points that are not in this set: the superior and inferior ulnar collateral, the radial and ulnar recurrent,
   the middle and radial collateral (now the deep brachial's distal end), and the posterior interosseous crossing
   6.6 ± 1.0 cm below the lateral epicondyle (`ai2025`).
5. **Channel.** The path is the neurovascular channel carried by the tissue: the volume's
   `neurovascular_bundles` voxels, moved with the tissue solution. Use self-contact at the outer diameter.
6. **Coupling: one way first.** The rods read the tissue's motion and push nothing back. Their forces are about
   0.1–0.3 N against hundreds of newtons of muscle (R18b 4.1).
7. **Outputs and the first target.** Outputs are the bend radius at the elbow, the axial force and the calibre at
   0–145°. There is no healthy-adult measurement of kinking or sliding (R18b 4.1). The first target is
   qualitative: the arteries move away from the coronoid with flexion (`enad2015`, abstract).

**Veins: compressible channels, not rods.** Following R14f row 9 and R18b step 2:
- **Collapse.** The channel's bulk response is calibrated so that its venous share (50–70 % of its area) empties
  between 0 and 1–2 kPa of outside pressure.
- **Transmural pressure.** Venous pressure comes from `hydrostatic`: antecubital 11.3 ± 1.9 mmHg supine,
  `shoemaker1999`, abstract. The outside pressure is the compartment pressure (R14g2).
- **Check.** The whole forearm's venous compliance should be about 0.08–0.11 ml/dl/mmHg (`oue2019`, full)
  *(derived)*. The superficial veins stay in the subcutaneous fat.
- **What this round gives the channel.** The six deep veins now give it its measured placement: two per artery,
  each beside the artery.

## 6. Checks

- `python3 -I tools/meshes/repair_bp3d_vessels.py --check`: all 20 committed files match. It was run twice, about
  110 s each.
- The build stops if a vein junction is lost or any surface fails the closure, manifold, Euler and no-crossing
  checks. All 18 surfaces pass.
- `cargo test -p biomech --lib vessel`: 14 of 14 pass.
- **Workspace tests** (release, after merging `8efebc42`): 1,321 passed and **22 failed**. These are the same 22 as
  joint round 14 records on its base:
  - the wrist-strength, palmaris, supraspinatus and triceps-body tests;
  - the `biomech_labs` chapter tests;
  - joint rounds 13 and 14's chapter numbers.

  None reads the vessel files or calls `biomech::vessel`. The `arm_volume` unit tests pass.
  After the final merge (`8bfdf276`, bone round 4), `bone_bending_reproduces_the_worked_example` passes, so 21
  are expected. The vessel tests (14) and `arm_catchup` were re-run after it: 3 fail, all on the base's list.
- `cargo clippy --workspace --all-targets`: no warnings.
- `arm_builder --check`: passes.
- **`arm_builder --volume --check`: FAILS.** It reports that `models/arm/tissue-volume-report.md` differs from a
  fresh build. This lane did not cause it: `arm_builder` reads no vessel file, and the one Rust change here is a new
  module that nothing calls. The file is the tissue lane's, so it was not rebuilt here.
- `python3 tools/book/sources.py check`: 2,048 sources ok.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 109 laboratories, 0 failed.
- Not run: `cargo run -p arm_volume -- --check`. It would differ by design until the volume is rebuilt on the new
  centrelines (section 3).

## 7. Decisions for the owner

1. **Medial brachial vein size.** It is 5.35 mm (median of stations) against 2.5 ± 0.8 mm (cadaver) and
   3.5 ± 0.77 mm (patients), both full texts found this round. Healthy volunteers measured 2.8 mm (preprint). The
   decision to leave it rested on "only an abstract and a preprint". Should it now be scaled to the second vein's
   3.0 mm?
2. **Radial and ulnar vein sizes and the radial vein's course.**
   - At 4 and 6 cm above the wrist the atlas radial vein (1.82 and 2.03 mm) is above `leclerc2026`'s
     1.35 ± 0.84 and 1.32 ± 0.85 mm² (1.31 and 1.30 mm). At 2 cm it is within.
   - The ulnar vein (median 2.95 mm) is above `yamakawa2023`'s 1.2 mm, which is an abstract.
   - The radial vein was moved beside its artery, though it was not on the list: it lay up to 16 mm away.

   Keep the move, and scale the radial vein to `leclerc2026`?
3. **The 0.1 mm gap** between each vein and its artery is a judgement. An ultrasound measurement of the sideways
   spacing would replace it; this could be a data request.

## 8. Book sentences

None changed: no chapter describes the vessel geometry or the rod. The module supports R18b 7.1's proposed
sections "Tubes under pressure" and "Slack across a hinge", and its proposed lab "fold-at-the-elbow".

## Sources

New this round, in `reference/sources/vessels.toml`:

| Id | Read | Licence | Used for |
|---|---|---|---|
| `leclerc2026` | full | CC BY 4.0 | radial venae comitantes' areas, depths and side-by-side position (input) |
| `shima1992` | full (machine-read Japanese) | publisher, free access | brachial vein 2.5 ± 0.8 mm (input, with the next); pairing 70 % |
| `decastrosantos2019` | full | CC BY | brachial vein 3.5 ± 0.77 mm (input) |
| `santos2011` | full | open access | lateral and medial brachial veins uniting, 73 % (placement) |
| `yamakawa2023` | abstract | restricted | ulnar venae comitantes 1.2 / 1.0 mm (abstract-only input; gap list) |
| `kadiwar2021` | abstract (preprint) | — | brachial vein median 2.8 mm (cross-check) |
| `sanliturk2024` | full | CC BY-NC 4.0 | deep brachial origin 2.5 ± 0.6 mm (cross-check) |
| `yoshimatsu2023` | full | CC BY 4.0 | deep brachial 2.7 ± 0.71 mm at origin (cross-check) |
| `uzawa2026` | full | CC BY 4.0 | profunda brachii vein 1.89 mm, paired 48 % (missing structure, later) |

Existing: `zhang2025`, `laurent1994`, `haladaj2018`, `vandepol2016`, `przybycien2025`, `jadidi2021`,
`kamenskiy2017`, `trudnowski1974`, `bjarnegard2010`, `ai2025`, `enad2015`, `oue2019`, `shoemaker1999`,
`cappelletti2022`, `mukai2020`.

**Gap list (abstract-only inputs).**
- `przybycien2025`: the deep brachial length. Its open full text is at
  `https://journals.viamedica.pl/folia_morphologica/article/download/105743/82822`; a browser download would settle
  the endpoint of the length and its spread.
- `yamakawa2023`: the ulnar vena comitans diameter.
