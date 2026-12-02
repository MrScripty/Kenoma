# Stuck, sliding, or free to part

**The question.** Two tissues meet. Are they stuck together, free to slide, or free to part, and how does each of those become an energy the simulator can minimise?

So far every pair of neighbours in the arm has been kept apart by contact: each point of one body is either pressed into the other or free. Real neighbours are not like two blocks on a table. A muscle is wrapped in its own sheath, and between it and the next muscle lies a thin web of loose fibres that joins the two and lets them glide. They slide past each other by centimetres in a curl, and they never part. A model that lets them part leaves gaps no arm has, and one that glues them together stops the sliding. This chapter gives each kind of interface a law of its own.

By the end you will be able to write the three laws an interface can follow as energies of one gap, explain why a sliding interface needs a bounded shear and not a spring, and bound an interface that has never been measured by two runs.

## How neighbouring tissues are joined

A limb has no empty space inside it. Where two muscles meet, the space between their sheaths is filled by **loose connective tissue**: a sparse network of thin collagen and elastic fibres in a watery matrix, which joins the two surfaces and lets them slide by stretching and rearranging, as the endoscopic images of living tissue show it doing ([Guimberteau, Sawaya and Armstrong 2025](../appendix/sources.md#guimberteau2025)). The deep fascia that wraps the arm's muscles, about 0.6 to 0.8 mm thick, is "partially free to glide over the underlying muscular plane, but at some points it attaches to bones or inserts into muscular fibers" ([Pirri et al. 2021](../appendix/sources.md#pirri2021), the discussion).

Three kinds of interface follow from that.

- **Stuck.** Where a muscle arises directly from bone, or one muscle merges into another, the two are one piece of tissue across the interface. The brachialis arises from the front of the lower humerus over a wide area; the short head of the biceps joins the long head.
- **Sliding, never parting.** Neighbouring muscles, and each muscle against its fascia. Most of the arm's interfaces are of this kind.
- **Free to part.** A few places hold a sac of fluid, a **bursa**, whose walls can move apart, such as the one between the biceps tendon and the radius; the cartilage of a joint against the cartilage facing it; and the skin against anything outside the body.

## Three laws on one gap

Take a point $a$ of one body's surface and the point $b$ of the other body that faces it. Their difference $\boldsymbol\delta = \mathbf{x}_a - \mathbf{x}_b$ has two parts: the **gap** $g$, its part along the normal of the surface, positive where the surfaces are apart, and the **slip**, its part along the surface. Let the point stand for the area $A$, and let $k$ be a penalty stiffness in pascals per metre.

**Bonded.** Neither gap nor slip is allowed:

$$ E = \tfrac12\,k\,A\,|\boldsymbol\delta|^2 $$

In words: half the stiffness times the area times the square of the distance between the two points. It is a **tie**, and the simulator joins the short head of the biceps to the long head with it, each point of the short head's end to the material of the long head that lay in the same place at rest. It is never negative, it is zero exactly when the two points coincide, and moving both points by the same amount does not change it: it resists only their moving apart.

**Sliding, never parting.** The gap is held at zero; the slip is free:

$$ E = \tfrac12\,k\,A\,g^2 $$

In words: half the stiffness times the area times the square of the gap, whichever its sign. The interface pushes when the surfaces overlap and pulls when they part. This is a **tied normal**: an equality, $g = 0$, enforced by a penalty.

**Free to part.** Overlap is resisted; parting is free:

$$ E = \tfrac12\,k\,A\,\max(0, -g)^2 $$

This is **unilateral contact**, the penalty of the chapter on tissues that touch: an inequality, $g \ge 0$.

**Touching a sheet.** The same law serves a sheet that a body slides in, measured from the gap $g_0$ at which the sheet was laid on the body: $E = \tfrac12\,k\,A\,\min(0, g - g_0)^2$, frictionless, pressing but never pulling. The arm's sleeve of fascia rests on its muscles this way. It was first held by a tied normal, and after the first balance it pulled the muscles outward where it had been laid on them inward of its own outline: a ring that is hollow there carries its tension outward. A sheet that a body slides in must be able to lift off where the body falls away from it.

**What separates the last two.** The force is minus the slope of the energy with the gap. For the tied normal it is $-k\,A\,g$ everywhere. For unilateral contact it is $k\,A\,\max(0,-g)$: zero for a gap, growing with the overlap. Both slopes are continuous at $g = 0$, so both energies have a smooth slope. But the slope of the unilateral force, its stiffness, is $k\,A$ on one side of touching and zero on the other. A Newton search on unilateral contact must find which points press, the **active set** of the [previous chapter](surface-contact.md), and finds it again whenever a point crosses $g = 0$. A tied normal has no active set. Its stiffness is $k\,A$ always, and a search on it never switches.

**Sharing the force among the corners.** Each point of either surface is embedded in its body's lattice, carried by the corners of its brick with weights $N_a$ that add up to 1. As in the chapter on tissues that touch, the corners of the brick receive the point's force $\mathbf f$ shared out by the weights, $\mathbf f_a = N_a\,\mathbf f$. Because the weights add up to 1, the shares add up to $\mathbf f$. And because the weighted corners are the point itself, $\sum N_a\,\mathbf{x}_a = \mathbf x$, the shares turn about any point as the force at the point does:

$$ \sum_a \mathbf{x}_a \times (N_a\,\mathbf f) = \Big(\sum_a N_a\,\mathbf{x}_a\Big) \times \mathbf f = \mathbf x \times \mathbf f $$

In words: sharing a force among the corners changes neither the force nor its turning effect. The two bodies receive equal and opposite forces at the same place, so an interface adds no net force and no net turning to the pair.

## Resisting the slide

A sliding interface has two choices for its tangential part.

**Friction.** In **Coulomb friction** the surfaces stick until the shear reaches a coefficient times the pressure, then slide with that shear. It is not an energy: the force depends on the direction of sliding and on the pressure, and a solver that minimises an energy must hold both fixed at their last values and repeat, which is called *lagging*. The authors of incremental potential contact, a method built on energies, write that they "have no guarantee for convergence of lagged friction" ([Li et al. 2020](../appendix/sources.md#li2020-ipc), section 5, read in the authors' text). And no human friction coefficient between muscle and fascia has been measured: the one value found is for rabbit fascia on a rubber stand-in with a lubricant, 0.029 to 0.056 ([Stredanska et al. 2024](../appendix/sources.md#stredanska2024)).

**A shear spring.** Loose connective tissue is fibres that stretch, not surfaces that rub. A spring on the slip $s$, storing $\tfrac12 k_t s^2$ per unit area with $k_t$ in pascals per metre, is an energy and fits the minimisation without lagging. Its trouble is the size of the slide. Each muscle shortens by about its moment arm times the angle the elbow turns. Over 100° of flexion (1.745 rad), with the average moment arms Murray, Buchanan and Delp measured in ten arms, 3.7 cm for the biceps and 2.1 cm for the brachialis ([Murray et al. 2000](../appendix/sources.md#murray2000), Table 2), the biceps shortens by 64.6 mm and the brachialis by 36.6 mm: the biceps slides over the brachialis by about 28 mm. A spring of $10^6$ Pa/m stretched 28 mm carries 28 kPa of shear, about a twentieth of the largest active stress this book gives a muscle fibre, 508 kPa, over the whole face between the two muscles. Yet the force passed between neighbouring human muscles at rest is tiny: moving the thumb's long flexor passively raised the force of the index finger by 0.005 to 0.034 N, at most 0.1 % of its maximum ([Diong et al. 2019](../appendix/sources.md#diong2019)).

**The bounded shear.** A law that is stiff for small slips and bounded for large ones stores

$$ \psi(s) = \frac{\tau^2}{k_t}\,\ln\cosh\!\Big(\frac{k_t\,s}{\tau}\Big) , \qquad \tau_{\text{shear}}(s) = \psi'(s) = \tau\,\tanh\!\Big(\frac{k_t\,s}{\tau}\Big) $$

per unit area. In words: for a small slip the shear is $k_t$ times the slip, as for a spring; for a large one it approaches the limit $\tau$ and stays there. $\tanh$ rises from 0 with slope 1 and never exceeds 1, so the shear never exceeds $\tau$, and since $\ln\cosh$ is smooth and convex, so is $\psi$: a Newton search handles it without lagging. This is the **bounded shear law** the simulator uses for sliding interfaces. Its two numbers are bounded by data rather than measured. The shear stiffness, $k_t = 2 \times 10^6$ Pa/m, is derived from four estimates: the shear modulus of rat loose connective tissue under the skin spread over the layer's thickness, about $3 \times 10^6$ Pa/m ([Iatridis et al. 2003](../appendix/sources.md#iatridis2003), read in its abstract); the same for the loose tissue round the tendons of the human carpal tunnel, about $5.6 \times 10^6$, an upper value ([Osamura et al. 2007](../appendix/sources.md#osamura2007), abstract); the lumped stiffness of the pathway between two rat muscles, $1.6 \times 10^6$ at its low end and also an upper value, because the muscles were active ([Bernabei, Maas and van Dieën 2016](../appendix/sources.md#bernabei2016)); and the slip that elastography by magnetic resonance sees between muscles, which allows no more than about $2 \times 10^6$. Their geometric mean, $2.7 \times 10^6$, was lowered for the two upper values. Until soft-tissue round ST1 (28 November 2026) the simulator used $10^6$, from the first and third alone. The limit, $\tau = 300$ Pa, is set by the small forces passed between human muscles ([Tian et al. 2012](../appendix/sources.md#tian2012), abstract; Diong et al. 2019). Neither has been measured for any human interface.

**Bounding what is unknown.** When a law's numbers are unknown, the answer can still be bounded. Run the model twice, once frictionless and once bonded: the real interface lies somewhere between. Handsfield and colleagues did this for the subtendons of the Achilles tendon, the strands from its three muscles that run side by side, and found that eliminating sliding between them reduced the nonuniformity of the tendon's displacement by 96 % ([Handsfield et al. 2017](../appendix/sources.md#handsfield2017)). In a model of the Achilles tendon by Diniz and colleagues, the free tendon's strain was 4.19 to 4.37 % with sliding allowed and 3.04 % with the subtendons tied, against 6.4 ± 3.1 % measured in living people ([Diniz et al. 2023](../appendix/sources.md#diniz2022)). Each result of the arm that depends on an interface between muscles is reported three times: frictionless, with the bounded shear, and bonded.

## A worked example

Two strips of tendon, each 60 mm long, 3 mm wide and 3 mm deep, lie side by side, held at one end. Strip A is pulled with 50 mN and strip B with 25 mN.

**Frictionless.** Each strip carries its own pull, and A, pulled twice as hard, stretches twice as far.

**Bonded.** The two strips move as one bar, so by symmetry each carries the mean of the two pulls, $(50 + 25) \div 2 = 37.5$ mN. A passes $50 - 37.5 = 12.5$ mN to B across the interface.

**Bounded shear.** Spread evenly over the interface, $60 \times 3 = 180$ mm², those 12.5 mN are a shear of $0.0125 \div 0.000180 = 69$ Pa. The limit, 300 Pa, could carry $300 \times 0.000180 = 0.054$ N, more than four times as much, so the limit does not bind. But at $k_t = 2 \times 10^6$ Pa/m a shear of 69 Pa needs a slip of $69 \div (2 \times 10^6)$ m, 0.03 mm, and the strips must slide that far, and more where the shear gathers, before the interface passes its share. The bounded shear lies between the two runs, nearer the bonded one.

## Try it: two strips, joined or sliding

The lines were drawn straight across both strips before they were pulled; where the strips slide, the lines break at the interface. A frictionless sheath keeps both strips straight.

<kenoma-lab name="sliding-subtendons"></kenoma-lab>

1. **Check the worked example.** Bonded, with 50 and 25 mN, the far end of A moves 1.278 mm and that of B 1.226 mm: A's end is only 0.052 mm ahead of B's, and the interface passes 12.5 mN, as symmetry says.
2. **Predict, then check.** Let the strips slide freely. Will A's end move twice as far as B's? Not quite: A's end moves 1.805 mm and B's 0.698 mm, 1.107 mm apart. The two strips still share their width, which each squeezes as it stretches. The interface passes nothing.
3. **The bounded shear.** Choose it, at its 300 Pa and 2 kPa per mm. A's end is 0.228 mm ahead of B's, between the two runs, and the interface passes 12.4 mN with a shear of at most 268 Pa: below the limit everywhere.
4. **Lower the limit.** Set the limit to 30 Pa. Now the shear reaches 30 Pa and stays there over much of the interface; A's end is 0.869 mm ahead, and only 5.3 mN pass. Raise it to 1000 Pa: A's end is 0.204 mm ahead, close to the 0.228 mm at 300 Pa. With the loose tissue's stiffness, the stiffness governs and the limit rarely binds.
5. **Pull them equally.** Set both pulls to 25 mN. Nothing slides and nothing passes, whatever the join.

Between bonded and frictionless, the difference between the two ends falls from 1.107 mm to 0.052 mm: bonding removes 95 % of it. Every value of the bounded shear lies inside that bracket.

## One surface for two tissues

The arm's muscles were drawn separately in the atlas, and their surfaces overlap in places and leave gaps in others. A sliding interface needs to know which point of one body faces which point of the other. The simulator can build each interface as one **shared surface**: the points of one body on it, each held to the place on the other body's surface that faced it at rest, by one of the three laws and the bounded shear. Where the two sides start on one surface, this works as hoped. On two blocks, bonded, the worst node differed from one solid block by 0.80 µm; frictionless, the top block was dragged 12 mm with a sideways force of at most 0.25 % of the pressing force; and the bounded shear carried 300 Pa times the area to within 2 %. A sleeve round a contracting core, sharing one surface, carried a hoop force equal to its pressure times its radius to within 1.4 %, and took 43 Newton iterations where contact took 140, with no gap where contact opened 0.25 mm.

On the atlas's own surfaces it did not. Each point kept the gap or overlap it had at rest; after tens of millimetres of slip it lay over a part of its neighbour where the gap was different, and the tied normal held the old gap with a penalty of $1.25 \times 10^9$ Pa/m, making pressures up to 1.9 MPa that no tissue carries. Nine of the twenty pairs of muscles lay more than 2 mm apart at rest and got no interface at all, so the medial head of the triceps ended 4.68 mm inside the lateral head. The searches took twice the iterations of contact. Shared surfaces need shapes built without gaps or overlaps, with the spaces between muscles filled by a soft tissue of their own; the arm's shapes are not yet built that way, and its muscles are kept apart by contact.

## Each pair its own law

The forearm has 21 muscles, packed side by side in two groups round two bones. Their neighbours are joined in every one of the ways above. So for the forearm the simulator gives each pair of neighbouring bodies its own law, a **pair law**, chosen from what is known of that interface.

**The table.** A file of the model, `models/arm/tissue-interfaces.toml`, lists 85 pairs: every pair that involves one of the forearm's 21 surfaces and has at least 0.5 cm² of surface within 4 mm of its neighbour in the atlas's pose. Each row gives the shared area, the law, and the source or the judgement behind it.

**How a pair's law is chosen.** The rules are applied in this order.

1. **Two heads of one muscle are bonded** where they fuse. The atlas's contact between the heads is taken as where they fuse (a judgement). Four pairs: the two heads of pronator teres, of flexor carpi ulnaris and of extensor carpi ulnaris, and the two parts of flexor digitorum superficialis.
2. **Two muscles that share a sheet of tendon are bonded** along it. Flexor carpi ulnaris and extensor carpi ulnaris meet at the ulna's back border through a shared aponeurosis, a flat sheet of tendon, to which the forearm's fascia is anchored ([Drees et al. 2025](../appendix/sources.md#drees2025): 10 fresh-frozen arms). Two pairs.
3. **Muscles from a common origin are bonded near it and slide beyond.** The superficial flexors arise together from the medial epicondyle. In 17 dissected elbows from 16 Japanese donors (8 men and 8 women, mean age 83, formalin-fixed), a shared origin tendon and tendinous walls between the muscles joined them over their first 2 to 4 cm ([Hoshika et al. 2019](../appendix/sources.md#hoshika2019)). So each pair of them is bonded where the first body lies within 30 mm of its origin, the middle of that span (a judgement), and slides below. Five pairs.
4. **The extensors from the common extensor tendon** (extensor carpi radialis brevis, extensor digitorum, extensor digiti minimi and extensor carpi ulnaris) take the same rule, by analogy with the flexors (a judgement). That tendon is measured, 4.9 mm thick at the epicondyle of the dominant arm in 264 adults by ultrasound ([Krogh et al. 2017](../appendix/sources.md#krogh2017)), but the length over which its members are joined has not been. Five pairs.
5. **Every other pair of neighbouring bellies slides and never parts**, with loose tissue's bounded shear. Flexor digitorum superficialis lies over profundus on a layer of loose tissue. Flexor pollicis longus slides beside profundus: moving it passes at most 0.1 % of the index finger's greatest force ([Diong et al. 2019](../appendix/sources.md#diong2019): 15 healthy adults). Extensor carpi radialis brevis lies under longus and over supinator. Thirty-four pairs.
6. **Against bone or the membrane between the bones**, a muscle is held where it attaches and kept out of the bone by frictionless contact elsewhere, as the elbow's bodies are ([Tissue pulling on bone](../tissue/attachment.md)). The membrane is not yet a body, so a muscle's origin on it waits for a tie that can follow two bones at once. Thirty-five pairs.

Of the 85 rows, 48 cite a registered source; the other 37 rest on a judgement recorded in the row.

**Zones.** A pair can have more than one law, each over its own **zone** of the surface. Rules 3 and 4 split the first body's surface into points within 30 mm of its own origin, which are bonded, and the points beyond, which slide. The split is made once, where the points lie at the first balance.

**How it is solved.** A pair with a law is first kept apart by contact, as any pair is. At the first balance the contact has closed the atlas's gaps and overlaps, and from then on the pair is held by one [shared surface](#one-surface-for-two-tissues) for each zone. That is where the shared surface failed on the atlas's own shapes: each point kept the gap it had at rest. Here a sliding zone is paired again at the start of every solve, so each point faces the part of its neighbour that faces it now. The energy that the re-pairing changes is booked in the [energy ledger](../solving/energy-ledger.md) on its line for contact updates.

**Tested.** Two blocks are sheared along a shared face by a slider. Bonded, the interface holds the slider back with 0.0408 N; with loose tissue's shear, 0.0296 N, below its limit of 0.06 N; frictionless, $3 \times 10^{-12}$ N. Each law gives the same answer as the shared surface built alone to within $10^{-9}$. Bonded on its lower half only, the face holds 0.87 as much as bonded over the whole.

**In the arm.** The elbow's nine bodies keep contact on all 36 of their pairs, and their own definition lists no pair law. The laws come in with the forearm's bodies. So far there is one: extensor carpi radialis brevis, which slides under the body of extensor carpi radialis longus by rule 5 ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)). It was staged until its 2 kg curl met every check, and since 1 December 2026 it is part of the default arm, so that pair's law is the first in use by default.

**Between the two layers of fat.** The bounded shear of loose tissue has a second home: the **membranous layer**, the thin sheet of superficial fascia that splits the fat under the skin into a superficial and a deep layer. In the staged skin and fat the superficial fat moves with the skin and slides on the deep fat through the same law ([Skin, fat and the bursae](../arm/skin-and-fat.md)). Keeping two faceted surfaces together under that slide is its own problem; soft-tissue round ST9 describes it.

## Check against measurement

No sliding between two muscles of the human arm has been measured: none was found. What has been measured is the sliding of the skin over the elbow, 19 mm in a quarter of full flexion and 79 mm in full flexion in forty adults ([Choi, Lee and Lee 2023](../appendix/sources.md#choi2023)), and the small force between human muscles at rest that bounds the shear. The two strips are a principle, not a measurement.

## What this model leaves out

- **The time the interface takes to give.** Loose connective tissue relaxes over seconds to minutes; the bounded shear is elastic.
- **Re-pairing.** The strips' nodes face each other forever. In the arm, the point facing a point changes as the surfaces slide. The forearm's pair laws find it again at the start of each solve; that has been run only with one forearm body staged.
- **Bursae.** An interface that slides and can open a little, but not far, is a fourth law; it is not built.
- **Fibres.** The strips are the simulator's soft tendon law, the same in every direction; a real tendon is far stiffer along its fibres. A later chapter of this part, *Tendons as bodies*, gives tendon its own material.
- **Shapes without gaps.** The shared surfaces need them, and the arm's shapes are not yet built so.
- **Measured interfaces.** Every law in the forearm's table is chosen from anatomy, not measured at that interface; 37 of the 85 rest on judgement alone.

## Summary

- Neighbouring tissues in a limb are joined by loose connective tissue: most interfaces slide and never part; a few are bonded; only bursae, joints and the skin can open.
- Bonded, tied normal and unilateral contact are three energies of one gap. The tied normal pulls as well as pushes and has no active set.
- A force shared among the corners of a brick keeps its size and its turning effect, so an interface adds no net force to the pair.
- A shear spring would carry impossible stresses over the centimetres of slide in a curl; the bounded shear $\tau\tanh(k_t s/\tau)$ is stiff at first and never exceeds $\tau$. Its numbers are unmeasured, so results are bracketed by frictionless and bonded runs.
- In the forearm each of 85 pairs has its own law, chosen by rule from anatomy: heads of one muscle bonded, a common origin bonded within 30 mm and sliding beyond, other bellies sliding, bone by attachment and contact. The default arm uses none of them yet.

**Next:** contact that can open must still never let surfaces cross: [Barriers that never let surfaces cross](barriers.md).
