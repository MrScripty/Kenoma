# R55a: forearm rotation during voluntary elbow flexion, measured

Research lane R55a, 2026-12-02. Branch `worktree-agent-acb276816755f8da4`, from `feature/accurate-arm-baseline` at
`5a612ca8` (tissue round 23 merged). Low-resource lane: no cargo build, test or tissue run, and no code, constant,
test or chapter changed. Searches were run through `tools/research/r55a/epmc.py` (Europe PMC) and a web search.
Downloads sit in git-ignored `local/research-data/r55a/` and were read with `python3 -I`.

**The question** (tissue round 23, section 5). In the default curl the forearm's rotation is now free. Nothing holds
it but the muscles. The task controller holds it weakly, about 2.5 N·m/rad. The forearm turns +3.16° in the lead-in,
swings about ±2° through the move and ends +0.14°. The lead will not change the controller without a measurement.
What do living people do?

**Labels.**
- *Measured*: a value the source prints, with its registry id.
- *Derived*: our arithmetic, or the source's own derivation, said which.
- *Second-hand*: read through a later paper that quotes it.
- *Lead*: an abstract-only source. It may not be an acceptance target.
- **(judgement)**: a choice no measurement decides.
- *Model-own*: tissue round 23's printed values.

**Words.**
- **PS:** pronation–supination, the forearm's rotation (`forearm_pronation`, pronation positive).
- **PT, PQ:** pronator teres and pronator quadratus.
- **Stiffness** (N·m/rad): the moment needed per radian of turn.
- **Relaxed (passive) stiffness:** the stiffness with the muscles at rest. **Active stiffness** is the stiffness while
  the muscles are contracting; co-contraction (antagonists pulling against each other) raises it.
- **%MVC:** EMG as a share of the EMG in a maximal voluntary contraction.

The derived table is `reports/r55a-forearm-rotation-during-flexion.csv` (rows F1–F8, K1–K3, E1–E9, and M1–M2 for the
model).

## Summary

1. **No study measures the forearm's rotation through a curl.** I searched Europe PMC and the web for the PS angle
   during voluntary elbow flexion, with or without a hand-held load, and found none. The curl's excursion (+3.16°)
   and oscillation (±2°) have nothing to be tested against (K1).
   - The nearest kinematic sources are task-driven:
     - `lan2004` (abstract): the forearm turns with the elbow to keep a cup level.
     - `gates2016adl` (abstract): ADLs use −53/0/13° of forearm rotation.
   - Neither says how still people hold the forearm when no rotation is wanted.
2. **No study measures the forearm's active rotational stiffness** (F7). The only in vivo values are relaxed.
   - **`formica2012`** (full; 7 M / 3 F): 0.210 N·m/rad toward pronation and 0.166 toward supination. Weighted with
     the sexes equal, the mean is **0.188 N·m/rad** (men 0.251, women 0.125; *derived*). It was measured about
     neutral, ±45°, with the elbow at about 60°.
   - **`drake2014ps`** (abstract; second-hand through `davidson2017tremor` Table 1): **0.756 N·m/rad**. Sex is not
     known, and why it is four times Formica's was not traced.
   - Second-hand wrist evidence (`davidson2017tremor`) says co-contraction raises joint stiffness 1–10 fold for 0–2.1
     N·m of torque. Applied to the forearm, that gives an *analogue* band of 0.19–1.9 or 0.76–7.6 N·m/rad (F8,
     **judgement**).
3. **EMG: people hold a free forearm with co-active rotators. Biceps in flexion turns the forearm unless something
   balances it.**
   - `kondi2026` (full; 3 M / 1 F) held a neutral forearm against 0.98 N·m and found all four rotators active.
     Resisting pronation: supinator 0.46 and PQ 0.32 of the trial maximum. Resisting supination: PQ 0.31 and
     supinator 0.25.
   - `lunasin2026` (abstract): 7–9 of 12 subjects co-activate PT and PQ even without resistance.
   - PT is active in elbow flexion with no pronation demand (`thepautmathieu1985`, `stewart1981`, abstracts).
   - Biceps stimulated alone flexes and supinates at once (`naito1994`, abstract).
   - This is the mechanism the controller already models: the muscles balance the rotation. No source gives the
     amount in a curl.
4. **Recommendation: do not change the controller's forearm hold on this evidence** (section 4).
   - Its 2.5 N·m/rad is 13 times the relaxed floor (F3) and 3.3 times F4.
   - It lies inside the analogue band for co-contraction (F8), so nothing measured says it is too weak or too stiff.
   - The excursion stays reported, not tested.
   - If a measurement arrives, the hold should be set in moment terms (N·m/rad) from it, as tissue round 23
     proposed.
   - One finding for the model, not the controller: the rotation's damping of 0.2 N·m·s/rad (judged in tissue
     round 23) is about 10 times the 0.021 N·m·s/rad that `davidson2017tremor` derives for the relaxed forearm (F5).
     Neither value is measured.
5. **What is missing** is listed in `data-requests.md` 1.R55a (listed, never sent).

## 1. The model's curl, the terms of like for like

The curl (`tissue_elbow::ElbowSettings::default`, `CurlPlan::atlas_lift`):
- **Load:** 2 kg held in the lumped grasp's handle.
- **Motion:** elbow from 20° to 110° in 1 s (minimum jerk), after a 0.2 s lead-in and before a 0.5 s hold.
- **Posture:** the shoulder is held at the reference pose. The forearm's reference is the atlas's supination:
  `ATLAS_ROTATION` −77.4°, 7–8° short of the model's −85° range end.
- **The forearm is free:** `Forearm::Free`. The muscles and the controller's feedback hold it.
- The controller's critically damped feedback (errors decaying at 20 s⁻¹) is an acceleration. It asks −0.126 N·m when
  the forearm is turned 0.05 rad and turning at 0.1 rad/s, about 2.5 N·m/rad (*model-own*, T23 1.1).
- The bodies pronate up to 0.44 N·m less than their lines. The controller's model-error estimate makes that up with
  brachioradialis and PT (T23 5).

A like-for-like measurement would have:
- the upper arm at the side;
- a weight of 1–2 kg in the hand;
- the forearm supinated (near the range end) and free to turn;
- a 1 s flexion;
- the PS angle recorded by motion capture, with women and men reported apart.

No source found has more than two of these.

## 2. What was searched

- **Europe PMC**, sorted by citations and by relevance, on:
  - forearm rotation, pronation or supination with elbow flexion, curl, kinematics, motion capture, IMU, coupling and
    synergy;
  - forearm stiffness or impedance with pronation or supination, robot, perturbation, active, co-contraction;
  - pronator teres, pronator quadratus or supinator with EMG and elbow flexion;
  - author searches (Charles SK, Formica D, Naito A, Basmajian JV, Thépaut-Mathieu C, Lacquaniti F);
  - the papers citing `formica2012`, `drake2014ps` and `peaden2014`.
- **Two web searches.** One found the lead `lan2004`.
- **Excluded:**
  - cadaver simulators (Wilps et al. 2025);
  - isometric MVC posture studies of biceps and brachioradialis only (Chen et al. 2025, 2026);
  - stroke synergy work without a healthy PS measurement;
  - tremor and ADL range papers (these were kept only as leads).

## 3. Sources and values

Every source also has a row in the CSV with n, sex, age, method, posture, load, speed, forearm state and
instruction. Women and men are given apart only where the source gives them.

### 3.1 Rotation angle during flexion (kinematics)

| Source | n (sex), age | Method; task | Forearm | Values | Like for like |
|---|---|---|---|---|---|
| none found | | PS angle through voluntary flexion with or without load | | | K1: the curl's excursion is untested |
| `lan2004` (abstract) | not in abstract | Kinematics; reach, grasp a cup, bring it back | Free; the task asks for the cup level | Rotation coordinated with the elbow (qualitative) | Task-driven turn, not drift |
| `gates2016adl` (abstract) | 15, right-handed; sex not in abstract | Motion capture; 8 ADLs | Free | Forearm rotation −53/0/13° over all tasks | Range people use, not how still they hold |
| `kleiber2015` (full; registered by R35a) | 16 (12 M, 4 F), 24.8 ± 9.2 y | Vicon and surface EMG; unloaded flexion at 20°/s, standing, shoulder neutral | Set at each subject's maximum pronation or supination, or neutral | Forearm angle not reported | Posture nearest the curl's; no load; no PS trace |

### 3.2 Rotational stiffness and impedance in vivo

| Source | n (sex), age | Method; posture | State | Values (N·m/rad unless stated) | Like for like |
|---|---|---|---|---|---|
| `formica2012` (full) | 10 (7 M, 3 F), 30 (24–42) y | Wrist–forearm robot ramps at 0.1–0.2 rad/s, ±45° (to ±0.8 rad); seated, shoulder abducted ~40° and flexed ~35°, elbow ~60°, hand bound to the handle | Relaxed ("relax and not interfere"); wrist-muscle EMG 1.0 ± 0.33 % MVC in a 5 M follow-up | Toward pronation: M 0.285 ± 0.120, F 0.135 ± 0.107. Toward supination: M 0.217 ± 0.093, F 0.114 ± 0.083. **Sexes equal: 0.210, 0.166, both 0.188** (*derived*). The printed overall values, 0.240 and 0.186, weight by n. The two directions do not differ significantly; PS R² 0.61 | Relaxed and about neutral. The curl's −77° is past the measured ±45°, where stiffness may rise (not measured) |
| `drake2014ps` (abstract; value second-hand) | 10, sex not in abstract | Wrist–forearm robot, coupled 3-DOF | Relaxed | Forearm diagonal 0.756 (`davidson2017tremor` Table 1, symmetric part) | Relaxed; 4.0 × F3, reason not traced |
| `davidson2017tremor` (full; a model) | n/a | Impedance assembled from the literature | Relaxed, plus simulated co-contraction | PS inertia 0.002 kg·m²; damping 0.021 N·m·s/rad (0.028 s × stiffness; *derived by the source*); co-contraction stiffness ×1–10 (wrist FE, 0–2.1 N·m, sources not read here) | Analogue only (F5, F6, F8) |
| `peaden2014`, `park2017forearm` (abstracts) | not given; 8 | Subject-specific PS impedance; 3-DOF in vivo impedance (dIMBIC) | Not in abstract | Not in abstract | Leads (data request) |

No source measures the forearm's stiffness while the muscles are active, in any posture (F7).

### 3.3 Rotator EMG during flexion or a held forearm

| Source | n (sex), age | Method; task | Load; speed | Forearm; instruction | Values | Like for like |
|---|---|---|---|---|---|---|
| `kondi2026` (full) | 4 (3 M, 1 F), 29–39 y | Surface EMG (biceps, triceps, PT, PQ), fine wire (supinator); RMS / trial maximum; isometric | 1 kg at 10–35 cm from the axis (0.98–3.43 N·m), 3 s | Neutral, held by the subject; "maintain a neutral forearm position" | At 0.98 N·m resisting pronation: supinator 0.455, biceps 0.129, PQ 0.315, PT 0.198, triceps 0.215. Resisting supination: PQ 0.313, PT 0.090, biceps 0.284, supinator 0.246, triceps 0.300. At 3.43 N·m, biceps and PT rise most (E1–E3). No per-sex values | The forearm is held only by its muscles, as in the curl; no flexion, no %MVC |
| `lunasin2026` (abstract) | 12; sex and age not in abstract | Intramuscular PT and PQ | None, high, MVIC; dynamic | Elbow extended, 90°, maximal flexion | Co-activation ≥ 10 % MVIC in 7/12 (extended, 90°) and 9/12 (maximal flexion) without resistance | Rotation task |
| `thepautmathieu1985` (abstract) | not in abstract | Surface EMG; horizontal-plane flexion | Several velocities | Semi-pronated | PT active in flexion; onset biceps → PT → brachioradialis; integrated EMG linear in work | Dynamic flexion, no rotation demand |
| `stewart1981` (abstract) | not in abstract | EMG; dynamic flexion | Several resistances and speeds | Pronated, neutral, supinated | Every flexor but PT more active supinated; all rise with resistance and speed | Closest design to the curl; values need the full text |
| `vanhoecke1978a`, `vanhoecke1978b` (abstracts) | not in abstract | EMG of biceps and PT; isometric and dynamic, combined flexion and rotation | Varied | Varied | PT always active in pronation, load- and posture-dependent; the pronators do not selectively inhibit biceps' supinating action | Combined tasks; values need the full text |
| `naito1994` (abstract) | 7 (stimulation), 8 (EMG) | Stimulation of each biceps head; EMG in loaded PS | Load in the EMG part | Free (stimulation) | Short head 7/7 and long head 6/7: flexion and supination together | Mechanism |
| `naito1991`, `naito1995` (abstracts); `naito1998` (registered, full) | 6; 1; 9 (6 M, 3 F) | EMG of the elbow flexors | Flexion–extension; PS with elbow held | | Biceps less active pronated; reciprocal biceps against brachialis and brachioradialis | Flexors only |
| `hebert1991` (abstract) | 6 | Surface EMG; isometric ramp flexion ± 20 % MVC pronation or supination | Isometric | | Only biceps modulated | Flexors and extensors only |
| `coratella2023` (full) | 10 M bodybuilders, 29.8 ± 3.0 y | Surface EMG; standing cable curl, 8-RM, 6 reps | 8-RM | Set by the bar or rope | Biceps: supinated > neutral (+12 %) > pronated (+19 % supinated over pronated) | The handle holds the rotation; men only |
| `jamison1993`, `buchanan1989`, `gielen1986` (registered, abstracts) | 20; 14; – | Isometric flexion with PS torque | | | Supination effort raises biceps and lowers brachialis and brachioradialis | Isometric |
| `basmajian1961pronators`, `travill1961supinators` | – | Registry records only | | | Nothing taken | Full texts wanted |

**Instructions to subjects**, where printed:
- "maintain a neutral forearm position" (`kondi2026`);
- "relax and not interfere with the motion of the robot" (`formica2012`);
- forearm position set by the protocol or the handle (`kleiber2015`, `coratella2023`).

No source instructs subjects to keep the forearm still during a free curl and then measures it.

## 4. Should the controller's forearm hold change?

**No, on this evidence (judgement, from the measurements).** Reasons:

1. **There is no target.** No source measures the PS excursion in a curl (K1) or the forearm's active stiffness
   (F7). Retuning the gain now would fit it to the model's own preference, not to data.
2. **The present hold is not out of band.**
   - 2.5 N·m/rad is 13.3 times the relaxed stiffness, 0.188 N·m/rad with the sexes equal (F3), and 3.3 times
     `drake2014ps`'s 0.756 (F4).
   - The only evidence on stiffness under contraction is a second-hand wrist analogue (×1–10; F8). It puts 0.76–7.6
     N·m/rad around the coupled value, and 2.5 is inside that band.
   - The relaxed values also show the muscles must hold the rotation. At 0.188 N·m/rad the 0.44 N·m imbalance of
     tissue round 23 would turn a relaxed forearm 134°, beyond its range (*derived*, illustrative). That is what the
     controller does.
3. **The mechanism agrees.**
   - A free forearm is held by co-active rotators (E1–E4).
   - PT works in flexion without a rotation demand (E5, E6).
   - Biceps turns the forearm as it flexes (E7).
   - The controller balances the rotation with the muscles; it does not lock it. That matches.
4. **What would change it.**
   - A measured PS excursion through a hand-held curl.
   - Or a measured active PS stiffness at the rotators' co-activation in such a curl.
   - Then the hold should be written as a moment feedback in N·m/rad (and N·m·s/rad) set from that measurement, not
     as an acceleration feedback whose stiffness scales with the rotation's small inertia (T23 section 8, item 2).
   - That is a change of the task controller and waits for the data.

**Two model-side checks the measurements do support** (proposed, not made):
- **A relaxed forearm, like for like with `formica2012`.** Set the model at an elbow angle of about 60°, the forearm
  neutral and the muscles at the activation floor. Turn the forearm ±0.8 rad at 0.1–0.2 rad/s and read the slope.
  - Target: 0.135–0.285 N·m/rad toward pronation and 0.114–0.217 toward supination (the sex means). The sexes-equal
    means are 0.210 and 0.166.
  - This tests the passive tissue the muscles' hold adds to. It is not a controller test.
  - Formica's EMG check covered the wrist muscles only; the rotators' rest was not confirmed. That stays a caveat.
- **The rotation's damping.** It is the elbow's 0.2 N·m·s/rad (T23 1.1, judged). `davidson2017tremor` derives 0.021
  N·m·s/rad for the relaxed forearm from damping ratios measured elsewhere.
  - Neither is measured, so neither should be adopted.
  - A measured value is already requested (1.T23); 1.R55a adds `peaden2014`'s and `park2017forearm`'s full texts,
    which may hold one.

## 5. What is missing

Listed in `data-requests.md` 1.R55a (never sent). The main gaps:
- a hand-held curl with the PS angle recorded, by sex;
- the forearm's active stiffness while the rotators co-contract, by sex;
- PT, PQ and supinator EMG (fine wire) through a loaded curl with the forearm free;
- the full texts of `stewart1981`, `thepautmathieu1985`, `drake2014ps`, `peaden2014`, `park2017forearm` and the two
  1961 Basmajian–Travill papers.

## 6. Records and checks

- `reference/sources/r55a.toml`: 19 new sources. Seven registered sources are reused: `formica2012`, `kleiber2015`,
  `naito1998`, `jamison1993`, `buchanan1989`, `gielen1986`, `haugstvedt2001`.
- `reports/r55a-forearm-rotation-during-flexion.csv`: the derived table.
- `tools/research/r55a/`: `epmc.py` (search, abstracts, references, citations, PMC XML), `xmltext.py` (from R53a) and
  `htmltext.py` (the PMC page of `formica2012`).
- `data-requests.md` 1.R55a; an execution-ledger entry; the roadmap's tissue round 23 "Next".
- `python3 tools/book/sources.py check`: **2,677 sources ok.**
- No cargo, book build or labcheck: nothing they read changed.
