# Tendon: a stiff spring in series

**The question.** When a muscle pulls on its tendon, how far does the tendon stretch, and why should a simulator care about a few millimetres?

Most fibres do not attach to bone. They attach to tendon, and the tendon attaches to bone, so the force a fibre produces passes through a tendon first. Where a muscle is anchored to bone over a broad fleshy area, as the brachialis is on the humerus, the tendon in the path is short ([What a muscle is](anatomy.md)). A tendon is stiff but not rigid. The little it stretches is enough to change the length and the speed of the fibres behind it, and so, through the curves of the earlier chapters, their force.

By the end you will be able to find the force in a tendon from its length, its stiffness at that length, and the energy stored in it.

## What a tendon is

A **tendon** is the cord, band or sheet of tough tissue that joins a muscle to a bone. It is made mostly of fibres of the protein collagen, and it behaves as a spring: it can be stretched, it pulls back harder the further it is stretched, and it gives back energy when released ([Maganaris & Paul 1999, Introduction](../appendix/sources.md#maganaris1999)).

Three words describe a spring of this kind.

- Its **slack length**, $l_s$, in metres, is the longest length at which it carries no force. A tendon shorter than its slack length hangs loose; it can pull but not push.
- Its **strain**, $\varepsilon$ (the Greek letter epsilon), is its stretch as a fraction of its slack length: $\varepsilon = (l_T - l_s)/l_s$, where $l_T$ is its present length. Strain has no unit and is usually given in percent.
- Its **stress**, $\sigma$ (sigma), is the force it carries divided by the area of its cross-section, $\sigma = F/A$. The unit is the pascal, one newton per square metre; tendon stresses are millions of pascals (MPa), and 1 MPa is 1 N/mm². A thousand MPa is one gigapascal (GPa).

Force and stretch describe one particular tendon. Stress and strain divide out its thickness and its length, and so describe the material.

## The shape of the curve

Pull on a tendon and plot stress against strain. The curve is not a straight line. It starts almost flat and bends upward, so that the tendon gets stiffer as it is stretched; this first part is the **toe region**. In tests that pull tendon to breaking, the curve then runs nearly straight, the **linear region**, until the tendon begins to fail.

Living tendon shows the toe region clearly. In five men the tendon of tibialis anterior, a muscle of the lower leg, was watched with ultrasound while the muscle was stimulated. Its stiffness rose from 62 N/mm at the lowest forces to 161 N/mm at the greatest, and the authors concluded that in normal use this tendon works within the toe region, which in tests on removed tendon ends at about 4 % strain ([Maganaris & Paul 1999, Results and Discussion](../appendix/sources.md#maganaris1999)).

## Stiffness and modulus

**Stiffness**, $k$, is how much the force rises for each extra millimetre of stretch: the slope of the force–length curve, in newtons per millimetre. It belongs to one tendon.

**Young's modulus**, $E$, is the slope of the stress–strain curve, in pascals. It belongs to the material. On a curved line the slope depends on where you measure it, so for tendon it is often called the tangent modulus.

The two are linked. A small extra force $dF$ raises the stress by $dF/A$; a small extra stretch $dl$ raises the strain by $dl/l_s$. So

$$ E = \frac{dF/A}{dl/l_s} = k\,\frac{l_s}{A} \qquad\text{and}\qquad k = \frac{E\,A}{l_s} $$

In words: **stiffness is modulus times cross-section divided by length.** A thicker tendon is stiffer; a longer tendon of the same material is less stiff, because each part of its length adds its own stretch.

A check with the measurement above: the tendon was 162 mm long with a cross-section of 20.5 mm², and its stiffness at the greatest force was 161 N/mm. Then $E = 161 \times 162 / 20.5 = 1{,}270$ N/mm², or 1.27 GPa. The authors report 1.2 GPa.

## How far a tendon stretches at its muscle's greatest force

One number sums up a tendon for a simulator: its strain when its own muscle pulls with its maximum isometric force. Published measurements do not agree on it.

| Tendon | Strain at the muscle's greatest force | How it was measured | Source |
|---|---|---|---|
| Finger flexors, eight tendons | 0.83 to 1.53 % | Cadaver tendons loaded to their muscle's predicted greatest force | [Ward et al. 2006, Table 1](../appendix/sources.md#ward2006) |
| Tibialis anterior | 2.5 ± 0.4 % | Living, ultrasound, greatest stimulated force, 5 men | [Maganaris & Paul 1999](../appendix/sources.md#maganaris1999) |
| Calf muscles, two sites | 4.4 ± 0.5 % and 5.6 ± 0.4 % | Living, ultrasound, greatest voluntary force, 5 men | [Magnusson et al. 2001](../appendix/sources.md#magnusson2001) |

The values span a factor of seven. Some of the spread is real: tendons differ. Some comes from method. The cadaver strains depend on a predicted muscle force, which used a specific tension of 22.5 N/cm², the low end of the range in [the chapter on length](force-length.md); and the measurements in living legs include the tendon sheet inside the muscle as well as the cord outside it.

## Breaking

Ten tendons from human donors, pulled until they broke, failed at a strain of 8.1 ± 2.1 % and a stress of 54 ± 7 MPa ([Zhang et al. 2022, Table 1](../appendix/sources.md#zhang2022)). Two cautions go with those numbers: the tendons were not all from the same place in the body, and the strain was measured between the clamps of the testing machine, not on the tendon itself.

For the elbow there are breaking loads but not breaking strains. Three cadaver biceps tendons, tested at their elbow end, failed at more than 580 N, a value the authors themselves thought low ([Klein et al. 2007, Results](../appendix/sources.md#klein2007)), and the triceps tendon of nine cadaver elbows failed at a median of 1,390 N ([Geyer et al. 2023, Results](../appendix/sources.md#geyer2023)).

So a tendon working at 3 to 5 % strain is roughly halfway to the strain at which donor tendons broke.

## The simulator's tendon curve

The simulator describes every tendon with one curve, scaled to its muscle ([De Groote et al. 2016, supplement, equation S1](../appendix/sources.md#degroote2016-supplement), in the form used by [OpenSim 4.6](../appendix/sources.md#opensim-core-4.6)):

$$ f_t(\varepsilon) = 0.2\,\big(e^{\,k_T\,\varepsilon} - 1\big), \qquad k_T = \frac{\ln 6}{\varepsilon_0} $$

Here $f_t$ is the tendon force divided by the muscle's maximum isometric force $F_0$, and $\varepsilon_0$ is the strain at which the tendon carries exactly $F_0$. In words: the force is zero at slack length and grows exponentially with strain, and the constant $k_T$ is chosen so that the curve passes through 1 at $\varepsilon_0$ (at that strain $e^{k_T\varepsilon_0} = 6$ and $0.2 \times 5 = 1$).

The default is $\varepsilon_0 = 4.9\,\%$, which the authors of the reference program chose to match strain measured in living tendon at greatest effort ([OpenSim 4.6](../appendix/sources.md#opensim-core-4.6)). Then $k_T = 36.6$.

| Strain | 1 % | 2 % | 3 % | 4 % | 4.9 % | 6 % |
|---|---|---|---|---|---|---|
| $f_t$ | 0.088 | 0.216 | 0.399 | 0.663 | 1 | 1.594 |

Two things about this curve should be kept in mind. It is all toe: it never straightens into a linear region. And it ties each tendon to its muscle, which amounts to assuming that every tendon in the body is at the same strain when its own muscle pulls its hardest. The table of measurements says that this is not so.

## Energy

Stretching a spring takes work, and from [the chapter on energy](../rigid/energy.md) the work is the area under the curve of force against distance. For the model tendon the area can be written down exactly:

$$ U = F_0\,l_s \times 0.2\left[\frac{e^{\,k_T\varepsilon} - 1}{k_T} - \varepsilon\right] $$

In words: the stored energy $U$, in joules, is the muscle's maximum force times the slack length times a number that depends only on the strain. The model tendon gives all of this energy back when it shortens. Real tendon does not give all of it back. Studies of the share lost are listed among the sources (for example [Maganaris & Paul 2002](../appendix/sources.md#maganaris2002)), but only their abstracts were read for this book, so no figure is quoted here.

## A worked example

The tendon of the long head of the biceps. In cadavers the part of this muscle–tendon unit that is not fibre measured 22.9 cm ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)); we take that as the slack length, which is an assumption. The model of the whole arm cannot take it so, for a reason given [later in this chapter](#research-update-the-models-tendon-slack-lengths). Its muscle has $F_0 = 350$ N. For the cross-section we use 23 mm², measured by ultrasound on the tendon at the elbow in young men ([Smart et al. 2021, Results](../appendix/sources.md#smart2021)).

| Quantity | At 2.5 % strain | At 4.9 % strain |
|---|---|---|
| Stretch | $0.025 \times 229 = 5.7$ mm | $0.049 \times 229 = 11.2$ mm |
| Force | $0.299 \times 350 = 104.6$ N | $1 \times 350 = 350$ N |
| Stiffness | 27.9 N/mm | 67.1 N/mm |
| Stress | $104.6 \div 23 = 4.5$ MPa | $350 \div 23 = 15.2$ MPa |
| Tangent modulus $k\,l_s/A$ | $27.9 \times 229 \div 23 = 278$ MPa | $67.1 \times 229 \div 23 = 668$ MPa |
| Stored energy | 0.25 J | 1.41 J |

The stiffness comes from the slope of the curve: $k = (F_0/l_s) \times k_T\,(f_t + 0.2)$, which at 4.9 % is $(350/229) \times 36.6 \times 1.2 = 67.1$ N/mm.

## Why a few percent matters

The fibres of this muscle have an optimal length of 12.8 cm; the tendon is nearly twice as long. A stretch of 11.2 mm is only 4.9 % of the tendon, but it is 8.8 % of the optimal fibre length. If the bones do not move, every millimetre the tendon stretches is a millimetre the fibres have shortened. So:

- the fibres are at a **different length** from the one the skeleton alone would suggest, and the length factor changes;
- while the force is changing, the fibres are **moving** even though the joint is still, and the speed factor changes;
- energy flows into the tendon and out again.

This is not a small-print effect. In young men holding their elbow still against a load, ultrasound showed the junction between the biceps and its tendon at the elbow moving by 15.5 ± 4.4 mm at 80 % of their greatest effort, which the authors take as the lengthening of the tendon ([Smart et al. 2021, Results](../appendix/sources.md#smart2021)).

## Try it

The lab pulls on the biceps tendon. The lower strip shows the stretch alone, drawn ten times larger. **Play** pulls slowly.

<kenoma-lab name="tendon-stretch"></kenoma-lab>

1. **Check the worked example.** At the starting strain of 4.9 % the force is 350 N, the stretch 11.22 mm, the stiffness 67.1 N/mm, the stress 15.2 MPa, the modulus 0.668 GPa and the energy 1.41 J.
2. **Predict, then check.** At about half the strain, 2.5 %, is the force about half? Set the starting strain to 2.5 %. It is 104.6 N, under a third, and the energy is under a fifth: that is the toe region.
3. **Pull from slack.** Set the starting strain to 0 and press **Play**. The force arrow hardly grows at first, then grows faster and faster.
4. **A stiffer tendon.** The markers show measured strains at the muscle's greatest force. Set both sliders to 1.2 %, the average for the finger flexor tendons. At the same 350 N the stiffness is now 274 N/mm and the stored energy 0.34 J: four times stiffer, and a quarter of the energy.
5. **Too far.** Set both sliders back to 4.9 % and press **Play**. The lab stops at 8.3 % strain, where the model tendon carries four times its muscle's greatest force. The model would go on for ever; donor tendons broke at about this strain.

## Check against measurement

**Strain.** The default of 4.9 % lies inside the range measured in living leg tendons, 2.5 to 5.6 %, and is three to six times the 0.8 to 1.5 % measured in cadaver finger tendons at a predicted force. For arm tendons the model may well be too stretchy.

**Stiffness.** For the biceps tendon at the elbow, ultrasound in living subjects gave 170 ± 133 N/mm in nine young men and 56 ± 43 N/mm in eight young women ([Smart et al. 2021, Table 1](../appendix/sources.md#smart2021)). Our example has 67 N/mm at 350 N. The comparison is loose. The measured values were taken at tendon forces up to about 1,100 N, because that study computed the tendon force by assigning the whole turning effect at the elbow to this one tendon; and the scatter is almost as large as the mean.

**Modulus.** At its muscle's greatest force our example tendon has a tangent modulus of 0.67 GPa. Measured values are 1.2 GPa for tibialis anterior, 1.05 and 1.47 GPa at the two calf sites, and 0.88 ± 0.22 GPa for the donor tendons ([Maganaris & Paul 1999](../appendix/sources.md#maganaris1999); [Magnusson et al. 2001](../appendix/sources.md#magnusson2001); [Zhang et al. 2022](../appendix/sources.md#zhang2022)). The example is softer than all of them, which agrees with the suspicion about strain.

## Research update: the model's tendon slack lengths

*From research lane R29b (`r29b-slack-lengths.md`, 28 November 2026), which follows R29a. Passive round M1 built its values the same day (`passive-m1.md`): they are now the model's.*

The worked example above took a cadaver tendon length as the slack length. The model of the whole arm cannot do that, and this section explains why.

### How the model sets a slack length

The model never reads a tendon length off the atlas. For each muscle it states how long the fibres are in one pose, as a multiple $n$ of their optimal length. This multiple is the muscle's **operating length** in that pose. The path length in that pose is known. The fibres take up their share of it, and the tendon slack length $l_s$ is what remains:

$$ l_s = l_\text{path}(\text{pose}) - \sqrt{(n\,l_0)^2 - (l_0 \sin\alpha)^2} $$

In words: the path length less the length the fibres cover along the path. The square root turns a fibre at pennation angle $\alpha$ into its length along the line ([Fibres at an angle](pennation.md)). This is the classic definition, $l_T = l_{MT} - l\cos\alpha$ ([Zajac 1989](../appendix/sources.md#zajac1989)). The slack length therefore stands for all the series tissue at zero force, the free tendon and the sheets of tendon inside the muscle together. The code is `operating_length` in `crates/arm_builder/src/muscles.rs`. Each muscle's pose and $n$ are in `models/arm/spec.toml`.

### Why measured tendon lengths cannot be carried over

Cadaver studies measured exactly this quantity, the muscle–tendon length less the fibre length. But the model's paths run between the **centroids** of the attachment areas, the middle points of the patches where each muscle meets bone. A muscle with a long fleshy origin, such as brachialis, the lateral and medial heads of triceps, or brachioradialis, gets a path far shorter than its real length from origin to insertion. Its slack length absorbs the difference. R29b compared the two, with the shoulder at 0° and the elbow at 10° (the slack lengths are passive round M1's; R29b's, before the round, in brackets):

| Muscle | Model path | Model slack length | Measured tendon, cadavers ([Murray et al. 2000](../appendix/sources.md#murray2000), Table 2) |
|---|---|---|---|
| Triceps, long head | 248 mm | 148 mm (154) | 217 ± 29 mm (9) |
| Triceps, lateral head | 158 mm | 92 mm (95) | 187 ± 18 mm (8) |
| Biceps, long head | 361 mm | 204 mm (215) | 229 ± 16 mm (6) |
| Brachialis | 123 mm | 20 mm (unchanged) | 116 ± 13 mm (9) |
| Brachioradialis | 315 mm | 75 mm (79) | 169 ± 17 mm (10) |

The lateral head's measured tendon is longer than its whole model path. Brachialis's tendon alone is almost as long as its path: taken over, it would leave the fibres at 0.18 of their optimal length. Only the biceps, whose two ends are both tendon, comes near: 229 against 204 mm. So **a model slack length is not an anatomical tendon length**, and the book should not set the two side by side without saying so.

### What does carry over: the operating length at a known pose

A sarcomere length measured at a known pose, divided by the model's 2.7 µm, is $n$ directly. It is a ratio, so it does not depend on how long the path is. This is the like-for-like quantity, and R29b collected it for each elbow muscle, and passive round M1 built it:

| Muscle | Before M1 | Since M1 | Kind | Basis |
|---|---|---|---|---|
| Triceps, all three heads | 0.75 at 10° | **0.789** at 10° | **derived** from cadavers | 2.131 µm pooled over 6 cadavers, divided by 2.7 |
| Biceps, both heads | 1.23 at 10° (calibrated) | **1.307** at 25°, shoulder abducted 85° | **measured** in living arms | 3.53 µm, n 8 |
| Brachioradialis | 1.40 at full extension | **1.42** at full extension | measured during surgery | 3.83 µm, 19 limbs |
| Brachialis | 1.23 at 10° | unchanged | **calibrated** | no measurement exists |

- **Triceps.** Five frozen and thawed arms fixed in extension gave 2.13 µm in the long and lateral heads, measured by **laser diffraction**: a laser shone through a fixed fascicle spreads into bands whose spacing gives the sarcomere length ([Murray et al. 2000](../appendix/sources.md#murray2000), Fig. 2B). One embalmed man of 57 gave 2.135 µm in the long head ([Klein Breteler's report, through Veeger and van der Helm 2024](../appendix/sources.md#veeger2024-4tu), Table C2). Pooled by specimen, that is 2.131 µm, and 2.131 / 2.7 = 0.789. The 0.75 used before was Murray's figure rounded to 2.1 µm and divided by Murray's optimum of 2.8 µm, not the model's 2.7. Three steps are **judged**: that "extended" means 10°, which was Murray's choice; that the medial head shares the other two heads' value; and that a cadaver's sarcomeres stand for a living arm's. The tendons shortened by 5.4 mm (long head, 153.8 → 148.4 mm), 3.6 mm (lateral, 95.4 → 91.8 mm) and 3.4 mm (medial, 23.7 → 20.3 mm).
- **Biceps.** In living arms a fine probe through the skin imaged the long head's sarcomeres at 3.59 µm in 7 arms, with the elbow at 25° and the shoulder abducted 85° ([Adkins et al. 2021](../appendix/sources.md#adkins2021pnas): the unaffected arms of stroke survivors, 5 men and 2 women, 59 ± 10 years), and at 3.10 µm in one healthy person ([Sanchez et al. 2015](../appendix/sources.md#sanchez2015)). Pooled, that is 3.53 µm, and 3.53 / 2.7 = 1.307. It replaced a value calibrated to strength with a measurement, in an entry of the biceps' own; the long head's tendon went from 215.3 to 203.9 mm and the short head's from 169.3 to 172.2 mm. The strength comparison it had been calibrated against was run again, and it now fails at 15° of bend, 2.03 standard deviations below the mean ([Stage 3](whole-arm-1d.md)). The failure is recorded, and the calibration does not come back.
- **Brachioradialis.** A first-hand abstract gives 3.78 ± 0.27 µm in 11 limbs during surgery ([Murray et al. 2005](../appendix/sources.md#murray2005isb)). It replaces the second-hand 3.7 µm. Pooled with the 8 patients of [Lieber et al. 2005](../appendix/sources.md#lieber2005br), it gives 3.83 µm and 1.42, 0.02 above the earlier value. The tendon went from 78.6 to 75.1 mm.
- **Brachialis.** No sarcomere length has been published for it alone at a known pose, so it stays calibrated.

**A correction to the record.** The model's settings file and R29a called the triceps' 2.1 µm "assumed". It is **measured** in cadavers. Murray assumed only the elbow angle, 10°, and the use of one value for both heads. What nobody has measured is the triceps' sarcomere length in a living arm. Where a flexor has been measured both ways, the living sarcomeres read 9 to 30 % longer than the cadaver ones (**derived**). Whether extensors differ in the same way is unknown.

### A pass that would not be robust

Before the round, R29b predicted the relaxed elbow under the gracilis curve of [How a fibre makes force: length](force-length.md#research-update-which-passive-curve), with these lengths. The prediction is a **hinge reading**: every other joint is held still, each muscle keeps its moment arm, and the stiffness is scaled by R29a's factor of 0.894 to the full balance (**derived**). The targets are a rest angle of 73 ± 10° and a stiffness of 1.06 ± 0.34 N·m per radian ([The relaxed elbow](../joints/passive-elbow.md)).

| Slack lengths | Rest | Stiffness |
|---|---|---|
| Before M1 | 60.6° (−1.24 SD) | 0.29 N·m/rad (−2.27 SD): fails |
| Triceps 0.789 | 54.1° (−1.89 SD) | 0.40 N·m/rad (−1.95 SD) |
| Triceps 0.789 and biceps 1.307 | 55.1° (−1.79 SD) | 0.44 N·m/rad (−1.83 SD) |

Both new rows pass every check, but only by 0.05 to 0.17 SD, which is smaller than the method's own error. Each of the first two changes below moves one check outside 2 SD, and the third is an error of its own:
- reading "extended" as 0° (the rest fails) or as 20° (the stiffness fails);
- one standard error of the cadaver mean, either way;
- the hinge factor, which was worked out for today's curve and not for the gracilis curve.

The rest angle and the stiffness pull against each other. A longer triceps adds stiffness but draws the rest towards straight, because under the gracilis curve the flexors carry almost nothing. If the living triceps were 9 to 25 % longer than the cadaver one (**judged**, from the flexors' ratios), the stiffness would reach 0.62 to 1.39 N·m per radian, but the rest would fall to 42° or below (−3.1 SD). So no single triceps length meets both targets.

A second, structural reason also argues against reading a narrow pass or fail as decisive. In living arms, ultrasound shows the fascicles of the lateral triceps changing length by 15.3 mm between 80° and 25°, in 11 adults ([Nelson et al. 2016](../appendix/sources.md#nelson2016)). The model's path changes by 20.4 mm over the same angles, so the fascicles take about 0.75 of it (**derived**). The fascicles of brachialis take 0.65 of its lengthening, in 15 adults ([Thom et al. 2017](../appendix/sources.md#thom2017)). A line model with a rigid tendon gives all of the lengthening to the fibres.

**Built** (passive round M1, 28 November 2026). The triceps is at 0.789, the biceps has its own measured entry at 1.307, and brachioradialis is at 1.42. The relaxed elbow's full balance then gives a rest of 57.3° (−1.57 SD) and a stiffness of 0.515 N·m per radian (−1.60 SD): both pass, close to R29b's hinge estimate of 55.1° and 0.44. The fragility R29b predicted is there too: one standard error on the triceps' cadaver mean, either way, fails one of the two ([The relaxed elbow](../joints/passive-elbow.md#the-triceps-operating-length-decides-it)). None of the three values was moved to meet a test. The living triceps' sarcomere length, and any measurement of brachialis, are on the data request list.

## What this model leaves out

- **Energy loss and creep.** The model tendon is perfectly elastic and its force depends only on its present length. Real tendon loses some energy in each cycle, and donor tendons loaded repeatedly grew a few percent longer ([Zhang et al. 2022, Table 1](../appendix/sources.md#zhang2022)). The tissue arm's tendons lose energy: their fibres' stress relaxes through a few branches with time scales of their own, set to tendon's measured loss tangent of about 0.045, about 7 % of the energy put in each cycle ([Ker 1981](../appendix/sources.md#ker1981)); [Tissue that loses energy](../solving/damping.md) describes the law. Creep is not modelled.
- **Breaking.** The curve has no end.
- **Tendon inside the muscle.** The sheets of tendon within the belly are treated as rigid in [Fibres at an angle](pennation.md); only the outer tendon stretches.
- **A cross-section.** The tendon here is a line. [Rods: a line and a frame](../interfaces/rods.md) gives it a frame that twists and bends, and [Tendons as bodies](../interfaces/tendon-volumes.md) a body of bricks.
- **The path.** Here the tendon is a straight spring. Tendons that bend round bones are treated in [Leverage: moment arms and wrapping paths](moment-arms.md).
- **Differences between tendons.** One curve shape and, by default, one strain at greatest force serve every muscle.

## Summary

- A tendon is a collagen spring between muscle and bone. It carries no force below its slack length and stiffens as it stretches: a toe region, then a nearly straight region, then failure.
- Stiffness belongs to a tendon, modulus to the material: $k = E\,A/l_s$.
- Measured strain at the muscle's greatest force ranges from under 1 % to over 5 %. The simulator's default is 4.9 %.
- The model's curve is $f_t = 0.2\,(e^{k_T\varepsilon} - 1)$, and the energy stored is the area under it.
- A few percent of a long tendon is many percent of a short fibre, so the fibres' length and speed differ from what the skeleton alone would give.

**Next:** the fibres and the tendon must agree on one force: [Balancing fibre against tendon](fibre-tendon-balance.md).
