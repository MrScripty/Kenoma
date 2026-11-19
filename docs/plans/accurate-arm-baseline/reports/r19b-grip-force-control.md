# R19b: how people control grip force on a held object, and a grip-force law for the model

Collected on 2026-11-18 by one delegated literature task (research round R19b), with one helper for skin friction and hand–handle compliance (sections 3 and 4). It answers the owner item in `grasp-round2-default.md` (section 7, item 2). Today the lumped grasp (stage H1, `r18e-hand.md` section 7; `line-model-round-wrist-hand.md` section 3) squeezes the handle at a constant force: `planned_squeeze`, the largest load across the squeeze over the motion divided by 2μ. Its least friction margin is therefore 1.00. It extends `r18e-hand.md` (R18e: the palm, the fingertip pulp, μ 0.29 from `mcfarland2023`) and does not repeat it.

No code, spec, register, book, plan, issue, ledger or registry file was changed, and no cargo was run. Every "computed here" or **derived** number comes from `tools/research/r19b/r19b_arithmetic.py` (`python3 -I`, standard library; 42 of 42 values match; see its README).

**Labels**, as in R10a and R18e:

- `full`: the methods and the passages the numbers come from were read.
- `abstract`: only the indexed abstract was read. Its numbers are leads, not model inputs.
- `secondary`: the number was read in another paper, named beside it.
- "Computed here": this report's arithmetic, in the script.
- **Derived**: a value no source gives, obtained from sourced values plus a stated assumption.
- **(judgement)**: a reading of the evidence that no single source states.
- **Chosen**: a placeholder with no source, to be replaced.

**How the sources were read.**

- **Full texts:** the PMC OAI service (open-access subset), CDC Stacks (NIOSH-funded manuscripts), the White Rose repository (Sheffield), and the ISB abstract archive. Abstracts came from Europe PMC.
- **Publisher pages:** the publisher sites of J Neurophysiol, J Neurosci and Exp Brain Res, and the PMC HTML pages, refused automated reading this round (403 or a browser check). So the classic papers (Westling & Johansson 1984, Flanagan & Wing 1993–1997, Cadoret & Smith 1996) were read at abstract depth only. Their numbers below come from abstracts or from open papers that quote them. Reading them in full is the first item under Access needed.
- **Licences:** `flanagan1997` is in PMC under CC BY-NC-SA, and `cole1999` likewise. Under the licence policy their derived values may feed the model, but verbatim copies stay git-ignored.

## Summary

Terms first, one line each:

- **Grip force (GF):** the force pressed into the object, normal to the contact surfaces; in the model, the handle's squeeze.
- **Load force (LF):** the force along the contact surfaces that friction must hold: the weight, plus mass times acceleration, resolved along the surface.
- **Slip force / slip ratio:** the smallest grip that holds a given load (GF_slip = LF/(2μ) for two opposed contacts); the slip ratio is GF_slip/LF.
- **Safety margin:** grip in excess of the slip force. *Relative* margin: (GF − GF_slip)/GF (most papers), or /GF_slip (Cole 1999). *Safety factor* S = GF/GF_slip, the model's "slip margin".
- **Feedforward (anticipatory) control:** the grip is set from a prediction of the load, so it rises *with* the load rather than after it; **feedback (reactive)**: set after touch receptors signal a slip.
- **Preload / loading phase:** in a lift, the brief grip-only rise after contact (preload), then the parallel rise of grip and load until the object leaves the table (loading).
- **Gain and offset:** in GF = α·LF + β, α is the extra grip per newton of load and β the grip that remains at zero load.

1. **Grip follows load, in time, with a small margin above slip.**
   - In lifting, holding, point-to-point and cyclic arm movements, grip rises and falls in parallel with load (`westling1984`, `johansson1984`, `flanagan1993a`, `flanagan1993b`, `flanagan1995`, `flanagan1997`, all abstract). This holds for every grip tested, one- and two-handed and whole-hand included (`flanagan1994`, abstract), and it is obligatory: it persists when the grip is already far above slip (`flanagan1995`).
   - The grip is scaled to friction: the more slippery the surface, the higher the grip at any load (`johansson1984`). The adjustment comes about 0.1 s after first touch, and a slip triggers a reflex rise 60–80 ms later (74 ± 9 ms, `johansson1987`) that is then remembered.
2. **The margin.**
   - **Range:** healthy adults keep a relative margin of "some 20–50 % of the employed grip force" (`hiramatsu2015`, full, CC BY, reviewing seven studies). That is a safety factor S of **1.25–2.0** (computed here).
   - **Measured, 200 g objects:** Hiramatsu's 17 adults kept 40–50 % with objects of 100 g or more. At 200 g, GF/LF was 1.37 on rayon and 0.70 on sandpaper: S = 1.94 and 1.84 (computed here).
   - **What changes it:** the margin rises steeply for light objects (about 80 % at 6 g). It is higher in free holding than against a fixed handle (`defreitas2009`, abstract). It about doubles in older adults, whose grip is twice the young's (`cole1991`, abstract; `cole1999`, abstract). It rises when the skin is anaesthetised (`augurelle2003`).
3. **Timing in arm movement.**
   - **Peaks:** in vertical movements the peak grip coincides with the peak load: early in upward movements, late in downward ones (`flanagan1993b`, abstract).
   - **Lag, by cross-correlation:** for a 400 g object moved ±30 cm by 19 adults, grip lagged load by 12 ms going up and led it by 17 ms going down (`toma2020`, full, CC BY). Coupling worsens as the movement frequency rises (`jaric2013`, full, CC BY).
   - **Gain and offset:** over 0.235–0.733 kg and 0.66–1.66 Hz, grip is linear in load. The gain does not depend on mass or frequency (except the heaviest mass), but the offset grows with both (`white2015`, full, CC BY; 6 adults).
   - **Gravity against inertia:** the same load is gripped differently when it comes from gravity than from acceleration. The static slope is steeper than the dynamic one, and the dynamic slope falls with frequency (`zatsiorsky2005`, abstract; `white2015`).
4. **Friction of the hand on handles (section 3).**
   - **Fingertip values** are many: dry smooth metals and plastics 0.25–0.6, rubbers 0.5–1.4, falling with normal force up to about 10 N and then roughly constant.
   - **Palm values** are few and all from one group (Seo, Armstrong et al.), and they are higher: bare palm on aluminium 0.80 ± 0.06 (SE) and on rubber 1.10 ± 0.06 (SE) (`seo2010`, full; 8 adults; tilt method).
   - **Moisture:** friction rises with moisture to a peak and falls once a water film forms; occlusion raises it over tens of seconds (`tomlinson2011`, `adams2013`, full).
   - **Composite (judgement):** dry or natural palm on smooth metal or plastic, static, **0.45 (0.3–0.8)**; textured rubber 0.8 (0.5–1.2); wet with a film or oily 0.2–0.5. The model's 0.29 is a dynamic fingertip value at the low end.
5. **Compliance (section 4).**
   - **Fingertip pulp:** stiffens exponentially with force, F = (b/m)(e^{mx} − 1) with m ≈ 2.5 /mm (`jindrich2003`, full; 8 adults).
   - **Measured hand–handle stiffness** on a cylinder, at 30 N grip: palm side 36–38, finger side 100–114 N/mm (`dong2013`, full). In series that is **27.4 N/mm** (computed here), against the model's **chosen** 200 N/mm.
   - **Contact area** on a 48 mm handle is near its plateau (about 90–100 cm²) above 15 N of grip (`welcome2004`, full).
6. **Fatigue and wrist posture (section 5).**
   - Fatigue of the hand muscles, not of the arm, lowers grip scaling and grip–load correlation (`emge2013`, abstract).
   - Wrist flexion lowers maximal grip about 27 % (`odriscoll1992` via `mcfarland2023`, already met by the model). No study of grip–load coupling against wrist angle was found.

**Recommendation (judgement): a predictive grip law with a measured safety factor (section 6).**

- **The law:** squeeze N(t) = S · L⊥(t + τ) / (2μ) + N₀, floored at N_min and capped by grip capacity. L⊥ is the predicted load across the squeeze.
- **Default values:** S = 1.67 (range 1.25–2.0), τ = 0 (−15 to +20 ms), N₀ = 0 for slow movements (rising with frequency), and μ the handle's.
- **On the 2 kg weight held still:** 56.4 N at μ 0.29, or 36.3 N at μ 0.45, against 33.8 N today (computed here). Adopting the margin *and* a palm friction from research leaves the 2 kg hold close to today's squeeze. Adopting the margin alone raises it by two thirds.
- **Validation:** measured traces exist for precision-grip lifts and vertical moves. **No open, numeric grip-force trace of a power grip during an elbow curl was found** (Gao 2012 measured one, abstract only).

## 1. Grip force against load force: lifting, holding and transport

### 1.1 The lift

| Finding | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Grip and load rise in parallel during the loading phase, at a ratio adapted to friction, with a "relatively small safety margin"; the more slippery, the higher GF at a given LF | — | precision grip, lift–hold–replace, sandpaper/suede/silk, anaesthesia | `westling1984`, `johansson1984` (abstract) |
| Friction of those surfaces (from slip ratios, 10 subjects) | sandpaper 320: 1.21; suede 0.69; silk 0.35 | slip at slow release | `westling1984` via `buchholz1988` (secondary) |
| Grip balanced on friction, on weight and on "a safety margin factor related to the individual subject"; the previous trial's friction carries over | — | — | `westling1984` (abstract) |
| Friction sensed and used | ≈ 0.1 s after first contact | anaesthesia | `johansson1984` (abstract) |
| Slip-triggered grip increase | latency 60–80 ms; 74 ± 9 ms; the raised ratio is kept (sensorimotor memory) | microneurography, FA I, FA II, SA I units | `johansson1984`, `johansson1987` (abstract) |
| Skin deformation mostly at grip below about 1 N; FA I and SA I fire in the initial grip rise | — | microneurography | `westling1987` (abstract) |
| Adults: preload, then a loading phase with bell-shaped single-peaked force-rate profiles, "programmed as one coordinated event" | — | adults and children | `forssberg1991` (abstract) |
| Peak grip and load force rates and peak forces scale with the *expected* weight (visual size), the static grip with the actual weight | — | 15 subjects, size–weight illusion | `gordon1991` (abstract) |
| Static grip, 200 g: rayon 2.68 N, sandpaper 1.37 N; static friction 0.71, 1.32 (two digits) | GF/LF 1.37, 0.70; S 1.94, 1.84; relative margin 0.48, 0.46 (computed here) | 17 adults (8 F, 9 M, 18–30 y), 6–200 g | `hiramatsu2015` (full, CC BY) |
| Relative margin vs mass | ≈ 40–50 % at ≥ 100 g; ≈ 80 % at 6 g | as above | `hiramatsu2015` (full) |
| Healthy adults' margin generally | "some 20–50 % of the employed grip force" | review of 7 studies | `hiramatsu2015` (full) |
| Contact to lift-off | 388 ± 248 ms | unusual instrumented object, 20 adults | `willemet2025` (full, PMC OA) |
| Response to a sudden load increase while holding | median 192 ms (quartiles 72–408) | as above | `willemet2025` (full) |

- **Definitions differ.** Hiramatsu, Westling and Johansson express the margin as a fraction of the grip used; Cole 1999 as a fraction of the slip force. A Cole margin SM′ is S − 1, a Hiramatsu margin is 1 − 1/S (computed here; script section 2).
- **Hiramatsu's friction** is the two-digit coefficient LF/(2 GF_slip). Read as LF/GF_slip, the sandpaper slip force would be 1.49 N, above the 1.37 N actually used. That is impossible, so the two-digit reading is the paper's (computed here).
- **Absolute against relative margin.** de Freitas 2009 (abstract; 14 participants, acetate and rubber coatings, several grasps) found the relative margin rose with friction while the absolute margin stayed constant (free holding). It proposed the absolute margin as the controlled quantity. Jaric & Uygur 2013 (full, CC BY) repeat this. **(judgement)** For the model this is a choice between S·GF_slip and GF_slip + ΔN. It matters only when friction changes a lot, which the model's handle does not do. Section 6 uses S, with ΔN as a variant.

### 1.2 Moving the held object

| Finding | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Grip is modulated in phase with inertial load in point-to-point and cyclic movements of any rate and direction | — | precision grip | `flanagan1993a`, `flanagan1993b` (abstract) |
| Vertical movements: maximum grip coincides with maximum load, early in upward and late in downward movements; horizontal: grip rises at the start and stays high to the end | — | — | `flanagan1993b` (abstract) |
| The coupling holds in every grip tested (one- and two-handed, inverted) and during jumping with the arm fixed | — | — | `flanagan1994` (abstract) |
| Cyclic: gain and offset are set independently; slipperier → both rise; faster → offset rises, gain falls; a voluntary high baseline still modulates | — | — | `flanagan1995` (abstract) |
| Inertial, viscous, elastic and composite loads (linear motors): grip anticipates load whatever its form | — | precision grip | `flanagan1997` (abstract; PMC, CC BY-NC-SA) |
| Grip and ground reaction torque rise before any detectable load force | — | standing, push–pull | `wing1997` (abstract) |
| Grip leads or follows load: baseline lags | −12 ms upward (grip after load), +17 ms downward (grip before) | 19 adults (15 M, 24 ± 5 y), 400 g, ±30 cm vertical | `toma2020` (full, CC BY) |
| Grip "parallel with, or slightly ahead of" load when the other hand loads the held device | — | 11 adults | `danion2004` (abstract) |
| Gain constant across 0.235–0.658 kg and 0.66–1.66 Hz; offset grows with mass and with frequency; examples: LF 2.3 N → GF ≈ 2 N (0.235 kg), LF 5.7 N → GF 8.5 N (0.583 kg) | GF/LF 0.87 and 1.49 (computed here) | 6 adults (5 F, 25 y), vertical oscillation 30 cm, plus 3 in parabolic flight | `white2015` (full, CC BY) |
| GF = α_g·mg + α_i·ma + β fits better than one gain; gravitational and inertial gains differ and change with gravity (0, 1, 1.8 g) | values in figures only | as above | `white2015` (full) |
| Static slope steeper than dynamic; stato-dynamic offset rises with frequency and load; dynamic slope falls with frequency, rises with load | — | handle 3.8–13.8 N, 1–2 Hz | `zatsiorsky2005` (abstract; method in `zatsiorsky2008`, full) |
| In parallel manipulations (vertical handle moved vertically), grip is coupled to the manipulation force; peak grip in horizontal oscillation at minimal acceleration | — | 6 subjects, 1–3 Hz | `gao2005`, `zatsiorsky2008` (abstract; full) |
| Five-finger grip shaking a 400 g object at 33 and 66 cm/s: all finger forces couple with acceleration; walking and running alike | — | 13 and 10 subjects | `kinoshita1996a` (abstract) |
| Coupling (correlation) falls with the *frequency* of the load (0.67–3.33 Hz), not with its range (6–30 N) | — | isometric, `uygur2010` | `jaric2013` (full, CC BY) |
| Power grip held at 20, 40, 60 % of maximum during repeated elbow movement at three speeds: grip fluctuation, flexor activity and elbow co-contraction rise with speed and level | no numbers in abstract | 13 right-handed adults | `gao2012` (abstract) |

- **Gravity against inertia, quantitatively (computed here):** the test curl (20° → 110°, minimum jerk, 1.0 s, `atlas_lift.rs`) peaks at 9.07 rad/s² and 2.95 rad/s. At an assumed 0.33 m from the elbow axis to the grip, the hand's tangential and centripetal accelerations reach 0.31 g and 0.29 g. So the inertial load is up to about a third of the weight in that curl. The model's planned squeeze rose only 0.9 % above the static one (34.1 against 33.8 N, `grasp-round2-default.md`). The motion's largest need happens where the weight is already mostly across the squeeze, so the inertial part adds little to the *maximum*. It adds much to how the load across the squeeze *varies* through the curl, which a following grip would track **(judgement)**.
- **What is missing:** the papers that give gain and offset values (`flanagan1995`, `zatsiorsky2005`, `white2015`) give them only in figures or in closed text. A digitisation of White 2015 Figures 3–4 (CC BY) would give α and β per mass and frequency. That is the derived route if the closed texts stay unread.

### 1.3 Power grip and whole-hand grips specifically

The model's grasp is a power grip on a 48 mm cylinder. Nearly all the force-coupling studies use a two-digit precision grip. The evidence that the same rules hold for a whole hand:

- `flanagan1994` (abstract) tested one- and two-handed grips; `kinoshita1996a` (abstract) a five-finger grip; `burstedt1999` (abstract) three digits, where each digit's normal-to-tangential ratio follows its own local friction.
- `kinoshita1996b` (abstract): circular five-finger grips from above on cylinders of 0.5–2 kg and 5–10 cm diameter, 26 adults. Total grip rose with weight and away from 7.5 cm; the thumb always gave at least 38 %. Numbers not in the abstract.
- **A whole hand wraps the handle.** The total normal force round a cylinder is 2.43 × the grip force measured by a split handle, on 48 mm (`welcome2004`, full; 10 men), and 2.3 × on 38–83 mm (`seo2008b`, full).
  - The model's friction capacity is 2μN with N the squeeze. A wrap-around capacity is μ·2.43·N, which is 1.22 times the model's (computed here). That is a measured reason for the model's two-contact picture to under-estimate holding capacity by about a fifth.
  - **(judgement)** Fold the factor into μ (μ_eff = 1.22 μ), not into S, if the grasp keeps two contacts.
- **Form closure.** On a horizontal handle hanging from flexed fingers, the load is carried partly by the fingers' geometry, not by friction (`r18e-hand.md` section 5.3). The model resolves the load into a part across the squeeze and a part along it. `planned_squeeze` uses only the part across. **(judgement, for the lead to check in the code)** When the load pushes the handle out between palm and fingers, along the squeeze, the finger contact must take that component as normal force on top of the friction need. The law in section 6 should then include it.

## 2. Anticipatory coupling: lead, lag and ratio across speed and mass

| Quantity | Composite for the model | Range and basis |
|---|---|---|
| Lead (+) or lag (−) of grip on load | **0 ms** | −12 to +17 ms (`toma2020`, full); "parallel or slightly ahead" (`danion2004`); peaks coincide (`flanagan1993b`); larger lags (40–65 ms) only with an elastic or delayed load (`takamuku2019`, full, CC BY) |
| Static safety factor S | **1.67** | 1.25–2.0 (20–50 % relative margin, `hiramatsu2015`); 1.84–1.94 measured at 200 g in pinch |
| Dynamic gain against static | **equal** (default); variant: dynamic gain lower | `zatsiorsky2005`: static slope steeper than dynamic; `white2015`: gain independent of mass and frequency over 0.24–0.66 kg, 0.66–1.66 Hz |
| Offset N₀ | **0** for movements below about 1 Hz | rises with frequency and mass (`flanagan1995`, `white2015`, `zatsiorsky2005`); values in figures only |
| Reaction to an unexpected slip or load | **+ step in S after 70 ms**, kept | 60–80 ms (`johansson1984`), 74 ± 9 ms (`johansson1987`); 192 ms median to a load step (`willemet2025`) |
| Friction adaptation after contact | **0.1 s** | `johansson1984` (abstract) |

- **Why the lag matters (computed here):** a 70 ms reflex is a phase of 34° at 1.33 Hz, so feedback alone could not keep grip in phase with a cyclic load. This is the standard argument for feedforward control, and the anaesthesia data show it: grip stays coupled but the object is dropped (`augurelle2003`, abstract; 10 adults, 250 g, 1 Hz, 20 cm). The model's controller already plans ahead (`track_ahead`), so it can predict L⊥(t) from the planned motion, as `planned_squeeze` does.
- **Mass and speed together.** White 2015 picked a narrow 3.25–3.75 N band of load reached by heavy-and-slow and light-and-fast conditions. The grips differed, and a two-gain model separated the parts due to gravity and to inertia. **(judgement)** With a single gain the model would over-grip fast light movements and under-grip slow heavy ones by an amount that is only in the figures; for the arm's curls (slow, about 0.5 Hz equivalent) one gain is adequate.

## 3. Friction of skin against handle materials

Collected by the helper. Every number below has its read depth. "Site" is where the skin touched.

### 3.1 Measurements

| Material | μ | Normal force; moisture | Site; subjects; method | Source (read) |
|---|---|---|---|---|
| Sandpaper 320; smooth vinyl rubber; textured vinyl; cloth tape; suede; polished aluminium; paper | dry 0.66, 0.56, 0.50, 0.41, 0.39, **0.33 ± 0.09**, 0.27; moist 0.57, 0.49, 0.49, 0.66, 0.66, **0.42 ± 0.14**, 0.42 | 9–55 N (pinch 22 and 39 N); moist = dipped and shaken | thumb–index **pulp** pinch (not palm, despite the title); 7 (4 M, 3 F, 23–41 y); static, slip onset | `buchholz1988` (full, CDC Stacks) |
| as above | μ falls linearly with pinch force by 0.002–0.01 /N; subject means 0.43–0.54 | | | `buchholz1988` |
| Aluminium; rubber (bare palm) | **0.80 ± 0.06; 1.10 ± 0.06 (SE)** | 30 N object | **palm**; 8 (4 M, 4 F, 26 ± 5 y); static, tilt | `seo2010` (full, author manuscript) |
| Aluminium; cardboard; rubber | 1.15 ± 0.37; 0.48 ± 0.12; 2.11 ± 0.88 | 4–27 N | flat **palm** (higher than fingertips); 5 (3 M, 2 F); tilt | `seo2005` (full, 1-page ISB abstract) |
| Aluminium flat; aluminium r 21 mm; rubber hoses | 0.6/0.4/0.4; 1.0/0.5/0.4; 1.1–1.4/0.6–0.8/0.6–0.7 at 1/10/20 N | washed hands | middle-finger pad; 10 or 12 (the paper differs between sections); slip onset | `seo2009b` (full) |
| Aluminium; rubber | 0.5; 0.9 | — | index middle phalanx on thumb pad; 10 (18–51 y) | `seo2009a` (full) |
| Stainless steel; aluminium; brass; HDPE; PP; PVC; acetal; nylon; elastomers | 0.25; 0.34; 0.25; 0.28; 0.26; 0.30; 0.34; 0.16; 0.43–0.90 | 2–20 N, moisture held at 45–65 au | finger, sliding; **1 subject**; 32-volunteer subset showed no age or sex effect | `tomlinson2009` (full, thesis ch. 4) |
| Sandpaper 320; silk; polyester; cotton; rayon | 0.96/0.78/0.70 at 4/8/12 N; 0.43–0.45; 0.42–0.44; 0.38–0.39; 0.33–0.36 | 4–12 N | fingertip; 12 (6 M, 6 F); sliding at 6 mm/s | `savescu2008` (full) |
| Textured polycarbonate | 2.22 at 1 N → 0.85 at 20 N; paraffin oil 0.28 | 6–81 kPa | index finger; 14 men; kinetic | `bobjer1993` (abstract) |
| Palm on polythene | up to 2.2; dorsum 0.3 | below 3 N departs from Amontons | — | `comaish1971` via `buchholz1988` (secondary) |
| Glass; PP, occluded over time | 0.23 → 3.1; 0.37 → 3.6 at 0.2 N, time constants 23 s and 16 s | — | finger pad | `pasumarty2011` via `adams2013` (secondary) |

### 3.2 Dependences

- **Normal force.** μ = k·N^(n−1). From 1 to 10 N, n ≈ 0.82 on aluminium (`seo2009b`) and 0.68 on textured polycarbonate (1 to 20 N, `bobjer1993`) (computed here). Above about 2 N per contact the friction force is nearly linear in load with an intercept (`tomlinson2009`), so n → 1 at grip loads.
  - On a 48 mm handle the mean contact pressure is only 7.8 kPa at 30 N of grip and 17.9 kPa at 75 N (computed here from `welcome2004`'s area and the 2.43 factor). Peak pressures under the thenar eminence reach 46–128 kPa at 15–75 N (`aldien2005`, full).
  - **(judgement)** At the model's 20–70 N of squeeze, a constant μ is adequate.
- **Moisture.** Friction rises with skin hydration to a peak, then falls once a water film forms. At peak moisture the friction force was 3.9 times the natural one on PVC (`tomlinson2011`, full). Occlusion (skin held on a non-porous surface) raises fingertip friction several-fold over tens of seconds (`pasumarty2011`, secondary). Porous materials gain the most when moist (`buchholz1988`: aluminium moist over dry 1.27, not significant, computed here). Grip force is lowest at the friction-optimal moisture, and fingertip moisture tends towards it (`andre2010`, abstract). Blocking sweat (scopolamine) lowered friction on smooth polyamide and raised grip (`smith1997`, abstract; 8 adults).
- **Individuals, age, sex.** Subject means spread ±10 % (`buchholz1988`); no age or sex effect (`tomlinson2009`, `sivamani2003`). Older adults' skin is slipperier from age 50 (`cole1999`, abstract).
- **Static against dynamic.** The tilt and slip-onset methods (static) give higher values than sliding (`seo2009c`, abstract; `tomlinson2009` is sliding).

### 3.3 Composite (judgement)

| Condition | μ for the model | Range | Basis |
|---|---|---|---|
| Dry or natural palm and fingers on smooth metal or hard plastic, static | **0.45** | 0.3–0.8 | fingertip 0.33–0.6 static (`buchholz1988`, `seo2009b`); palm 0.80 aluminium (`seo2010`); sliding 0.25–0.34 (`tomlinson2009`) |
| Moist (natural sweat), non-porous | 0.6 | 0.45–1.0 | `buchholz1988`, `tomlinson2011` |
| Textured rubber or vinyl | 0.8 | 0.5–1.2 | `buchholz1988`, `seo2009b`, `seo2010` |
| Wet with a water film; oily | 0.3; 0.25 | 0.2–0.5 | `tomlinson2011`, `bobjer1993` |
| Model today | 0.29 | — | `mcfarland2023` Table I (secondary: Tomlinson 2007, Li 2012, Pawlaczyk 2013) — a fingertip, sliding value |

**Wrap-around:** if the grasp keeps its two-contact picture, multiply by 1.22 (section 1.3) for a cylinder held by the whole hand **(derived)**.

## 4. Fingertip and palm pad compliance under grip

| Quantity | Value | Subjects, method | Source (read) |
|---|---|---|---|
| Index pulp, tapping | F = (b/m)(e^{mx} − 1), m 2.46–2.89 /mm (subjects 1.8–3.4), b 0.20–0.25 N/mm; about 81 % of the energy dissipated | 8 (4 M, 4 F, 27–38 y) | `jindrich2003` (full, CDC Stacks) |
| Implied (helper's arithmetic from m 2.48, b 0.25; extrapolated beyond about 4 N) | 1 N: 0.97 mm, 2.7 N/mm; 10 N: 1.86 mm, 25 N/mm; 20 N: 2.13 mm, 50 N/mm | as above | **derived** |
| Pulp exponent | m 1.6–3.2 /mm, mean 2.1 | — | `pawluk1999` via `jindrich2003` (secondary) |
| Pulp compliant below 1 N, stiffening steeply above; small effect of size, sex, age | — | 20 subjects | `serina1997` (abstract) |
| Palm over the trapezium, 3 mm flat indenter | 0.2 Hz: 0.16–0.26 (small strain), 0.43–0.58 (large strain) N/mm; 20 Hz: 0.32–0.66, 1.04–1.25 N/mm; no sex effect | 15 (8 M, 7 F, 26.5 y) | `spartacus2021` (full, CC BY) |
| 39 hand points, 1–6 N | 0.2–7.7 N/mm; fingertip stiffness rises linearly with force, palm stiffness roughly constant | 20 | `perezgonzalez2013` (abstract) |
| **Whole hand on a cylinder handle** (30 N grip + 50 N push; vibration-identified, linear) | palm side 35.9–37.7 N/mm; finger side 100–114 N/mm; damping 56–74 N·s/m | — | `dong2013` (full, author manuscript) |
| Contact area, 48 mm handle | ≈ 58–70 cm² at 0 N, 84–92 at 15 N, 90–97 at 30 N, 100–104 at 75 N grip | 10 men (glove size 9) | `welcome2004` (full) |
| Peak pressure, 48 mm, grip only | 46 ± 22, 62 ± 20, 88 ± 24, 128 ± 36 kPa at 15, 30, 50, 75 N; always over the thenar | same | `aldien2005` (full) |

- **Computed here:** palm and fingers in series, 36.8 and 107 N/mm, give 27.4 N/mm, a seventh of the model's 200 N/mm. At a 56.4 N squeeze, the contact compresses 2.06 mm at 27.4 N/mm against 0.28 mm at 200 N/mm.
- **Consistency (judgement):** four finger pads at about 10 N each, at 25 N/mm per pad (Jindrich, extrapolated), give 100 N/mm in parallel, close to Dong's finger side. The palm side is softer.
- **Recommendation (judgement):** set the handle contact to **27 N/mm** (range 20–60), with damping from Dong (about 65 N·s/m) or kept critical as now. Dong's values are dynamic (vibration), so the quasi-static stiffness is probably lower **(judgement)**. The model's grasp angle then closes about 2 mm further on the handle at the squeezes of section 6. That is small against the 61° closure, but it changes the stored contact energy that `grasp-round2-default.md` section 3.3 reports.

## 5. Fatigue and wrist posture (brief)

- **Fatigue.** Fatiguing the hand (distal) muscles lowered grip scaling (mean GF/LF) and the grip–load correlation; fatiguing the arm (proximal) muscles did not (`emge2013`, abstract; 15 participants; ramp, oscillation and lift tasks). Their conclusion is that fatigue "partly decouples GF from LF and reduces the overall GF magnitude", which could explain dropping objects. No measurement of the safety factor under fatigue was found. **(judgement)** For the model this means S falls towards 1 with flexor fatigue. It becomes relevant only once the model has a muscle fatigue state.
- **Long holds.** With intact sensation, grip stayed stable for 8 s after a friction change (`willemet2025`, full). Under anaesthesia it drifted down over 20–30 s holds (`augurelle2003`, abstract).
- **Wrist posture.**
  - Maximal grip about 27 % weaker with the wrist shifted into flexion (`odriscoll1992` via `mcfarland2023`, secondary). The model already reproduces 26 % (`line-model-round-wrist-hand.md`).
  - Wrist flexion strength rises 34 % from minimal to maximal grip; extension falls 10 % (`seo2008`, registry).
  - Gripping at 15 % MVC worsens wrist position sense (3.8 ± 0.3° against 3.1 ± 0.2°; `li2023`, abstract; 22 adults).
  - **Not found:** any study of the grip-to-load ratio or its timing as a function of wrist angle. **(judgement)** Wrist posture enters the law only through the grip capacity ceiling and the muscle cost; the safety factor need not depend on it.
- **Age** (for later personalisation): older adults grip about twice as hard with larger margins and more variability (`cole1991`, abstract; 10 elderly, 9 young). Margins rise from age 50, explained by slipperier skin until 60 and by poorer touch after (`cole1999`, abstract).

## 6. A proposed grip-force law for the model

### 6.1 The law

For a held object of mass m in the lumped grasp with friction μ (section 3.3) and wrap factor w (1, or 1.22 for a whole-hand cylinder, section 1.3):

- predicted load at the handle: **L(t) = m (a_h(t) − g)**, with a_h the handle centre's planned acceleration (as `planned_squeeze` computes it);
- its part across the squeeze L⊥(t), and its part along the squeeze towards the fingers L∥⁺(t) = max(0, L·n_fingers);
- **squeeze**

  N(t) = clamp( S · L⊥(t + τ) / (2 w μ) + L∥⁺(t + τ) + N₀ ,  N_min ,  N_max )

with:

| Parameter | Default | Range | Source |
|---|---|---|---|
| S, static safety factor | 1.67 | 1.25–2.0 | `hiramatsu2015` (20–50 %; 1.84–1.94 measured at 200 g) |
| τ, lead of grip on load | 0 | −15 to +20 ms | `toma2020`; `flanagan1993b`; `danion2004` |
| N₀, offset | 0 below about 1 Hz | rises with frequency and mass; values to digitise | `white2015`, `flanagan1995`, `zatsiorsky2005` |
| Variant: S_i for the inertial part | = S | lower than S (dynamic slope below static) | `zatsiorsky2005`, `white2015` |
| Variant: absolute margin | S = 1 plus ΔN | ΔN from `defreitas2009` (not read in full) | `defreitas2009`, `jaric2013` |
| N_min, floor at small L⊥ | **chosen**: 0.5 · S · m g/(2 w μ) | no power-grip measurement found | a person does not release a held weight as it turns in the hand; the size of the residual grip is unknown |
| N_max | grip capacity at the wrist angle (the model's own maximal grip, 341 N at neutral) | — | `line-model-round-wrist-hand.md`, `mcfarland2023` |
| Reflex | if the margin 2wμN/L⊥ falls below 1 (unplanned load), raise S by a step after 70 ms and keep it | step size unknown | `johansson1984`, `johansson1987` |

- **In the code (for the lead; not done here):** the controller already counts the handle (`counted_by_controller`), so the squeeze can become a planned input, either as a time-varying `HeldObject::squeeze` or a target grasp angle from N(t). Then FDS, FDP and the interossei follow the load through the motion rather than holding the motion's maximum.
- **The 2 kg weight held still (computed here):** S 1.25–2.0 gives 42.3–67.6 N (56.4 N central) at μ 0.29, and 27.2–43.6 N (36.3 N) at μ 0.45. Today's squeeze is 33.8 N (S = 1.00).
- **Flexor loads (judgement):** the squeeze-driven part of FDS + FDP tension scales roughly with the squeeze. With S alone, at μ 0.29, the grasp's flexor loads (58–119 N in the 2 kg curl) rise by up to about two thirds. With S and μ 0.45 together they stay near today's.

### 6.2 Validation targets

| # | Target | Measured value | Source (read) | Model check |
|---|---|---|---|---|
| V1 | Static hold: S = GF/GF_slip | 1.25–2.0; 1.84–1.94 at 200 g; relative margin 40–50 % at ≥ 100 g | `hiramatsu2015` (full) | N/(L⊥/2wμ) during the hold within 1.25–2.0 |
| V2 | Lift: preload then a loading phase with grip and load rising in parallel; a single bell-shaped force-rate pulse; peak grip near lift-off, settling to the static grip | qualitative; contact to lift-off 0.39 ± 0.25 s | `forssberg1991`, `westling1984`, `gordon1991` (abstract); `willemet2025` (full) | lift test from a table: GF(t) and LF(t) correlation > 0.9 **(chosen threshold)**, GF rising before LF |
| V3 | Vertical move: peak grip at peak load, early going up, late going down | lag −12 ms (up), +17 ms (down), 400 g, ±30 cm | `flanagan1993b` (abstract); `toma2020` (full) | cross-correlation lag of N(t) on L⊥(t) within −15…+20 ms |
| V4 | Cyclic vertical oscillation: GF linear in LF; gain independent of mass (0.24–0.66 kg) and frequency (0.66–1.66 Hz); offset rising with both | GF/LF 0.87 (0.235 kg) and 1.49 (0.583 kg) as means | `white2015` (full) | needs N₀(f, m); digitise Figures 3–4 first |
| V5 | Friction scaling: grip at a given load inversely proportional to μ; slip ratio per material | sandpaper 1.21, suede 0.69, silk 0.35 | `westling1984` via `buchholz1988`; `cadoret1996` (abstract) | handle μ swept 0.3–0.8: N·μ constant |
| V6 | Elbow curl in a power grip | grip fluctuation rises with speed and grip level; **no open numeric trace** | `gao2012` (abstract) | after Access: compare N(t) with Gao's traces |
| V7 | Never slip in planned motion; slip after an unplanned load step, recovered within 70–200 ms | 74 ± 9 ms; 192 ms median | `johansson1987`; `willemet2025` | drop test: add an unplanned load and check recovery |

**What remains unmeasured (stated plainly).** No open study gives grip-force traces for a whole hand holding a weight on a cylindrical handle during an elbow curl, or the safety factor of a power grip on loads above 1 kg. The nearest are Kinoshita 1996b (2 kg cylinders from above), Gao 2012 (power grip during elbow movement) and Seo 2010 (palm friction and pull forces), all closed. **(judgement)** Until one is read, the precision-grip values are the best-informed composite, and the power-grip margin may be lower for heavy loads, because the absolute margin is what tends to stay constant (`defreitas2009`).

### 6.3 Proposed CSV rows

For `reference/measurements/i_multi_grip_safety_margin_r19b.csv`:

```
quantity,value,unit,condition,n,sex_age,method,locator,read,source_id
static GF at 200 g,2.68,N,rayon,17,"8 F 9 M, 18-30 y (mean 22.2)",precision grip lift-hold; slip by slow release,Results Fig 3A text,full,hiramatsu2015
static GF at 200 g,1.37,N,sandpaper 240,17,as above,as above,Results Fig 3A text,full,hiramatsu2015
static friction (two digits) at 200 g,0.71,,rayon,17,as above,LF/(2 GF_slip),Results Fig 3C text,full,hiramatsu2015
static friction (two digits) at 200 g,1.32,,sandpaper 240,17,as above,as above,Results Fig 3C text,full,hiramatsu2015
relative safety margin,0.40-0.50,fraction of GF,>= 100 g both surfaces,17,as above,(GF - GF_slip)/GF,Results Fig 3D text,full,hiramatsu2015
grip-load lag,-12,ms,upward vertical move 400 g,19,"15 M, 24.2 +/- 5.1 y",cross-correlation; + = grip leads,Results Fig 4,full,toma2020
grip-load lag,17,ms,downward vertical move 400 g,19,as above,as above,Results Fig 4,full,toma2020
mean GF at mean LF 2.3 N,2,N,0.235 kg oscillated 30 cm at 1 Hz,6,"5 F, 25.3 y",example from Fig 2B,Results text,full,white2015
mean GF at mean LF 5.7 N,8.5,N,0.583 kg oscillated 30 cm at 1 Hz,6,as above,as above,Results text,full,white2015
slip-triggered grip latency,74 +/- 9,ms,precision grip,not in abstract,,microneurography,abstract,abstract,johansson1987
```

For `reference/measurements/i_multi_hand_handle_friction_r19b.csv`: the rows of section 3.1 for `buchholz1988` (14), `seo2010` (2 bare-hand rows plus gloves), `seo2009b` (6), `tomlinson2009` (9), `savescu2008` (5), each with site, n, sex and age, method (static/kinetic, tilt/slip/sliding), normal force and moisture. For `reference/measurements/i_multi_hand_handle_contact_r19b.csv`: the `dong2013` stiffness and damping rows, the `welcome2004` areas and the `aldien2005` peak pressures.

## 7. Proposed book sections, labs and Lean statements

### Book sections

| Title | Principle taught | Prerequisites in the book |
|---|---|---|
| Holding without dropping: friction and the slip limit | two opposed contacts hold a tangential load only while 2μN ≥ L; the safety factor | friction at contacts; the grasp (R18e chapter) |
| The hand predicts the load | feedforward against feedback; why a 70 ms reflex cannot keep grip in phase at 1 Hz; grip following m(a − g) | the controller's look-ahead (`track_ahead`); Newton's second law in the hand's frame |
| Skin is not a textbook solid | friction that falls with load, rises with moisture to a peak and depends on occlusion; why a single μ is a modelling choice | Amontons–Coulomb friction |
| How hard the hand squeezes, and what that costs the arm | the grip law raises finger flexor tension, wrist co-contraction and elbow contact force | the grasp's flexor loads; joint contact (real elbow) |

### Labs

| Lab | What the reader does | What it shows | Compute size (WASM) |
|---|---|---|---|
| Grip–load coupling | moves a held mass up and down (minimum jerk or sinusoid), sets μ, S, τ and N₀, and switches between a following grip, the model's constant grip and a reflex-only grip | the slip margin over time; slips appear with reflex-only control at high frequency and with τ beyond the load's rise time | 1-D, trivial |
| Friction bench | chooses material, moisture and normal force | μ = kN^(n−1) and the moisture peak from section 3; the grip each needs for 2 kg | trivial |
| Curl with a grip law | runs the 2 kg line-model curl with constant and following squeeze | flexor tension and elbow load along the curl; energy saved by following the load | the line model's curl (seconds natively; feasible in WASM at reduced step count) |

### Lean statements

- **Slip-free under the law (provable).** If N(t) ≥ S·L⊥(t)/(2μ) with S ≥ 1 for all t, then the friction margin 2μN/L⊥ is at least S wherever L⊥ > 0. This is immediate, but worth stating as the model's invariant.
- **Lag bound (provable).** If N(t) = S·L⊥(t − τ)/(2μ) + N₀ and |dL⊥/dt| ≤ R, then no slip occurs whenever S·(L⊥(t) − R|τ|) + 2μN₀ ≥ L⊥(t). Proof by the mean value theorem. It gives the largest tolerable lag for a given safety factor, R and load: |τ| ≤ (1 − 1/S)·L⊥/R + 2μN₀/(S·R).
- **Margin conversions (provable).** For Hiramatsu's relative margin r = 1 − 1/S and Cole's r′ = S − 1: r = r′/(1 + r′). Both are monotone in S.
- **Wrap capacity (provable, for a model):** on a cylinder wrapped by contacts whose normal forces sum to ΣN, the axial load held by Coulomb friction is at most μΣN. With ΣN = 2.43·F_grip this exceeds 2μF_grip by the factor 1.215.
- **Must be tested, not proved:** every measured value (S, τ, gain and offset, μ per material and moisture, pad stiffness), the lift-phase shape and the curl targets V1–V7.

## Sources

Existing registry ids used: `mcfarland2023`, `kursa2005`, `serina1997`, `pawluk1999`, `odriscoll1992`, `seo2008`, `hume1990`, `goislard2012`, `dodds2014`.

| Proposed id | Citation | URL / DOI | Licence | Read |
|---|---|---|---|---|
| `westling1984` | Westling G, Johansson RS (1984). Factors influencing the force control during precision grip. Exp Brain Res 53:277–284 | 10.1007/BF00238156 | closed | abstract; friction values secondary via `buchholz1988` |
| `johansson1984` | Johansson RS, Westling G (1984). Roles of glabrous skin receptors and sensorimotor memory in automatic control of precision grip when lifting rougher or more slippery objects. Exp Brain Res 56:550–564 | 10.1007/BF00237997 | closed | abstract |
| `johansson1987` | Johansson RS, Westling G (1987). Signals in tactile afferents from the fingers eliciting adaptive motor responses during precision grip. Exp Brain Res 66:141–154 | 10.1007/BF00236210 | closed | abstract |
| `westling1987` | Westling G, Johansson RS (1987). Responses in glabrous skin mechanoreceptors during precision grip in humans. Exp Brain Res 66:128–140 | 10.1007/BF00236209 | closed | abstract |
| `flanagan1993a` | Flanagan JR, Tresilian J, Wing AM (1993). Coupling of grip force and load force during arm movements with grasped objects. Neurosci Lett 152:53–56 | 10.1016/0304-3940(93)90481-Y | closed | abstract |
| `flanagan1993b` | Flanagan JR, Wing AM (1993). Modulation of grip force with load force during point-to-point arm movements. Exp Brain Res 95:131–143 | 10.1007/BF00229662 | closed | abstract |
| `flanagan1994` | Flanagan JR, Tresilian JR (1994). Grip-load force coupling: a general control strategy for transporting objects. J Exp Psychol Hum Percept Perform 20:944–957 | 10.1037/0096-1523.20.5.944 | closed | abstract |
| `flanagan1995` | Flanagan JR, Wing AM (1995). The stability of precision grip forces during cyclic arm movements with a hand-held load. Exp Brain Res 105:455–464 | 10.1007/BF00233045 | closed | abstract |
| `flanagan1997` | Flanagan JR, Wing AM (1997). The role of internal models in motion planning and control: evidence from grip force adjustments during movements of hand-held loads. J Neurosci 17:1519–1528 | 10.1523/JNEUROSCI.17-04-01519.1997; PMC6793733 | CC BY-NC-SA (PMC) | abstract (full text not reachable this round) |
| `wing1997` | Wing AM, Flanagan JR, Richardson J (1997). Anticipatory postural adjustments in stance and grip. Exp Brain Res 116:122–130 | 10.1007/PL00005732 | closed | abstract |
| `forssberg1991` | Forssberg H, Eliasson AC, Kinoshita H, Johansson RS, Westling G (1991). Development of human precision grip. I: Basic coordination of force. Exp Brain Res 85:451–457 | 10.1007/BF00229422 | closed | abstract |
| `gordon1991` | Gordon AM, Forssberg H, Johansson RS, Westling G (1991). Visual size cues in the programming of manipulative forces during precision grip. Exp Brain Res 83:477–482 | 10.1007/BF00229824 | closed | abstract |
| `burstedt1999` | Burstedt MK, Flanagan JR, Johansson RS (1999). Control of grasp stability in humans under different frictional conditions during multidigit manipulation. J Neurophysiol 82:2393–2405 | 10.1152/jn.1999.82.5.2393 | closed (free at publisher) | abstract |
| `hiramatsu2015` | Hiramatsu Y, Kimura D, Kadota K, Ito T, Kinoshita H (2015). Control of precision grip force in lifting and holding of low-mass objects. PLoS ONE 10:e0138506 | 10.1371/journal.pone.0138506; PMC4574045 | CC BY 4.0 | full |
| `white2015` | White O (2015). The brain adjusts grip forces differently according to gravity and inertia: a parabolic flight experiment. Front Integr Neurosci 9:7 | 10.3389/fnint.2015.00007; PMC4324077 | CC BY 4.0 | full |
| `toma2020` | Toma S, Caputo V, Santello M (2020). Visual feedback of object motion direction influences the timing of grip force modulation during object manipulation. Front Hum Neurosci 14:198 | 10.3389/fnhum.2020.00198; PMC7272672 | CC BY 4.0 | full |
| `takamuku2019` | Takamuku S, Gomi H (2019). Better grip force control by attending to the controlled object. Sci Rep 9:13114 | 10.1038/s41598-019-49359-8; PMC6739397 | CC BY 4.0 | full |
| `jaric2013` | Jaric S, Uygur M (2013). Assessment of hand function through the coordination of contact forces in manipulation tasks. J Hum Kinet 37:7–15 | 10.2478/hukin-2013-0001; PMC3661894 | CC BY 3.0 | full |
| `zatsiorsky2008` | Zatsiorsky VM, Latash ML (2008). Multi-finger prehension: an overview. J Mot Behav 40:446–476 | 10.3200/JMBR.40.5.446-476; PMC2659677 | NIH author manuscript | full |
| `zatsiorsky2005` | Zatsiorsky VM, Gao F, Latash ML (2005). Motor control goes beyond physics: differential effects of gravity and inertia on finger forces during manipulation of hand-held objects. Exp Brain Res 162:300–308 | 10.1007/s00221-004-2152-2; PMC2845181 | NIH author manuscript | abstract |
| `gao2005` | Gao F, Latash ML, Zatsiorsky VM (2005). Internal forces during object manipulation. Exp Brain Res 165:69–83 | 10.1007/s00221-005-2282-1; PMC2847586 | NIH author manuscript | abstract |
| `willemet2025` | Willemet L, Roël F, Abbink D, Birznieks I, Wiertlewski M (2025). Grip force control under sudden change of friction. J Physiol | 10.1113/JP286486; PMC11737538 | PMC open-access subset (licence not recorded) | full |
| `danion2004` | Danion F (2004). How dependent are grip force and arm actions during holding an object? Exp Brain Res 158:109–119 | 10.1007/s00221-004-1882-5 | closed | abstract |
| `kinoshita1996a` | Kinoshita H, Kawai S, Ikuta K, Teraoka T (1996). Individual finger forces acting on a grasped object during shaking actions. Ergonomics 39:243–256 | 10.1080/00140139608964455 | closed | abstract |
| `kinoshita1996b` | Kinoshita H, Murase T, Bandou T (1996). Grip posture and forces during holding cylindrical objects with circular grips. Ergonomics 39:1163–1176 | 10.1080/00140139608964536 | closed | abstract |
| `cole1991` | Cole KJ (1991). Grasp force control in older adults. J Mot Behav 23:251–258 | 10.1080/00222895.1991.9942036 | closed | abstract |
| `cole1999` | Cole KJ, Rotella DL, Harper JG (1999). Mechanisms for age-related changes of fingertip forces during precision gripping and lifting in adults. J Neurosci 19:3238–3247 | 10.1523/JNEUROSCI.19-08-03238.1999; PMC6782297 | CC BY-NC-SA (PMC) | abstract |
| `augurelle2003` | Augurelle AS, Smith AM, Lejeune T, Thonnard JL (2003). Importance of cutaneous feedback in maintaining a secure grip during manipulation of hand-held objects. J Neurophysiol 89:665–671 | 10.1152/jn.00249.2002 | closed | abstract |
| `defreitas2009` | de Freitas PB, Uygur M, Jaric S (2009). Grip force adaptation in manipulation activities performed under different coating and grasping conditions. Neurosci Lett 457:16–20 | 10.1016/j.neulet.2009.03.108 | closed | abstract |
| `emge2013` | Emge N, Prebeg G, Uygur M, Jaric S (2013). Effects of muscle fatigue on grip and load force coordination and performance of manipulation tasks. Neurosci Lett 550:46–50 | 10.1016/j.neulet.2013.07.008 | closed | abstract |
| `gao2012` | Gao F (2012). Power grip force is modulated in repeated elbow movement. Ergonomics 55:489–499 | 10.1080/00140139.2011.646320 | closed | abstract |
| `li2023` | Li L, Li S (2023). Grip force makes wrist joint position sense worse. Front Hum Neurosci 17:1193937 | 10.3389/fnhum.2023.1193937; PMC10264640 | CC BY | abstract |
| `cadoret1996` | Cadoret G, Smith AM (1996). Friction, not texture, dictates grip forces used during object manipulation. J Neurophysiol 75:1963–1969 | 10.1152/jn.1996.75.5.1963 | closed | abstract (via helper) |
| `smith1997` | Smith AM, Cadoret G, St-Amour D (1997). Scopolamine increases prehensile force during object manipulation by reducing palmar sweating and decreasing skin friction. Exp Brain Res 114:578–583 | 10.1007/PL00005666 | closed | abstract |
| `buchholz1988` | Buchholz B, Frederick LJ, Armstrong TJ (1988). An investigation of human palmar skin friction and the effects of materials, pinch force and moisture. Ergonomics 31:317–325 | 10.1080/00140138808966676; stacks.cdc.gov/view/cdc/185560 | Taylor & Francis copyright (CDC Stacks copy) | full (helper) |
| `seo2005` | Seo NJ, Armstrong TJ, Drinkaus P (2005). Methods to measure static coefficient of friction between hand and other materials. ISB/ASB 2005, abstract 602 | media.isbweb.org/images/conf/2005/abstracts/0602.pdf | conference abstract | full (helper) |
| `seo2008b` | Seo NJ, Armstrong TJ (2008). Investigation of grip force, normal force, contact area, hand size, and handle size for cylindrical handles. Human Factors 50:734–744 | 10.1518/001872008X354192; CDC Stacks 249579 | closed (CDC Stacks copy) | full (helper) |
| `seo2009a` | Seo NJ, Armstrong TJ et al. (2009). Dependence of safety margins in grip force on isometric push force levels in lateral pinch. Ergonomics 52 | 10.1080/00140130802578555; PMC8853688 | author manuscript | full (helper) |
| `seo2009b` | Seo NJ, Armstrong TJ (2009). Friction coefficients in a longitudinal direction between the finger pad and selected materials for different normal forces and curvatures. Ergonomics 52:609–616 | 10.1080/00140130802471595; PMC6756432 | author manuscript | full (helper) |
| `seo2009c` | Seo NJ, Armstrong TJ, Drinkaus P (2009). A comparison of two methods of measuring static coefficient of friction at low normal forces. Ergonomics 52:121–135 | 10.1080/00140130802238622 | closed | abstract (helper) |
| `seo2010` | Seo NJ, Armstrong TJ, Young JG (2010). Effects of handle orientation, gloves, handle friction and elbow posture on maximum horizontal pull and push forces. Ergonomics 53:92–101 | 10.1080/00140130903389035; PMC8855308 | author manuscript | full (helper) |
| `bobjer1993` | Bobjer O, Johansson SE, Piguet S (1993). Friction between hand and handle. Effects of oil and lard on textured and non-textured surfaces; perception of discomfort. Appl Ergon 24:190–202 | 10.1016/0003-6870(93)90007-V | closed | abstract (helper) |
| `tomlinson2009` | Tomlinson SE (2009). Understanding the friction between human fingers and contacting surfaces. PhD thesis, University of Sheffield | etheses.whiterose.ac.uk/150 | repository; licence not checked | full, chapter 4 (helper) |
| `tomlinson2011` | Tomlinson SE, Lewis R, Liu X, Texier C, Carré MJ (2011). Understanding the friction mechanisms between the human finger and flat contacting surfaces in moist conditions. Tribol Lett 41:283–294 | 10.1007/s11249-010-9709-y; eprints.whiterose.ac.uk/42900 | author copy | full (helper) |
| `adams2013` | Adams MJ, Johnson SA, Lefèvre P, et al. (2013). Finger pad friction and its role in grip and touch. J R Soc Interface 10:20120467 | 10.1098/rsif.2012.0467; PMC3565724 | © authors, all rights reserved (not CC BY) | full, first part (helper) |
| `pasumarty2011` | Pasumarty SM, Johnson SA, Watson SA, Adams MJ (2011). Friction of the human finger pad: influence of moisture, occlusion and velocity. Tribol Lett 44:117–137 | 10.1007/s11249-011-9828-0 | closed | secondary via `adams2013` |
| `comaish1971` | Comaish S, Bottoms E (1971). The skin and friction: deviations from Amonton's laws, and the effects of hydration and lubrication. Br J Dermatol 84:37–43 | 10.1111/j.1365-2133.1971.tb14194.x | closed | secondary via `buchholz1988` |
| `andre2009` | André T, Lefèvre P, Thonnard JL (2009). A continuous measure of fingertip friction during precision grip. J Neurosci Methods 179:224–229 | 10.1016/j.jneumeth.2009.01.031 | closed | abstract (helper) |
| `andre2010` | André T, Lévesque V, Hayward V, Lefèvre P, Thonnard JL (2010). Effect of skin hydration on the dynamics of fingertip gripping contact. J Neurophysiol 103:402 (as cited by the helper; check details) | 10.1152/jn.00901.2009 | closed | abstract (helper) |
| `savescu2008` | Savescu AV, Latash ML, Zatsiorsky VM (2008). A technique to determine friction at the fingertips. J Appl Biomech 24:43–50 | 10.1123/jab.24.1.43; PMC2827180 | author manuscript | full, table (helper) |
| `derler2012` | Derler S, Gerhardt LC (2012). Tribology of skin: review and analysis of experimental results for the friction coefficient of human skin. Tribol Lett 45:1–27 | 10.1007/s11249-011-9854-y | closed | abstract (helper) |
| `sivamani2003` | Sivamani RK, Goodman J, Gitis NV, Maibach HI (2003). Coefficient of friction: tribological studies in man — an overview. Skin Res Technol 9:227–234 | 10.1034/j.1600-0846.2003.02366.x | closed | abstract (helper) |
| `jindrich2003` | Jindrich DL, Zhou Y, Becker T, Dennerlein JT (2003). Non-linear viscoelastic models predict fingertip pulp force-displacement characteristics during voluntary tapping. J Biomech 36:497–503 | 10.1016/S0021-9290(02)00438-4; CDC Stacks 214532 | closed (CDC Stacks copy) | full (helper) |
| `perezgonzalez2013` | Pérez-González A, Vergara M, Sancho-Bru JL (2013). Stiffness map of the grasping contact areas of the human hand. J Biomech 46:2644–2650 | 10.1016/j.jbiomech.2013.08.005 | closed (author copy exists) | abstract (helper) |
| `spartacus2021` | Spartacus V et al. (2021). In vivo soft tissue compressive properties of the human hand. PLoS ONE 16:e0261008 | PMC8668133 | CC BY 4.0 | full (helper) |
| `dong2013` | Dong RG, Welcome DE, McDowell TW, Wu JZ (2013). Modeling of the biodynamic responses distributed at the fingers and palm of the hand in three orthogonal directions. J Sound Vib 332:1125–1140 | 10.1016/j.jsv.2012.10.003; PMC4656148 | author manuscript | full, tables (helper) |
| `welcome2004` | Welcome D, Rakheja S, Dong R, Wu JZ, Schopper AW (2004). An investigation on the relationship between grip, push and contact forces applied to a tool handle. Int J Ind Ergon 34:507–518 | 10.1016/j.ergon.2004.06.005; CDC Stacks 196862 | closed (CDC Stacks copy) | full (helper) |
| `aldien2005` | Aldien Y, Welcome D, Rakheja S, Dong R, Boileau PE (2005). Contact pressure distribution at hand–handle interface: role of hand forces and handle size. Int J Ind Ergon 35:267–286 | 10.1016/j.ergon.2004.09.005; CDC Stacks 197083 | closed (CDC Stacks copy) | full (helper) |
| `welcome2001` | Welcome D, Rakheja S, Dong RG, Westfall B, Schopper AW (2001). Relationship between hand-handle contact area, grip and push forces. 36th UK Conference on Human Response to Vibration, 368–375 | CDC Stacks 198775 | public (CDC Stacks) | full (helper) |

The helper's titles for `welcome2004`, `aldien2005`, `welcome2001` and `andre2010` were given by DOI and journal. The lead should check the exact title wording when registering them.

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Westling & Johansson 1984; Johansson & Westling 1984, 1987 (`westling1984`, `johansson1984`, `johansson1987`) | as in Sources | slip ratios per surface and subject, safety margins (absolute and relative) by weight, timing of the loading phase: the primary values of V1, V2, V5 | library (Springer) |
| Flanagan & Wing 1993, 1995, 1997; Flanagan & Tresilian 1994 | as in Sources (1997 is in PMC but was not reachable automatically) | gain and offset by frequency and texture; grip–load lag in point-to-point moves; whole-hand grips | library; or read PMC6793733 in a browser |
| Zatsiorsky, Gao & Latash 2005 (`zatsiorsky2005`) | PMC2845181 (author manuscript) | static and dynamic slopes by load and frequency | read in a browser (PMC blocked automated access) |
| Gao 2012 (`gao2012`) | 10.1080/00140139.2011.646320 | the only power-grip grip-force traces during elbow movement found: V6 | library |
| Kinoshita, Murase & Bandou 1996 (`kinoshita1996b`) | 10.1080/00140139608964536 | total grip on 0.5–2 kg cylinders: a power-grip safety factor at our masses | library |
| de Freitas, Uygur & Jaric 2009 (`defreitas2009`) | 10.1016/j.neulet.2009.03.108 | absolute safety margin and friction for palm and finger grasps (rubber, acetate/silk) | library |
| Cadoret & Smith 1996 (`cadoret1996`) | 10.1152/jn.1996.75.5.1963 | μ per coating and the grip it set | library (publisher returned 403) |
| Goodwin, Jenmalm & Johansson 1998, J Neurosci 18:10724 | 10.1523/JNEUROSCI.18-24-10724.1998; PMC6793331 | grip as the object tilts and its tangential load changes: the basis for N_min in a turning hand | browser read of PMC |
| Ramalho et al. 2007, Wear 263:1044 | 10.1016/j.wear.2006.11.051 | palm friction against load and moisture (two-part linear law) | library |
| Derler & Gerhardt 2012; Tomlinson, Lewis & Carré 2007 (JET review) | 10.1007/s11249-011-9854-y; 10.1243/13506501JET313 | tabulated μ by site and hydration | library |
| Pérez-González et al. 2013 | 10.1016/j.jbiomech.2013.08.005 | stiffness at 39 hand points, 1–6 N | author copy (core.ac.uk), download by hand |
| Serina et al. 1997, 1998; Pawluk & Howe 1999 | as in R18e | quasi-static pulp fits | library |
| Seo et al. 2009c (`seo2009c`) | 10.1080/00140130802238622 | palm against fingertip friction table | library |
| White 2015 figures (open, CC BY) | PMC4324077 | gain α and offset β per mass and frequency, by digitising Figures 3–4 (no access needed, only time) | the lead or a later round |
