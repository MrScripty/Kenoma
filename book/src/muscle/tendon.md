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

The tendon of the long head of the biceps. In cadavers the part of this muscle–tendon unit that is not fibre measured 22.9 cm ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)); we take that as the slack length, which is an assumption. Its muscle has $F_0 = 350$ N. For the cross-section we use 23 mm², measured by ultrasound on the tendon at the elbow in young men ([Smart et al. 2021, Results](../appendix/sources.md#smart2021)).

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
