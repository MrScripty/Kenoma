# Fitting the arm to a person

**The question.** The arm model is one man's arm. How is it made to stand for someone of another size, what does that rest on, and how far can the result be trusted for any one person?

Wherever the size of the people measured was recorded, this book has made the model their size before comparing its strength with theirs, because a larger person is expected to be stronger. That step is easy to take for granted. It has a rule behind it, and each part of the rule is a claim about how people of different sizes differ, which measurement can confirm or refute. One study measured both the size and the strength of ten people one by one. This chapter builds the rule from what has been measured, works out what it does to strength, and sets the result beside each of the ten.

By the end you will be able to scale the model to a person by hand, say which of its numbers follow a person's size and which do not, and judge from the comparisons how close a scaled model is likely to come to one person's strength.

## Two numbers for a person's size

[Scaling a skeleton to a person](../skeleton/scaling.md) scaled the segments of a limb from a person's stature and body mass: lengths with stature, masses with body mass. Two numbers describe the person against the atlas man, who is 1.72 m and 65 kg ([Stage 3](../muscle/whole-arm-1d.md)):

- The **stature ratio**, $\lambda$ (the Greek letter lambda), is the person's stature divided by the atlas man's.
- The **body-mass ratio**, $\mu$ (the Greek letter mu), is the person's body mass divided by the atlas man's.

The question for each number of the model is whether it follows one of these, and which.

## What follows body size, and what does not

**Bones, and what is fixed to them.** A taller person has longer bones, and the rule takes them to be the same shape, only larger: every length of the skeleton is multiplied by $\lambda$. Muscles attach to bones and bend round them, so every point of every muscle path and every wrapping radius goes with them. That makes every muscle–tendon path length and every moment arm $\lambda$ times as long. This is the assumption of proportional scaling of body segments ([de Leva 1996](../appendix/sources.md#deleva1996)). Its limits are taken up below, under "What scaling cannot change".

**Masses.** A heavier person is taken to carry the extra mass in the same proportions: every mass is multiplied by $\mu$, and every rotational inertia, a mass times a length squared, by $\mu\lambda^2$ ([de Leva 1996](../appendix/sources.md#deleva1996)).

**Muscle volume.** Holzbaur and co-authors measured, by magnetic resonance imaging, the volumes of 32 muscles of the arm in ten young adults, five women and five men, from 1.58 to 1.88 m tall and from 50 to 93 kg ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007vol)). The total volume of arm muscle ranged from 1,427 to 4,426 cm³, a factor of three. But each muscle kept nearly the same share of that total: the mean share of each muscle, times a person's total, accounted on average for 85 % of the differences in that muscle's volume between people ([Holzbaur et al. 2007, Abstract and Results, p. 745](../appendix/sources.md#holzbaur2007vol)). The **share of the variation explained**, written $r^2$, is how much of the spread of one measured quantity a fitted line through another accounts for: 1 means all of it, 0 none. So all muscles grow together, and the rule multiplies every muscle's volume by one number, $\mu$, as it does every other mass.

Which number is less certain. Among the five men, stature accounted for 77 % of the differences in total muscle volume and body weight for only 40 % ([Holzbaur et al. 2007, Discussion, p. 748](../appendix/sources.md#holzbaur2007vol)). Five people make a weak test, and the authors print no equation for either relation. In the leg, where 34 limbs were dissected, muscle mass grew faster than body mass: as body mass to the power 1.3 ([Son, Ward & Lieber 2024, Abstract and Results](../appendix/sources.md#son2024)). The rule keeps the simplest choice, volume in proportion to body mass, and the laboratory lets you try another.

**Fibre length does not follow body size.** It would be natural to expect a taller person's muscle fibres to be longer in proportion. Measurement says otherwise. Son, Ward and Lieber dissected 896 muscles from 34 legs of people from 152 to 188 cm tall and from 58 to 105 kg, and measured each fibre's sarcomere length, so that every fibre length could be given at the same sarcomere length and the posture the leg was fixed in dropped out ([What a muscle is](../muscle/anatomy.md) explains sarcomeres). No muscle's fibre length correlated with body mass, none in the thigh with the length of the femur, and none in the lower leg with the length of the tibia; on average body mass accounted for 4 % of the differences in fibre length, and femur length for 6 % ([Son, Ward & Lieber 2024, Results](../appendix/sources.md#son2024)). Their advice to model builders is not to scale fibre length with body size or with the length of the bones ([Son, Ward & Lieber 2024, Discussion](../appendix/sources.md#son2024)).

For the arm the evidence is thinner and points the same way. Murray and co-authors measured the fibres and the bones of ten cadaver arms. Fibre length went with bone length in only two of the muscles that cross the elbow, brachioradialis and extensor carpi radialis longus, and in no head of triceps ([Murray et al. 2000, Results, p. 949](../appendix/sources.md#murray2000)). Ten arms could hardly have shown more. Their humeri differed little in length, from 29.4 to 34.0 cm, while the fibres of the lateral head of triceps measured 93 mm on average with a standard deviation of 28 mm, nearly a third of it ([Murray et al. 2000, Tables 1 and 2](../appendix/sources.md#murray2000)). Most of the difference in fibre length between people is not a difference of size.

So the rule leaves every optimal fibre length as it is, and the pennation angle with it.

**Tendons fill the rest of the path.** If the paths grow and the fibres do not, the difference has to go somewhere. No registered study measures how tendon length follows body size, so the rule here is derived, not measured: the tendon takes up all of the change, so that each muscle's fibres still reach their optimal length at the same joint angles as the atlas man's. At that pose the path was the tendon slack length $l_s$ plus the fibres' length along the path, $l_0 \cos\alpha_0$, where $l_0$ is the optimal fibre length and $\alpha_0$ the pennation angle there ([Fibre and tendon in balance](../muscle/fibre-tendon-balance.md)). The scaled path there is $\lambda$ times as long and the fibres are not, so

$$ l_s \;\to\; \lambda\,(l_s + l_0\cos\alpha_0) - l_0\cos\alpha_0 $$

In words: **the tendon becomes longer by the whole of the growth of the path.** A muscle that is nearly all fibre, such as the medial head of triceps, has almost no tendon to shorten, and in a person a few centimetres shorter than the atlas man the rule would ask for a tendon shorter than nothing. There the tendon is given 1 mm, the shortest the atlas arm gives any muscle ([The arm, piece by piece](anatomy.md)), and its fibres sit a little short of optimal length where the atlas man's were optimal.

| What | Multiplied by | On what evidence |
|---|---|---|
| Every length of the skeleton: segments, joint centres, landmarks | $\lambda$ | proportional scaling of segments |
| Every point of every muscle path, every wrapping radius; so every path length and moment arm | $\lambda$ | the paths are fixed to the bones |
| Every optimal fibre length and pennation angle | 1: unchanged | fibre length does not follow body size (34 legs, 10 arms) |
| Every tendon slack length | grows by $(\lambda - 1)(l_s + l_0\cos\alpha_0)$, never below 1 mm | derived: the fibres stay optimal at the same angles |
| Every mass, and every muscle's volume | $\mu$ | muscles keep their shares; total volume follows body size loosely |
| Every rotational inertia | $\mu\lambda^2$ | a mass times a length squared |

Nothing else changes. Where a muscle starts and ends, what it bends round and which side of a joint it passes are all the atlas man's, at a new size.

## From the rule to strength

What does this do to the torque a muscle can give? Follow it one quantity at a time.

**Step 1: the force.** [What a muscle is](../muscle/anatomy.md) gave the maximum isometric force as specific tension times volume over optimal fibre length, $F_0 = \sigma_0 V / l_0$. The specific tension $\sigma_0$ is one fixed number, 58.7 N/cm² in this model ([What a muscle is](../muscle/anatomy.md)). The volume is multiplied by $\mu$ and the fibre length is not:

$$ F_0 \;\to\; \sigma_0 \frac{\mu V}{l_0} = \mu F_0 $$

In words: **the maximum isometric force grows with body mass alone.** More muscle on fibres of the same length means more fibres side by side.

**Step 2: the moment arm.** A moment arm is the rate at which a path's length changes as the joint turns ([Leverage](../muscle/moment-arms.md)), a length per radian. It is multiplied by $\lambda$: $r \to \lambda r$.

**Step 3: the fibre length in a pose.** At the angles where the atlas man's fibres are at their optimal length, the scaled muscle's are too, so there the force–length factor $f_l$ is the same as before. Away from those angles it is not. When the joint turns, the path's length changes by the moment arm times the angle, which is now $\lambda$ times as much, and the fibres take it all while the tendon is held at its slack length. Fibres of the same length that are stretched or shortened $\lambda$ times as far move $\lambda$ times as far along their force–length curve. A taller person's fibres reach the far parts of the curve, where force falls, at smaller turns of the joint.

**Step 4: the torque.** Torque is force times moment arm:

$$ \tau = F_0\,(f_l + f_p)\,r \;\to\; \mu F_0\,(f_l' + f_p')\,\lambda r $$

where $f_l'$ and $f_p'$ are the active and passive factors at the scaled fibre length. Near the pose where the fibres are at optimal length they are about what they were, and

$$ \tau \;\to\; \approx \mu\lambda\,\tau $$

In words: **scaled this way, a muscle's torque grows with body mass and with stature: with body mass through the force, with stature through the leverage.** Away from that pose the torque grows by less, because the fibres have moved further down the force–length curve.

The same result can be written another way. Put $F_0 = \sigma_0 V / l_0$ into $\tau = F_0 (f_l + f_p) r$:

$$ \tau = \sigma_0 \, V \, (f_l + f_p) \, \frac{r}{l_0} $$

In words: a muscle's torque is its volume times a ratio of two of its lengths, the moment arm over the fibre length, times factors that depend on the pose. The rule multiplies the volume by $\mu$ and the ratio $r/l_0$ by $\lambda$: a taller person's muscles buy more leverage with each centimetre of fibre. The price is range. For the same fibres to cover a turn of the joint that is $\lambda$ times as long in path length, they must work over more of their force–length curve. Son and co-authors drew the same conclusion from the leg: larger people's muscles gain force at the expense of the distance they can shorten over ([Son, Ward & Lieber 2024, Abstract](../appendix/sources.md#son2024)).

## A worked example

The first man of the strength study, M1, was 1.727 m tall and weighed 72.6 kg. With the elbow at a right angle, the upper arm hanging and the palm up, he held 78.2 N·m bending the elbow and 62.3 N·m straightening it ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007mom)). How strong is the model made his size?

| Quantity | Calculation | Result |
|---|---|---|
| Stature ratio, $\lambda$ | $1.727 \div 1.72$ | 1.004 |
| Body-mass ratio, $\mu$ | $72.6 \div 65$ | 1.117 |
| Optimal fibre length, every muscle | unchanged | × 1 |
| Maximum isometric force, every muscle | $\mu$ | × 1.117 |
| Moment arm, every muscle | $\lambda$ | × 1.004 |
| Bending torque at the model's own size | from the model | 69.37 N·m |
| Bending torque at M1's size, by hand | $69.37 \times 1.117 \times 1.004$ | 77.80 N·m |
| Bending torque at M1's size, from the model | | 77.69 N·m |
| Model ÷ measured | $77.69 \div 78.2$ | 0.994 |
| Straightening torque at the model's own size | from the model | 35.24 N·m |
| Straightening torque at M1's size, by hand | $35.24 \times 1.117 \times 1.004$ | 39.52 N·m |
| Straightening torque at M1's size, from the model | | 39.51 N·m |
| Model ÷ measured | $39.51 \div 62.3$ | 0.634 |

The estimate by hand is a little high in bending, because at a right angle the bending muscles' fibres are not at their optimal length, and in M1's arm, with paths 0.4 % longer round fibres of the same length, they are a little further from it; in straightening the two agree to a hundredth. Made M1's size, the model bends the elbow with 0.99 of his strength and straightens it with a little under two thirds of it. These numbers are on the model of 23 December 2026 (issue I54), whose long head of biceps runs over the head of the humerus and not below it, and whose biceps tendons are set with the shoulder blade turning as a living one does: its fibres at a right angle are at 1.06 of their optimal length ([Stage 3](../muscle/whole-arm-1d.md)). Before that, they were on the model of own-mesh stage 11 (2 December 2026), which put the origins of the biceps's two heads and the triceps's long head on the shoulder blade where dissected shoulders have them ([Veeger and van der Helm 2024](../appendix/sources.md#veeger2024-4tu)). The long head's path was then 6 mm shorter with the arm at the side, and since its tendon was set so that its fibres have their measured length with the arm raised sideways, its fibres sat nearer their shortest at a right angle (0.91 of their optimal length, 0.97 before): bending fell from 69.80 N·m at the model's own size (1.000 of M1) to 67.00 N·m. Before that, the numbers were on the model of elbow round E4 (30 November 2026). E4 made the triceps wrap the olecranon on the ulna, so that its lever falls with flexion as measured ([Moment arms](../muscle/moment-arms.md)); at a right angle it is 19.7 to 20.5 mm, against 18.5 to 24.5 mm before, and straightening fell (from 40.11 N·m at the model's own size, 0.722 of M1). Own-mesh stage 4b put the muscles' attachments at the elbow where they were measured on the bone: three forearm extensors that bent the elbow at a right angle before (extensor carpi radialis brevis, extensor carpi ulnaris and extensor digitorum) then straightened it, and the long and lateral heads of triceps gained leverage ([Stage 3](../muscle/whole-arm-1d.md)), so bending fell and straightening rose. E2 moved the line of extensor carpi radialis brevis to the first point of its measured footprint, from which it bends the elbow a little, as it did in every cadaver arm whose muscles were replaced by strings ([Ettema et al. 1998](../appendix/sources.md#ettema1998)); bending rose a little and straightening fell a little. Under stage 4b the model at its own size bent with 68.87 N·m and straightened with 40.87 N·m (0.986 and 0.736 of M1). Before stage 4b the model at its own size bent with 71.72 N·m and straightened with 36.55 N·m, and made M1's size held 1.027 and 0.658 of his strength; before passive round M1 (28 November 2026), 68.24 and 35.55 N·m, 0.977 and 0.640.

A man pushing as hard as he can reaches about 0.96 of his muscles' full drive, his **voluntary activation**, and his opposing muscles work a little at the same time ([Arney et al. 2025](../appendix/sources.md#arney2025); [Stage 3](../muscle/whole-arm-1d.md)). The laboratory drives every muscle that turns the joint the tested way at that 0.96 and every other at rest, leaving the opposing muscles' work out. So its ratios are a little above what the model gives with that work counted. Driven as Holzbaur's men drove their muscles, the model holds 0.94 of their elbow bending and 0.70 of their straightening, on average over the five (0.90 of their bending before issue I54) ([Stage 3](../muscle/whole-arm-1d.md)).

## Try it

The laboratory scales the model to one of the ten people at a time and works out its strength in the six directions they were measured in, each in their posture: raising the arm sideways and pulling it down with the arm 60° out to the side; bending and straightening the elbow at 90° with the palm up; and bending the wrist towards the palm and back with the palm down ([Holzbaur et al. 2007, Methods](../appendix/sources.md#holzbaur2007mom)). The bars set the model beside the person; the plots set the model scaled to each person beside all ten. **Play** shows the ten people in turn.

<kenoma-lab name="fit-to-person"></kenoma-lab>

1. **Check the worked example.** The lab opens on M1. Every length is multiplied by 1.004, every optimal fibre length by 1, and every muscle volume and maximum isometric force by 1.117. Bending the elbow, the model holds 77.69 N·m against his 78.20 N·m, 0.994 times it (74.99 N·m, 0.959 times, before issue I54 led the long head of biceps over the head of the humerus).
2. **One man at a time.** Choose M2, M3, M4 and M5 in turn and read the six ratios. Before you do, predict which way the shoulder will be wrong. In every man the model raises the arm sideways with between 0.49 and 0.80 of his strength, and pulls it down with between 1.25 and 1.44 times his. The measuring arm held the man's arm, so what it felt is the moment at the shoulder's ball joint, and that is what the laboratory gives: a muscle that only turns the shoulder blade adds nothing to it ([The moving shoulder girdle](shoulder-girdle.md)). (Before 23 December 2026 the shoulder blade stood still, and the ranges were 0.61 to 1.00 and 1.22 to 1.40; 0.57 to 0.93 in raising before issue I54, when the long head of biceps ran below the head of the humerus and pulled the arm in; 0.55 to 0.90 and 1.10 to 1.27 before own-mesh stage 9 put the shoulder's muscles at their measured attachment sites; 1.17 to 1.35 before own-mesh stage 10 drew pectoralis major from its measured origins on the trunk; 0.60 to 0.97 and 1.13 to 1.30 before own-mesh stage 11 moved the origins of the biceps and the long head of triceps to their measured sites, from where the biceps pulls the arm in a little more near the side and the long head of triceps, which pulls a raised arm down, has more leverage).
3. **Predict, then check.** M4 is 5 cm taller than M1 and weighs the same. Will the model bend his elbow harder than M1's, and by how much? By hand, body mass times stature says by $1.778 \div 1.727 = 1.030$. The model holds 79.23 N·m for M4 against 77.69 N·m for M1, only 1.020 times as much: his fibres, the same length as M1's on longer paths, are further from their optimal length at a right angle. M4 held 82.10 N·m, M1 78.20 N·m.
4. **A woman of the same size.** Choose F5: 1.778 m and 72.6 kg, the same stature and body mass as M4. The model is the same as for M4, 79.23 N·m. She held 30.30 N·m, little more than a third of what M4 held, and the model is 2.61 times as strong as she is.
5. **Read the plots.** The model's points, one for each of the ten people, rise with body mass. At 72.6 kg there are two: M1's, and M4's and F5's together, a little higher. In bending, every woman's dot lies below the model's point for her, and two of the five men's, M1's and M4's, above. Stature and body mass together do not separate the people who are strong from the people who are not.
6. **Another rule.** Holzbaur's men suggested that muscle volume follows stature more closely than body mass. Set **Muscle volume grows with** to "stature cubed": each person gets the atlas man's build at their own stature. Choose M2, the man who weighs most for his height after M3. The model's bending strength falls from 1.328 of his to 1.089, and over the five men its mean falls from 1.129 to 0.999. The second rule gives every one of these men less muscle, because they are all heavier for their height than the atlas man.

## Check against measurement: five men, one at a time

The table gives the model's strength as a fraction of each man's measured strength, with the model scaled to his stature and body mass ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007mom)). A value of 1 would be a perfect match.

| Man | Stature, body mass | Shoulder: raising sideways | Shoulder: pulling down | Elbow: bending | Elbow: straightening | Wrist: bending toward the palm | Wrist: bending back |
|---|---|---|---|---|---|---|---|
| M1 | 1.727 m, 72.6 kg | 0.51 | 1.33 | 0.99 | 0.63 | 1.12 | 0.65 |
| M2 | 1.753 m, 83.9 kg | 0.80 | 1.39 | 1.33 | 0.80 | 1.12 | 0.83 |
| M3 | 1.753 m, 93.0 kg | 0.62 | 1.26 | 1.11 | 0.98 | 0.89 | 0.61 |
| M4 | 1.778 m, 72.6 kg | 0.49 | 1.25 | 0.97 | 0.59 | 1.17 | 0.96 |
| M5 | 1.880 m, 86.2 kg | 0.59 | 1.44 | 1.25 | 0.83 | 1.72 | 0.85 |
| Mean | | 0.60 | 1.33 | 1.13 | 0.77 | 1.20 | 0.78 |

**What the table shows.** Some errors have a direction that is the same in every man. In four of the six columns the model errs the same way for all five men: it raises the arm sideways, straightens the elbow and bends the wrist back too weakly, and pulls the arm down too strongly. Straightening was too weak for four of them until elbow round E4 gave the triceps a lever that falls with flexion; M3, the heaviest, was then 12 % stronger, and is now 2 % weaker. In the other two columns the men fall on both sides: in bending the wrist towards the palm M3 is stronger than the model, and in bending the elbow M1 and M4 are, by 1 and 3 %. Raising the arm sideways is the weakest of the six, three fifths of the men's strength on average (three quarters while the model's shoulder blade stood still). An error that points the same way for everyone is not a matter of how people differ. It is in the model, and the earlier chapters have found where: at the shoulder eleven of the 34 measured moment arms are more than 20 mm off with the shoulder blade still (ten before own-mesh stage 9 put the shoulder's muscles at their measured sites, twelve before own-mesh stage 10 drew pectoralis major from its measured origins); the long and lateral heads of triceps had a lever that did not change with the bend until elbow round E4; the side tendons of the wrist pull the wrong way ([Stage 3](../muscle/whole-arm-1d.md); [The arm, piece by piece](anatomy.md)). Scaling cannot remove such errors, because it treats every muscle alike.

**How much is left to scaling.** Down each column, the ratio still moves from man to man: by a factor of 1.4 in bending the elbow, 1.7 in straightening it and 1.9 in bending the wrist towards the palm. That is the part of each man's strength that his stature and body mass, put through the rule, do not account for. M1 and M4 weigh the same and differ by 5 cm, so the model makes M4 2.0 % stronger in bending the elbow; the men differ by 5 % in bending the elbow and 11 % in straightening it.

**Five women.** The same comparison for the five women of the study comes out differently. The model is a man's arm. Made each woman's size, it bends the elbow harder than every one of them, and straightens it about as hard as they do or harder (F2 aside, at 0.90), where for M1 and M4, the two men of F5's body mass, it bent about as hard as they did and straightened with three fifths to two thirds of their strength.

| Woman | Stature, body mass | Elbow: bending | Elbow: straightening |
|---|---|---|---|
| F1 | 1.575 m, 49.9 kg | 2.13 | 1.08 |
| F2 | 1.626 m, 49.9 kg | 1.46 | 0.90 |
| F3 | 1.626 m, 59.0 kg | 1.59 | 1.26 |
| F4 | 1.651 m, 52.2 kg | 1.67 | 1.16 |
| F5 | 1.778 m, 72.6 kg | 2.61 | 1.55 |

F5 and M4 have the same stature and the same body mass. M4 bent his elbow with 82.1 N·m and F5 with 30.3 N·m ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007mom)). No rule that uses only stature and body mass can give them different strengths. In the leg, the muscles of women and men of the same size differed in mass and cross-section by about 40 %, and in fibre length by about 10 % ([Son, Ward & Lieber 2024, Results](../appendix/sources.md#son2024)).

## What scaling cannot change

Some differences between people are differences of shape, and multiplying every length by one number does not touch them.

**Where muscles attach.** Murray and co-authors measured the bones of their ten cadaver arms, which came from people between five feet and six feet four inches tall, and asked which bone dimensions went with large moment arms ([Murray et al. 2002, Methods and Table 1](../appendix/sources.md#murray2002)). The length of the humerus accounted for at most 40 % of the differences in any muscle's largest moment arm, and for none of those of triceps. What did predict a muscle's largest moment arm was the distance from the elbow's axis to its nearer attachment, which within single arms accounted for 93 % to 99 % of the differences between muscles ([Murray et al. 2002, Results and Fig. 2](../appendix/sources.md#murray2002)). A person with long bones does not necessarily have long levers.

The model's brachioradialis and biceps show what that means for scaling. The atlas drew the origin of brachioradialis much nearer the elbow's axis than any measured arm had it, and its largest moment arm was 52 mm, below the smallest measured, 70 mm; no single stature could have brought it into range without carrying biceps out of its own. So its origin is placed instead where Murray's law puts it ([The arm, piece by piece](anatomy.md)). At the atlas man's size its largest moment arm is now 76.9 mm, inside the measured 70 to 90 mm, and those of the two heads of biceps are 48.3 and 48.5 mm, inside 42 to 54 mm (46.1 and 46.3 mm until own-mesh stage 4b put the biceps's insertion where it was measured on the radius). Scaling multiplies all three by the same factor, so it keeps them inside only between $70 \div 76.9 = 0.911$ and $54 \div 48.5 = 1.113$ times the atlas man's stature: from 1.57 m to 1.91 m. Outside that band one of them leaves its range, whatever the person's own anatomy, because the ratio between them is the atlas man's. Moving an attachment changes that ratio; scaling cannot.

**Proportions inside the limb.** Two men of the volume study, M1 and M2, differed in stature by 2.6 cm; M1's humerus was 35.1 cm long and M2's 31.5 cm ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007vol)). Scaled by stature, the model gives M2 the longer upper arm. And the shares of the muscles inside the arm are fixed. [What a muscle is](../muscle/anatomy.md) found the atlas man's brachialis at 45 % of his biceps, where measured people have the two the same size on average. The model gives each of the main elbow muscles, biceps, brachialis, brachioradialis, pronator teres and triceps, its measured share of their combined volume, the mean of ten young adults ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)), so its biceps and brachialis are about the same size; every other muscle keeps the atlas man's share. Scaling leaves those shares as they are for everyone.

**Fibre lengths.** They are not scaled, and that is what measurement supports; but they are not the person's either. They are the atlas arm's, taken from published tables of other people's arms ([The arm, piece by piece](anatomy.md)), and between people they differ by far more than size would explain.

**The joints.** The joint surfaces of [Stage 4](../joints/real-elbow.md) were fitted to the atlas humerus and the surfaces of the forearm bones built as their mates, and its ligaments were placed on the atlas bones from measurements of other people. The rule of this chapter scales the arm of Stage 3; it does not scale the real elbow at all. The fit describes one constructed man at his own size.

## Closing the gap

A model of one particular person has to be built from that person, not scaled to them. The measurements that would do it are the ones the studies above made: the lengths of the person's own bones, which set the segments; the volume of each of their muscles, from magnetic resonance images, which sets each muscle's force; the places their muscles attach, which set the moment arms; and the length of their fibres, from imaging, since no formula from their size gives it. Holzbaur's results say which matters most for strength: the muscle volumes, which accounted for most of the differences in strength between the ten people where stature and body mass did not. Scaling by stature and body mass is what is left when none of these is known. It gives the right order of size and nothing that belongs to the person.

## What this model leaves out

[What the model leaves out](limits.md) gathers everything this part has found. For fitting to a person:

- **The person's own shape.** Attachments, bone proportions and the share of each muscle in the whole are the atlas man's at every size.
- **Sex and build.** A man and a woman of the same stature and body mass get the same model.
- **Muscle volume from anything but body mass.** The other rule tried here, stature cubed, does no better for the five men; the faster growth of muscle with body mass measured in the leg is not tried.
- **Fibre lengths of one's own.** Optimal fibre lengths come from published tables of other people's arms and are the same at every size; the evidence that size does not change them comes mostly from the leg.
- **A measured rule for tendons.** Tendon slack lengths take up the growth of the path by a derived rule, not a measured one.
- **The real elbow.** Its surfaces, cartilage and ligaments are not scaled.

## Summary

- Scaling the arm to a person multiplies every length fixed to the bones, and so every path length and moment arm, by the stature ratio, and every mass, muscle volume included, by the body-mass ratio. Optimal fibre lengths are left unchanged, because in 34 legs, and in 10 arms for all but two muscles, they did not follow body size; tendons take up the growth of the path.
- Maximum isometric force then grows with body mass, moment arms with stature, and a muscle's torque, near the pose where its fibres are at optimal length, with body mass times stature; elsewhere by less, because the same fibres travel further along their force–length curve.
- A muscle's torque is its volume times the ratio of its moment arm to its fibre length, times factors of the pose. Scaling multiplies the volume by the body-mass ratio and the ratio by the stature ratio.
- Scaled to each of five men with the muscles that pull the tested way at the voluntary ceiling of 0.96, the model errs the same way for all of them in three of six directions, by the same errors found at the model's own size; the man-to-man spread that remains reaches a factor of 1.9. Scaled to five women, it bends the elbow harder than any of them.
- One rule from stature and body mass cannot tell a man from a woman of the same size, whose elbow strengths differed by a factor of 2.7.

**Next:** [One muscle, many people](shape-variation.md) asks how a muscle's own shape differs from person to person.
