# How a fibre makes force: length

**The question.** Why can a muscle pull hardest at one particular length, and less when it is shorter or longer?

Hold a heavy bag with your elbow almost straight, then with it bent to a right angle, then bent as far as it goes. The bag feels different each time, and part of the reason lies inside the muscle. A simulator that switches muscles on and reads off their pull must know how that pull changes with the length of the muscle. This chapter builds the first of the three curves that turn a muscle's length, speed and state of activity into a force.

By the end you will be able to say how much force a fully active fibre can hold at any length, and how much force it resists with when it is switched off and stretched.

## What a fibre is made of

A muscle is a bundle of long thin cells. Each cell is a **muscle fibre**. Inside a fibre run many thinner strands, the **fibrils**, and each fibril is a chain of identical short units joined end to end. One unit is a **sarcomere**. A sarcomere is about two to three thousandths of a millimetre long, so lengths at this scale are given in micrometres (µm): one micrometre is a millionth of a metre.

A sarcomere has three kinds of parts.

- Two **Z-discs**, one at each end. A Z-disc is the partition between one sarcomere and the next.
- **Thin filaments**, threads of the protein actin, fixed to each Z-disc and pointing toward the middle of the sarcomere.
- **Thick filaments**, rods of the protein myosin, lying in the middle between the thin filaments and touching neither Z-disc.

Along each thick filament, except for a short bare stretch at its centre, small projections reach out to the thin filaments beside it. They are the **cross-bridges**. When the fibre is switched on, each cross-bridge that can reach a thin filament pulls that filament toward the centre of the sarcomere. Both Z-discs are drawn inward and the sarcomere pulls on its neighbours.

When a sarcomere changes length, the filaments keep their own lengths and slide past each other. This is the **sliding-filament theory**. It makes a prediction that can be tested: if force comes from cross-bridges, the force should depend on how much of the thick filament lies beside thin filament, because only there can a cross-bridge take hold.

## The measurement

In 1966 Gordon, Huxley and Julian tested the prediction on single fibres from frog muscle. They held a short stretch of fibre at a fixed sarcomere length, stimulated it until its force stopped rising, and recorded that force. A contraction at fixed length is called **isometric**. Then they repeated the measurement at another length ([Gordon, Huxley & Julian 1966, Methods](../appendix/sources.md#gordon1966)).

The filament lengths were known from electron microscopy: thick filaments 1.6 µm long, thin filaments 2.05 µm from the tip of one, through the Z-disc, to the tip of its partner on the other side, a bare zone of 0.15 to 0.2 µm, and a Z-disc 0.05 µm wide ([p. 184](../appendix/sources.md#gordon1966)). With those numbers, the picture predicts four things.

1. **Longer than 3.65 µm** (1.6 + 2.05): thick and thin filaments do not overlap. No cross-bridge can reach, so there is no active force.
2. **From 3.65 µm down to about 2.25 µm**: overlap grows steadily as the sarcomere shortens, so force should rise in a straight line.
3. **From about 2.25 µm to 2.05 µm**: the thin filaments have reached the bare zone. Every cross-bridge is already beside a thin filament. Force should stay level.
4. **Shorter than 2.05 µm**: thin filaments from the two ends meet and pass each other, and below 1.65 µm the thick filaments run into the Z-discs. Something should start to go wrong.

The measured forces matched. Force was level on a plateau between 2.05 and 2.2 µm. Above the plateau it fell on a straight line that reached zero at 3.65 µm. Below, it declined gently at first, then steeply below about 1.67 µm, reaching zero near 1.27 µm ([Summary and Fig. 12](../appendix/sources.md#gordon1966)). The authors summarised their results as straight lines joining five corners:

| Sarcomere length (µm) | 1.27 | 1.67 | 2.0 | 2.25 | 3.65 |
|---|---|---|---|---|---|
| Force (% of greatest) | 0 | 84 | 100 | 100 | 0 |

On the long side, they concluded, force is in direct proportion to the number of cross-bridges that a thin filament overlaps ([p. 185](../appendix/sources.md#gordon1966)). The short side is less tidy: the corner at 1.67 µm sits where the thick filaments meet the Z-discs, but the authors could not match the zero at 1.27 µm to any event in the picture.

These are frog fibres at 3 to 4 °C. Human sarcomeres give their greatest force at a longer length; the studies of human arm muscle used in this book take it as 2.7 or 2.8 µm ([Murray et al. 2000, Methods](../appendix/sources.md#murray2000); [Holzbaur et al. 2005, Table 1](../appendix/sources.md#holzbaur2005)).

## One curve for every muscle

A fibre is thousands of sarcomeres in series, so a fibre has a length at which it pulls hardest, just as a sarcomere does. That length is the **optimal fibre length**, written $l_0$ and measured in metres. The force a fully active fibre holds at that length, without moving, is its **maximum isometric force**, $F_0$, in newtons.

Different muscles have very different $l_0$ and $F_0$, but the shape of the curve comes from the sarcomere and is shared. So we divide them out. The **normalised fibre length** is

$$ \widetilde l = \frac{l}{l_0} $$

In words: length as a multiple of the optimal length. It has no unit; $\widetilde l = 1$ is the optimal length. Force divided by $F_0$ is treated the same way.

The simulator's **active force–length curve**, $f_l(\widetilde l)$, gives the fraction of $F_0$ that a fully active fibre can hold at normalised length $\widetilde l$. We will call its value the **length factor**. It is a smooth hump made by adding three bell-shaped terms, each of the form

$$ b_1 \exp\!\left[-\tfrac12\left(\frac{\widetilde l - b_2}{b_3 + b_4\,\widetilde l}\right)^{2}\right] $$

In words: each term is largest, with height $b_1$, where $\widetilde l = b_2$, and falls away on both sides over a width set by $b_3$ and $b_4$. The twelve constants are listed in [De Groote et al. 2016, supplement, Table 1](../appendix/sources.md#degroote2016-supplement); the simulator uses them in the form given by [OpenSim 4.6](../appendix/sources.md#opensim-core-4.6), which makes the curve exactly 1 at $\widetilde l = 1$. Some values:

| $\widetilde l$ | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | 1.0 | 1.1 | 1.2 | 1.4 | 1.6 |
|---|---|---|---|---|---|---|---|---|---|---|
| $f_l$ | 0.054 | 0.302 | 0.684 | 0.836 | 0.937 | 1 | 0.953 | 0.794 | 0.380 | 0.124 |

## Passive force

Pull on a relaxed muscle and it pulls back, like a rubber band that is slack at first and then stiffens. This **passive force** needs no activity and adds to whatever the cross-bridges produce.

Where it comes from depends on the scale. Within a single fibre the main source is a large protein, titin; in bundles of fibres and in whole muscle, the connective tissue wrapped around fibres and bundles carries a growing share. The study that reports this for human muscle adds that firm statements about the structures responsible cannot yet be made ([Persad et al. 2021, Introduction and Discussion](../appendix/sources.md#persad2021)).

The simulator does not model those structures. It uses a second curve, the **passive force–length curve**:

$$ f_p(\widetilde l) = \frac{e^{\,4(\widetilde l - 1)/0.6} - e^{\,4(0.2 - 1)/0.6}}{e^{\,4} - e^{\,4(0.2 - 1)/0.6}} $$

In words: an exponential that is zero at $\widetilde l = 0.2$, tiny at the optimal length (0.018), and equal to 1 when the fibre is stretched 60 % beyond its optimal length. The 60 % is a modelling choice inherited from earlier models ([Thelen 2003, Table 1](../appendix/sources.md#thelen2003)).

| $\widetilde l$ | 1.0 | 1.2 | 1.4 | 1.5 | 1.6 |
|---|---|---|---|---|---|
| $f_p$ | 0.018 | 0.069 | 0.264 | 0.513 | 1 |

This is the simulator's default curve, and the one this chapter's examples use. **The arm's line muscles use another since passive round M1** (28 November 2026): the same formula with a shape of 9.86 in place of 4 and a strain at $F_0$ of 0.50 in place of 0.6, read from the one human whole muscle measured on the model's axes (the research update below). Its values:

| $\widetilde l$ | 1.0 | 1.2 | 1.34 | 1.5 | 1.6 |
|---|---|---|---|---|---|
| $f_p$, the arm's line muscles | $5 \times 10^{-5}$ | 0.0027 | 0.043 | 1 | about 7 |

It was measured only up to 1.34; beyond that it is an extrapolation. The default curve stays for the comparisons with the published OpenSim models, and for the fibres of the 3-D tissue.

## From a fraction to newtons: specific tension

The curves give fractions of $F_0$. To get newtons we need $F_0$ itself. A thick muscle is stronger than a thin one because it has more fibres side by side, so $F_0$ is estimated from the muscle's cross-section:

$$ F_0 = \sigma_0 \times \text{PCSA} $$

In words: maximum isometric force equals force per unit area multiplied by area. The area is the **physiological cross-sectional area** (PCSA), the muscle's volume divided by its optimal fibre length; the chapter on [pennation](pennation.md) explains why that area and not a simple slice. The force per unit area, $\sigma_0$, is the **specific tension**, in newtons per square centimetre (N/cm²).

Specific tension is the least certain number in this part of the book. Published values include:

| Value (N/cm²) | What it is | Source |
|---|---|---|
| 22 to 33 | Greatest force of single frog fibres at 3–4 °C, seven runs (2.2–3.4 kg/cm²) | [Gordon et al. 1966, Table 1](../appendix/sources.md#gordon1966) |
| 22.5 | A constant assumed for human forearm muscles | [Ward et al. 2006, Methods](../appendix/sources.md#ward2006) |
| 45 and 140 | Chosen for an arm model: 45 for forearm and hand, 140 for elbow and shoulder muscles | [Holzbaur et al. 2005, Methods](../appendix/sources.md#holzbaur2005) |
| 50.8 | Best fit of a later arm model to the strength of five young men | [Saul et al. 2015, Methods](../appendix/sources.md#saul2015) |
| 58.7 | This book's arm, refitted the same way to all its strength comparisons at once: 67 measurements of men in nine studies, each study counted once (standard error 5.9) | [Stage 3](whole-arm-1d.md) |
| 99 to 148, and 43 to 91 | Elbow flexors, and elbow extensors, worked back from measured elbow strength | [Buchanan 1995, Results](../appendix/sources.md#buchanan1995) |

The values in this table span a factor of more than six, and force scales directly with the one you pick. Much of the spread comes from the area, not the tissue. The 140 N/cm² was paired with cross-sections measured in elderly cadavers, which are small; the 50.8 N/cm² was paired with cross-sections from scans of living young adults, which are large. For the brachialis, a muscle that bends the elbow, the two pairings nearly agree: 5.4 cm² × 140 N/cm² = 756 N ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)) against 14.4 cm² × 50.8 N/cm² = 732 N ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)). For the whole biceps they do not: 5.1 cm² × 140 = 714 N against 8.2 cm² × 50.8 = 417 N. A specific tension must be used with the kind of cross-section it was derived for, and even then the answer is uncertain by tens of percent.

## A worked example

**A frog sarcomere at 2.95 µm.** Each half of the thick filament has 0.7 µm of cross-bridges. The thin filament tip lies $2.95/2 - 1.025 = 0.45$ µm from the centre, and the cross-bridges end $0.8$ µm from the centre, so the overlap is $0.8 - 0.45 = 0.35$ µm: half of the greatest overlap. The measured straight line gives $(3.65 - 2.95)/(3.65 - 2.25) = 50\,\%$ of the greatest force. To compare the simulator's curve we place its optimal length at 2.13 µm, the middle of the measured plateau: $\widetilde l = 2.95/2.13 = 1.385$ and $f_l = 0.408$.

**The long head of the biceps.** The biceps has two parts, called heads, and both cross the elbow. For the long head, cadaver measurements give an optimal fibre length of 12.8 cm and a PCSA of 2.5 cm² ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)). With the 140 N/cm² that was paired with these cross-sections, $F_0 = 2.5 \times 140 = 350$ N. This muscle is the running example of the next chapters.

| Fibre length | $\widetilde l$ | Active, fully on | Passive |
|---|---|---|---|
| 10.24 cm | 0.8 | $0.836 \times 350 = 293$ N | $0.005 \times 350 = 1.7$ N |
| 12.8 cm | 1.0 | $350$ N | $0.018 \times 350 = 6.4$ N |
| 15.36 cm | 1.2 | $0.794 \times 350 = 278$ N | $0.069 \times 350 = 24$ N |

## Try it

The lab shows one frog sarcomere. Thick filaments are red with a grey bare zone, thin filaments blue, and the purple ticks are cross-bridges that have a thin filament within reach. **Play** stretches the sarcomere slowly.

<kenoma-lab name="sarcomere"></kenoma-lab>

1. **Check the worked example.** At the starting length of 2.95 µm the overlap reads 0.35 µm, which is 50 % of the greatest overlap; the measured force is 50 % and the model's active force 40.8 %.
2. **Predict, then check.** Before moving the slider: what are the overlap and the measured force at 2.25 µm? Set it. The thin filaments just reach the bare zone, the overlap is its greatest, 0.70 µm, and the force is 100 %.
3. **Stretch.** Press **Play** from 2.25 µm. Cross-bridges drop out one by one and the cursor slides down the straight side of the curve. The measured markers and the dashed overlap line agree all the way to 3.65 µm, where the last cross-bridge lets go.
4. **Shorten.** Set 1.65 µm. The overlap is still at its greatest, yet the measured force is down to 80 %: the thick filaments are now pressed against the Z-discs. Overlap explains the long side of the curve, not the short side.
5. **Find the crossing.** Predict the length at which passive force overtakes active force in the model, then find it with the slider. It is near 3.05 µm, or 1.43 optimal lengths.

## Check against measurement

**Active curve.** Against the five measured corners, with the model's optimal length at 2.13 µm, the model gives 0.29, 0.82, 0.97, 0.99 and 0.06 where the frog fibres gave 0, 0.84, 1, 1 and 0. It is close through the middle and too high at both ends, because a smooth curve cannot come down to zero at a corner. In between, on the long side, it runs below the measured line: 0.41 against 0.50 at 2.95 µm. Near the top, the model has a rounded peak where the fibres had a flat plateau; over the seven lengths measured there (1.98 to 2.28 µm) the two differ by at most one percentage point ([Gordon et al. 1966, Table 1](../appendix/sources.md#gordon1966)). The second plot of the lab shows this.

**Passive curve.** In eleven patients, the passive stress of the whole gracilis muscle, its force per unit of cross-section, was measured during surgery. Stress is given in kilopascals (kPa); 10 kPa is 1 N/cm². The values were 1.6 kPa with the fibres 15 % beyond optimal length, rising to 27.8 kPa at 59 % ([Persad et al. 2021, Abstract](../appendix/sources.md#persad2021)). At 59 % the model's passive factor is 0.94. Multiplied by a specific tension between 22.5 and 140 N/cm², which is 225 to 1,400 kPa, that is 210 to 1,300 kPa: between 8 and 47 times the measured stress. On this one human measurement, the default passive curve is far too stiff at long lengths. The arm's line muscles no longer use it (above); the tissue's fibres still do, so the disagreement should be kept in mind whenever a simulated body is stretched far.

That reading takes the muscle's lengthening as if it were all the fibres'. The next section shows why that is not quite like for like, and what the same study gives when it is read on the model's own axes.

## Research update: which passive curve?

*From research lane R29a (`r29a-passive-muscle.md`, 28 November 2026). Passive round M1 (`passive-m1.md`) built its first proposal the same day: the arm's line muscles now take the gracilis curve. The rest of this section is R29a's reasoning, kept because it is why.*

**What the model did before.** Every muscle in the arm used the one passive curve above. Its strain at $F_0$ of 0.6 is **assumed**: the stretch beyond optimal length at which the passive force reaches $F_0$ was taken over from earlier models, not measured on any muscle. With its shape constant of 4, the curve gives 1.8 % of $F_0$ at the optimal length and rises at 4/0.6 = 6.67 per unit of $\widetilde l$ (R29a, section 1.1).

**What a like-for-like measurement would have to give.** A measurement can set this curve only if it gives three things:
- force over the physiological cross-section, to compare with the model's 58.7 N/cm²;
- length normalised as the model normalises it, either sarcomere length over 2.7 µm or the change in muscle length over the optimal fibre length;
- a measurement on a whole muscle, because each line muscle stands for a whole muscle.

**No arm muscle has been measured that way.** R29a searched for intraoperative data, elastography paired with force, and cadaver data, and found none for any muscle of the elbow or forearm. The only human whole-muscle curve on the model's axes is the gracilis, a long muscle of the thigh. It was measured in 11 patients (10 men and 1 woman, 33 ± 12 years) whose healthy gracilis was being moved to the arm to restore a lost movement. A force gauge clipped onto the tendon read its pull in four positions of the leg, and a small sample of the muscle gave its sarcomere length ([Persad et al. 2021](../appendix/sources.md#persad2021); full text).

The study can be read in two ways, and they disagree.

- **Against sarcomere length over 2.7 µm.** Its two end points give $f = \exp(-9.86 + 19.77\,(\widetilde l - 1))$, which reaches $F_0$ at $\widetilde l = 1.50$. So its strain at $F_0$ is **0.50** (**derived** from two measured points). It is far softer than the model at moderate stretch: $5 \times 10^{-5}$ of $F_0$ at $\widetilde l = 1$, against the model's 0.018, and 0.0027 at 1.2, against 0.069. Beyond that it is steeper. It was measured only up to $\widetilde l = 1.34$. Over the joints' ranges, 31 of the model's 48 tabulated muscles go beyond that somewhere, 11 beyond 1.5 and 4 beyond 1.6 (passive round M1).
- **Against the muscle's own lengthening.** Between 15 % and 59 % of the optimal fibre length, the stress rises 17.4 times: a rate of 6.49 per unit of stretch, against the model's 6.67 (**derived**). On this reading the model's shape agrees with the one measured human muscle. But the reading cannot set the curve's level, because the study's starting position is not tied to any sarcomere length.

**Why the two readings differ.** Between the two end points the sarcomeres stretch by 12 %, while the muscle lengthens by 44 % of its fibre length. The rest of the lengthening goes into the sheets of tendon inside the muscle, the outer tendon and slack in the fibres. The line model has one element for all of it. R29a judged the sarcomere reading to be the like-for-like one, because the model sets its tendon slack lengths from sarcomere lengths ([Tendon](tendon.md#research-update-the-models-tendon-slack-lengths)). Using it for the arm means carrying one muscle of the leg over to the arm, and that transfer is **judged**.

**Why fibre and fascicle curves are not like for like.** Passive curves do exist for one arm muscle, flexor carpi ulnaris. They were measured on single fibres and on small bundles of fibres, called fascicles, cut from 10 people during surgery (3 men and 7 women, 21 to 62 years). The pieces were tested in a bath at 20 °C, and they went slack at a sarcomere length of 2.44 ± 0.06 µm (fibres) and 2.49 ± 0.05 µm (fascicles) ([de Bruin et al. 2014](../appendix/sources.md#debruin2014)). They are still not like for like with a whole muscle. A whole muscle carries passive force in the connective tissue that wraps its fibres and fascicles, so it is stiffer than its parts. A review of 80 papers, 28 of them with human data, put the ratio of the curves' stiffness at 7.17 for whole muscle against fascicle, and 2.10 for whole muscle against fibre ([Binder-Markey et al. 2021, Table 5](../appendix/sources.md#bindermarkey2021)). A fascicle curve set into a line muscle would measure the wrong thing.

**One conflict at the biceps.** In living arms the biceps' sarcomeres are 3.53 µm long at 25° of elbow flexion ([Adkins et al. 2021](../appendix/sources.md#adkins2021pnas), 7 arms), and elastography finds the muscle going slack near 95° ([Lacourpaille et al. 2013](../appendix/sources.md#lacourpaille2013), 10 men). With the model's excursion between those angles, passive force would then begin near $\widetilde l = 1.0$ (**derived**). That matches the fibres' slack length, not the whole gracilis, which carries almost nothing there. Either elastography detects very small stresses, or arm muscles are not like the gracilis. No study has measured biceps elastography and a passive elbow torque together. That measurement is on the data request list.

**What either curve does to the elbow.** [The relaxed elbow](../joints/passive-elbow.md#which-passive-curve) gives R29a's predictions. With the default curve, the relaxed elbow was 2.66 N·m per radian stiff, +4.7 SD against the pooled measurement. R29a predicted 0.29, −2.2 SD, with the gracilis curve alone. Choosing an unmeasured strain at $F_0$ of 0.8 to 1.0 because it passes would be calibrating to the test.

**Built** (passive round M1, 28 November 2026):
- the curve's shape is a parameter beside the strain at $F_0$ (`PassiveForceLength`), and the proofs of the curve's properties hold for any positive shape ([Proved properties](../appendix/proofs.md));
- every line muscle of the arm takes the gracilis curve, shape 9.86 and strain 0.50, from the arm's settings file; the default stays the published curve;
- with the measured operating lengths of [Tendon](tendon.md#research-update-the-models-tendon-slack-lengths), the relaxed elbow rests at 57.3° and is 0.515 N·m per radian stiff: both pass, low and fragile ([The relaxed elbow](../joints/passive-elbow.md));
- every test that reads a passive force was re-run. Two fail and are left failing: the elbow's bending strength at 15° and the fingers' tenodesis ([Where the model and the measurements disagree](../accuracy/disagreements.md)). Passive round M2 traced the tenodesis failure to a wrap in the grasp's extensor paths that winds a full extra turn, not to the curve's extrapolated part ([Holding a weight with the fingers](../arm/grasp.md));
- since passive round M2 the curve carries its measured range, $\widetilde l = 1.344$ (3.63 µm over 2.7 µm), and every pose beyond it prints a flag naming the muscle, the pose and its length;
- since tissue round 21 the tissue's bodies take the same curve as their line muscles, and since tissue round 22 a body is flagged too when its fibres go beyond the measured range: at the end of the 2 kg curl every body has some cubes beyond $\widetilde l = 1.344$, pronator teres 22 % of its volume, so a body's relaxed pull there rests partly on the extrapolated curve;
- since hand round H2w the staged thumb's strength tests flag, as the dynamic tests do, each reading that rests on a muscle beyond 1.344: 39 and 48 of the 72 directions of two of them ([The thumb](../arm/thumb.md)).

## What this model leaves out

- **Speed.** These forces are for a fibre held still. A fibre that is shortening pulls less; that is the subject of [the next chapter](force-velocity.md).
- **Partial activity.** The curve is for a fully active fibre. [Switching a muscle on and off](activation.md) adds a factor for that.
- **The structures themselves.** There are no filaments or cross-bridges in the simulator, only curves fitted to what whole fibres do. The limits of that approach are set out in [The fibre as a force generator](hill-model.md).
- **Unequal sarcomeres.** On the long side of the curve, sarcomeres in one fibre do not all stay the same length, and the measured force creeps upward during a contraction ([Gordon et al. 1966, p. 176](../appendix/sources.md#gordon1966)). The model treats every sarcomere in a fibre as identical.

## Summary

- A fibre is a chain of sarcomeres. Thick and thin filaments slide past each other, and cross-bridges on the thick filaments pull on the thin ones.
- Active force follows filament overlap: none beyond 3.65 µm in frog fibres, greatest on a plateau near 2.1 µm, and falling again when the filaments collide at short lengths.
- Dividing length by the optimal fibre length $l_0$ and force by the maximum isometric force $F_0$ gives one active curve, $f_l(\widetilde l)$, and one passive curve, $f_p(\widetilde l)$, for every muscle.
- $F_0$ is specific tension times physiological cross-sectional area. Published specific tensions differ more than six-fold, and each belongs with its own way of measuring area.

**Next:** the force a fibre can hold also depends on how fast it is moving: [How a fibre makes force: speed](force-velocity.md).
