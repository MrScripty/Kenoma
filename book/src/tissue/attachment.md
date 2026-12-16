# Tissue pulling on bone

**The question.** Where is a body of tissue fixed to a bone, how does the simulator hold it there, and how can a wrong choice of those places spoil the pull?

A muscle that only leans on its neighbours moves nothing. It moves a bone through the places where it is fixed to that bone, and everywhere else it slides. Fix a body in too few places and it tears loose in the simulator; fix it in too many, or in the wrong ones, and it pulls on bone that a real muscle slides over, with fibres stretched or slack where they should not be. Getting those places right is as much a part of an accurate arm as getting the material right.

By the end you will be able to say where a muscle is bonded to bone and where it slides, turn a measured attachment into a set of held nodes by either of two rules and count them by hand, work out the mean stress a tendon puts on its footprint, and say why a fix to one attachment can show up as a fault somewhere else.

## Where a muscle meets bone

**The enthesis.** The place where a tendon or ligament attaches to bone is its **enthesis**, and the patch of bone it covers is its **footprint**. Anatomists distinguish two kinds ([Benjamin et al. 2006](../appendix/sources.md#benjamin2006), of which only the abstract was read for this book). At a **fibrocartilaginous enthesis**, typical of tendons that end on the knobs of bone near a joint, the tendon passes through a layer of cartilage-like tissue, part of it hardened with mineral, before it reaches the bone. At a **fibrous enthesis** the tendon or muscle is fastened to the shaft of a bone directly, or through the bone's lining, often over a large area. Of the three great tendons at the elbow, the biceps's has the most uncalcified fibrocartilage and the brachialis's the most calcified tissue and bone ([Benjamin et al. 1992](../appendix/sources.md#benjamin1992), abstract).

**The periosteum.** The **periosteum** is the skin of a bone: a thin sheet of two layers, an inner layer of cells and an outer layer of fibres, over the whole outer surface except where cartilage covers it. Strips of it cut from sheep's thigh bones shrank by 44 to 54 % of their area once cut free, so in place it is stretched. Pulled along the bone, its stiffness, the [Young's modulus](elements.md) of a strip, was 1.93 MPa at first and 25.67 ± 6.87 MPa once it had straightened, up to failure; pulled around the bone it was 4.41 ± 1.21 MPa ([McBride et al. 2011](../appendix/sources.md#mcbride2011)). That is several hundred times softer than the bone it covers, so for the simulator it is not a load path: it is the surface on which a muscle is either bonded or free.

**Fleshy origins.** Many muscles do not start from a tendon at all. Their fibres arise straight from the periosteum over a broad area: a **fleshy origin**. Brachialis arises in this way from the lower half of the front of the humerus, the lateral and medial heads of triceps from the back of it ([Gray 1918](../appendix/sources.md#gray1918)).

**Bonded or sliding.** Over the rest of the bone a muscle slides. Between the deltoid and the top of the humerus lies a fluid-filled sac, a bursa; the tendon of the long head of biceps runs in its groove on the humerus inside a sheath; the radial nerve and its vessels lie on the back of the humerus in loose tissue, in the groove that winds round the shaft. Gathered from these descriptions, the arm's map, region by region, reads as follows. It is a reading of the anatomy, not a measurement:

| Region | Bonded to bone | Slides over bone |
|---|---|---|
| Top of the humerus | — | the deltoid over its bursa; the long head of biceps in its groove |
| Back of the humeral shaft | the lateral and medial heads of triceps, over large areas | the radial nerve and vessels in their groove |
| Front of the humeral shaft, lower half | brachialis (fleshy) | biceps over brachialis: muscle on muscle, not on bone |
| Ridges and epicondyles above the elbow | brachioradialis and extensor carpi radialis longus (fleshy); the common origins of the forearm's flexors and extensors | — |
| Olecranon | triceps's insertion (fibrocartilaginous) | the skin over its bursa |
| Neck and tuberosity of the radius | supinator, wrapped round the neck | the biceps tendon over the front of the tuberosity, on its own bursa |

The rule the simulator follows from it is short: **bond where a fleshy origin or an enthesis is mapped; everywhere else, a muscle lying on bone is in [frictionless contact](contact.md) with it.**

## From a measured attachment to a patch of surface

A body of tissue in the simulator is made from its atlas surface ([A muscle from its surface](bodies-from-surfaces.md)). Its attachment to a bone starts as the part of that surface lying on the bone: every vertex of the muscle's surface within 2 mm of the bone's surface. This distance is the **contact reach**. The patch it finds is usually larger than the real attachment, because a muscle lies on bone in many places it is not fastened to. Each attachment is then cut down to what research says, in one of two ways.

**By a measured footprint.** Where the attachment has been measured, the patch keeps only the vertices that lie where the measurement puts it, measured along the bone from a landmark. The insertion of brachialis keeps the part from 11 to 41.8 mm along the ulna from the tip of its coronoid process, the start taken from [Cage et al. 1995](../appendix/sources.md#cage1995) and the length pooled from [Kamineni et al. 2015](../appendix/sources.md#kamineni2015-brachialis). The lateral head of triceps keeps the part of the back of the humerus above the radial nerve's groove, which [Gray](../appendix/sources.md#gray1918) gives as its origin, with a strip 5 mm either side of the groove left free: the nerve lies on the bone there, from 109 to 171 mm above the lateral epicondyle ([Carlan et al. 2007](../appendix/sources.md#carlan2007), abstract).

**At the enthesis itself.** A footprint is held where it is, and no further. A body's nodes are the corners of its cubes, and the first rule of the simulator bound every node of every cube that held any part of a footprint. For brachialis's insertion those cubes reach beyond the footprint's upper edge, over the coronoid and the joint capsule, and they held the tendon there too. Fully active at 90°, that body's pull on the ulna acted 16.6 mm from the elbow's axis, where its own line muscle acts 26.8 mm out and nine cadaver arms put brachialis's largest moment arm at 26 ± 3 mm ([Murray et al. 2002, Table 3](../appendix/sources.md#murray2002)). Bound only at those cubes' corners that lie within half a cube's edge of the footprint's surface, the same body pulls 26.1 mm from the axis. That is the rule the arm uses: a tendon is held at its enthesis, the footprint itself.

**At a fleshy origin.** The origins kept the first rule. Round T29 (14 December 2026) found what that costs. Pronator teres's origin held 39 of its 378 nodes, a block a cube deep over 37 mm of the humerus. That block propped brachialis with 174 N as the elbow closed, and took brachialis's lever. Since round T30 (15 December 2026) the arm holds the six fleshy origins by the enthesis rule above (`TISSUE_ORIGIN_REACH=off` gives the old rule back): brachialis, the lateral and medial heads of triceps, pronator teres, brachioradialis and extensor carpi radialis longus ([Gray 1918](../appendix/sources.md#gray1918)). Pronator teres then holds 11 nodes, brachialis 56 instead of 200, and the medial head of triceps 33 instead of 186. The tendons of origin of biceps and of the long head of triceps keep their cubes: held at the surface, the short head of biceps would hang from a single node and turn freely about it.

**By the fibres' span.** Where only a description exists, the patch keeps the vertices that are at least as far from the insertion, in a straight line, as the muscle's fibres are long. Fibres shorter than that distance could not reach the insertion from there. This is the **fibre-span rule**. Brachialis's origin keeps 35.9 cm² of the humerus by it, between 73.5 and 169.5 mm above the epicondyles.

## Holding the nodes

A body of tissue is a [lattice of cubes](elements.md) carrying the smooth surface inside it. The bone cannot hold a surface vertex directly: only nodes can be held. A **bound node** is a node of the lattice that moves with a bone. Its place in the bone's own frame is fixed, so wherever the bone goes the node goes with it, and the force the bone needs to hold it there, reversed, is the tissue's pull on the bone. [Tissue and skeleton together](../solving/coupling.md) turns those pulls into the torque on a joint.

So an attachment, a patch of surface, has to become a set of nodes. The simulator has two rules for it, and a third that holds points instead of nodes.

**Binding by vertex.** Bind the eight corners of every cube that holds a vertex of the patch. This is the rule the arm uses.

**Binding by area.** Share the patch's area among the cubes it passes through, and bind the eight corners of every cube that holds at least a share $s$ of a cube's face, $s\,h^2$ for cubes of edge $h$. The area in each cube is found by cutting every triangle of the patch into 576 small ones and giving each small triangle to the cube that holds it; a small triangle counts if the corner of the big one nearest to it belongs to the patch. The arm's choice is $s = 0.1$: on 8 mm cubes, a cube must hold 6.4 mm² of the patch.

The two rules agree when the triangles are small beside the cubes. They part when the triangles are large. A cube can lie under the middle of one big triangle and hold none of its corners; binding by vertex then leaves it free, while binding by area binds it if it holds enough of the triangle. So the number of nodes bound by vertex depends on how finely the surface was cut into triangles as well as on the attachment. Binding by area depends on the patch's area, which the triangles change only along its rim, and a short argument bounds what it can bind. Call the area in cube $c$ $a_c$, with all the $a_c$ adding up to the patch's area $A$. Every cube that is bound holds at least $t = s\,h^2$, so if $n$ cubes are bound,

$$ n\,t \;\le\; \sum_{\text{bound}} a_c \;\le\; \sum_{\text{all}} a_c = A, \qquad\text{so}\qquad n \le \frac{A}{s\,h^2}. $$

In words: **binding by area binds no more cubes than the patch's area divided by the least area a cube must hold**, however the patch is cut into triangles. The statement is proved in the appendix of [proved properties](../appendix/proofs.md). Binding by vertex has no such bound: its count follows the corners.

**Anchoring over the footprint.** A third rule, since round T30, for a tendon whose footprint is small beside the cubes. Points are spread over the footprint's triangles, four to an edge: 481 points over the 113 mm² of biceps's footprint on the radius. Each point sits inside a cube and moves with that cube's eight corners, weighted by where it lies (the cube's own trilinear weights). Each is held to its place on the bone by a stiff spring whose stiffness is in proportion to the point's share of the footprint's area. The tendon's load is then shared by area over the footprint, wherever the cube corners fall. The spring's stiffness per unit area is the tendon's modulus over a twentieth of a cube's edge, so a point parts from its place by about 0.2 mm at most on 8 mm cubes. The arm anchors biceps's insertion this way (`TISSUE_INSERTION=nodes` binds nodes instead).

**It has not converged.** On the long head alone, at activation 0.59, the tolerances were set before the runs: 3 % in pull and moment between successive cube sizes, and 2 mm in lever. 8 and 6 mm cubes differ by 11 % in pull and by 12 % (90°) and 21 % (110°) in moment. 6 and 5 mm cubes still differ by 4–6 % in pull. So on the arm's 8 mm cubes the long head's moment is 11–16 % below the finer cubes' (**measured**, T30, section 2.3). An earlier comparison, within 8.4 %, was judged against a tolerance chosen after the runs, and is withdrawn. The lever stays 35–37 mm at 90° on every cube size, as with bound nodes. Murray's ten specimens span about 41–54 mm at 90° ([Murray et al. 2002](../appendix/sources.md#murray2002), read off the figure), measured with the forearm neutral, where the model's reference pose is supinated. Neither stiffer springs, finer cubes nor a softer tendon law moved it. So the short lever comes from where the body's tendon runs, not from how it is held.

## A worked example: one sheet, two rules

Take a thin sheet of muscle 66 mm long, 44 mm wide and 4 mm thick lying flat on a bone, its whole lower face its footprint, on a lattice of 8 mm cubes. The face covers $\lceil 66/8 \rceil = 9$ cubes along its length and $\lceil 44/8 \rceil = 6$ across, 54 cubes in one layer, with $10 \times 7 = 70$ nodes on each face of the layer: 140 nodes.

Now cut each face of the sheet into triangles about 24 mm across. Along the length that is $\lceil 66/24 \rceil = 3$ parts, so corners at 0, 22, 44 and 66 mm; across, 2 parts, corners at 0, 22 and 44 mm. The lower face has $4 \times 3 = 12$ corners.

**By vertex.** A corner at 22 mm lies in cube 2 (22/8 = 2.75, counting from 0), one at 44 mm in cube 5, one at 66 mm on the far edge, which belongs to the last cube, 8. So the corners lie in cube columns 0, 2, 5 and 8 and rows 0, 2 and 5: $4 \times 3 = 12$ cubes. Their corners take the node columns 0, 1, 2, 3, 5, 6, 8 and 9 (eight of ten: columns 4 and 7 are missed) and the node rows 0, 1, 2, 3, 5 and 6 (six of seven), on both faces of the layer: $8 \times 6 \times 2 = 96$ nodes bound out of 140.

**By area.** The narrowest cubes are those of the last column, 66 − 64 = 2 mm of the face in each, and of the last row, 44 − 40 = 4 mm. The corner cube holds the least of the face, $2 \times 4 = 8$ mm², more than 6.4 mm². Every one of the 54 cubes holds enough, and all 140 nodes are bound.

The same attachment, the same cubes: 96 nodes by one rule and 140 by the other, because the triangles are three cubes across.

## Try it

The laboratory lays the sheet on its bone and binds its lower face by both rules. It draws the footprint's triangles, outlines the cubes the chosen rule binds and marks their nodes, and labels the cube that holds the least of the footprint with its area. The plot gives the nodes bound by each rule against the size of the triangles.

<kenoma-lab name="binding-rules"></kenoma-lab>

1. **Check the worked example.** The lab opens with triangles of 24 mm: 12 corners in the footprint; by vertex, 12 cubes and 96 nodes; by area, 54 cubes and 140 nodes; a cube must hold 6.4 mm².
2. **Predict, then check: fine triangles.** Before you set the triangles to 2 mm, predict how many nodes each rule binds. Both bind all 54 cubes and all 140 nodes: with triangles a quarter of a cube across, every cube holds a corner.
3. **Find where the vertex rule starts to miss.** Move the triangles up from 2 mm and watch the plot. Binding by vertex keeps all 140 nodes up to 20 mm, though at 20 mm it binds only 20 of the 54 cubes, because neighbouring cubes share their nodes. From 22 mm it loses 44 nodes. Binding by area stays at 140 throughout.
4. **Raise the threshold.** Set the least share to 0.5, half a face, 32 mm². Binding by area now leaves out four of the narrow cubes along the sheet's edges and binds 50 cubes and 134 nodes. The threshold decides which slivers count; the triangles do not.

The readout "footprint area, as binding by area counts it" is larger than the face's 2,904 mm². A small triangle counts when its nearest corner is in the footprint, and the triangles of the sheet's sides that meet the lower face have two corners in it, so a rim of the side walls is counted with the face. Real footprints have the same rim, half a triangle wide, which is one more reason to keep triangles small.

## The arm's attachments

**Auditing them.** Each of the nine elbow bodies' 19 bound areas was set beside the measured or described attachment ([Check against measurement](#check-against-measurement) below gives a few of them). (The tenth body, extensor carpi radialis brevis, a default since tissue round 24, is held at the elbow by a tendon of origin from its measured footprint rather than by a bound area, so it was not in this audit.) Three were bound where the anatomy has no attachment, and all three were moved:

- **The long head of biceps** had been bound to the humerus along its groove, including six nodes at the start of its belly; it is now bound by its tendon of origin only. Its tendon in the groove is still bound, where in life it slides in its sheath, because an older contact could not hold the thin tendon in place; this is a known departure from the anatomy.
- **The lateral head of triceps** had been bound over 32.2 cm², down across the nerve's groove and below it. Bound only above the groove, over 17.2 cm², the relaxed head pulls 35.9 N at 90° of elbow bend and 47.1 N at 110°, where its line muscle pulls 34.6 and 47.3 N; before, it pulled 88.0 and 127.7 N, two and a half times as much, because its fibres were held where they do not arise.
- **Brachioradialis** had been bound on the tip of the radius's styloid process. It is now bound from 17 to 31 mm from the tip, on the base of the process, as Gray describes and as [Koh et al. 2006](../appendix/sources.md#koh2006) measured (abstract).

**The long head of triceps, on its measured insertion** (tissue round 20). The triceps' footprints on the olecranon are measured from its tip. Joint round 16 lengthened the model's olecranon by 3.56 mm, but the builder still measured from the tip as the atlas drew it, so the bound region began 11 mm from the new tip. The lengthened point of the bone then pressed on tendon that nothing held, and the long head's body pulled more than its own line muscle. The builder now measures every tissue footprint from the tip as built.

The long head is then bound where it inserts. In 82 embalmed elbows of 41 donors (20 men and 21 women, 84 ± 9 years), the capsule inserts over the first 7.4 ± 1.5 mm from the tip, the medial head's deep fibres next, and then the long and lateral heads' tendon, over a band 12.0 ± 1.5 mm high that ends 26.7 ± 2.3 mm from the tip ([Wegmann et al. 2022](../appendix/sources.md#wegmann2022)). So the long head's insertion begins 26.7 − 12.0 = 14.7 mm from the tip (**derived**); a second study measured 14.8 mm ([Keener et al. 2010](../appendix/sources.md#keener2010), abstract).

- **Place, but not size.** On the atlas the long head binds 140 mm², from 14.7 to 18.3 mm, against 218 ± 41 mm² measured: the atlas's long head ends 18 to 20 mm from the tip, short of the measured 26.7 mm. The surfaces rebuilt from a labelled volume of the arm reach further and bind 221 mm². Extending the atlas's tendon is left for a later round.
- **The body against its line.** Half active, the long head on 5 mm cubes pulls 0.860 of its line muscle at 11.9° of bend and 0.963 at 60° ([Stage 5](muscle-3d.md)), as tissue round 20 measured it; the test passed. Since tissue round T22 it fails narrowly: 0.848 against the test's bar of 0.85, either from the long head's relaxed shape or from its new line (elbow round E4), not separated ([Where the model and the measurements disagree](../accuracy/disagreements.md)).
- **A cost to its leverage.** Freed between the capsule's end and its insertion, the tendon lies on the olecranon, and alone at 60° the long head turns the elbow with 16.5 mm of leverage, where its line muscle has 21.8 mm and ten cadaver arms put triceps' largest moment arm at 23 ± 3 mm, 18 to 28 mm ([Murray et al. 2002](../appendix/sources.md#murray2002)). Bound from the capsule's end, as before, it had 21.1 mm. In life the tendon there lies on the medial head's deep insertion, which a single body leaves out, so the like-for-like check would be the three heads together (**judgement**). Murray measured triceps as one muscle, so that is the test (tissue round 21): the three heads together, half active, have their largest leverage at 30°, 23.5 mm on 8 mm cubes and 22.2 mm on 5 mm cubes, inside the ten arms' range on both, though not yet independent of the cubes (tissue round 22). In the curl the triceps are relaxed and hardly feel it.

**Binding by vertex against binding by area, on the arm.** The atlas's triangles are coarse beside its 8 mm cubes, and the same attachment cut from a finer surface of the same muscle binds more nodes by vertex. Brachialis's origin, 39.5 cm² on the atlas's surface resized to its measured share and 36.9 cm² on a finer surface built for the same arm, binds 153 nodes on the first and 214 on the second; cutting the atlas's triangles in four, which changes neither the shape nor the footprint, adds up to 30 % (the medial head of triceps, 135 to 176 nodes). Bound by area, at a tenth of a cube face, the same origin binds 224 and 201 nodes, close to as its two areas differ. Since 1 December 2026 the bodies are built from surfaces remeshed with triangles of at most half a cube ([Even triangles](../interfaces/remeshing.md)), so the default arm no longer has the coarse case: on the report's 5 mm cubes brachialis's origin (39.6 cm²) binds 409 nodes where the atlas's triangles bound 228, and the medial head of triceps's 342 where they bound 180 (tissue round 23).

**Why the arm still binds by vertex.** A rule that is better in principle has to be shown better in the whole arm before it replaces the one that works. With every body bound by area, the 2 kg curl of [Stage 5](muscle-3d.md) did not reach its aim: it peaked at 107.0° and ended 8.5° short of its 110°. On bodies resized to the measured shares of [The whole arm in three dimensions](../arm/whole-arm-3d.md), fully active, extensor carpi radialis longus bound by area pulled 0.15 of its line muscle, against 0.44 to 0.48 bound by vertex; its insertion on the second metacarpal is where to look. Binding by area is kept as an option until that is understood.

## The medial head of triceps

The medial head shows how attachments, fibre lengths and contact depend on one another.

Gray gives its origin as the back of the humerus below the radial nerve's groove, down to about 2.5 cm above the joint. In the model it is bound by the fibre-span rule over 30.0 cm², which takes in 11.8 cm² above the groove and on the nerve's strip, where the anatomy leaves it free, and leaves out its lowest 25 mm, where the anatomy binds it.

**Binding the lowest part** was tried first. With the origin reaching down near the joint, fibres from there to the olecranon are only a few centimetres long, while the fibre lengths given for the muscle are 85 to 114 mm ([Stage 3](../muscle/whole-arm-1d.md)). Fibres of that length held across so short a distance are slack in some poses and must stretch far in others: relaxed, the body pulled 15 to 22 times as hard as its line muscle. The bond was right and the fibre lengths were not: a muscle whose fibres differ in length from one part to another needs that variation, or a separate body for its deepest part, before its whole origin can be bound.

**Binding it only below the groove** was tried next: 18.2 cm², from 54.6 to 118.3 mm above the epicondyles. The head on its own behaved: relaxed, it pulled 20.5 N at 90° and 26.3 N at 110°, 1.2 times its line muscle, inside the pass mark of about twice. The curl reached its aim. But the upper part of the head, now free, lay 8.6 mm inside the short head of biceps at the start of the curl and up to 12.8 mm inside it during the move. The contact keeps 19 pairs of muscles apart, and that pair is not one of them; with the old bond the upper part was held where it could not wander into its neighbour.

**The lesson.** A correct bond can expose a fault that the wrong one hid. Freeing tissue that the anatomy leaves free is right, but the freed tissue then goes wherever the forces send it, and every neighbour it can reach must be kept out of it. The fix is to keep that pair apart, and to find out why the atlas puts the head's upper part on the far side of the groove, not to choose a different bond. Until then the medial head keeps its old bond.

## How hard a tendon pulls on its footprint

The mean **stress** on a footprint, the force on each unit of area, is the tendon's pull divided by the footprint's area:

$$ \bar\sigma = \frac{F}{A_{\text{footprint}}}. $$

In words: spread the pull evenly over the patch of bone it is fastened to.

**A worked example: the biceps tendon.** Fully active, the two heads of biceps pull 358.7 + 244.4 = 603.1 N, in the line model and in the tissue arm alike, since the bodies have the line muscles' sizes ([The whole arm in three dimensions](../arm/whole-arm-3d.md)). The footprint on the radius was measured at 108 mm² in fifteen arms ([Athwal et al. 2007](../appendix/sources.md#athwal2007)) and at 156.3 mm² in twenty-five ([Cho et al. 2011](../appendix/sources.md#cho2011)), both read in their abstracts. So

$$ \bar\sigma = \frac{603.1}{108} = 5.6\ \text{MPa} \quad\text{to}\quad \frac{603.1}{156.3} = 3.9\ \text{MPa}. $$

The tendon itself is narrower: 23.0 mm² across in young men ([Smart et al. 2021](../appendix/sources.md#smart2021)), so it carries $603.1 / 23.0 = 26.2$ MPa. The footprint spreads the tendon's stress over $108 / 23.0 = 4.7$ to $156.3/23.0 = 6.8$ times its area.

The stress is not even. At a fibrocartilaginous enthesis the mineral and the fibres' direction change gradually over a few hundred micrometres, which is thought to lower the peak at the bone's edge ([Genin et al. 2009](../appendix/sources.md#genin2009), abstract). A cube of the simulator is 8 mm across, so it sees none of that: what the simulator gets right is where the pull enters the bone, the footprint's place and size, which sets the moment arm.

## Check against measurement

The model's bound areas against the measured attachments, for a few of the nine bodies. The model's area is the area of the muscle's surface within the contact reach of the bone, not of the bone's footprint, so areas compare only roughly; places compare directly.

| Attachment | Model | Measured |
|---|---|---|
| Biceps on the radius | 1.39 cm², from 26.5 to 41.4 mm below the radius's upper end | starts about 23 mm below the edge of the radial head's joint surface and is about 21 mm long, 108 to 156 mm² ([Athwal et al. 2007](../appendix/sources.md#athwal2007), [Cho et al. 2011](../appendix/sources.md#cho2011), abstracts) |
| Extensor carpi radialis longus on the humerus | 4.61 cm², up to 46.6 mm above the lateral epicondyle | the lower third of the ridge, up to 45.2 mm; 451 mm² ([Bernholt et al. 2020](../appendix/sources.md#bernholt2020)) |
| The long head of triceps on the olecranon | 140 mm², from 14.7 to 18.3 mm along the ulna from the olecranon's tip as built | the long and lateral heads' tendinous insertion, 218 ± 41 mm², from 14.7 to 26.7 mm from the tip; the capsule before it reaches 7.4 mm ([Wegmann et al. 2022](../appendix/sources.md#wegmann2022)); 14.8 mm from the tip to the tendon's footprint in 36 elbows ([Keener et al. 2010](../appendix/sources.md#keener2010), abstract) |
| The lateral and medial heads of triceps on the olecranon | 217 and 751 mm², from 7.4 mm along the ulna from the tip as built | the capsule reaches 7.4 mm from the tip ([Wegmann et al. 2022](../appendix/sources.md#wegmann2022)) |
| Lateral head of triceps on the humerus | 17.2 cm², 123 to 241 mm above the epicondyles | above the radial groove ([Gray 1918](../appendix/sources.md#gray1918)); the nerve lies on the bone 109 to 171 mm above the lateral epicondyle ([Carlan et al. 2007](../appendix/sources.md#carlan2007), abstract) |

Every bound node lies within one cube of its footprint: on average 4.6 to 7.6 mm from the nearest footprint vertex, at most 13.2 mm, under the cube's diagonal of 13.9 mm.

## What this model leaves out

- **Attachments to soft structures.** The bicipital aponeurosis, a sheet from biceps into the deep fascia of the forearm, 4.5 to 6.2 cm long and 0.5 to 2.6 cm wide in 58 arms ([Caetano et al. 2018](../appendix/sources.md#caetano2018)), has nothing to attach to, since the forearm has no fascia yet; nor do the origins of brachialis, triceps and brachioradialis from the intermuscular septa, or the deep fibres of brachialis into the joint's capsule. [Sheets that only pull](../interfaces/membranes.md) builds the sheets they need.
- **Sliding where the anatomy slides.** The long head of biceps is bound in its groove; [Stuck, sliding, or free to part](../interfaces/interface-laws.md) gives the laws a sliding tendon needs.
- **The lowest parts of two origins.** Brachialis's lowest 45 mm and the medial head's lowest 25 mm are free, for want of fibres of different lengths within one body.
- **A second head.** The ulnar head of pronator teres, present in 86 % of 50 limbs ([Olewnik et al. 2018](../appendix/sources.md#olewnik2018)), pulls as a line beside the body of the humeral head ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)). Round T30 found what that costs. Alone and fully active at 90°, the body presses on the ulna at the coronoid process, where the ulnar head arises, with 36 N, which turns the elbow 1.06 N·m the wrong way. Nothing binds the body there.
- **The enthesis itself.** Its graded layers, a few hundred micrometres thick, and the periosteum are not built; the pull enters the bone at the bound nodes, or at an anchor's points. Bone that bends is in [How much does a bone bend?](../arm/bone-bending.md).
- **Friction.** Where a muscle lies on bone it slides without friction.

## Summary

- A muscle is bonded to bone at its entheses and fleshy origins and slides elsewhere; the simulator bonds where an attachment is mapped and gives every other contact with bone to frictionless contact.
- An attachment starts as the muscle's surface within 2 mm of the bone and is cut down by a measured footprint or by the fibres' span.
- The bone holds nodes, not vertices. Binding by vertex binds the cubes that hold a corner of the footprint, and its count follows the triangles; binding by area binds the cubes that hold at least $s\,h^2$ of it, and can bind no more than $A/(s\,h^2)$ cubes. An anchor holds points spread over the footprint, each with its share of the area, and the arm's biceps insertion uses one.
- The mean stress on a footprint is the pull over its area: 3.9 to 5.6 MPa for biceps fully active, about five to seven times less than in its tendon.
- Correcting one attachment can expose a missing contact or a wrong fibre length elsewhere, as the medial head of triceps did.

**Next:** a body held to its bones still has no weight of its own: [Tissue that has weight](weight.md) gives it one.
