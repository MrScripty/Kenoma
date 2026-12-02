# Where the numbers come from

**The question.** Every value in the model was measured in someone, worked out from something measured, or chosen. How does a published study become a value in the model, or a test the model must pass, and how do you tell which kind each number is?

The earlier chapters of this part ask how close the simulator comes to the answer of its own equations. This chapter asks how close those equations' inputs come to real arms. The two questions are separate. A solver can be exact and its answer still be wrong, because a fibre length came from one specimen or a test compared the model with a study that loaded its arms differently.

The project answers this with a few rules, applied the same way to every value. This chapter states them and shows each one at work in a real decision from the model's reports. By the end you will be able to say what a number's label means, how several studies are combined into one value, when they must not be combined, how far a model value lies from a measurement in standard deviations, and why the project will not choose a value just because it makes a test pass.

## Three labels

Every number in the model and its reports carries one of three labels.

- **Measured.** Someone observed it in people or tissue, and the model uses it as reported, perhaps converted to other units. The relaxed elbow's stiffness in 19 adults, 0.96 ± 0.40 N·m per radian, is measured ([Wiegner & Watts 1986](../appendix/sources.md#wiegner1986)).
- **Derived.** It was worked out from measured values by a stated calculation, sometimes with a stated assumption. A mean pooled over two studies is derived. So is a curve fitted to two measured points.
- **Judged.** No measurement settles it, so someone chose it and wrote down why. Deciding that a leg muscle may stand in for an arm muscle is a judgement.

One research round on the relaxed elbow (R29a) shows all three side by side:

- Measured: the stiffness target, the capsule's thickness, and the two points of a passive force curve measured in a living leg muscle ([Persad et al. 2021](../appendix/sources.md#persad2021)).
- Derived: the curve fitted to those two points, and the stiffness the model would have under it.
- Judged: that the thigh's gracilis may stand for the arm's muscles at all.

A fourth kind of number is kept apart from all three: the **calibrated value**, set so that the model reproduces one named measurement. Its section is near the end of this chapter, and [What the model leaves out](../arm/limits.md) lists the arm's calibrated values.

**Why label every value.** A label tells you how much an answer can be trusted. A result that rests on measured inputs can be wrong because people differ. A result that rests on a judgement can be wrong because the judgement was. The label also tells the next round of work where to look first, since judged values are the first candidates to replace with measurements.

The labels live in the **parameter register**, `models/arm/register/`. It has one entry for every number in the model's specification files. Each entry gives the value, every study in the registry that measured the same quantity, whom each study measured and how, and the rule that turned them into the value. The book's source check (`tools/book/sources.py check`) fails when a number in a specification has no register entry, or when the two disagree. When the evidence argues against a value already in the model, the register records a **finding** and leaves the value alone. A finding states what the sources say, by how much they disagree, and what value the evidence would support. A later modelling round decides whether to act on it.

## A default is the mean of what was measured

A study of many people gives a distribution: a mean and a spread. The model's default, the value it uses unless an option changes it, is the **mean** of that distribution. The default is not the value of one convenient specimen, and not whichever value makes the model behave best.

That rule has changed the model more than once.

- **Pronator teres.** Its optimal fibre length was 4.9 cm, which is the value of one specimen from one series ([Murray et al. 2000](../appendix/sources.md#murray2000), through [Holzbaur et al. 2005](../appendix/sources.md#holzbaur2005)). Pooled over every series that scaled its fibres to a measured sarcomere length, 39 specimens in all, it is 6.00 cm. That is the default now (R26b).
- **Extensor carpi radialis longus.** The same thing happened here. 8.1 cm came from the one specimen whose bones had been digitised, where that series' mean, rescaled to the model's standard sarcomere, is 8.87 cm. Pooled with the other series it is 8.93 cm (R26a).
- **How far the wrist tilts towards the little finger.** The limit was 28.3°, from one series. Three series of living young adults, 582 people, give 39.9° when each person counts once, so the limit became 40° (the register's finding `wrist-ulnar-deviation-low`).

**Who was measured.** With every value the project records the subjects: how many, their sex, age and size, and the method. These are the **subject metadata**. The ulnar-deviation limit, for example, records 582 living adults of 18 to 49 years, Greek, Omani and Korean, measured with a goniometer. The records are in `reference/measurements/subjects/` and in each register entry ([Data and model files](../appendix/data.md)).

The model does not use them yet. It is one composite arm, built from the best-informed mean of each quantity. The metadata are kept so that the model can later be fitted to a particular person, or to a group such as older women, without going back to the papers.

## Pooling studies

When two or more studies measured the same quantity in the same way, they are combined. Two numbers come out.

The **subject-weighted mean** counts each study's mean once for each person it measured:

$$\bar x = \frac{n_1 \bar x_1 + n_2 \bar x_2 + \dots}{n_1 + n_2 + \dots}.$$

The **pooled standard deviation** is the spread of all the subjects together about that common mean. It counts the spread inside each study and also the gaps between the studies' means:

$$s^2 = \frac{\sum_i (n_i - 1)\, s_i^2 + \sum_i n_i\, (\bar x_i - \bar x)^2}{N - 1},$$

where $N$ is the total number of subjects. In words: add up each study's squared spread, weighted by its subjects less one. Add each study's squared distance from the common mean, weighted by its subjects. Divide by one fewer than the total and take the square root. If two studies disagree, the pooled spread widens to show it.

### A worked example: the relaxed elbow's stiffness

Two studies measured how stiff a relaxed elbow is about the angle where it rests. Both had their subjects relaxed, with muscle activity watched, the arm moved slowly and the upper arm horizontal at shoulder height.

| Study | Subjects | Stiffness (N·m per radian) |
|---|---|---|
| [Wiegner & Watts 1986](../appendix/sources.md#wiegner1986) | 19 adults (11 men, 8 women, 20–78 years) | 0.96 ± 0.40 |
| [Howell et al. 1993](../appendix/sources.md#howell1993) | 13 adults (6 men, 7 women, 22–32 years) | 1.20 ± 0.17 |

**The mean.** $(19 \times 0.96 + 13 \times 1.20) / 32 = (18.24 + 15.60)/32 = 1.06$.

**The spread.** Inside the studies: $18 \times 0.40^2 + 12 \times 0.17^2 = 2.88 + 0.35 = 3.23$. Between them: $19 \times (0.96 - 1.06)^2 + 13 \times (1.20 - 1.06)^2 = 0.18 + 0.26 = 0.44$. So $s = \sqrt{(3.23 + 0.44)/31} = 0.34$.

The pooled target is **1.06 ± 0.34 N·m per radian, 32 adults**, R29a's figure. Pooling here does not loosen the test. A test that asks for the model within two standard deviations had the window 0.16 to 1.76 with the first study alone. Pooled, the window is 0.37 to 1.75, which is narrower.

A third study agrees, 0.97 ± 0.46 in nine men ([Wu et al. 2018](../appendix/sources.md#wu2018catch)), but it is printed beside the test, not pooled. Its slope is a tangent at one angle, not a slope across the range, and its caption may give a standard error rather than a standard deviation. On 28 November 2026 the pooled target was still a proposal, and the model's test compared with the first study alone.

### When studies may be pooled

Studies may be pooled only if they measured **like for like**: the same quantity, by protocols that hold and load the body the same way, as the model's test does. Where a study's protocol differs, it is printed beside the test as a **printed reference**, and it is neither pooled nor tested against.

**The index finger pushed sideways.** Three studies measured how hard the index finger can push away from the middle finger (hand round H2g):

| | [Tracy et al. 2015](../appendix/sources.md#tracy2015) | [Cho et al. 2026](../appendix/sources.md#cho2026himdna) | [Sars et al. 2018](../appendix/sources.md#sars2018) |
|---|---|---|---|
| Subjects | 27 (12 men, 15 women), 18–30 years | 48 (21 men, 27 women), 20–39 years | 51 (26 men, 25 women), 19–77 years |
| How the hand was held | finger strapped to a brace, other fingers held | palm on a plate, back of the hand strapped | not held: the subject holds the meter |
| Force | 41.0 (12.7) N | men 23.4 (6.4), women 15.3 (3.8) N | pooled 37.6 (10.7) N |

The model's test holds the hand fixed and lets only the index finger's own joints and muscles act. Tracy's and Cho's subjects were held the same way, so they are pooled: **26.8 (14.1) N, 75 people**. Sars's subjects held the meter themselves, so the push went through their own grip. That study is printed, not pooled. The model gives 21.7 N, 0.37 standard deviations below the pooled mean, and passes (hand round H2j; 22.3 N, 0.32 below, in hand round H2g). Against Sars's mean it sat 1.50 below in H2g.

Some differences remain inside the pooled target, and they are recorded, not corrected. Tracy tested the non-dominant hand, and Cho does not say which hand. The forearms were turned differently. No author explains why Cho's forces are about half the others'. The pooled spread carries the two studies' difference; it is not a loosening of either.

**The elbow's capsule.** The front of the elbow's joint capsule has two measured thicknesses: 1.3 ± 0.4 mm by micro-CT in 20 elbows ([Fukai et al. 2022](../appendix/sources.md#fukai2022)), and 0.6 ± 0.2 mm under the microscope in 7 elbows ([Cohen et al. 2007](../appendix/sources.md#cohen2007)). Both studies measured the front of the capsule, both in preserved cadaver tissue, and neither method is known to be the better. Embedding in paraffin shrinks tissue. A coarse scan of a flattened capsule may err either way. So they are like for like, and their pooled thickness, by the formula above, is **1.12 ± 0.47 mm over 27 elbows**. This was proposed by joint round 19 and R29a, and passive round M1 adopted it on 28 November 2026.

**A rule for thin evidence, labelled judged.** Fibre lengths of the forearm's muscles come from several cadaver series of very different sizes. Two of them are single elderly donors, aged 87 and 104. R26a set a rule. A value moves only where a second series of at least five specimens joins Lieber's, the series the model's table was built on. Where only the two single donors join it, the pooled mean is reported but not applied. So palmaris longus keeps 6.4 cm, though the full pool gives 6.70 cm. No measurement says what the threshold should be, so the rule is labelled **judged** in the register. It was confirmed for the next round (R26b) and used there.

## Comparing like with like

A comparison with a measurement means something only if the model is set up, loaded and read the way the measured arms were. When a comparison turns out to be unlike, it is **replaced** with one that is like for like. It is never loosened. Widening a band until the model fits would leave a test that cannot fail, and so tells nothing.

Four cases show what replacing a test means.

**The radial share, restated as a statics check** (research round R21d, joint round 9). Test T4 asked what share of a load along the forearm passes through the head of the radius rather than the ulna, and wanted 50 to 60 %. For six rounds the model's mean stayed near 36 to 41 %. R21d found that T4's own conditions explain this. The forearm was free to tip sideways, and the load ran along a line 14.9 mm towards the inner side of the capitellum's centre. With the tilt free and the ligaments slack, the share is set by the lever rule alone. With the ulna's force in the middle of its notch the share is 30.5 %, and even with it at the notch's far end it is at most 55.6 %. The measured studies had not left the tilt free: one potted both bones and held all six freedoms, and others set the alignment and saw the share move from 7 % to 88–93 % with it. So T4 became what it is, a check of the statics with the derived band 30.5 to 55.6 %, which the model passes at 36.5 %. The measured bands moved to new tests that copy each study's rig. The copy of Kahmann's rig, for example, is tested against 57.2 ± 18.2 %, or 39.0 to 75.4 % for one elbow ([Kahmann et al. 2023](../appendix/sources.md#kahmann2023)).

**The wrist's joint spaces on CT** (joint rounds 18 and 19). The model's wrist bones were seated against the joint spaces of three living wrists traced on CT ([Andreassen et al. 2026, data](../appendix/sources.md#andreassen2026data)). Joint round 18 found that a CT surface reads a joint space narrower than the cartilage that fills it. In nine donated elbows the space between ulna and humerus reads 1.50 ± 0.23 mm on CT, where about 2.3 mm of cartilage was measured, and the reading moves by 0.8 mm with the brightness threshold chosen. The model's bones are drawn surfaces, with no brightness to threshold, so the model cannot be read by the CT's own rule. Joint round 19 corrected the CT instead, joint by joint. Each bias is the cartilage measured on both facing bones less the CT's space, and it runs from +0.42 to +1.30 mm. Against the corrected targets the built model's misfit rises from 22.4 to 318.5. Only 3 of its 18 spaces lie inside the corrected windows, where 14 lay inside the raw ones. The carpus could be re-seated to meet them, but only by moving its bones up to 4.5 mm, and that is the owner's decision ([The wrist as two rows of bones](../arm/carpus.md)).

**The ulnar nerve in an opened bed** (the neurovascular rounds). A cadaver study measured how much the ulnar nerve stretches between the arcade of Struthers, above the elbow, and the entrance of the cubital tunnel at the elbow, as the elbow bends from straight to 90°: 9.3 ± 2.6 % in seven fresh-frozen arms ([Mihata et al. 2025](../appendix/sources.md#mihata2025)). Its methods say that the nerve was exposed by dissection along the intermuscular septum. The like-for-like model therefore opens the nerve's bed over that stretch, and since neurovascular round 3 it also takes the paper's posture, the forearm turned fully palm up and the wrist fully bent back. So set up, the model's nerve stretched 6.39 %, below the band, and the test failed; with the bed intact it would have given 7.03 % and passed. The failing version was the one kept ([Nerves that slide](../arm/nerves.md)). The round then found why it failed: both ends of the measured stretch were carried by the humerus in the model, so the nerve's bed between them did not lengthen at all as the elbow bent, and the shortfall lay in the nerve's path behind the elbow, not in its bed. Neurovascular round 4 changed the path, not the band: the nerve now turns from the groove behind the medial epicondyle, and the tunnel is its roof between the epicondyle and the olecranon. The same test gives 6.84 % and passes.

**How the elbow's flexors share a load** (research lane R35a, lane LS1). The tissue curl's brachialis worked 1.62 times as hard as the long head of biceps, where nine people holding a load with the palm up worked them at 0.85 ([Naito et al. 1998](../appendix/sources.md#naito1998)). But the curl held 2 kg at 110° with the forearm's turn held by a support, and the people held a cord's pull at 90° with the shoulder flexed and their forearm held by their own muscles. Lane LS1 replaced the comparison with four tests in the people's own posture and load, the forearm left to its muscles. They fail too, by less: brachialis at 1.34 times the long head against a window of 0.30 to 1.20. The like-for-like test also showed which part of the old gap came from the unlike setup: holding the forearm's turn alone takes brachioradialis's share from 0.48 to 1.02 of the long head's ([Many muscles, one joint](../muscle/load-sharing.md#tested-like-for-like-lane-ls1)).

**Unlike in the other direction.** The same rule removes false failures. The model's finger flexor once looked 1.4 standard deviations too thick against a study of living arms ([Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007vol)). R26a found that the study divided each muscle's volume by an estimated fibre length, not a measured one, so the gap compared unlike quantities. So the 1.4 is not evidence that the fibres should be longer.

**The grip's squeeze, against a cadaver pull** (hand round H2t). The default hand's long finger flexors were held to a band of 1.5 to 3.9 N of tendon force for each newton held in the hand. Its top came from an index fingertip pressing on a plate and its bottom from an assumption: neither was a hand gripping. The band was replaced by the one like-for-like measurement found, eleven cadaver arms whose flexor tendons were pulled on a Jamar dynamometer ([Kaufmann et al. 2007](../appendix/sources.md#kaufmann2007jamar)). The model meets the pull with both tendons and fails it with each alone ([Where the model and the measurements disagree](disagreements.md)).

**Two studies that disagree are kept apart** (hand round H2v). Two studies splinted the wrist at 30° toward the palm and measured how much weaker the grip became: 46.3 % in 100 adults ([Bhardwaj et al. 2011](../appendix/sources.md#bhardwaj2011)) and 23.1 % in ten ([Di Domizio et al. 2008](../appendix/sources.md#didomizio2008)). Their protocols differ in ways neither tested. Merging them into one band would loosen both tests, so each is its own test, within 10 points of its own mean: the model fails the first and meets the second, and both verdicts are reported.

**Ackland's shoulder moment arms** (own-mesh stage 10). Read in full, the study measured its moment arms about the glenohumeral joint, with the pulleys of the muscles that join humerus and blade riding on the blade. So the like-for-like model is the humerus turned against a still blade, the fixed girdle. The older test with the blade moving reads the lever about the arm's angle to the trunk: unlike. It was kept, flagged, and the 34 comparisons are now tested one by one on the fixed girdle ([Where the model and the measurements disagree](disagreements.md#the-shoulder)).

## Research beats the atlas

The model's shapes come from the BodyParts3D atlas, one man's anatomy redrawn by illustrators ([Mitsuhashi et al. 2009](../appendix/sources.md#bodyparts3d-2009)). Where measurements of many people show the atlas wrong, the measurements win.

- **The ulna shortened 3.91 mm.** The atlas's ulna stood too long at the wrist, and the joint between radius and ulna there stood open. One weighted fit of about fifty measured relations shortened it by 3.91 mm and seated its head in the radius's notch (joint round 16; [Fitting bones to CT scans](../joints/fitting-to-ct.md)).
- **The olecranon's beak.** The same fit extended the tip of the olecranon by 3.56 mm. The span from its tip to the coronoid's tip went from the atlas's 23.93 mm to 27.50 mm, against 27.46 ± 1.52 mm in nine donated arms. Only the beak moved, so the joint's notch and the elbow's axis stayed where they were fitted.
- **Extensor carpi ulnaris's groove.** The atlas draws this tendon over the ulna's styloid itself. In six dissected forearms it lies in a groove on the back of the ulna's head, 30 to 60° round from the styloid ([Nemeth et al. 2015](../appendix/sources.md#nemeth2015)). Carpus round 4 placed it 40° round, the dissections' mean. Its leverage for tilting the wrist rose from 18.1 to 20.2 mm, against 23.7 (3.3) mm measured in ten wrists ([Garland et al. 2018](../appendix/sources.md#garland2018)), from 1.7 to 1.1 standard deviations below.
- **The thumb's short muscles.** In the staged hand, the origins of the short thumb muscles had been chosen, laid 35 to 55 mm back along the thumb's line. One dissected hand, measured point by point, puts them 25 to 44 mm across the palm towards the little finger ([Mirakhorlo et al. 2016, data](../appendix/sources.md#mirakhorlo2016data); one woman of 87). On the chosen lines, four of the six muscles turned the thumb's metacarpal the wrong way about its long axis. Laid on the measured lines, every one turns it towards the fingers, as anatomy texts say. Opponens pollicis's lever went from −7.21 to +5.95 mm (R28a, hand round H2g). The measurement is from one person, so it is labelled derived, with n = 1.
- **The elbow's attachments.** Own-mesh stage 4b placed the forearm extensors' origins on footprints measured in ten men's arms ([Bernholt et al. 2020](../appendix/sources.md#bernholt2020)), pronator teres's humeral origin at its measured centre ([Frangiamore et al. 2018](../appendix/sources.md#frangiamore2018)), the long and lateral heads of triceps 19.9 mm from the olecranon's tip, and the biceps 34 mm below the radial head and turned about the radius as measured radii are ([Hilgersom et al. 2021](../appendix/sources.md#hilgersom2021)). The atlas's sites lay 8 to 26 mm away. The atlas radius's tuberosity is turned 66° from the styloid, against 148.6° in measured radii. Several checks that had passed now fail (below and [What the model leaves out](../arm/limits.md)).
- **The shoulder's attachments.** Own-mesh stage 9 put the shoulder's muscles where the Delft deposit's dissected shoulders put them ([Veeger and van der Helm 2024](../appendix/sources.md#veeger2024-4tu)), and stage 10 drew pectoralis major's trunk origins as fans of measured lines. Two measured checks of the insertions now pass, and Ackland's moment arms, which had passed on misplaced attachments, fail honestly.

## Scoring a model against a measurement

**The SD score.** To see how far a model value lies from a measured mean, divide the distance by the measured standard deviation:

$$z = \frac{\text{model} - \text{mean}}{\text{SD}}.$$

In words: how many standard deviations the model lies from the average subject. A score of ±1 is an ordinary person, and ±3 is rare. The relaxed elbow is 0.515 N·m per radian stiff in the model, so against the pooled target of 1.06 ± 0.34 its score is $(0.515 - 1.06)/0.34 = -1.60$. [Fitting bones to CT scans](../joints/fitting-to-ct.md) calls the same number a residual. Dividing by the spread lets millimetres, newtons and degrees be judged on one scale.

**Which spread.** The spread must be that of individuals, the standard deviation, because the model is one arm and not the mean of a group. A paper that prints a standard error of the mean gives a spread several times too narrow for this. Mihata's 9.3 % carries ±1.0 as a standard error over seven arms, and the test uses the standard deviation recovered from it, $1.0 \times \sqrt 7 \approx 2.6$. In the same way, a cadaver series of five arms with a standard error of 1.8 mm gives a derived standard deviation of 4.0 mm ([Loren et al. 1996](../appendix/sources.md#loren1996); carpus round 4).

**The weighted misfit.** When many relations are compared at once, the squares of their SD scores are added into one number, the weighted misfit. Squaring makes a miss on either side count the same, and makes one large miss count for more than several small ones. Its use in a fit is worked through in [Fitting bones to CT scans](../joints/fitting-to-ct.md). The joint spaces above are an example: 22.4 against the raw targets and 318.5 against the corrected ones.

**Choosing among fits.** A fit with more unknowns can always reach a smaller misfit. **Akaike's information criterion** adds 2 to the misfit for each unknown, so a correction is made only if it pays for itself. That is how the fit chose to extend the olecranon (78.4) and not the styloid (82.7). The full working is in the [same chapter](../joints/fitting-to-ct.md).

## Why calibration is refused

A **calibrated value** is one chosen so that a test passes. It may pass, but the test then says nothing, because the model was adjusted until it agreed. The project calibrates only where nothing else is possible, names each calibrated value, and lists the measurement it has used up ([What the model leaves out](../arm/limits.md)).

R29a met the temptation directly. The relaxed elbow was then too stiff because of the muscle model's passive curve. On that curve a relaxed fibre pulled with the muscle's greatest active force once it is stretched 0.6 of its optimal length beyond optimal, a value taken from earlier models rather than measured. R29a predicted the elbow's stiffness under every curve it could find:

| Passive curve | Label | Stiffness (N·m per radian) | Against 1.06 ± 0.34 |
|---|---|---|---|
| The model's curve then (stretch 0.6) | assumed | 2.66 | +4.7 SD |
| Fitted to the one measured human whole muscle | derived | 0.29 | −2.2 SD |
| Fitted to measured forearm fascicles | derived, not like for like | 4.35 | +9.6 SD |
| Stretch 0.8 | not measured | 1.79 | +2.1 SD |
| Stretch 1.0 | not measured | 1.38 | +0.9 SD |

No measured curve passed on its own. Only an unmeasured stretch of about 1.0 would have. Choosing it would have made the stiffness test pass by construction, and the test would then no longer check anything. Any new curve also changes every other passive force in the arm, at the wrist, in the hand and in the curls. So it was not chosen. The question went to the owner, who chose the one measured curve.

Passive round M1 built it, together with operating lengths measured for the triceps (in cadavers), the biceps and brachioradialis (R29b). With all of them the relaxed elbow passes at −1.60 SD: low, and fragile, since one standard error on the triceps' cadaver mean fails it ([Why a relaxed elbow resists](../joints/passive-elbow.md)). The refusal had a price, paid openly. The measured biceps replaced a value that had been calibrated to the elbow's strength at 15°, and that comparison now fails: at −2.03 SD as built, and at −2.11 SD once it was made like for like by subtracting the model's relaxed moment, as the measured men's was (passive round M2). It is recorded, and the calibration does not come back.

**A pass that comes from a fault is not a pass** (the owner's rule, 29 November 2026). Two of Delp's wrist values sat inside the ten men's ranges only because the model carried the pisiform with the wrist's first row, which let flexor carpi ulnaris's last span shrink to 1 mm and flip its lever. When measured anatomy removes such a fault, it is adopted after a confirming run, and the checks the fault had passed are reported as the failures they are. The pisiform's measured turns were adopted on that rule in carpus round 7, and the two values now fail ([The wrist as two rows of bones](../arm/carpus.md#the-pisiforms-own-motion)). The same round moved the pisiform to the place on the triquetrum that 60 living wrists give, and flexor carpi ulnaris's lever at 20° of tilt, which had passed on the atlas's seat, failed at 2.12 standard deviations; the atlas's seat contradicted the measurement, so its pass did not count. Hand round H2k applied the rule to the thumb: the staged thumb's better pinches rested on its metacarpal's base lying 2.5 mm inside the trapezium, and with the base seated where the same wrists put it most thumb strength tests moved further from measurement, honest failures ([The thumb](../arm/thumb.md)). Own-mesh stage 4b found two more. The biceps reached its largest moment arm on time, at 99°, only because its insertion sat on the atlas radius's misplaced tuberosity; on its measured place it peaks at 105°, later than any of Murray's arms ([Stage 3](../muscle/whole-arm-1d.md)). And the wrist's extension against Holzbaur's five men was judged to rest on extensor carpi radialis brevis shortening as the elbow bent, where its sarcomeres, measured in surgery, were read as lengthening ([Lieber et al. 1997](../appendix/sources.md#lieber1997acta)). Research lane R50a found that reading wrong: the quoted 3.34 and 3.81 µm are one 30° step between two pooled groups of patients, whose net changes over the bend were −0.17 and +0.21 µm. A rule applied to a misread source is no better than the source. The atlas's origin, on the neighbouring muscle's footprint, was still the wrong place, and its levers of up to 19 mm were larger than Lieber's patients allow. Elbow round E2 put the line at the first point of the muscle's own measured footprint, where it bends the elbow with 4 to 5 mm, inside all three of Ettema's cadaver arms ([Ettema et al. 1998](../appendix/sources.md#ettema1998)). The wrist's extension against Holzbaur's men then reads 0.45, which passes that check's window; the window was set around the model's own earlier shortfall, so the pass is reported for what it is, not as agreement with the men.

Since then the rule has found more, each now an honest failure:
- **The elbow's anterior bundle** (ligament round LG1). With a stiffness taken from a published model, the bundle stayed under its failure strain by 3 %. With the stiffness derived from a measured tissue modulus it reaches 150 % of the pooled failure strain under 2 N·m of valgus ([Stage 4: the real elbow](../joints/real-elbow.md)).
- **A test reading the wrong side of an angle** (own-mesh stage 4a). Bottlang's angle between the elbow's axis and the humerus's shaft is the medial one, 86.1 ± 2.5°; the test read the lateral one, so the atlas's axis, tilted into varus, passed. Joint round J28 found the same fault in the forearm's axis against the flexion axis, read without its side. Both now fail on the atlas bones and pass on the mean bones built from CT.
- **Ackland's shoulder moment arms** (own-mesh stage 9). Teres minor's and the upper subscapularis's levers had the measured sign only because their attachments were misplaced; on the measured sites they take the other sign.
- **The triceps's lever** (own-mesh stages 8 and 9). It lies inside Murray's ten arms only because the atlas's olecranon is short: 26.3 mm behind the axis where nine donors' reach 33.4 mm. The pass is marked as a fault pass, and the olecranon's reach is a test of its own, failing.

## When the method itself is wrong

Not every wrong number is a wrong value. Some are faults of the method, found by tracing a number back to its first wrong step.

- **Every answer of an optimiser is checked** (hand rounds H2u and H2v). The hand's strength tests find the greatest force that muscles, each between zero and its strength, can hold in balance: a **linear programme**. The small solver first used for them could return an answer whose balances did not hold, without saying so (hand round H2u). Each answer is now checked: every balance, every bound, and a **dual certificate**, a second set of numbers whose existence proves no larger answer exists. No test's verdict changed, and none had passed on a broken balance.
- **A numerical stop read as physiology** (hand round H2w). The staged hand's held curl failed at its first instant, and the failure was read as the hand being too weak, nine of its muscles at their ceiling. It was the solver's: it took its slopes by nudging each activation up by 10⁻⁷, and a muscle already fully active refused an activation of 1.0000001. With such a slope taken from inside, the curl starts.
- **A solver on another branch** (hand round H2w). The thumb's base, turned by a search for where its restraint balances the load, sometimes stepped onto another solution of its angles, where the thumb's muscles were stretched to 3.45 times their optimal length and their capacities reached 8 × 10¹⁸ N. A guard now keeps the search on its branch, and the readings that rest on a muscle stretched beyond its measured curve are flagged ([The thumb](../arm/thumb.md)).

## Try it

This chapter has no laboratory. The steps below use only the numbers on this page.

1. **Pool the capsule.** With the formula for the subject-weighted mean, combine 20 elbows at 1.3 mm and 7 at 0.6 mm. You should get 1.12 mm.
2. **Predict, then check.** Will the model's 0.515 N·m per radian score better or worse against the pooled target than against Wiegner's study alone, 0.96 ± 0.40? Work it out: $(0.515 - 1.06)/0.34 = -1.60$, against $(0.515 - 0.96)/0.40 = -1.11$. The pooled target's narrower spread makes the miss larger, not smaller: pooling did not loosen the test.
3. **Like for like.** In the index-finger table, cover the "How the hand was held" row and pool all three studies in your head. Which way would the mean move? Up, towards Sars's 37.6 N. A pass would then rest on subjects whose hands were not held as the model's is.

## What this method leaves out

- **Personal values.** The model is one composite arm built from means. The subject metadata are recorded but not yet used to fit a person or a group.
- **Sexes and ages mixed.** A pooled mean of men and women, or of young and old, describes no one exactly. The pooled spread shows how widely they differ, but the model has one value.
- **One source.** Many values have only one measurement behind them. The register's `gaps.toml` ranks them, with the measurements that would fill them.
- **Abstracts.** Some sources were read only in abstract, or second-hand through another paper. The register lists every model input whose source was read less than in full.
- **The shape of a distribution.** An SD score treats the spread as if it were symmetric. With three or five subjects the spread itself is uncertain, which is why some relations are given a floor.

## Summary

- Every value is labelled measured, derived or judged, and the register records its candidates, subjects and rule. Calibrated values are listed apart.
- A default is the mean of the measured distribution. One specimen does not set a value when a series exists. Subject metadata are kept for later personalisation.
- Like-for-like studies are pooled into a subject-weighted mean and a pooled standard deviation. Studies with a different protocol are printed as references.
- An unlike comparison is replaced by a like-for-like one, never loosened.
- Where research and the atlas disagree, research wins: the ulna, the olecranon, extensor carpi ulnaris's groove, the thumb's short muscles.
- An SD score uses the spread of individuals. Misfits add squared scores. Akaike's criterion makes each correction pay for itself.
- A value chosen only to make a test pass is refused: R29a's unmeasured stretch of 1.0 would have passed the stiffness test and was not chosen. A pass that comes from a fault is not a pass: the pisiform, the thumb's base, the biceps's insertion, the elbow's anterior bundle, two axes read without their side, the shoulder's attachments and the olecranon's reach.
- The method's own answers are checked too: every optimiser's answer against its balances, bounds and a certificate, and a number that looks like physiology is traced back to its first wrong step.

**Next:** where the model and the measurements still disagree, test by test: [Where the model and the measurements disagree](disagreements.md).
