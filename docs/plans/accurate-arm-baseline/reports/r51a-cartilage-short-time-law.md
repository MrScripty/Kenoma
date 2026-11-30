# R51a: a short-time cartilage contact law fitted to measured stiffening, and its validity bound

Research lane R51a, 2026-11-30, on branch `worktree-agent-a8489c360d96cbadc`, fast-forwarded to `feature/accurate-arm-baseline` at `eaf54155`. The latest `feature/accurate-arm-baseline` (elbow round E2) was merged before hand-back.

**The curl's quote after the merge.** E2 moved ECRB's origin, and the curl now reads **25.9 %** (`elbow-e2.md`), not J21's 26.2 %. It is still past the 25 % limit. Under today's law 25.9 % is 3.85 MPa (derived). The one-contact indicator of section 3 puts it at 19.4 % and 6.8 MPa under the proposed law (derived, judged). The 26.2 % figures below are J21's, quoted as the brief gave them.

**How it was run.**
- Low-resource mode: no cargo, build, test or simulation was run. The current law was read from `crates/biomech/src/joint/contact.rs`.
- The arithmetic is three short Python scripts (`python3 -I`, kept outside the repository). Their inputs are the published constants quoted here.
- One research helper searched for in vivo strains (topic 2). It wrote no files; its readings are marked "(helper)".
- Downloads went into fresh `/tmp` directories and are not committed.

**Labels.**
- *Measured*: printed by a source, with its registry id. New ids are in `reference/sources/r51a.toml`.
- *Second-hand*: quoted by a later text.
- *Derived*: our arithmetic, with how it was done.
- *Judged*: a reading that no number states.
- *Model*: the code or a Kenoma report.

**Words.**
- **Strain** (here): loss of thickness over the resting thickness. For a joint, it is the overlap of the undeformed cartilage surfaces over the combined thickness, x = d/h, as in the model.
- **Tangent modulus**: the slope of stress against strain at a given strain.
- **Unconfined compression**: a plug pressed between plates, free to bulge sideways.
- **Confined compression**: a plug in a tight well, which can only shorten.
- **In situ indentation**: a probe pressed into cartilage left on its bone.
- **Fung law**: p = A (e^{Bx} − 1). Its tangent A B e^{Bx} grows by the factor e^{B Δx} over a strain step Δx. B is the stiffening exponent; A sets the scale.
- **Yeoh law**: an incompressible rubber-like law, W = C10 (I₁ − 3) + C20 (I₁ − 3)². C20 adds stiffening at large strain.

## Summary

1. **Human cartilage loaded in about a second stiffens six-fold from 10 to 30 % strain.** The model's law stiffens 1.29-fold.
   - **Human source.** `robinson2016cartilage` (read in full):
     - knee osteochondral plugs on their bone, unconfined, 20 %/s to 30 %;
     - 32 control plugs from 1 M / 2 F cadavers (59 y) and from 4 M / 6 F knee-replacement patients (70 y), graded OARSI 0–1;
     - thickness 2.2 ± 0.3 mm.
   - **Its Yeoh constants** (C10 1.7, C20 3.9 MPa) give 1.3, 4.3 and 11.8 MPa at 10, 20 and 30 % (derived). The tangent rises **6.4-fold**.
   - **A Fung fit** over 0–30 % gives **B = 8.95** (derived; rms 0.045 MPa).
   - **The analogues agree on B:** bovine dynamic tests give 8.4–9.0 (`park2004cartilage`, derived) and canine tests 7.9–11.5 (`li2021cartilage`, derived).
   - **No elbow tissue test at any rate exists**, beyond R40a's equilibrium `schenck1994`.
2. **Living cartilage works at a quarter to a third of its thickness.** No elbow study exists (helper and lane searches). The rest are analogues:
   - knee gait: 23 ± 6 % medial (`liu2010gait`);
   - knee lunge: 24–30 % (`bingham2008`);
   - ankle under body weight: 34.5 ± 7.3 % (`wan2008ankle`), and 24–38 % within 20 s;
   - held knee stance: 5.4 % at 1 s, 8.3 % at 10 s and 10.5 % at 50 s (`hosseini2010`; the first-second share);
   - knee intratissue strain at half body weight (dualMRI): men −9.2 % and women −10.3 % (femur), men −8.1 % and women −7.1 % (tibia). With the sexes weighted equally that is −9.8 % and −7.6 % (`chan2016dualmri`; derived).
3. **Proposed law** (section 3): **p = A (e^{Bx} − 1)**.
   - **B = 9.0** (derived from the human curve).
   - **A = S/B = 1.43 MPa** (derived). This keeps the small-strain slope at `kahmann2023`'s confined modulus S = 12.86 MPa.
   - **Validity bound x ≤ 0.30**, the measured human range. Under the law that is 19.8 MPa.
   - A one-contact estimate (judged) puts the curl at about 20 % overlap and 7 MPa, against today's 26.2 % and 3.91 MPa.
4. **`kahmann2023`'s loading time is not "seconds"** (paper re-read in full).
   - **The rig.** It loaded at 0.6 mm/min after 30 preconditioning cycles. Each 100 N step to 1000 N was **held 60 s**, and the whole protocol ran three times. The stiffness was linearised above 400 N.
   - **The film.** Its peaks at 1000 N (10.1 ± 3.3 MPa) lie far beyond its calibration: it was conditioned to 110 % of 1.27 MPa.
   - **Corrected.** The register (`cartilage.toml`, `elbow.toml`) and the registry entry. The same wording in `elbow-spec.toml` and the two generated elbow JSONs is left for the build round, which regenerates them.
5. **Build step proposed** for a joints round (section 5): the law, `DEEPEST` 0.25 → 0.30, and the tests to re-run.

## 1. Measured short-time stress against strain (task 1)

### 1.1 The model's law now

`Foundation::pressure`, `FoundationLaw::LargeStrain`:
- **The law.** p = −S ln(1 − x), with S = (1 − ν)E/((1 + ν)(1 − 2ν)) = 12.86 MPa (E 6 MPa, ν 0.4, `kahmann2023`). Above x = 0.9 it continues linearly.

| x | 0.10 | 0.20 | 0.25 | 0.262 | 0.30 | 0.40 |
|---|---|---|---|---|---|---|
| p, MPa | 1.36 | 2.87 | **3.70** | 3.91 | 4.59 | 6.57 |
| tangent, MPa | 14.3 | 16.1 | 17.1 | 17.4 | 18.4 | 21.4 |
| tangent / tangent at 10 % | 1 | 1.13 | 1.20 | 1.22 | **1.29** | 1.50 |

(derived; the 25 % and 26.2 % columns are J21's cap and curl.)

### 1.2 The evidence

| Source | Tissue, n, sex, age | Test, rate | Range | What it gives | Read |
|---|---|---|---|---|---|
| `robinson2016cartilage` | human knee (tibia 10, femur 22 control plugs). Cadavers 1 M / 2 F, 59.1 ± 7.2 y; patients 4 M / 6 F, 69.7 ± 9.3 y; sex per plug not given. Thickness 2.2 ± 0.3 mm | osteochondral plug on its bone, unconfined, **20 %/s** (1.5 s to peak), specimen FE fits | **0–30 %** | Yeoh C10 1.7 ± 0.8, C20 3.9 ± 3.4 MPa (tibia 2.0 / 4.5, femur 1.4 / 3.6); neo-Hookean μ 6.0 ± 1.6 MPa. Neo-Hookean misfits (too stiff low, too soft high); Yeoh fits at all strains | full (author manuscript) |
| `henak2014hip` | human hip, 5 cadavers | instantaneous compression; neo-Hookean and Veronda-Westmann (exponential) fits | not in abstract | acetabulum stiffer than femoral head. Neo-Hookean μ 4.9 ± 2.0 (head), 6.4 ± 2.6 MPa (acetabulum), second-hand via Robinson | abstract |
| `deneweth2013` | human tibial plateau, **8 women**, 41–54 y | unconfined, **100 %/s** | not in abstract | regional tangent modulus at 10 %; non-linear curves fitted by a chain model | abstract |
| `shepherd1997`, `shepherd1999` (registered) | human knee; hip, knee, ankle (11 sets) | in situ indentation, load in 20 ms | small | 4.4–27 MPa at 20 ms; ankle stiffest | abstract |
| `barker2001` | human knee, 24 plugs, 3 knees | in situ indentation under a walking cycle, 1 h | elastic strain 0.05–0.36 | strain falls exponentially with modulus; below 4 MPa, 18–36 % | abstract |
| `park2004cartilage` (analogue) | bovine femur, 12 plugs | unconfined, load-controlled, 0.1–40 Hz, to 4.8 MPa | to 15.8 % | incremental modulus 14.6 → 48.2 MPa from 0 to 4 MPa (0.1 Hz); 28.7 → 64.8 (40 Hz) | abstract |
| `li2021cartilage` (analogue, registered) | canine knee, 12 dogs, sex not reported | unconfined, 5 %/s | **10–40 %** | tangent 1.28, 4.61, 12.79, 23.82 MPa at 10–40 % (medial) | full |
| `kerin1998` (analogue) | bovine cartilage-on-bone | flat indenter, 1 s ramps to failure | – | surface failure at 14–59 MPa nominal | abstract |
| Elbow | – | – | – | **none** at short times. Equilibrium only: `schenck1994` (R40a). an elbow cartilage-model paper (Miyake et al. 2026, Bone Joint Res) is geometry and FE only (helper) | – |

**Confined compression at short times to large strain.** No human test was found. The finite-strain confined laws (Holmes–Mow, Ateshian 1997) are fitted to bovine equilibrium data, so they are not like for like (judged; leads, not registered).

### 1.3 The shapes, side by side (derived)

| Curve | t(20 %)/t(10 %) | t(30 %)/t(10 %) | Fung B (fit range) |
|---|---|---|---|
| Model, −ln law | 1.13 | **1.29** | – |
| `robinson2016cartilage` pooled controls (Yeoh, uniaxial) | 2.52 | **6.4** | **8.95** (0–30 %), A 0.86 MPa |
| tibial controls / femoral controls | 2.50 / 2.61 | 6.4 / 6.8 | 8.90 / 9.30 |
| OA plugs (OARSI ≥ 2) | 2.33 | 5.7 | 8.26 |
| constants at ±1 SD (each alone) | – | – | 3.7–12.2 |
| `park2004cartilage` (E rising with stress = Fung) | – | – | 8.4 (0.1 Hz), 9.0 (40 Hz) |
| `li2021cartilage` medial / lateral | 3.6 / 2.7 | 10.0 / 5.8 | 11.5 / 8.8 (10–30 %); 9.8 / 7.9 (10–40 %) |
| Fung, B = 9.0 | 2.46 | 6.05 | – |

**Checks.**
- The Park-derived law (B 8.4, A 1.74 MPa) predicts 14.2 % strain at 4 MPa, against the measured 15.8 ± 3.4 % (derived).
- The canine curve's local B falls from 12.8 (10–20 %) to 6.2 (30–40 %). Past 30 % the exponential overstates its stiffening, which is one reason to bound the law at 30 % (judged).

**Sex.**
- Robinson pools plugs from both sexes without per-plug sex, so B cannot be weighted by sex. Its supplementary table is a data request.
- `deneweth2013` is all women; its numbers are in the closed full text.

## 2. In vivo strains under load (task 2)

| Source | Subjects | Joint, load | Time | Strain (definition) | Read |
|---|---|---|---|---|---|
| `liu2010gait` | 8 knees, 6 M / 2 F, 32–49 y | tibiofemoral, treadmill gait | each 10 % of stance (< 1 s) | peak local overlap / thickness: medial 23 ± 6 % at 30 % of stance, 22 ± 5 % at 80 %; lateral 16 ± 4 % | abstract (full, helper and J21's helper) |
| `bingham2008` | 11 knees | single-leg lunge, quasi-static | – | peak local: 24 ± 6 % medial at 30°; 30 ± 13 / 30 ± 10 % at 120° | abstract |
| `hosseini2010` | 6 knees, all men, 30–45 y | single-leg stance, full body weight, held 300 s | **0, 1, 10, 50, 300 s** | overlap / summed thickness, medial: 4.0, **5.4 (1 s)**, 8.3, 10.5, 12.1 %. Lateral 2.6 → 9.9 (10 s) → 12.6 % (50 s) | abstract (full, helper) |
| `wan2008ankle` | living ankles | single-leg full body weight | – | peak 34.5 ± 7.3 %; 42 ± 16 % of the contact above 15 %; layers 1.43 / 1.42 mm | abstract |
| Li, Wan, Kozanek 2008 (in `wan2008ankle`'s note) | 4 ankles, 700–820 N | held 300 s | 1–300 s | 24–38 % within 20 s, steady after 50 s | abstract |
| `chan2016dualmri` | 5 M (25.8 y), 4 F (21.3 y) | medial knee, half body weight at the foot, cyclic, 1.4 s plateaus | at ~1 s, after ~65 cycles | intratissue principal strain, largest by region: femur M −9.2 %, F −10.3 %; tibia M −8.1 %, F −7.1 %; shear up to ~12 % | abstract (full, helper); CC BY |
| `rovedo2024` | 10 men, 31 y | patellofemoral, 50 % body weight, 5 min | dynamic MRI | bone-to-bone distance: elastic (immediate) −12.5 ± 3.1 %, viscous −7.6 ± 1.5 % | abstract |
| `zhang2018shoulder` | 5 M / 3 F, 22–28 y | glenohumeral, after 30 push-ups (**not under load**) | scan from 3 min after | residual thinning 15–19 % | abstract (full, helper) |
| Elbow, cadaver (`eckstein1993`, `eckstein1995`, registered; `willing2013`) | 6–16 specimens | humero-ulnar casts and film at 10–1280 N | static | joint-space closure and area, no strain (helper, abstracts) | – |

**Reading (judged).**
- **Peak local strains** within a second of gait or lunge reach 23–30 % at the knee and about 35 % at the ankle. These are overlaps of unloaded MRI surfaces, the model's own measure. The held-stance series shows that only about half of the 50 s strain is present at 1 s (5.4 of 10.5 % medial).
- **The curl's 26.2 % is inside what living lower-limb joints show.** The −ln law's 25 % limit is therefore below the range living cartilage uses; the bound should come from the law's measured range, not from that.
- **No elbow measurement exists in vivo.** The ankle's layers (1.4 mm each) are the closest in thickness to the elbow's (0.67–1.23 mm per layer, `miyamura2019`).

**Sex-weighted pooling.**
- Only `chan2016dualmri` reports by sex. With the sexes weighted equally its largest principal strain is −9.8 % (femur) and −7.6 % (tibia) (derived).
- `hosseini2010` and `rovedo2024` are men only. `liu2010gait` (6 M / 2 F) gives no per-sex values.

## 3. A contact law for the thin-layer foundation (task 3)

**Form.** For x = d/h, with h the combined thickness at the point (`pressure_at` already takes it):
- **pressure** p(x) = A (e^{Bx} − 1);
- **energy per area** u = h A [(e^{Bx} − 1)/B − x];
- **thickness derivative** at fixed depth, ∂u/∂h = A[(e^{Bx} − 1)/B − x] − x p. This has the same structure as the present code's third return value.

The law is finite at every x, so it needs no linear continuation. It matches the linear law S x at small x when A B = S.

| Parameter | Value | Label | Basis |
|---|---|---|---|
| B | **9.0** | derived (from measured) | Fung fit to `robinson2016cartilage`'s human control curve over 0–30 % (8.95). Tibial and femoral 8.9 / 9.3; bovine 8.4–9.0 and canine 7.9–11.5 agree |
| A | **S/B = 1.43 MPa** | derived | keeps the small-strain slope at `kahmann2023`'s fitted S = 12.86 MPa (E 6 MPa, ν 0.4), the one elbow calibration |
| Validity | **x ≤ 0.30** (p ≤ 19.8 MPa) | measured range | the human curve's strain range. The canine curve shows the exponential overstating past 30 %. In vivo peaks reach 23–35 % |
| Sensitivity | B 6 and 12 | judged | Robinson's constants at ±1 SD span 3.7–12.2; 6–12 covers the analogues |

**Values of the proposed law** (A 1.43, B 9; derived):

| x | 0.10 | 0.20 | 0.25 | 0.30 |
|---|---|---|---|---|
| p, MPa | 2.11 | 7.80 | 12.13 | 19.83 |

| Pressure | 3.70 MPa (today's cap) | 10.1 MPa (`kahmann2023`) | 13.4 MPa (+1 SD) |
|---|---|---|---|
| Overlap x | 0.142 | 0.232 | 0.260 |

**Why A comes from the joint and B from the tissue (judged).**
- The foundation stands for a thin layer bonded to bone. Loaded quickly, such a layer is nearly incompressible (`ateshian2007`), and its stiffness depends on the contact's width over its thickness as well as on the material. A plug test therefore cannot give A, and `kahmann2023`'s joint fit is kept for the scale.
- The *shape* of the stiffening comes from the collagen network resisting the sideways bulge, which a pressed thin layer also has. The human, bovine and canine fits agree on B (8–11).
- That B transfers from an unconfined plug to an in situ thin layer is the main judgement here. A human in situ or confined short-time curve would remove it (data request 1.R51a).

**One-contact indicator (judged).**
- **Assumption.** A paraboloid overlap, d(r) = d₀ − r²/2R, on a uniform foundation carries F = 2πRh ∫₀^{x₀} p dx. At equal force, curvature and thickness, the two laws then store equal ∫p dx.
- **The curl.** Today's 26.2 % (3.91 MPa) would become **19.6 %** at **6.9 MPa** (B 8.3–9.3: 19.4–20.0 %, 6.6–7.0 MPa).
- **Today's 25 % cap** corresponds to 18.9 % and 6.4 MPa.
- **Caveat.** The notch is not a paraboloid and its layers vary, so only a run can say. The indicator suggests the curl would pass a 0.30 bound with room.

**What A = S/B changes.**
- At small overlaps the joint is as stiff as now: the two laws differ by under 10 % below x ≈ 0.02 (derived).
- From about 10 % overlap it is stiffer: 2.11 against 1.36 MPa at 10 %. Laxity, rig shares and areas at low load should move little; anything carried at 10–25 % overlap moves more.
- If the Kahmann rig's force–approach curve over 400–1000 N moves by more than `kahmann2023`'s own FE-to-test force error (3–12 %), A should be refitted to that rig. A then becomes *calibrated*, with B unchanged.

## 4. `kahmann2023`'s loading protocol (task 4)

From the paper (author manuscript, read in full, lines 74–129 and 207–229):
- **Specimens.** 8 arms of 4 donors (1 F, 3 M), 78 (62–89) y, potted in full extension and 60° of pronation.
- **Film.** Tekscan 5040, 10 Hz, preconditioned and calibrated "under experiment-like conditions". The conditioning loads went "up to 110 % of the highest expected pressure (1.27 MPa)", with a second-order calibration curve (RMSE 0.05 MPa).
- **Loading.** "The humeri were loaded axially with a rate of 0.6 mm/min."
  - Preconditioning was 30 cycles between 10 and 100 N.
  - Then 10 N, 100 N, and 100 N increments to 1000 N and back to 10 N.
  - "At each step of the test protocol, the position was held for 60 s", while pressure and displacement were recorded.
  - "The whole protocol was repeated three times per specimen."
- **Stiffness.** Force over displacement, "linearized … based on the load cases higher than 400 N", because contact was incomplete at low load. Two specimens had no radiocapitellar contact up to 300 and 400 N.
- **Peaks.** Before and after each 60 s wait they "differed less than 0.04 MPa". The order of the load cases did not matter.

**Readings.**
- **Timing (derived).** The ascending series alone holds 11 steps of 60 s, so it lasts more than 11 minutes, after preconditioning. Each step is a ramp at 0.01 mm/s followed by a minute's hold.
- **Regime (judged).** The fit describes a joint loaded in steps over minutes, not over seconds. It is still short of a 1 mm layer's 18–24 minute drainage (R40a) and of the far slower drainage sideways out of a contact. The joint-level response barely relaxed over a minute (under 0.04 MPa), so the regime is still nearer the short-time one. The register's conclusion (the 6 MPa belongs with the short-time values, not `schenck1994`'s equilibrium 0.8 MPa) stands; only the wording changes.
- **Film range (judged).** The film was conditioned to about 1.4 MPa, yet reported peaks of 10.1 ± 3.3 MPa. Those peaks are extrapolated about seven-fold beyond calibration. They are usable as an order of magnitude, not as a tight target; the authors themselves note that film output may fall with time and reuse.

**Corrected here.**
- `models/arm/register/cartilage.toml` (`material.youngs_modulus_mpa`, "why") and `models/arm/register/elbow.toml` (`contact.material.youngs_modulus_mpa`, "why") now state the protocol.
- `kahmann2023`'s registry note (`elbow-ligaments-3d.toml`) carries the protocol and the calibration range.

**Left for the build round.** The sentence "a joint-level fit of the response over seconds" in `elbow-spec.toml`'s `contact.material` note is copied into `models/arm/elbow.json` and `elbow-seated.json`. Changing it means running `arm_builder`, which this low-resource lane did not do.

## 5. Proposed build step for a joints round

1. **Code** (`crates/biomech/src/joint/contact.rs`):
   - Add `FoundationLaw::Exponential { stiffening: f64 }`, with A = S/B, to `pressure` and `pressure_at`.
   - Extend the unit tests: the pressure is the energy's derivative in depth and thickness, and the law meets the small-strain law as x → 0.
2. **Spec** (`elbow-spec.toml`):
   - Replace `large_strain = true` (atlas `[contact]` and `[seated]`) with a law selector and `stiffening_exponent = 9.0`, sourced to `robinson2016cartilage`, with the analogues and this report.
   - The DRUJ contact and the olecranon stop take the elbow's law (J17) and follow automatically.
   - Correct the "over seconds" note; regenerate the JSONs; run `arm_builder --check`.
3. **Limit.** `DEEPEST` 0.25 → **0.30** in `real_elbow.rs` and in `biomech_labs`' real-elbow lab. The comment cites the human curve's measured range.
   - This replaces a *chosen* limit with a measured validity range. It is not a loosened measured test: the 0.25 compared with no measurement (J21 section 3).
   - The curl's printout should add the peak pressure beside `kahmann2023`'s 10.1 ± 3.3 MPa, for information.
4. **Tests to re-run** (one long run at a time):
   - **The curl:** `the_real_elbow_curls_the_weight_like_the_hinged_arm_and_the_energy_adds_up`, its contact map, and the welded-hand variant.
   - **Kahmann:**
     - `real_elbow_round9::t4k_radial_share_in_kahmanns_potted_rig`: compare the force–approach curve over 400–1000 N with the −ln law's; refit A if it moves by more than 12 %.
     - `real_elbow_seating::contact_area_and_radial_share_against_smithson_and_kahmann` (ignored; run it): peak pressure at 1000 N, now 3.70 MPa (`elbow.toml` sensitivity note, round M-B), against 10.1 ± 3.3.
   - **Laxity:** `valgus_and_varus_laxity_compared_with_cadaver_measurements` and the T5m (`kim2011`) reading.
   - **LG1:** `ligament_strains_follow_the_published_pattern_and_stay_below_failure`, `biomech_labs` `valgus_stiffness_of_the_joint_lies_within_the_measured_spread`, and `the_real_elbow_agrees_with_the_arm_tests_and_with_what_was_measured`. All three fail on the base for ligament reasons; report any change.
   - **Rigs** (misfit table): Roth, Markolf, Solitro, Smithson T6h, T4h; the DRUJ glide (J17) and the olecranon stop's −5.2°.
   - **Labs:** `cartilage_contact` and `newton_balance` (their own `DEEPEST`s: say whether they adopt the law), `biomech_labs/tests/joints.rs`, then labcheck.
   - **Sensitivity:** the curl at B = 6 and 12.
5. **Book.** `joints/contact.md` gets the new law, its measured shape and its bound, and the number changes go to `book-pass-numbers.md`.

**Not proposed.** A Yeoh law for the optional solid layers (`cartilage_layers`). Robinson's finding that the neo-Hookean misfits at 30 % applies there too, but the layers are an option and a separate round.

## 6. For the owner

- **Adopt the exponential law, B = 9 from the human knee curve, with a validity bound of 30 %?**
  - **Trade-off.** It replaces a chosen 25 % limit with a measured range and a measured shape. But the shape is from the knee, not the elbow, and transferring it to the thin layer is judged.
  - **The alternative.** Keep the −ln law and its failing curl until elbow tissue data exist (data-requests 1.R51a, the new study).

## Files

- `reference/sources/r51a.toml`: 12 new sources.
- `kahmann2023` registry note amended (`elbow-ligaments-3d.toml`).
- `models/arm/register/cartilage.toml`, `models/arm/register/elbow.toml`: the "seconds" correction.
- `docs/plans/accurate-arm-baseline/data-requests.md`: section 1.R51a.

## Sources

| Id | Read | Used for |
|---|---|---|
| `robinson2016cartilage` (new) | full | the human short-time curve, B |
| `park2004cartilage` (new) | abstract | the bovine B (analogue) |
| `deneweth2013` (new) | abstract | an all-female human set (values closed) |
| `henak2014hip` (new) | abstract | hip, instantaneous (values closed) |
| `barker2001`, `kerin1998` (new) | abstract | in situ strain under cyclic load; damage pressure (bovine) |
| `hosseini2010`, `chan2016dualmri`, `zhang2018shoulder` (new) | abstract (full by helper) | in vivo strain by time; by sex; upper limb |
| `rovedo2024`, `bingham2008`, `wan2008ankle` (new) | abstract | in vivo strain |
| Registered before | as registered | `kahmann2023` (re-read in full), `li2021cartilage`, `liu2010gait`, `shepherd1997`, `shepherd1999`, `schenck1994`, `ateshian2007`, `bei2004`, `miyamura2019`, `eckstein1993`, `eckstein1995`, `willing2013` |
| Leads, not registered | – | Kurz B et al. 2001, J Orthop Res (injury above 0.1/s at 50 %); Holmes MH, Mow VC 1990 and Ateshian GA et al. 1997 J Biomech 30:1157 (finite-strain confined laws, bovine, equilibrium); Halonen KS et al. 2014 J Biomech 47:2467 (knee under standing load, 80 % of strain immediate); Herberhold C et al. 1999 J Biomech 32:1287; Deneweth, McLean, Arruda 2013 J Biomech (chain model) |
