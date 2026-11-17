# Fitting the arm to a person

**The question.** The arm model is one man's arm. How is it made to stand for someone of another size, what does that rest on, and how far can the result be trusted for any one person?

Wherever the size of the people measured was recorded, this book has made the model their size before comparing its strength with theirs, because a larger person is expected to be stronger. That step is easy to take for granted. It has a rule behind it, the rule has assumptions behind it, and the assumptions can be checked: one study measured both the size and the strength of ten people one by one. This chapter takes the rule apart and sets it beside each of them.

By the end you will be able to scale the model to a person by hand, say which of its numbers scaling changes and which it cannot, and judge from the comparisons how close a scaled model is likely to come to one person's strength.

## What scaling changes

[Scaling a skeleton to a person](../skeleton/scaling.md) scaled the segments of a limb from a person's stature and body mass: lengths with stature, masses with body mass. The arm model is scaled the same way, and the rule is carried on to the muscles. Two numbers describe the person against the atlas man, who is 1.72 m and 65 kg ([Stage 3](../muscle/whole-arm-1d.md)):

- The **stature ratio**, $\lambda$ (the Greek letter lambda), is the person's stature divided by the atlas man's.
- The **body-mass ratio**, $\mu$ (the Greek letter mu), is the person's body mass divided by the atlas man's.

Proportional scaling multiplies by these two numbers and nothing else.

| What | Multiplied by | Why |
|---|---|---|
| Every length of the skeleton: segments, joint centres, landmarks | $\lambda$ | a taller person is taken to be the same shape, only larger |
| Every point of every muscle path, every wrapping radius | $\lambda$ | the paths are fixed to the bones |
| Every optimal fibre length and tendon slack length | $\lambda$ | so that fibre and tendon keep their share of the path |
| Every mass | $\mu$ | a heavier person is taken to carry the extra mass in the same proportions |
| Every muscle's volume | $\mu$ | muscle is part of that mass |
| Every rotational inertia | $\mu\lambda^2$ | a mass times a length squared |

Nothing else changes. Where a muscle starts and ends, what it bends round and which side of a joint it passes are all the atlas man's, at a new size.

## From the rule to strength

What does this do to the torque a muscle can give? Follow it one quantity at a time.

**Step 1: the force.** [What a muscle is](../muscle/anatomy.md) gave the maximum isometric force as specific tension times volume over optimal fibre length, $F_0 = \sigma_0 V / l_0$. The specific tension $\sigma_0$ is one fixed number. The volume is multiplied by $\mu$ and the fibre length by $\lambda$:

$$ F_0 \;\to\; \sigma_0 \frac{\mu V}{\lambda l_0} = \frac{\mu}{\lambda} F_0 $$

In words: **the maximum isometric force grows with body mass and shrinks with stature.** A taller person of the same mass has the same muscle spread along longer fibres, and so fewer fibres side by side.

**Step 2: the fibre length in a pose.** The path length and the tendon slack length are both multiplied by $\lambda$, so the fibres' share of the path, their length divided by their optimal length, is the same as before at the same joint angles. The force–length factor $f_l$ and the passive factor $f_p$ do not change. Neither does the pennation angle, which is an angle.

**Step 3: the moment arm.** A moment arm is the rate at which a path's length changes as the joint turns ([Leverage](../muscle/moment-arms.md)), a length per radian. It is multiplied by $\lambda$: $r \to \lambda r$.

**Step 4: the torque.** Torque is force times moment arm:

$$ \tau = F_0\,(f_l + f_p)\,r \;\to\; \frac{\mu}{\lambda} F_0\,(f_l + f_p)\,\lambda r = \mu\,\tau $$

In words: **scaled in proportion, every muscle's torque, and so every joint's strength, is multiplied by the body-mass ratio, and stature drops out.**

The same result can be written another way. Put $F_0 = \sigma_0 V / l_0$ into $\tau = F_0 (f_l + f_p) r$:

$$ \tau = \sigma_0 \, V \, (f_l + f_p) \, \frac{r}{l_0} $$

In words: a muscle's torque is its volume times a ratio of two of its lengths, the moment arm over the fibre length, times factors that depend only on the pose. Proportional scaling multiplies the volume and leaves the ratio alone. Everything a scaled model can say about a person's strength therefore comes from one assumption, that muscle volume follows body mass. The ratio $r/l_0$, which says how much leverage each muscle buys with each centimetre of fibre, stays the atlas man's for everyone.

## What the rule rests on

Holzbaur and co-authors measured, by magnetic resonance imaging, the volumes of 32 muscles of the arm in ten young adults, five women and five men, from 1.58 to 1.88 m tall and from 50 to 93 kg ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007vol)). Their findings bear on the rule in two ways.

**Proportions hold.** The total volume of arm muscle ranged from 1,427 to 4,426 cm³, a factor of three. But each muscle kept nearly the same share of that total: the mean share of each muscle, times a person's total, accounted on average for 85 % of the differences in that muscle's volume between people ([Holzbaur et al. 2007, Abstract and Results, p. 745](../appendix/sources.md#holzbaur2007vol)). That is the part of the rule that says all muscles grow together, and it is well supported. The **share of the variation explained**, written $r^2$, is how much of the spread of one measured quantity a fitted line through another accounts for: 1 means all of it, 0 none.

**The size of the total is less certain.** Among the five men, stature accounted for 77 % of the differences in total muscle volume and body weight for only 40 % ([Holzbaur et al. 2007, Discussion, p. 748](../appendix/sources.md#holzbaur2007vol)). Five people make a weak test, and the authors print no equation for either relation. But on their evidence body mass, which the rule uses, is the poorer of the two guides.

**Volume predicts strength.** The same ten people had their strength measured, in six directions at the shoulder, the elbow and the wrist ([Holzbaur et al. 2007, Methods and Table 1](../appendix/sources.md#holzbaur2007mom)). The volume of the muscles that turn a joint one way accounted for 83 % of the differences in elbow bending strength between them, 76 % in elbow straightening, 90 % and 95 % at the shoulder and 68 % at the wrist ([Holzbaur et al. 2007, Results](../appendix/sources.md#holzbaur2007mom)). That is the formula above at work: strength follows volume. The weak link is from body mass to volume, not from volume to strength.

## A worked example

The first man of that study, M1, was 1.727 m tall and weighed 72.6 kg. With the elbow at a right angle, the upper arm hanging and the palm up, he held 78.2 N·m bending the elbow and 62.3 N·m straightening it ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007mom)). How strong is the model made his size?

| Quantity | Calculation | Result |
|---|---|---|
| Stature ratio, $\lambda$ | $1.727 \div 1.72$ | 1.004 |
| Body-mass ratio, $\mu$ | $72.6 \div 65$ | 1.117 |
| Maximum isometric force, every muscle | $\mu \div \lambda = 1.117 \div 1.004$ | × 1.112 |
| Moment arm, every muscle | $\lambda$ | × 1.004 |
| Bending torque at the model's own size | from the model | 55.92 N·m |
| Bending torque at M1's size | $55.92 \times 1.117$ | 62.46 N·m |
| Model ÷ measured | $62.46 \div 78.2$ | 0.799 |
| Straightening torque at the model's own size | from the model | 29.67 N·m |
| Straightening torque at M1's size | $29.67 \times 1.117$ | 33.13 N·m |
| Model ÷ measured | $33.13 \div 62.3$ | 0.532 |

Made M1's size, the model bends the elbow with eight tenths of his strength and straightens it with a little over half.

## Try it

The laboratory scales the model to one of the ten people at a time and works out its strength in the six directions they were measured in, each in their posture: raising the arm sideways and pulling it down with the arm 60° out to the side; bending and straightening the elbow at 90° with the palm up; and bending the wrist towards the palm and back with the palm down ([Holzbaur et al. 2007, Methods](../appendix/sources.md#holzbaur2007mom)). The bars set the model beside the person; the plots set the model scaled to each person beside all ten. **Play** shows the ten people in turn.

<kenoma-lab name="fit-to-person"></kenoma-lab>

1. **Check the worked example.** The lab opens on M1. Every length is multiplied by 1.004, every muscle volume by 1.117 and every maximum isometric force by 1.112. Bending the elbow, the model holds 62.46 N·m against his 78.20 N·m, 0.799 of it.
2. **One man at a time.** Choose M2, M3, M4 and M5 in turn and read the six ratios. Before you do, predict which way the shoulder will be wrong. In every man the model raises the arm sideways with between 0.33 and 0.54 of his strength, and pulls it down with more than his.
3. **Predict, then check.** M4 is 5 cm taller than M1 and weighs the same. Will the model bend his elbow harder or less hard than M1's? Neither: it holds 62.46 N·m for both, because stature drops out. M4 held 82.10 N·m, M1 78.20 N·m.
4. **A woman of the same size.** Choose F5: 1.778 m and 72.6 kg, the same stature and body mass as M4. The model is the same as for M4, 62.46 N·m. She held 30.30 N·m, little more than a third of what M4 held, and the model is 2.06 times as strong as she is.
5. **Read the plots.** The line is the model scaled to each of the ten people; it rises straight with body mass. The men's dots lie above it and the women's below. Body mass alone does not separate the people who are strong from the people who are not.
6. **Another rule.** Holzbaur's men suggested that muscle volume follows stature more closely than body mass. Set **Muscle volume grows with** to "stature cubed": each person gets the atlas man's build at their own stature. Choose M2, the man who weighs most for his height after M3. The model's bending strength falls from 1.057 of his to 0.867, and over the five men its mean falls from 0.889 to 0.786. For these men the second rule is worse: they are all heavier for their height than the atlas man.

## Check against measurement: five men, one at a time

The table gives the model's strength as a fraction of each man's measured strength, with the model scaled to his stature and body mass ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007mom)). A value of 1 would be a perfect match.

| Man | Stature, body mass | Shoulder: raising sideways | Shoulder: pulling down | Elbow: bending | Elbow: straightening | Wrist: bending toward the palm | Wrist: bending back |
|---|---|---|---|---|---|---|---|
| M1 | 1.727 m, 72.6 kg | 0.35 | 1.28 | 0.80 | 0.53 | 0.94 | 0.58 |
| M2 | 1.753 m, 83.9 kg | 0.54 | 1.32 | 1.06 | 0.66 | 0.93 | 0.73 |
| M3 | 1.753 m, 93.0 kg | 0.42 | 1.19 | 0.88 | 0.81 | 0.73 | 0.54 |
| M4 | 1.778 m, 72.6 kg | 0.33 | 1.17 | 0.76 | 0.48 | 0.95 | 0.83 |
| M5 | 1.880 m, 86.2 kg | 0.38 | 1.29 | 0.95 | 0.64 | 1.34 | 0.70 |
| Mean | | 0.40 | 1.25 | 0.89 | 0.63 | 0.98 | 0.67 |

**What the table shows.** The errors have a direction, and it is nearly the same in every man. In four of the six columns the model is too weak for all five men or too strong for all five; in bending the wrist towards the palm one man, M5, falls on the other side, and in bending the elbow one man, M2, does. An error that points the same way for everyone is not a matter of how people differ. It is in the model, and the earlier chapters have found where: the atlas deltoid is small and its front part has little leverage for raising the arm sideways at that height, while the atlas pectoralis major is large; the triceps' leverage hardly changes with the bend; the side tendons of the wrist pull the wrong way ([Stage 3](../muscle/whole-arm-1d.md); [The arm, piece by piece](anatomy.md)). Scaling cannot remove such errors, because it multiplies every muscle by the same number.

**How much is left to scaling.** Down each column, the ratio still moves from man to man: by a factor of 1.4 in bending the elbow, 1.7 in straightening it and 1.8 in bending the wrist towards the palm. That is the part of each man's strength that his stature and body mass, put through the rule, do not account for. M1 and M4 weigh the same, so the model gives them the same strength, and they differ by 5 % in bending the elbow and 11 % in straightening it.

**Five women.** The same comparison for the five women of the study comes out differently. The model is a man's arm. Made each woman's size, it bends the elbow harder than every one of them, and straightens it about as hard as they do, where for every man but M2 it was too weak at both.

| Woman | Stature, body mass | Elbow: bending | Elbow: straightening |
|---|---|---|---|
| F1 | 1.575 m, 49.9 kg | 1.83 | 0.99 |
| F2 | 1.626 m, 49.9 kg | 1.22 | 0.80 |
| F3 | 1.626 m, 59.0 kg | 1.34 | 1.12 |
| F4 | 1.651 m, 52.2 kg | 1.39 | 1.01 |
| F5 | 1.778 m, 72.6 kg | 2.06 | 1.26 |

F5 and M4 have the same stature and the same body mass. M4 bent his elbow with 82.1 N·m and F5 with 30.3 N·m ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007mom)). No rule that uses only stature and body mass can give them different strengths.

## What proportional scaling cannot change

Some differences between people are differences of shape, and multiplying every length by one number does not touch them.

**Where muscles attach.** Murray and co-authors measured the bones of their ten cadaver arms, which came from people between five feet and six feet four inches tall, and asked which bone dimensions went with large moment arms ([Murray et al. 2002, Methods and Table 1](../appendix/sources.md#murray2002)). The length of the humerus accounted for at most 40 % of the differences in any muscle's largest moment arm, and for none of those of triceps. What did predict a muscle's largest moment arm was the distance from the elbow's axis to its nearer attachment, which within single arms accounted for 93 % to 99 % of the differences between muscles ([Murray et al. 2002, Results and Fig. 2](../appendix/sources.md#murray2002)). A person with long bones does not necessarily have long levers.

The model's brachioradialis shows what that means for scaling. Its largest moment arm is 52.0 mm, where the smallest measured arm had 70 mm ([The arm, piece by piece](anatomy.md)). To bring it up to 70 mm by scaling, every length would have to be multiplied by $70 \div 52.0 = 1.35$: a stature of 2.31 m. At that size the two heads of biceps would have largest moment arms of 61.8 and 62.0 mm, beyond the largest measured, 54 mm. No single stature puts both muscles inside the measured range, because their ratio is the atlas man's.

**Proportions inside the limb.** Two men of the volume study, M1 and M2, differed in stature by 2.6 cm; M1's humerus was 35.1 cm long and M2's 31.5 cm ([Holzbaur et al. 2007, Table 1](../appendix/sources.md#holzbaur2007vol)). Scaled by stature, the model gives M2 the longer upper arm. And the shares of the muscles inside the arm are the atlas man's: [What a muscle is](../muscle/anatomy.md) found his brachialis at 45 % of his biceps, where measured people have the two the same size on average. Scaling leaves that at 45 % for everyone.

**The joints.** The joint surfaces of [Stage 4](../joints/real-elbow.md) were fitted to the atlas humerus and the surfaces of the forearm bones built as their mates, and its ligaments were placed on the atlas bones from measurements of other people. The rule of this chapter scales the arm of Stage 3; it does not scale the real elbow at all. The fit describes one constructed man at his own size.

## Closing the gap

A model of one particular person has to be built from that person, not scaled to them. The measurements that would do it are the ones the studies above made: the lengths of the person's own bones, which set the segments; the volume of each of their muscles, from magnetic resonance images, which sets each muscle's force; and the places their muscles attach, which set the moment arms. Holzbaur's results say which matters most for strength: the muscle volumes, which accounted for most of the differences in strength between the ten people where stature and body mass did not. Scaling by stature and body mass is what is left when none of these is known. It gives the right order of size and nothing that belongs to the person.

## What this model leaves out

[What the model leaves out](limits.md) gathers everything this part has found. For fitting to a person:

- **The person's own shape.** Attachments, bone proportions and the share of each muscle in the whole are the atlas man's at every size.
- **Sex and build.** A man and a woman of the same stature and body mass get the same model.
- **Muscle volume from anything but body mass.** The other rule tried here, stature cubed, does no better for the five men.
- **The real elbow.** Its surfaces, cartilage and ligaments are not scaled.
- **Fibre lengths of one's own.** Optimal fibre lengths come from a published table of other people's arms and are scaled with stature.

## Summary

- Proportional scaling multiplies every length by the stature ratio and every mass, muscle volume included, by the body-mass ratio. Maximum isometric force then grows as body mass over stature, moment arms as stature, and a joint's strength as body mass alone.
- A muscle's torque is its volume times the ratio of its moment arm to its fibre length, times factors of the pose. Scaling changes the volume and never the ratio.
- Measured arms support the idea that all muscles grow together, but in five men total muscle volume followed stature more closely than body mass, and attachments, not bone length, set the moment arms.
- Scaled to each of five men, the model is too weak for all of them or too strong for all of them in four of six directions, by the same errors found at the model's own size; the man-to-man spread that remains reaches a factor of 1.8. Scaled to five women, it bends the elbow harder than any of them.
- One rule from stature and body mass cannot tell a man from a woman of the same size, whose elbow strengths differed by a factor of 2.7.

**Next:** [What the model leaves out](limits.md) sorts every part of the model by how far it can be trusted.
