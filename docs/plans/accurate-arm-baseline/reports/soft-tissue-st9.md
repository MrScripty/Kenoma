# Soft-tissue round ST9: the arm's membranous layer at its first balance; a twisted sleeve; a guard the faceting cannot meet

Soft-tissue lane, round ST9, 2026-12-02. Base `feature/accurate-arm-baseline` at `a8c23a6c` (ST8 merged).
Brief: task 1, make the guarded, searched layer slide (`membranous:searched`) reach the arm's first balance, fixing the
cause honestly (the layers slide without crossing); task 2, then run ST8's forearm-rotation measurement and the staged
skin and fat curl, and report crossing, drift, contacts, work balance and every measured check the skin and fat touch;
task 3, recommend whether the skin and fat can become a default.

**Labels.**
- *Measured*: a number a source gives, or one this round's runs printed (logs in `tools/research/st9/out/`).
- *Derived*: computed from measured values (here mostly from the model's own dumps, `tools/research/st9/membranous.py`).
- *Judged*: a reading no measurement decides.

**Crossings** are given as two numbers, *superficial through deep / deep through superficial*: how far the superficial
fat's bottom nodes lie under the deep fat's top face, and how far the deep fat's top nodes stand over the superficial
fat's bottom face. **Faceting**: how far a node stands out of the mean of its neighbours on its own face, along its
normal (convex positive); a crossing "beyond the faceting" is the crossing less the node's own faceting toward the other
face. **Slip**: how far a tied node has moved along the layer from where it was paired.

Timings are at 45 W on a machine shared with another repository's builds (cargo `-j 2`, `nice -n 10`,
`RAYON_NUM_THREADS=4`, one run at a time). Costs are given by counts; wall times only show what was feasible.

**Solver files.** No Newton, direct-solve or line-search code was touched (lane SOLVE1's). The changes are in the
interface's set-up (`coupled/layers.rs`: one new method, and the stored energy of added and removed layer slides taken
into the augmentation energy), the sleeve's build (`biomech_arm::tissue_soft`) and `TissueArm::start` (one call).

## Summary

| Question | Answer |
|---|---|
| Why the guarded slide found no first balance | **Two causes, one a build fault.** (1) **The sleeve was twisted at the elbow as built** (since ST3): each forearm ring took "anterior" as the biceps's offset from the shoulder squared to the *forearm's* axis; that offset lies mostly along the humerus, so the forearm's rings started **125° round** from the upper arm's. The band joining them was a 125° twist: node-to-node 48–66 mm where the rings are 8 mm apart, **24 of its triangles inside out and 64 wedges of fat left out**, and every angle below the elbow (the fat's side, the olecranon's patch) read 125° off. (2) **The guard asks two faceted faces to agree to 50 μm, and on the arm's 8 mm faces they cannot.** When one face's nodes are tied on the other's triangles, the other face's nodes stand out of the tied face's chords by up to their own faceting (how far a node stands out of its neighbours: 0.45 mm on a smooth ring of 32 nodes at the arm's radius, up to 8 mm at the hull's ridges). A slide of more than about 0.5 mm round the limb already breaches 50 μm; the guard can only hold by bending both faces, and the Newton search makes almost no progress. Without the guard the crossings are the faceting: **491 of 505 crossing nodes lie within their own faceting** after the first balance |
| What was changed | The sleeve's rings measure their angles from one anterior (`ring_frame`), and the elbow's ring lies square to the bisector of the two axes (judged): 0 triangles inside out, 0 wedges left out, skin 616.8 cm² (was 698.5 with the twisted band). A new pairing, `membranous:settled` (staged): the layer is **bonded through the first balance** (which only removes the build's overlaps, up to 5 mm into bone) and then **paired where that balance left it**; the tie holds the **deep fat's nodes on the superficial fat's faces** (the stiffer side as master); no guard, which on these faces could only lock. The monitor now reads the layers both ways whatever side is tied, and also beyond each node's own faceting |
| Does it balance | **Yes**: the first balance in 317 + 35 iterations (bonded), then 203 at the same pose after the release. The guarded variant (`membranous:settled-guarded`) still does not (550 iterations at 12° after the release, stopped) |
| Do the layers cross | **Not beyond the faceting, to 0.1 mm**: at 12° after the release the superficial fat's bottom lies under the deep fat's chords by up to 0.888 mm, all at concave superficial nodes and within each node's own faceting (largest excess 0.101 mm); the deep fat's nodes stay on the superficial fat (0.014 mm). ST4's held planes on the fixed sleeve: 1.48 / 1.83 mm at the first balance, 0.21 / 2.24 mm at 0°, up to 1.71 mm beyond the faceting. **Raw node-to-face crossings below the faceting remain at this mesh** |
| Rotation | ST8's measurement, now runnable, 48° of forearm rotation and back in 21 solves, no halvings: `membranous:settled` **deep through superficial 0.012 mm, superficial through deep 1.370 mm (0.221 beyond the faceting)**, no drift, contacts 0.11 / 0.36 mm; ST4's held planes 0.393 / **2.301 mm** (0.512 beyond), drift 0.558 mm |
| Curl | **Not finished**: first balance and the turn to 20° (1,876 s against 685), then 16 of about 340 steps at 3.4 × the default's iterations (about 21 h projected on the shared CPU); stopped. The claim, contacts over the motion and work balance were not reached. No measured check of the skin was run on the corrected sleeve. (Stopping it, another lane's curl process was stopped by mistake: section 5) |
| Default? | **No.** Keep `membranous:settled` as the sleeve's pairing (staged), drop the guard for the sleeve, and run the skin's curl and sweeps where they can finish (the CUDA lane). Owner question: read ST7's 0.1 mm beyond the faceting, or refine the membranous surface |

## 1. The sleeve was twisted at the elbow (a build fault since ST3)

### 1.1 Found from the model's own dump

`tissue_soft.rs` now writes the sleeve's four faces to CSV when asked (`ST9_DUMP`), and
`tools/research/st9/membranous.py` reads them: each face's nodes against the other face's triangles, how far each node
stands out of its ring neighbours, and which triangles of the deep fat's top face the limb's inside (logs
`out/diagnosis.txt`, `out/membranous_*.txt`).

As ST8 built it, **24 of the deep fat's top triangles faced the limb's inside before any solve**, all in the band between
the elbow's ring (ring 24, at the epicondylar level, square to the humerus) and the first forearm ring (ring 25, 8 mm
along the ulna). Node `k` of ring 24 and node `k` of ring 25 lay **47.6 to 65.7 mm apart** (median 56.4) where every other
pair of rings lies 8 to 10 mm apart. Read against the upper arm's own anterior, node 0 of ring 25 sits **126.5° round**,
of ring 26 123.9° and of ring 30 120.9° (derived).

**The cause.** Each ring measured its angles from "anterior": the offset of the biceps's centroid from the humerus's
joint centre, taken square to the ring's own axis. That offset lies mostly *along* the humerus (the biceps's centroid is
half-way down the arm). Square to the humerus, what is left is the biceps's true forward offset. Square to the forearm's
axis, 13° off the humerus, the along-the-arm part dominates and points the way the forearm leans, not forward. So every
forearm ring started about 125° round from the upper arm's.

**What it did** (all staged parts; the arm's default never builds the sleeve):
- the band at the elbow was a 125° twist: 64 of its wedges of fat were turned inside out as built and left out (the
  build's own count, "wedges left out"), and its skin triangles were 50–66 mm long (the skin's area 698.5 cm²);
- every angle below the elbow was 125° off: the fat's measured thickness by side (MULTIS's anterior and posterior
  forearm), the elbow profile's sites, the olecranon's unstretched patch (judged rule from R39a) and any reading by angle
  (T-S11's lateral region) on the forearm's rings;
- the open-face sign of the closest-point searches is unreliable at such folds.

### 1.2 The fix

`ring_frame` (`tissue_soft.rs`): anterior is the biceps's offset taken square to the humerus first, then square to each
ring's own axis, so the forearm's rings start where the upper arm's do, turned only by the elbow's 13°. A unit test
(`the_forearms_rings_start_from_the_upper_arms_anterior`) checks both frames are within the axes' angle of each other,
and that the old construction was more than 60° off.

With the frame fixed, the first forearm ring came within 1.45 mm of the elbow's ring in front (anteromedially, where the
two ring planes, square to axes 13° apart, close). **The elbow's ring now lies square to the bisector of the two axes**
(judged: the natural plane of a hinge's ring; each neighbour closes by half the angle), and the nearest pair is 4.82 mm
apart. As built now: **0 triangles face inward, 0 wedges are left out** (4,224 of 4,224), skin 616.8 cm², fat
272.25 cm³ (0.17–8.65 mm).

## 2. Why the guard cannot balance on the arm's faces

### 2.1 The guarded slide on the fixed sleeve

| Pairing (the sleeve fixed) | First balance | Layers after it |
|---|---|---|
| `membranous:searched` (ST8: searched tie, the superficial fat's nodes on the deep fat's faces, guard the other way) | **none**: stopped after 1 h 05 min in the first search (no balance; ST8's ended at 81 iterations, 10 N) | — |
| `membranous:unguarded` (ST8's sensitivity: no guard, folds) | 103 iterations, 873 s | deep through superficial **2.20 mm**, superficial through deep 0.004 mm; largest slip 7.47 mm |
| `membranous:held` (ST4's held planes, the default pairing) | 281 + 60 iterations, 522 s | drift 1.48 mm; 1.48 / 1.83 mm; slip 6.62 mm |

(ST8's numbers on the twisted sleeve: held planes drift 1.93 mm, crossing 1.82 / 2.86 mm; unguarded 0.004 / 2.87 mm. This
round's rerun of ST8's held planes on the twisted sleeve: 1.79 mm, 1.65 / 2.87 mm.) **Fixing the build lowered the
crossing (2.87 → 2.20 mm unguarded) but did not remove it, and the guard still did not balance.**

### 2.2 The crossing is the faceting

The unguarded tie holds each superficial node on the deep fat's faceted top. The superficial fat's own faces are then
chords between points on those facets, and wherever the deep face is convex its nodes stand above those chords. How far
is bounded by how far each deep node stands out of its neighbours on its own face (its *faceting*: the height of the node
above the mean of its ring neighbours along its normal, derived from the dump).

- After the unguarded first balance, **491 of the 505 nodes that cross by more than 0.05 mm lie within their own
  faceting** (crossing over faceting, median 0.19). ST4's held planes: 337 of 371 at the first balance, 509 of 524 at 0°.
- **The faceting is not small on this sleeve.** On a smooth ring of 32 nodes at the arm's radius (about 35 mm) a node
  stands 0.45 mm out of its six neighbours (four of them lie 11.25° round, 0.67 mm lower); the sleeve's median is 0.48 mm,
  its 95th percentile 2.72 mm and its largest 8.18 mm (the hull's ridges over the epicondyles, the olecranon and the
  muscles' bellies). Convex nodes: 793 (median 0.82 mm, 95th percentile 3.09); concave: 205 (median 0.44, 95th
  percentile 2.43, largest 6.9).
- For a slide `s` round the limb on faces of chord `h` and radius `R`, the far face's node stands out of the tied face's
  chord by about `s (h − s) / 2R` (derived). With `h` 6.9 mm and `R` 35 mm this passes the guard's 50 μm at a slide of
  about **0.5 mm**; half an element (3.4 mm) gives 0.17 mm, and over the hull's ridges millimetres. The first balance
  slides the layer up to 7.5 mm.

So **the guard asks the two faceted faces to agree beyond their own faceting, which on these faces they can do only by
bending both of them**: the fat (6.3 kPa) between the deep face and the bodies, the skin's tension over the superficial
face, and the bones under 0.17 mm of fat over the olecranon all resist that, and the two penalties (the tie and the
guard, each at the contact stiffness) fight over every node near a ridge. Newton's method then makes little progress
(in the settled, guarded run up to eleven line-search trials an iteration, 5.8 on average over 905 assemblies). ST7's
guard worked on the probe block because its faces were 0.5 mm across where the layers slid, on radii of tens of
millimetres: there `h² / 8R`, the most any slide can make, is about a micrometre (derived), within ST7's own reading of
the faces' sag (1–30 μm).

**The guard's 50 μm (ST7's `LAYER_GUARD`, judged as "above the faceted faces' own sag as they slide, 1–30 μm") was
judged for the probe block's mesh.** On the arm's 8 mm sleeve the faces' own sag is 0.1–3 mm. Lowering it is not the
fix; nor is a guard that allows each node its own faceting, because that would let a fold of the deep face (whose
faceting grows as it folds) pass unchecked.

## 3. The fix: settle bonded, then tie the deep fat on the superficial fat

### 3.1 What changed (`membranous:settled`, staged)

1. **Bonded through the first balance.** The first balance is not a motion: it removes the build's overlaps (the
   contacts read 5.01 mm into bone before it, 3.60 mm on the twisted sleeve; the bodies alone read 0.23 mm, so it is the sleeve's; where on it was not traced), with the fibres held still. Bonded node to
   node (`InterfaceLaw::Bonded`, each superficial node to its deep twin), the two fat layers cannot slide or cross through
   it.
2. **Paired where it left them.** After the first balance (`TissueArm::start` calls `tissue_soft::release_membranous`),
   the bond is removed (`CoupledTissue::remove_layer_slides`) and the slide paired in the settled shape: rest gaps and
   anchors where the layers are, so the layer slides from the settled arm, as if the sleeve had been built on it (ST8's
   recommendation 4, first option). The energy the bond stored there is taken into the augmentation energy, as a renewal
   of held planes is (`a_layer_bodys_slides_are_removed_and_paired_again`).
3. **The deep fat's nodes tied on the superficial fat's faces.** The tie is one-way by construction (a node on the other
   side's triangles). Which side is tied is a choice of discretisation, and contact mechanics takes the stiffer side as the
   master: here the superficial side, which the skin carries. A tied node cannot pass through the face it is tied to; the
   faces between tied nodes are chords of the master's faces and pass the master's nodes **only where the master is
   concave**, and by no more than its node's own faceting. The arm's sleeve is convex round every ring (each ring is a
   convex hull), so this leaves the fewest crossings (concave nodes: 205 of 1,088). The closest point is searched in the
   energy with the folds' stiffness (ST7), never let go.
4. **No guard.** On these faces it could only lock (section 2). `membranous:settled-guarded` keeps it as a sensitivity;
   `membranous:settled-held` uses held planes instead of the search.

### 3.2 The monitor

`tissue_soft.rs`'s membranous reading now reads both ways whatever side is tied (the superficial fat's bottom nodes
against the deep fat's top, and the deep fat's top nodes against the superficial fat's bottom), and gives beside the raw
crossing the crossing **beyond each node's own faceting** (the crossing less how far the node stands out of its
neighbours toward the other face). ST7's `LAYERS_CROSSED` (0.1 mm, judged) still marks a FAULT on the raw crossing; the
excess is printed beside it, not used to pass anything.

### 3.3 The variants at the first balance and the next solve (12°, the elbow tissue model, resting activations)

| Pairing (fixed sleeve) | First balance | 12° after it: iterations | Slip | Drift | Superficial through deep | Deep through superficial | Beyond the faceting (each way) |
|---|---|---|---|---|---|---|---|
| `membranous:held` (ST4) | 341 | 36 | 7.24 mm | 0.169 mm | 0.162 mm | **1.998 mm** | 0.137 / 0.595 mm |
| `membranous:settled` | 317 + 35 | 203 | 4.62 mm | — | **0.888 mm** | 0.014 mm | **0.101** / 0.008 mm |
| `membranous:settled-held` | 317 + 35 | 89 | 4.62 mm | 0.900 mm | 1.279 mm | 0.637 mm | 0.167 / 0.414 mm |
| `membranous:settled-guarded` | 317 + 35 | **no balance** (about 550 iterations, stopped after 28 min) | — | — | — | — | — |

After the release, the layers sit within 0.006 / 0.007 mm of each other. At the next solve the layer slides up to
4.6 mm (the bond had carried the skin's pre-stretch into the deep fat; the membranous law S T1 saturates at 300 Pa), most
at the elbow's ring and next to the forearm's bound end. **`membranous:settled`: the deep fat's nodes stay on the
superficial fat (0.014 mm), and the superficial fat's nodes lie under the deep fat's chords by up to 0.888 mm, all at
concave superficial nodes and all within their own faceting but 0.101 mm** (e.g. ring 24 at 135°: 0.888 mm under a node
standing 1.238 mm in). Held planes drift 0.9 mm under the release's 4.6 mm slide.

### 3.4 Under motion: slow on every pairing

Turned from 12° to 0° in 2° solves, every pairing on the fixed sleeve needed **3 halvings of each 2° solve**:
- ST4's held planes: 6 solves (419 iterations in the tries that balanced), 3,607 s; at 0° slip 8.93 mm, drift 0.210 mm, crossing
  0.211 / **2.243 mm**, beyond the faceting 0.211 / **1.707 mm** (4 triangles of the deep face facing inward);
- `membranous:settled`: the first 2° solve balanced after 3 halvings (75 iterations in the last, about 480 over the tries);
  stopped there to try the held variant;
- `membranous:settled-held`: the same, 3 halvings (49 in the last); stopped.

On the twisted sleeve ST8's held planes took 382 iterations for the same seven solves without halvings. The sleeve is now
continuous over the elbow (the twisted band had no fat in it and 50 mm skin triangles), so extending the elbow now
stretches and folds real skin and fat over the olecranon and in the crease. The cost is the sleeve's, not the pairing's
(judged from the three pairings behaving alike).

## 4. The forearm's rotation (task 2)

ST8's `measure_the_membranous_layer_through_the_forearms_rotation` had never run: built with no load in the hand, the
grasp asked for a positive mass and stopped before the build. It now builds the empty hand without a grasp (every joint
held but the forearm's rotation, `line_definition_keeping`), and reports the deepest contacts and the moment besides the
membranous layer at every solve. Run from the reference (−78.2° after the first balance, the atlas's supination) to the
coordinate's supinated end (−85°), 47.6° toward pronation (−37.4°) and back (−77.4°), in solves of at most 5°, at resting
activations, elbow straight (`out/rotation.txt`). Every solve balanced, with no halvings.

| | `membranous:settled` | ST4's held planes (`membranous:held`), fixed sleeve |
|---|---|---|
| first balance | 241 s; layers within 0.005 / 0.006 mm after the release | 230 s; drift 1.347 mm; 1.349 / **1.720 mm** |
| to −85° (2 solves) | 253 iterations; slip 4.87 mm; 1.215 / 0.012 mm (beyond the faceting 0.109 / 0.003) | 165; slip 6.20; drift 0.393; 0.393 / 2.026 (0.393 / 0.472) |
| to −37.4° (10 solves) | 457; slip 8.44; 1.307 / 0.008 (0.221 / 0.008) | 287; slip 9.08; drift 0.426; 0.156 / 2.301 (0.156 / 0.347) |
| back to −77.4° (9 solves) | 355; slip 8.43; 1.370 / 0.012 (0.124 / 0.003) | 241; slip 8.80; drift 0.130; 0.124 / 2.091 (0.124 / 0.389) |
| **worst over every solve** | slip 8.44 mm; no drift; **superficial through deep 1.370, deep through superficial 0.012 mm; beyond the faceting 0.221 / 0.009 mm** | slip 9.08; drift 0.558; **0.393 / 2.301; beyond the faceting 0.393 / 0.512 mm** |
| contacts: in bone; between bodies | 0.11; 0.36 mm | 0.11; 0.36 mm |
| tissue moment at −37.4°; back at −77.4° | −0.127; +0.087 N·m | −0.126; +0.085 N·m |
| iterations; wall time | 1,065; 2,356 s | 693; 1,741 s |

(Crossings: superficial through deep / deep through superficial; in brackets the same beyond each node's own faceting.)

- **The deep fat never passes up through the superficial fat** with `membranous:settled` (12 μm at most), against 2.3 mm
  under ST4's held planes. The other way, the superficial fat's corners lie under the deep fat's chords by up to 1.37 mm,
  at hollows, and beyond each hollow's own depth by at most 0.22 mm: the triangles' error, not the fat passing through.
- **Neither pairing is clean by ST7's 0.1 mm** read corner against triangle; `membranous:settled` exceeds it only by its
  faceting, ST4's held planes by up to 0.5 mm beyond it (and by 1.35 mm at their first balance).
- The tie costs 54 % more iterations than the held planes through the rotation (1,065 against 693); the moments agree to
  2 mN·m, the contacts exactly.
- The layer slides up to 8.4 mm from where it was paired, 4.9 mm of it at the first solve after the release (as at the
  elbow, section 3.3): the membranous law (S T1) carries at most 300 Pa past 0.15 mm of slip, so the skin's pre-stretch
  and the bodies' turning move it freely. The largest slip is about the same at −37.4° and back at −77.4° (8.44 and
  8.43 mm); which nodes carry it was not traced.
- **Work balance:** the rotation is turned by hand, quasi-statically, with no account of the work; the curl's account is
  in section 5.

## 5. The staged skin and fat curl (task 2)

`tissue_lift.rs`'s `measure_the_tissue_elbow_curling_a_two_kilogram_weight` with `TISSUE_SOFT=skin,membranous:settled`
and every default item, `TISSUE_VERBOSE=1`, the recording to a scratch file (`out/skin_curl.txt`; run before merging the
base's own-mesh stages 8–9). The curl now reads the membranous layer at every frame (`tests/common/soft.rs`).

| | ST8's default curl (no skin) | **With the skin and fat (`membranous:settled`)** |
|---|---|---|
| overlap before the first balance: with bone; between muscles | 0.23; 1.14 mm | **5.01**; 1.14 mm (the sleeve's own) |
| first balance | 222 s | 482 s |
| turned to 20° (8 solves) | 685 s | 1,876 s |
| membranous layer at 20°, t 0 | — | slip 7.85 mm; **1.378 / 0.015 mm**; beyond the faceting **0.066 / 0.007 mm** |
| first five steps (to t 0.025 s): iterations | 224 | **732** (3.3 ×) |
| first sixteen steps (to t 0.080 s): iterations | 768 | **2,586** (3.4 ×) |
| a step's wall time (the first five, before other runs shared the machine) | 43 s | about 3.8 min |
| q; moment at t 0.025 s | 19.76°; 1.380 N·m | 19.75°; 1.296 N·m |
| q; moment at t 0.080 s | 18.70°; 5.630 N·m | 18.63°; 5.534 N·m |
| membranous layer at t 0.050 s | — | slip 10.90 mm; 1.367 / 0.018 mm; beyond the faceting 0.332 / 0.004 mm |

**Stopped by hand at t 0.080 s** (of about 1.7 s; 16 of about 340 steps), by its own PID at 15:53 UTC. At the first
steps' rate the curl would take about 21 h on the shared CPU. So the curl's claim, its contacts over the motion, its
work balance and the flexors' shares **were not reached**, and nothing is reported for them. The first steps follow the
default's path (q within 0.07°, the moment 2–6 % lower; judged: the skin's and fat's own moment).

**A mistake in stopping it.** At about 14:23 UTC this run was to be stopped at t 0.025 s. The process was found by the
binary's name, which another lane's curl shares, and **another lane's `tissue_lift` process (PID 75443, started about
12:53 UTC) was stopped instead**. This run went on, beside this round's later checks (the merged-base re-run, the
workspace tests, the builder checks and the book), until it was found and stopped by its verified PID. Every later
stop was by a PID checked against this worktree's path. The lead should tell the lane whose curl stopped at 14:23 UTC.

The curl with the skin is the CUDA lane's kind of run (GPU1–GPU4), or a dedicated day of the CPU with the machine to
itself.

## 6. Every measured check the skin and fat touch

The skin and fat are still staged; the arm's default path never builds them, so **no default reading moved this round**.
What the corrected sleeve touches, check by check:

| Check | Source, measured | This round |
|---|---|---|
| The curl's claim, contacts and work balance (with the skin) | the default curl's own checks | **not reached** (section 5) |
| T-A5, the skin's girth from 0° to 90° | `openarm_simtk`, 10 young adults: +6.6 ± 3.0 % mid upper arm, +11.0 ± 3.2 % at the elbow | **not run** on the fixed sleeve (the passive sweep needs two sweeps to 90°; at the measured cost of 3 halvings each 2° of the elbow, about 7 h each) |
| T-S11, the lateral elbow's skin strain from 0° to 90° | `obropta2015thesis`, 6 subjects | **not run** (as T-A5). The 12° → 0° run under ST4's held planes printed a strain only over that 12° (not like for like) |
| T-B1, the triceps's deep face over the olecranon's tip | R14e, derived | printed by the sweeps beside the membranous layer, no verdict: 0.78 mm at 12° (all pairings), 5.72 mm at 0° (ST4's held planes) |
| The passive moment with and without the skin | R25a's T-S8 lead | **not run** (needs the sweep without the skin as well) |
| T-A6, the flexors' outline at 30 % MVC | `akagi2011`, 11 men | **not run** |
| T-F2, the fat's thickness by site | `neumann2018` (MULTIS), the build's identity | **corrected below the elbow**: the forearm's rings now take the measured thickness of the side they lie on (before, 125° off) |
| T-F3, T-F7, T-F6 (the probe block, the slip block, the pads) | MULTIS; `yamada2024`; R25b M3 | not touched: the blocks do not build the sleeve, and the pads were not changed |
| ST7's crossing mark (0.1 mm, judged), read corner against face | model-own | **fails raw** on every pairing (`membranous:settled`: 1.37 mm through the rotation). Beyond each node's own faceting `membranous:settled` comes to 0.066 mm at the curl's start, 0.101 mm at 12° and 0.221 mm through the rotation (ST4's held planes 1.37 mm at their first balance); this reading is printed beside the raw one and passes nothing |

## 7. Recommendation

**Do not make the skin and fat a default yet.**

1. **Keep `membranous:settled` as the sleeve's pairing for the next runs** (staged). It reaches the arm's first balance,
   it never lets the deep fat pass up through the superficial fat (12 μm at most through 48° of rotation), and what
   crossing is left is the triangles' own error at hollows (beyond it, at most 0.22 mm). ST4's held planes, the present
   pairing, let the deep fat through by 2.3 mm and drift 0.56 mm. It costs about half again as many iterations.
2. **Drop the guard for the arm's sleeve.** On 8 mm faces it cannot be met without bending both layers (section 2); it
   stays a sensitivity (`membranous:settled-guarded`).
3. **The skin's measured checks are still unrun on the corrected sleeve**: the curl did not finish (about 21 h projected
   on the shared CPU), and T-A5, T-S11, T-B1 and the passive moment need two sweeps to 90° at about 7 h each. They are
   the gate. The curl with the skin is a run for the CUDA lane or a day of the CPU alone.
4. **To meet ST7's 0.1 mm read corner against face**, the membranous surfaces must be finer or smooth: a corner stands out
   of its neighbours by about `h²/8R`, so 0.1 mm needs triangles of about 5 mm on the smooth limb and 2 mm over the
   elbow's ridges (derived), up to 16 times the sleeve's nodes; or the two fat layers could share one smooth membranous
   surface (curved triangles, or a subdivision surface) that both tie to. Either is a solver-and-build round of its own.

## 8. For the lead

1. **The sleeve was twisted 125° at the elbow since ST3** (the forearm's rings' anterior). Fixed: no triangle inside out,
   no wedge left out, the forearm's angles where they belong. Every staged reading on the forearm's rings by side before
   this round was read 125° off.
2. **The guarded slide cannot balance in the arm, and should not be made to.** At the arm's 8 mm faces a slide of about
   0.5 mm round the limb breaches the guard's 50 μm by the faceting alone; 491 of 505 crossing nodes lie within their own
   faceting. It can be met only by bending both layers, and the search then makes almost no progress.
3. **`membranous:settled` (staged) balances and holds the layers to the faceting**: bonded through the first balance,
   then the deep fat tied on the superficial fat, no guard. Through 48° of forearm rotation the deep fat never passes up
   (12 μm); the superficial fat lies under the deep fat's chords by up to 1.37 mm at hollows, 0.22 mm beyond their own
   depth. ST4's held planes: 2.30 mm, 0.51 mm beyond.
4. **The skin curl did not finish** (16 of 340 steps, 3.4 × the default's iterations, about 21 h projected); no
   measured check of the skin was run on the corrected sleeve. The skin stays staged.
5. **I stopped another lane's process by mistake**: a `tissue_lift` curl, PID 75443 (started about 12:53 UTC, stopped
   about 14:23 UTC), found by the binary's name, which it shares with this round's curl. Please tell its lane; it needs
   re-running. Every other stop this round was checked against this worktree's path.
6. **Owner question:** should ST7's crossing mark (0.1 mm, judged) be read beyond each node's own faceting for the arm's
   sleeve, the triangles' error being no crossing of the tissue; or must the raw corner-to-face crossing meet 0.1 mm,
   which needs the membranous surface refined to about 2 mm at the elbow (up to 16 times the sleeve's nodes) or made
   smooth?

## 9. Checks

After merging the base again (`731199a3`: own-mesh stages 8–9, GPU4, C2) the settled pairing's first balance and 12°
solve were re-run: **the same to the printed digits** (317 + 35 and 203 iterations; 4.62 mm; 0.888 / 0.014 mm, beyond the
faceting 0.101 / 0.008; `out/settled_merged.txt`). The elbow's tissue model does not read the shoulder's sites.

- **Workspace** (measure profile, `--no-fail-fast`, `--test-threads=4`, `-j 2`, at `731199a3` with this round's
  changes): **1,590 passed, 65 failed, 158 ignored**, against own-mesh stage 9's 1,588 / 65 / 158 on its base. The two
  more passes are this round's new tests (`the_forearms_rings_start_from_the_upper_arms_anterior`,
  `a_layer_bodys_slides_are_removed_and_paired_again`); the 65 failures are the base's by kind (listed in
  `out/workspace_failures.txt`): the soft-tissue lane's two (T-F3's plane-strain test `the_probe_section_matches_each_sites_measured_compliance`
  and ST4's pads test), the capsule rounds' five (C1's lines and membrane, C2's fibre membrane), own-mesh 9's (Ackland ×2, the moving girdle's
  fibre band, the olecranon's reach), and the earlier rounds' measured-check failures. None builds the skin sleeve, so
  no verdict changed with this round. (This round's curl was still running beside the workspace tests, section 5;
  the tests' verdicts do not depend on the machine's load.)
- **Clippy** (`biomech`, `biomech_arm`, all targets, measure profile, `-D warnings`): clean. rustfmt on the changed files.
- **`arm_builder --check` and `--volume --check`**: pass.
- **`sources.py check`**: 2,658 ok.
- **`./book/build.sh`**: built (its warnings are the generated `appendix/sources.md`'s unclosed tag and the search index's size, as before).
- **labcheck**: 113 laboratories, 0 failed.
- Proofs not touched.

Own-mesh stage 10 merged after these checks (`351a8772`); it changes no tissue file (Ackland's comparisons one by one,
pectoralis major's origins; its workspace 1,605 / 83 / 158). After that merge, clippy and this round's two new tests were
run again (clean; pass); the full workspace was not run again.

## 10. Sources and files

No new registry entries; no new source was read this round. Cited, already registered: `neumann2018`, `yamada2024`,
`openarm_simtk`, `obropta2015thesis`, `akagi2011` (the skin's checks, as the measurements' own documentation names them). Data requests (listed, never sent): `data-requests.md`
1.ST9.

Files:
- `crates/biomech_arm/src/tissue_soft.rs`: `ring_frame` and the bisector ring (the build fault); `MembranousPairing::Settled`
  (`membranous:settled`, `-held`, `-guarded`), `MembranousSlide`, `release_membranous`, `SleeveFacts::release`; unit test
  `the_forearms_rings_start_from_the_upper_arms_anterior`;
- `crates/biomech_arm/src/tissue_arm.rs`: `TissueArm::start` releases the settled layer after the first balance;
- `crates/biomech/src/tissue/coupled/layers.rs`: `CoupledTissue::remove_layer_slides`; layer slides' stored energy taken
  into the augmentation energy when added or removed; test `a_layer_bodys_slides_are_removed_and_paired_again`
  (`crates/biomech/tests/tissue_membrane_body.rs`);
- `crates/biomech_arm/tests/tissue_soft.rs`: the monitor both ways and beyond the faceting (`Membranous`, `faceting`),
  sleeve dumps (`ST9_DUMP`), the solver's counts every two minutes (`ST9_TRACE`), the rotation measurement's empty hand,
  contacts and moment;
- `crates/biomech_arm/tests/common/soft.rs`: the monitor, shared by `tissue_soft.rs` and `tissue_lift.rs` (the curl reads
  the membranous layer at every frame when the skin is built);
- `tools/research/st9/`: `run_sweep.sh`, `run_curl.sh`, `membranous.py`, `band.py`; logs in `out/` (`diagnosis.txt`,
  `unguarded.txt`, `held_fixed.txt`, `settled.txt`, `settled_merged.txt`, `rotation.txt`, `skin_curl.txt`, `band.txt`,
  `membranous_*.txt`, `workspace_failures.txt`). The sleeve's dumps themselves stay in `/tmp` (regenerated by
  `ST9_DUMP`).
