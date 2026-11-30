# R46a: the intrinsic muscles' share of a maximal power grip, and whether it changes with the wrist

Written 2026-11-30 by research lane R46a on `worktree-agent-aac2b69c145c3cd97`, from `feature/accurate-arm-baseline` at `e81fab03` (fast-forwarded). Inputs read: `hand-h2r.md`, `r45a-finger-flexor-lengths.md`, `hand-h2p.md` and the roadmap.

**The brief.** Since H2r, the long finger flexors on their own lose 27 % of the grip at 30° of wrist flexion and 45 % at 45°, roughly what people lose. The whole grip loses only 19.4 % (braced; `bhardwaj2011` measured 46.3 %) and 22.9 % (held; `mogk2003` measured 43.6 %). The default hand (H1) has lumped interossei that add a constant 96.9 N, 27 % of the straight-wrist grip, and they do not cross the wrist. This lane asks four questions:
1. How large is the intrinsics' share of a maximal power grip?
2. Does that share change with the wrist?
3. Are H1's lump and the staged hand H2 like for like?
4. Can an ulnar nerve block serve as a test of the share?

**How it was done.**
- One research helper searched and read the literature. Its downloads are in git-ignored `local/research-data/r46a-helper/`. Nothing in that directory was run, and nothing from it is committed.
- The lane re-read the decisive passages itself: `goislard2012` Table 1 and its results, the methods and results of `buchholz2001`, and the Schreuders thesis's summary of `kozin1999` (pp. 29 and 135).
- The model values come from two new ignored diagnosis tests, plus H2r's existing one. All were run in the measure profile at 45 W:
  - `grasp::diagnose_the_held_grip_without_the_interossei`;
  - `hand_h2_grip::diagnose_the_intrinsics_share_of_the_grip`;
  - `finger_flexors::diagnose_the_finger_flexors_lengths_and_wrist_levers`, part (f).
- The arithmetic is in `tools/research/r46a/r46a_intrinsics.py`. Run it with `python3 -I … --check`; all checks pass. Its output is in `out_r46a_intrinsics.txt`.
- No model value, default, test window or chapter was changed.

**Labels.**
- *Measured*: a printed value with its registry id, or a value the model printed.
- *Derived*: our arithmetic, with how it was done.
- *Judged*: no source or rule gives it.

**Words.**
- **Intrinsic muscle**: one that starts and ends in the hand. Here that means the interossei, the lumbricals and the hypothenar muscles.
- **Extrinsic muscle**: a forearm muscle whose tendon reaches the hand (FDS, FDP, the extensors).
- **Hood** (extensor hood): the sheet of tendon over the finger's back. Through it the interossei and lumbricals also extend the PIP and DIP joints.
- **Ulnar block at the wrist**: local anaesthetic on the ulnar nerve at the wrist. It paralyses every interosseus, the third and fourth lumbricals, the hypothenar muscles, adductor pollicis and the deep head of FPB. It spares FDP's ulnar slips, which are supplied above the wrist. It also numbs the ulnar fingers.
- **Moment potential**: a muscle's moment at full activation.
- **Braced** and **held** are as in H2r: the wrist held by a splint, or by the model's own muscles.

## Summary

| Question | Answer | Label |
|---|---|---|
| 1. The intrinsics' share of maximal grip | No measurement isolates it. The bounds:<br>- **Ulnar block at the wrist: grip −38 %** (`kozin1999`, 21 volunteers, both sexes, split not found) and **−26.9 %** (`wachter2018ulnar`, 25, sex not reported). Pooled by subjects: 32.0 %.<br>- Both include the block's loss of sensation. A median block at the wrist paralyses only muscles that work little in a power grip, yet costs 32 % and 13.4 %. So the motor share is smaller than the ulnar loss. Ulnar less median gives 6.0 and 13.5 points.<br>- **EMG:** the interossei work "at extremely low levels" in maximal cylinder grip, about 10–12 % of their own maximum in one trial (`buchholz2001`, 6 M, 3 F; `long1970` second-hand). The lumbricals are inactive.<br>- **Model** (`goislard2012`, 11 men, one posture): the interossei carry 31.4 % of the finger muscles' flexing tension.<br>- **Cadavers:** the intrinsics give 8–28 % of the MCP flexion moment potential (`koh2006b`, `buford2005`, abstracts). | measured (abstracts); derived |
| 2. Does it change with the wrist? | **Not measured at maximal effort.** No study gives the intrinsics' force, EMG or block loss against wrist angle in a power grip.<br>- The intrinsics' lengths and levers do not depend on the wrist (anatomy).<br>- The finger posture on a cylinder is set by the handle. MCP flexion changed little across wrist postures in pinch (`goislard2023forcelength`).<br>- At 10 % effort the intrinsics' EMG rose and fell with the extrinsics' across wrist angles, as one scaled pattern (`johnston2010`, 5 M, 3 F).<br>- Mechanism (derived from H2): the interossei flex the MCP and, through the hood, extend the IPs. A grip loads the middle and distal phalanges, so the interossei's usable force is limited by what FDS and FDP can hold at the IPs. That makes the intrinsics' useful share fall with the long flexors. | measured (absence searched); derived; judged |
| What a constant share implies | With a constant intrinsic share s, the measured losses need the long flexors to lose 46.3/(1 − s) % braced at 30° and 43.6/(1 − s) % held at 45°:<br>- s = 27 % (H1): 64 and 60 %;<br>- s = 32 % (the pooled block): 68 and 64 %;<br>- s = 10 %: 51 and 48 %.<br>H1's long flexors lose 26.7 and 45.4 %, and R45a's force–length band at 30° is 33–37 %. **A constant intrinsic share of a quarter or more is not compatible with the measured losses on the long flexors' measured mechanics.** | derived |
| 3. H1 and H2 like for like? | **No.** In H1 the interossei add 96.9 N braced at every angle: 27.4 % of the neutral grip, and 34.5 % of the held grip. **In H2 they add nothing: every block leaves H2's largest grip unchanged at every wrist angle.** Three differences cause this:<br>- (a) **the lever:** H1 gives all seven interossei 6.6 mm (`lee2015-finger`'s index dorsal interosseus). H2 gives the dorsal ones 2.0 mm and the palmar ones 4.0 mm (`an1983` via `valerocuevas1998`), 2.57 mm by PCSA. The two sources even disagree on which side is larger.<br>- (b) **the hood:** in H2, six of the seven send tension into the hood and extend the PIP by 2.5–5.1 mm.<br>- (c) **the balance:** H1 has one lumped knuckle and adds every closing moment. H2 balances every joint. Its grip is limited by IP flexion (FDS at capacity), and its MCPs have surplus flexion that the extensors cancel (−1.3 N·m). | measured (model); derived |
| H2's pressure pattern | H2's proximal phalanges carry almost nothing (index 3 N, little 0 N; only the middle finger's 73 N). Measured cylinder grips put the proximal phalanx second after the distal (`buchholz2001`), and the index's proximal phalanx as high as its distal (`goislard2012`, 49.4 N). H2's zero intrinsic share probably rests on this. | measured; judged |
| 4. The ulnar block as a test | **A good like-for-like test, once a full text is read.** Both studies are abstracts here (`kozin1999`, `wachter2018ulnar`), so neither can be an acceptance target yet (registry rule). Measured: 26.9–38 % at the wrist. These are upper bounds on the motor share; the lower bound is about 6–13.5 % after the median correction (derived, judged). H1 gives 27.4 % braced at 0° and 28.3 % held at its self-selected −35°. **H2 gives 0 %.** | measured (abstracts); derived |
| 5. Proposal | Section 5:<br>- settle the interossei's MCP lever from the primary source and carry it to both models;<br>- find why H2's proximal phalanges are unloaded;<br>- add the ulnar-block test, reported now and asserted once read in full;<br>- leave H1's lump constant rather than give it a wrist rule (no measurement supports one). | |

## 1. Measured evidence on the intrinsics' share (question 1)

### 1.1 Nerve blocks and nerve injury

| Source (read) | Subjects (sex) | Protocol | Grip lost | Label |
|---|---|---|---|---|
| `kozin1999` (abstract; MeSH; `schreuders2004`'s thesis pp. 29, 55, 135) | 21 healthy volunteers; MeSH both sexes, split not found; age not found | Mepivacaine at the **wrist**, median then ulnar or ulnar then median. The anaesthetic was chosen for complete motor and sensory block. A computerised dynamometer read each digit's force at three handle sizes. Wrist posture, SDs and block confirmation not found | **ulnar −38 %, median −32 %, both −49 %**. The middle, ring and little fingers lost force significantly; the index did not. Key pinch −77, −60, −85 % | measured (abstract) |
| `wachter2018ulnar` (abstract) | 25 healthy volunteers, within-subject; sex not reported | Wrist-level ulnar block, mepivacaine; JAMAR | **ulnar −26.9 %** (P < .0001); tip, tripod and key pinch −57.5, −61.0, −58.3 % | measured (abstract) |
| `wachter2018median` (abstract) | 21 healthy volunteers; sex not reported | Wrist-level median block; JAMAR at position 2, sensor glove | **median −13.4 %** (p < 0.03); the fingers' force shares unchanged | measured (abstract) |
| `schreuders2004` (full, as the thesis's chapter 9) | 34 patients more than 2 years after forearm nerve repair: 28 M, 6 F, 36 (12.7) y; 27 also had tendon or vessel injuries | Lode dynamometer at 4.6 cm, mean of 3, ASHT posture; % of the other hand | ulnar group (n 14) grip 84 (15) %, with little-finger and index abduction at 37 (22) and 26 (13) % of normal; median (n 12) 88 (21) %; both (n 8) 77 (18) %. Intrinsic strength did not correlate with grip | measured; confounded |
| `mahaffey1999` (letter, through the thesis) | | | Questions why `kozin1999` did not account for the sudden, complete loss of sensation | lead |
| `mannerfelt1966` | | Ulnar paralysis, including blocks in normal hands (by its title) | not reachable (403) | data request |

Derived:
- **Pooled ulnar loss:** 32.0 %, by subjects. The sexes cannot be weighted equally because neither study splits them.
- **Ulnar less median:** 6.0 points (`kozin1999`, the same 21 people) and 13.5 points (Wachter's two cohorts).
- **Why subtract the median block.** A median block at the wrist paralyses the thenar muscles and lumbricals 1–2. In a power grip the lumbricals are inactive, and the thumb's force on a two-bar dynamometer is small. So most of its grip loss is non-motor: sensation, and the thumb's part (judged).
- **What the subtraction can and cannot claim.** It is not an exact correction. The ulnar block numbs a different area, and the two losses need not add. Read it as a rough lower bound on the ulnar intrinsics' motor share (judged).
- **The chronic patients** (`schreuders2004`, 84 % of the other hand with the intrinsics at a quarter to a third of normal) fit a motor share in the low tens of per cent. This is confounded by tendon injuries and adaptation (judged).

### 1.2 EMG at maximal grip

| Source (read) | Subjects (sex) | Protocol | Values | Label |
|---|---|---|---|---|
| `buchholz2001` (full long abstract; R46a re-read) | 9: 6 M, 3 F, 25–33 y | Fine-wire EMG of the long finger, normalised to each muscle's maximum. A cylinder dynamometer with a beam under each phalanx; ramps to the maximum | "RI and UI were usually active at extremely low levels that increased with grip force". FDP was the primary muscle. Most force was on the distal phalanx, then the proximal, least on the middle. In one trial at the maximum (the helper's graph read, about): FDP 75–80 %, FDS about 35 %, EDC 25–30 %, the interossei 10–12 % of their maximum | measured (one trial read from a figure) |
| `long1970` (second-hand) | | Fine-wire EMG, power grip | Interossei low; lumbricals inactive (as `buchholz2001` cites it) | lead |

### 1.3 Models and cadavers

| Source (read) | Subjects (sex) | What it gives | Label |
|---|---|---|---|
| `goislard2012` (full: the thesis reprint; R46a re-read Table 1) | 11 men, 25.8 (3.2) y | A 33 mm cylinder held freely, 804 (118) N. One posture: wrist 34.3° extended, MCP 77.6°, PIP 59.7°, DIP 49.8°. Static optimisation. The tension of each muscle over the finger's force is in the Summary table's note (registry). **Derived:** the interossei carry 31.4 % of the finger muscles' flexing tension (index 50, middle 14, ring 21, little 33 % with FDQ). The lumbricals are about 0, and the extensors carry much tension | model (men only; one wrist angle) |
| `koh2006b` (abstract) | 11 fresh cadaver hands, both sexes, aged | Intrinsic share of the MCP flexion moment potential at MCP 0°: middle 8, ring 13, small 28 %. Lost in low ulnar palsy: 7, 13, 28 % | measured (abstract) |
| `buford2005` (abstract) | 11 cadaver hands | Index MCP: 24 % intrinsic (interossei 22, lumbrical 2). The earlier literature it cites ranges from 12.5 to 73 % | measured (abstract) |
| `ketchum1978` (abstract) | not in the abstract | Index intrinsics about 73 % of the MCP flexion moment with the IPs straight (the intrinsic-plus posture, not a grip) | lead |
| `caumes2019` (full), `goislard2023forcelength` (full) | 8 M, 8 F; 9 M, 9 F | Neither models the intrinsics | none |

**Reading.** The block losses are upper bounds on the motor share. The EMG says the interossei work far below capacity in a cylinder grip, and the one model that solves for them gives them 31 % of the flexing tension. A moment potential is not a share of a grip. Taken together, the intrinsics' motor share of maximal cylinder grip is most likely between about 6 and 32 % (judged). The middle of the evidence is nearer 10–20 % than 30 % (judged). The sexes cannot be separated in any of it.

## 2. Does the share change with the wrist? (question 2)

**Searched, not found:** the intrinsics' EMG, force or block loss against wrist angle at maximal power grip. `popp2023wrist` (precision grip at 11 wrist angles) has FDI's EMG in its closed text. `li2002wrist` and Hazelton et al. (1975) give finger forces against wrist angle without the intrinsics (abstracts).

**What bears on it:**
1. **Lengths and levers.** The intrinsics do not cross the wrist. Their lengths and levers depend on the MCP and IP angles only (anatomy; stated in `johnston2010`).
2. **Finger posture.**
   - On a cylinder, the handle sets the finger posture. No study measured the MCP angle against an imposed wrist angle in a cylinder grip.
   - In pinch, `goislard2023forcelength` (9 M, 9 F) found the index MCP "not different between postures". In a four-finger press it was flexed more only with the wrist flexed (7.8 (18.0)° extended against 29.1 (13.9)° flexed).
   - So a posture-driven change is unlikely in a cylinder grip (judged).
3. **Drive.**
   - At 10 % of maximal two-digit force, the first dorsal and first palmar interossei's EMG changed with wrist angle together with the extrinsics' (`johnston2010`: F(2,14) = 4.44, flexion above extension; unit-vector correlations > 0.96). That is the drive needed for a fixed force, not a maximum.
   - At maximum, FDS's EMG falls 18–24 % with the wrist flexed (`mogk2003` Fig. 4, `didomizio2008`; R45a, a lead). No intrinsic EMG was found for the same task.
4. **Mechanics** (derived from H2, section 3).
   - In a grip, most of the contact force falls on the middle and distal phalanges (`buchholz2001`; `goislard2012` 49 N distal against 49 N proximal on the index, more distal on the others).
   - The interossei cannot press those phalanges on their own, because through the hood they extend the IPs.
   - So their usable force is tied to what FDS and FDP can hold at the IPs, and it falls as the long flexors weaken.
   - This is a mechanism, not a measurement. How strong the coupling is in a living hand is unknown.

**The constraint the measurements set** (derived; script section 2). Suppose the intrinsics gave a constant share s of the neutral grip. Then the long flexors would have to lose 46.3/(1 − s) % braced at 30° and 43.6/(1 − s) % held at 45°:

| s | Needed braced, 30° | Needed held, 45° |
|---|---|---|
| 0 (fully coupled, or absent) | 46.3 % | 43.6 % |
| 10 % | 51.4 % | 48.4 % |
| 27.4 % (H1 now) | 63.8 % | 60.1 % |
| 32 % (the pooled ulnar block) | 68.1 % | 64.1 % |

H1's long flexors lose 26.7 % and 45.4 % (braced). R45a's force–length band with the measured levers is 33–37 % at 30° and 52–57 % at 45°.
- At 45°, a constant s of up to about 20 % is compatible with that band.
- At 30°, no constant share is compatible, even s = 0. The 30° shortfall is the long flexors', not the intrinsics'.
- So the lump's 27 % dilutes the loss but does not explain all of the shortfall at 30°. The braced 30° test also needs the open items R45a lists (neural drive, the extensors' passive pull, the anchor's spread).

## 3. H1 and H2, like for like? (question 3)

### 3.1 Printed (measure profile, 45 W; arm at commit `a46fd6f6`)

**H1, braced** (`finger_flexors` (f); N of grip):

| Wrist | FDS | FDS radial | FDP | Interossei | Total | Interossei share |
|---|---|---|---|---|---|---|
| 0° | 92.4 | 33.2 | 131.7 | 96.9 | 354.2 | 27.4 % |
| 30° | 73.1 | 27.0 | 88.9 | 96.9 | 285.4 | 34.0 % |
| 45° | 58.0 | 21.7 | 61.8 | 96.9 | 237.3 | 40.8 % |

**H1, held** (`grasp::diagnose_the_held_grip_without_the_interossei`):

| Wrist | Held grip | Without the interossei | Block loss | Loss from neutral, with / without |
|---|---|---|---|---|
| −35° | 342.4 N | 245.5 N | 28.3 % | −21.8 / −33.2 % |
| 0° | 281.2 | 184.3 | 34.5 % | 0 / 0 |
| 30° | 226.6 | 129.7 | 42.8 % | 19.4 / 29.6 % |
| 45° | 216.9 | 119.9 | 44.7 % | 22.9 / 34.9 % |

In the held grip the wrist extensors are at their ceiling at every angle, so they cap the long flexors. The interossei, which do not load the wrist, are a larger share there.

**H2, largest grip** (`hand_h2_grip::diagnose_the_intrinsics_share_of_the_grip`; full activation, rigid tendon, the measured posture):

| Wrist | Grip | Ulnar / median / both blocked | Intrinsics alone | FDS (of capacity) | FDP (of capacity) | Extensors | MCP flexion moment, FDS / FDP / intrinsics / extensors |
|---|---|---|---|---|---|---|---|
| −35° | 319.4 N | 319.4 / 319.4 / 319.4 | 0 | 432.8 (432.8) | 387.8 (498.8) | 213.3 | 5.18 / 4.30 / 0 / −1.46 N·m |
| 0° | 294.9 | 294.9 ×3 | 0 | 401.4 (401.4) | 357.3 (459.4) | 193.8 | 4.80 / 3.96 / 0 / −1.32 |
| 30° | 250.2 | 250.2 ×3 | 0 | 356.0 (356.0) | 288.4 (377.2) | 162.1 | 4.26 / 3.18 / 0 / −1.10 |
| 45° | 212.7 | 212.7 ×3 | 0 | 322.3 (322.3) | 226.6 (303.0) | 134.5 | 3.85 / 2.49 / 0 / −0.91 |

- With the extensors blocked, H2's grip falls only 2.5 % (294.9 → 287.4 N at 0°): their use is one vertex of a degenerate LP.
- **Contact forces at 0°** (N), index / middle / ring / little:
  - proximal phalanx: 3 / 73 / 20 / 0;
  - middle phalanx: 58 / 39 / 32 / 0;
  - distal phalanx: 52 / 89 / 46 / 13.
- **H2's loss from neutral** is 15.2 % at 30° and 27.9 % at 45°. The intrinsics take no part in it.

**H2's levers in the grip posture, at wrist 0** (mm; MCP / PIP / DIP flexion):

| Muscle | MCP | PIP | DIP |
|---|---|---|---|
| first dorsal interosseous | 2.00 | — | — |
| first palmar interosseous | 4.00 | −5.09 | −1.22 |
| second dorsal interosseous | 2.00 | −2.58 | −0.64 |
| third dorsal interosseous | 2.00 | −2.58 | −0.64 |
| second palmar interosseous | 4.00 | −4.94 | −1.17 |
| fourth dorsal interosseous | 2.00 | −2.47 | −0.59 |
| third palmar interosseous | 4.00 | −4.40 | −1.06 |
| lumbricals 1–4 (net, riding on FDP) | −2.7 to −4.7 | −11.8 to −18.0 | −7.5 to −10.3 |
| ADM | 5.70 | −2.20 | −0.53 |
| FDM | 7.52 | — | — |

The lumbricals' net MCP lever is negative because each one pulls FDP's tendon distally as it pulls the hood, so it relaxes FDP across the MCP. Their measured inactivity in power grip (`long1970`, `buchholz2001`; `goislard2012` about 0 N) agrees. They are 18 N of capacity in all.

### 3.2 Why the two hands differ

| | H1 (default) | H2 (staged) | Like for like? |
|---|---|---|---|
| Size | 9.20 cm², 32.0 mm (H2p: the sum of H2's seven) | the seven, 9.20 cm² | yes (H2p) |
| MCP flexion lever | 6.6 mm for all seven (`lee2015-finger` Table 2: the index's radial, dorsal interosseus, mean over 0–90°) | dorsal 2.0, palmar 4.0 mm (`an1983`'s index at MCP 45° via `valerocuevas1998`); 2.57 mm by PCSA | **no.** The two sources disagree on the same muscle: `lee2015-finger` gives the index's radial (dorsal) 6.6 and ulnar (palmar) 2.0 mm; H2 gives 2.0 and 4.0. H2p carried the size rule to H1 but not the lever |
| Where the force goes | all into MCP flexion | six of seven partly or wholly into the hood: PIP extension 2.5–5.1 mm | no |
| Balance | one lumped knuckle; every closing moment adds | MCP, PIP and DIP of four fingers balanced, contacts on 12 phalanges with friction | no |
| Activation | 0.96, tendon in balance | 1.0, rigid tendon (`common::lp::capacity`) | no (a small difference) |
| Result | +96.9 N braced, constant | 0 N at every angle | |

**Sensitivity of H1 to the lever alone** (derived, script section 3). The lump's force is held and its moment scales with the lever. These are not proposals:

| Lever basis | Interossei | Share at 0° | Braced loss 30° / 45° |
|---|---|---|---|
| 6.6 mm (now) | 96.9 N | 27.4 % | 19.4 / 33.0 % |
| `lee2015-finger`'s index pattern by PCSA (dorsal 6.6, palmar 2.0): 5.30 mm | 77.8 N | 23.2 % | 20.5 / 34.9 % |
| H2's levers by PCSA: 2.57 mm | 37.7 N | 12.8 % | 23.3 / 39.6 % |

**Is H2's zero a fault?** Probably, at least in part (judged). The diagnosis points at H2's contact pattern rather than at the intrinsics:
- H2's MCPs have flexion to spare. The extensors cancel 1.3 N·m of it, and an MCP flexor adds nothing.
- Measured grips load the proximal phalanx heavily (`buchholz2001`: second after the distal; `goislard2012`: the index's proximal phalanx equals its distal). In H2 the index and little fingers' proximal phalanges carry 3 and 0 N.
- A proximal-phalanx load is exactly what an MCP flexor can hold. So H2's measured posture on the fitted handle, or its single squeeze direction, may leave the proximal phalanges out of the grip.
- H2's T-G1 passes at 337 N without any intrinsic contribution. If the proximal contacts are wrong, that pass leans on a fault (fault-pass rule). This is a lead for the build lane, not a finding.

## 4. The ulnar block as a like-for-like test (question 4)

**What a block removes, in each model:**
- In a person, a wrist-level ulnar block removes all seven interossei, lumbricals 3 and 4, ADM, FDM and opponens digiti minimi, plus adductor pollicis and FPB's deep head, which are not in a finger grip. It spares FDP. It also removes sensation from the ulnar one and a half fingers.
- In H1 the same block is "the interossei off".
- In H2 it is the ulnar set: the seven interossei, lumbricals 3–4, ADM and FDM.

**Measured** (n, sex, protocol in section 1.1):
- `kozin1999`: −38 % (n 21, both sexes, split not found);
- `wachter2018ulnar`: −26.9 % (n 25, sex not reported);
- pooled by subjects, 32.0 %;
- both at the wrist, in healthy adults, within-subject.

**Like for like, and not:**
- The block's sensory loss is in the measurement and not in the model. So the measured loss is an upper bound on the motor loss, and a lower bound needs the median correction: 6.0 to 13.5 points (derived, rough).
- The wrist posture is not stated in either abstract. A standard JAMAR protocol uses the self-selected wrist, which is H1's −35° and the grip test's strongest posture (judged).
- Kozin's index finger did not lose force. Since 28 % of H1's total interossei PCSA is the first dorsal interosseous, that matters for a finger-by-finger version (H2 only).

**Today's values** (measured on the model): H1 27.4 % braced at 0° and 28.3 % held at −35°. H2 0 % at every angle.
- H1 sits inside 6–32 %, but on its own lever.
- H2 sits below every bound.

**Status.** Both studies are read only as abstracts here. By the registry's rule a measured acceptance target needs a full text, so the test should be **reported now and asserted once one is read** (data request 1.R46a).

## 5. Proposal for a build lane (no change made here)

1. **Settle the interossei's MCP flexion lever from the primary source, and use it in both hands** (measured, once read).
   - `an1983` (the index's tendon excursions against MCP angle) and `an1979` are closed here. `lee2015-finger` (full, CC BY) derives its 6.6 / 2.0 mm from `an1979`'s attachments as a mean over 0–90°. H2's 2.0 / 4.0 mm are `an1983`'s at MCP 45° through `valerocuevas1998`.
   - The build lane should read `valerocuevas1998`'s table and `lee2015-finger`'s Table 2 side by side, at the grip's MCP angle (46°, `shimawaki2019`; 78° in `goislard2012`).
   - Then lay the same lever in H2's seven and, PCSA-weighted, in H1's lump, as H2p did for the size.
   - The sensitivity (section 3.2) shows what this moves: H1's share would become 12.8–27.4 %. Whatever the source says is adopted; it is not chosen to meet `bhardwaj2011` or `mogk2003`.
2. **Find why H2's proximal phalanges carry almost nothing** (derived diagnosis, then measured).
   - Compare H2's contact forces by phalanx with the measured distributions: `buchholz2001`'s order; `goislard2012`'s per-phalanx forces (men, 33 mm, wrist −34°); `amis1987` (abstract, registered). The grip test already prints T-G3 (which phalanx carries most); add the proximal phalanges' share.
   - Check whether the fitted handle or the single squeeze direction excludes them.
   - Only then re-run the block diagnosis. If H2 then shows an intrinsic share, it will fall with the wrist through the IP coupling (section 2, item 4), with no rule added.
3. **Add a like-for-like ulnar-block test on both hands** (measured, abstracts for now).
   - Self-selected wrist. Ulnar set off. Grip loss printed against `kozin1999` 38 % and `wachter2018ulnar` 26.9 % (upper bounds) and the 6.0–13.5-point median-corrected floor (derived).
   - Report only, until a full text is read. Then assert loss ≤ the measured ulnar loss and ≥ the median-corrected floor (window judged).
   - This replaces the abstract-only T-G4 (`kozin1999` 49 %, both nerves): a combined block also takes the thenar muscles, which the finger grip has no use for.
4. **Do not give H1's lump a wrist-dependent rule** (judged).
   - No measurement gives the intrinsics' share against wrist angle. A factor that scaled the lump with the long flexors would be a rule fitted to the targets.
   - H1 is a single knuckle and cannot show the hood's coupling. The coupling belongs in H2, where it is mechanical.
   - If item 1 lowers H1's lever, the lump's dilution falls with it.
5. **Keep the 30° braced shortfall visible** (derived). Even with no intrinsic share the long flexors lose 26.7 % against the needed 46.3 %. The remaining items are R45a's: neural drive (FDS EMG −18 to −24 %, a lead), the extensors' passive pull, and the anchor's ±1 SD.

## 6. For the owner and the lead

1. **The two hands contradict each other on the interossei's lever** (6.6 against 2.0–4.0 mm, the radial and ulnar sides swapped). Should a build round settle it from `an1983`/`valerocuevas1998`/`lee2015-finger` before anything else in the grip moves? (Recommended: yes, it is item 1.)
2. **H2's intrinsics contribute nothing to its grip.** H2's T-G1 passes without them. Should that pass be treated as provisional until the proximal-phalanx loading is checked against `buchholz2001` and `goislard2012`?
3. **Library requests** for `kozin1999` and `wachter2018ulnar` in full would turn the block test into an acceptance target. Worth sending?

## 7. Checks

- `python3 -I tools/research/r46a/r46a_intrinsics.py --check`: ok.
- The two new diagnosis tests are `#[ignore]`d and print only; no assertion against measurement was added or changed. `cargo clippy --profile measure -p biomech_arm --test hand_h2_grip --test grasp -- -D warnings`: clean. rustfmt: clean.
- `grip_with_the_wrist_held` now calls `grip_with_the_wrist_held_blocking(arm, wrist, &[])`. Behaviour is unchanged: the held grip prints the same 281.2 / 216.9 N as H2r.
- `python3 tools/book/sources.py check`: ok (section 8).
- Low-resource lane: no tissue run and no workspace run. The only cargo runs were the three test binaries and clippy in the measure profile; `target/` holds that profile only. No model, chapter or laboratory changed, so `arm_builder --check`, the book build and labcheck are unaffected. They were not run.

## 8. Sources

**New** (`reference/sources/r46a.toml`; every DOI checked against Crossref): `wachter2018ulnar`, `wachter2018median`, `schreuders2004`, `mahaffey1999`, `ketchum1978`, `buchholz2001` (no DOI), `long1970`, `johnston2010`, `mannerfelt1966`.

**Updated** (`reference/sources/hand.toml`):
- `goislard2012`: abstract → full. The thesis reprint was read; Table 1 is recorded.
- `kozin1999`: protocol detail, still abstract.
- `koh2006b`: values, still abstract.
- `buford2005`: not read → abstract.

**Used, already registered:** `bhardwaj2011`, `mogk2003`, `didomizio2008`, `caumes2019`, `goislard2023forcelength`, `popp2023wrist`, `li2002wrist`, `lee2015-finger`, `an1983`, `an1979`, `valerocuevas1998`, `shimawaki2019`, `amis1987`, `jacobson1992`, `nishikawa2024`.

**Found, not registered (leads):**
- Hall EA, Long C (1968), Electromyography (PMID 5730262);
- Werremeyer & Cole (1997), J Neurophysiol, cited by `johnston2010` for FDI against the wrist (not verified);
- Chao EY, Opgrande JD, Axmear FE (1976), J Biomech 9:387, doi 10.1016/0021-9290(76)90116-0;
- Hazelton FT et al. (1975), J Biomech 8:301, doi 10.1016/0021-9290(75)90082-2;
- Sancho-Bru JL et al. (2003), J Biomech Eng 125:78, doi 10.1115/1.1532791.
