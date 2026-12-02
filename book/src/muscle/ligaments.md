# Ligaments: passive ties

**The question.** Your elbow bends freely forwards and hardly at all sideways. What stops it?

Part of the answer is the shape of the bones. The rest is a set of short, tough bands that tie one bone to the next. A simulator that leaves them out has joints that fold in directions no joint should, and it has nothing to stop a joint at the end of its range. The bands are also what tears when a joint is forced, so their tension is a result worth having in its own right.

By the end you will be able to find the tension in a ligament from its length, and to predict how far a joint held by ligaments opens under a sideways load.

## What a ligament is

A **ligament** is a band of fibrous tissue that joins bone to bone across a joint. A tendon, by contrast, joins muscle to bone ([Tendon: a stiff spring in series](tendon.md)). A ligament has no muscle fibres and nothing to switch on. It is **passive**: its tension depends only on how far it is stretched. Like a rope it can pull and cannot push. A joint is also enclosed in a sleeve of tissue, its **capsule** ([Kamineni et al. 2015](../appendix/sources.md#kamineni2015) map where the elbow's is attached).

Four words describe the sideways directions at the elbow. Stand with your arms hanging and your palms facing forwards. The **medial** side of the elbow is the side nearest your body and the **lateral** side is the side away from it. Tipping the forearm away from the body, so that the joint gapes on its medial side, is **valgus**. Tipping it towards the body is **varus**.

The ligaments on the two sides of a hinge joint are its **collateral ligaments**. At the elbow:

- **The medial collateral ligament** has an anterior bundle, at the front, and a posterior bundle behind it. The anterior bundle starts on the lower front face of the medial epicondyle, the bony bump you can feel on the inner side of your elbow; the middle of its attachment is 11.7 mm from the tip of the bump. It ends on the ulna, the forearm bone on the little-finger side, along a tapered strip about 30 mm long. Between the middles of its two attachments it measures 20.3 mm with the elbow straight and 22.6 mm at 90°: it lengthens by 2.3 mm as the elbow bends. The posterior bundle is shorter, 15.0 to 16.4 mm over the same range. These are means of ten elbows ([Camp et al. 2018, Results and Table 3](../appendix/sources.md#camp2018)). By ultrasound in 20 elbows of young men the anterior bundle was 21.8 mm long with a cross-section of 39.1 mm² ([Beason et al. 2025, Table 2](../appendix/sources.md#beason2025)).
- **The lateral collateral ligaments** start on the lateral epicondyle, the bump on the outer side. One part blends into the ring of tissue that holds the head of the radius, the forearm bone on the thumb side ([Hackl et al. 2016](../appendix/sources.md#hackl2016)), and another runs to the ulna. The first is described as starting where the elbow's hinge axis leaves the bone, so that bending the elbow does not change its length ([Morrey and An 1985](../appendix/sources.md#morrey1985)). Only the abstracts of these two papers were read.

## Tension from length

Pull on a ligament and it stretches. The law that the simulator uses for its tension has three pieces.

1. **Slack.** Below a certain length the strip hangs loose and carries nothing. The length at which it just begins to carry load is its **slack length**, $l_0$.
2. **Toe.** Just beyond the slack length the tension rises slowly at first and then faster. The fibres of a ligament are wavy when unloaded, and are pulled straight as the load grows.
3. **Straight part.** Once the fibres are straight, each further millimetre adds the same tension.

The stretch is measured by **strain**, the lengthening as a fraction of the slack length, as for a tendon:

$$ \varepsilon = \frac{l - l_0}{l_0} $$

where $l$ is the present length. A strain of 0.05 means 5% longer than slack. The tension $f$, in newtons, is then

$$ f = \begin{cases} 0 & \text{if } \varepsilon < 0 \\[4pt] \dfrac{k\,\varepsilon^2}{4\,\varepsilon_l} & \text{if } 0 \le \varepsilon \le 2\varepsilon_l \\[8pt] k\,(\varepsilon - \varepsilon_l) & \text{if } \varepsilon > 2\varepsilon_l \end{cases} $$

In words: nothing while slack; a curve that grows with the square of the strain through the toe; then a straight line. Two numbers shape it.

- $k$ is the **stiffness** of the straight part, in newtons per unit of strain. Laboratories report stiffness in newtons per millimetre of stretch, $K$. Since a strain of 1 is a stretch of one whole slack length, $k = K\,l_0$.
- $\varepsilon_l$ is the **toe strain**. The toe ends, and the straight part begins, at a strain of $2\varepsilon_l$.

This is the law used for the elbow by [Rahman et al. 2018, equations 1 and 2](../appendix/sources.md#rahman2018msk), who describe the toe as standing for the **crimp** of the fibres, their waviness at rest, and set $\varepsilon_l = 0.03$. They take the form of the law from earlier models of the knee, the first of which is [Wismans et al. 1980](../appendix/sources.md#wismans1980) (only its bibliographic record was checked). The simulator's version is `LigamentLaw` in `crates/biomech/src/ligament.rs`.

**The pieces join smoothly.** At the end of the toe, $\varepsilon = 2\varepsilon_l$, the toe formula gives $k\,(2\varepsilon_l)^2 / (4\varepsilon_l) = k\,\varepsilon_l$, and the straight line gives $k\,(2\varepsilon_l - \varepsilon_l) = k\,\varepsilon_l$: the same tension. The steepness agrees as well. The [derivative](../math/derivatives.md) of the toe formula with respect to strain is $k\,\varepsilon/(2\varepsilon_l)$, which rises from zero at the slack length to exactly $k$ at the end of the toe, the steepness of the line. So the curve has no step and no corner. The straight line, continued downwards, would reach zero tension at a strain of $\varepsilon_l$, not at zero: the toe shifts the whole line to the right.

**Energy.** Stretching a ligament stores energy in it, equal to the area under the curve of tension against length ([Adding up small pieces](../math/integrals.md)). The simulator keeps that total, so that energy handed to a ligament can be accounted for.

## A worked example

A ligament has a slack length of 20 mm, a stiffness of 72.3 N/mm and a toe strain of 0.03. Its stiffness per unit of strain is $k = 72.3 \times 20 = 1446$ N. The toe ends at a strain of 0.06, which is a length of 21.2 mm.

| Length | Strain | Piece | Calculation | Tension |
|---|---|---|---|---|
| 19.5 mm | −2.5% | slack | | 0 N |
| 20.6 mm | 3% | toe | $1446 \times 0.03^2 \div (4 \times 0.03)$ | 10.8 N |
| 21.2 mm | 6% | where they join | $1446 \times 0.03$ | 43.4 N |
| 22.0 mm | 10% | straight | $1446 \times (0.10 - 0.03)$ | 101.2 N |

On the straight part, one more millimetre adds 72.3 N. Half-way through the toe, at 20.6 mm, the steepness is half that: 36.15 N/mm.

Now suppose the slack length was measured wrongly by one millimetre, and the length is still 22.0 mm.

| Slack length | Strain at 22.0 mm | Tension |
|---|---|---|
| 19 mm | 15.8% | 175.7 N |
| 20 mm | 10% | 101.2 N |
| 21 mm | 4.8% | 28.7 N |

One millimetre either way changes the tension from 101 N to 176 N or to 29 N.

## Try it: stretching a ligament

<kenoma-lab name="ligament-law"></kenoma-lab>

1. **Check the worked example.** The tension reads 101.2 N at a strain of 10%. Set the length to 21.2 mm, then 20.6 mm, then 19.5 mm: the tension reads 43.38 N, then 10.8 N, then 0. At 20.6 mm the stiffness reads 36.15 N/mm.
2. **Check the slack-length table.** Put the length back to 22 mm. The last two readouts give 28.69 N and 175.7 N for slack lengths one millimetre longer and shorter. The second curve on the plot is the same law moved 1 mm to the right.
3. **Use measured lengths.** The four markers on the length axis are the measured lengths of the anterior bundle at 0°, 30°, 60° and 90° of elbow bending. Set the length to 22.6 mm, its length at 90°. Now try three slack lengths: 20.3 mm, 21.3 mm and 22.3 mm. Predict which gives the most tension before you look. The tensions are 122.3 N, 47.8 N and 2.4 N. Each of those slack lengths is a length the ligament really has at some elbow angle.
4. **Shorten the toe.** Put the slack length back to 20 mm and the length to 22 mm, and set the toe strain to 1%. The straight part now begins at 20.4 mm and the tension rises to 130.1 N. The dashed line shows the straight part continued down to zero: it has moved left.
5. **Press Play.** The ligament is let slack and drawn out again. Watch the cursor run along the flat part, round the toe and up the line.

## Slack length: a small number that matters most

Step 3 is the difficulty in one picture. Over the whole range from straight to 90°, the anterior bundle changes length by 2.3 mm. Whether that produces almost no tension or more than 100 N depends on a slack length that has to be known to a fraction of a millimetre.

It is not known that well. One elbow model sets each slack length by rule, as 80% of the greatest distance between the attachments seen while the joint is moved through its range ([Rahman et al. 2018, section 2.3](../appendix/sources.md#rahman2018msk)). In a companion model of two elbows by the same group, the anterior bundle reached strains of 0.50 and 0.40 ([Rahman et al. 2018, Tables 3 and 4](../appendix/sources.md#rahman2018mcl)). For comparison, the one arm ligament for which a breaking strain was read for this book, the central band of the membrane between the forearm bones, broke at a strain of 4.4% in five forearms ([Carrillo et al. 2020, Table 4](../appendix/sources.md#carrillo2020)). Every tension a ligament model reports should be read with its slack length in mind.

## A ligament turns a joint as a muscle does

A ligament crosses a joint along a path between two bones, and [the chapter on leverage](moment-arms.md) applies to it without change. It has a length $L$ that depends on the joint angle $q$, and a moment arm $r = -dL/dq$. Its torque on the joint is its tension multiplied by its moment arm:

$$ \tau = f(L)\,r $$

In words: the same rule as for a muscle, with the tension read from the ligament law instead of from an activation. Because a ligament pulls only when the joint has moved in the direction that lengthens it, its torque always pushes the joint back.

A simple case shows how a ligament limits a joint. A tie lies at a distance $d$ to one side of a pivot. If the joint tips by a small angle $\varphi$, in radians, the tie's far end moves by about $d\,\varphi$, and the tie is stretched by that much. A sideways torque $M$ is balanced when the tie's tension, acting at the lever $d$, gives an equal and opposite torque:

$$ M = f\,d $$

On the straight part of the law, an extra tip of $\Delta\varphi$ adds a stretch of $d\,\Delta\varphi$, a tension of $K\,d\,\Delta\varphi$ and a torque of $K\,d^2\,\Delta\varphi$. The joint's resistance to tipping, in newton-metres per radian, is therefore

$$ \text{joint stiffness} = K\,d^2 $$

In words: the stiffness of the tie multiplied by the square of its distance from the pivot. Doubling the distance makes the joint four times as stiff.

## A second worked example

A tie stands for the anterior bundle: 21.8 mm long with the joint straight, slack at exactly that length, with a stiffness of 72.3 N/mm and a toe strain of 0.03. It lies 3 cm from the pivot. The width of the elbow between its two bony bumps is 66.8 mm on average ([Kamineni et al. 2015, Table 2](../appendix/sources.md#kamineni2015)), so a ligament on one side can be at most about 3.3 cm from the middle of the joint. A valgus torque of 2 N·m is applied.

| Quantity | Calculation | Result |
|---|---|---|
| Tension needed | $2 \div 0.03$ | 66.7 N |
| Stiffness per unit of strain | $72.3 \times 21.8$ | 1576 N |
| Strain, from the straight part | $66.7 \div 1576 + 0.03$ | 0.0723 |
| Stretch | $0.0723 \times 21.8$ | 1.58 mm |
| Opening of the joint | $1.58 \div 30$ rad | 0.0525 rad = 3.0° |
| Joint stiffness on the straight part | $72.3 \times 30^2$ N·mm per radian | 65.1 N·m/rad = 1.14 N·m per degree |

The strain of 0.0723 is beyond 0.06, so using the straight part was right.

## Try it: a hinge held by two ties

<kenoma-lab name="ligament-restraint"></kenoma-lab>

1. **Check the worked example.** The joint opens by 3.04° and the medial tie carries 67.3 N at a strain of 7.27%. The lateral tie is slack. The laboratory keeps the exact geometry, in which the tie's lever shortens to 2.97 cm as the joint opens, so it differs slightly from the hand calculation.
2. **Predict, then check.** Make both ties 1 mm slacker. How much further does the joint open under the same torque? The medial tie must be stretched an extra millimetre at a lever of 3 cm, which is $1 \div 30$ rad, or 1.9°. The opening reads 5.05°.
3. **Tighten the ties.** Set the slack length to −1 mm, so that both ties are stretched even with the joint straight. The opening falls to 1.17°. Both ties now carry tension, 71.3 N and 4.4 N, and the stiffness of the joint has risen from 1.11 to 1.48 N·m per degree.
4. **Cut the medial tie.** Put the slack length back to 0 and choose "medial tie cut". Nothing in the model resists the valgus torque, and the joint opens past the 25° that the laboratory follows. Reverse the torque to −2 N·m: the lateral tie holds the joint at −3.04°.
5. **Load it hard.** With both ties intact, raise the torque to 10 N·m. The opening is 10.6°, the tension is 346 N and the strain is 25%. The law has no breaking point, so the model carries on where a ligament would have torn.
6. **Move the tie outward.** Set the distance from the pivot to 4.6 cm. At 10 N·m the joint stiffness reads 2.59 N·m per degree, which lies among the measured markers on the stiffness plot.
7. **Find the play in the joint.** Put the distance back to 3 cm and the torque to 2 N·m, and make the ties 1 mm slack. The opening plot now has a vertical step at zero torque: over that range the joint moves with no load at all. Press **Play** to swing the torque to varus and back and watch the joint cross it.

## Check against measurement

**Stiffness of the ligaments.** The stiffness of 72.3 N/mm is the value given to the anterior part of the medial collateral ligament in a published elbow model, which gives 52.2 N/mm to the posterior part and 57.0, 15.5 and 28.5 N/mm to three lateral ligaments ([Miguel-Andres et al. 2017, Methods](../appendix/sources.md#miguel2017)). A second model uses half of 72.3 for each of two anterior fibres ([Terzini et al. 2017, Table I](../appendix/sources.md#terzini2017)). Both are inputs to models, not measurements. The second model names as its origin a tensile study of the elbow ligaments, of which only the abstract was read for this book; the abstract reports that the anterior bundle was the strongest and stiffest and failed at 260 N ([Regan et al. 1991](../appendix/sources.md#regan1991)). The stiffness used in this chapter is therefore not confirmed here against the measurement it comes from. It stays here because it makes the worked example's arithmetic easy to follow, as a teaching value. The arm itself no longer uses it: since ligament round LG1 the model's anterior bundle takes 42.7 N/mm, a **derived stiffness**, worked out from a tissue modulus measured in place times a section over a length, because the study that measured the modulus did not print the section ([Ligaments as lines](../joints/ligaments-3d.md)).

**Stiffness of the joint.** Twenty elbows from young men were fixed at 90° of bending and twisted into valgus until the ligament failed. The slope of the straight part of torque against rotation was 2.72 ± 0.48 N·m per degree, and failure came at 45.0 ± 10.5 N·m in the 18 elbows that gave a failure torque ([Beason et al. 2025, Results and Table 2](../appendix/sources.md#beason2025); read in full). The model with one tie 3 cm from a fixed pivot gives 1.14 N·m per degree by the formula and 1.01 to 1.11 in the laboratory: about 40% of what was measured. A lever of 4.6 cm would bring it within the measured spread, but that is wider than half the elbow. The likely reason is the fixed pivot. In those tests the joint surfaces and the lateral ligaments were left in place, and a real elbow loaded in valgus presses its lateral surfaces together and tips about that contact, far from the medial ligament.

**Strength.** The same comparison shows what one tie cannot do. To resist 45 N·m at a lever of 3 cm a tie would need 1500 N, more than five times the 260 N at which the anterior bundle is reported to fail. The donors of the two studies differ, and the joint surfaces carry part of the load, but the model's picture of one ligament holding the joint alone is not the whole elbow.

**Play in the joint.** With its slack length set to the length in the straight joint, the model opens by 3.0° under 2 N·m. An abstract reports 3.6° under the same torque in 28 intact elbows, and a further 3.2° at 90° after the anterior bundle was cut ([Callaway et al. 1997](../appendix/sources.md#callaway1997); only the abstract was read). The first number is close, but step 2 showed that 1 mm of slack length moves the model's answer by 1.9°. The second number shows the larger gap: a real elbow with its anterior bundle cut opens a few degrees further, and the model opens without limit.

**The toe.** The toe strain of 0.03 is taken from knee models. In the forearm band whose breaking strain was quoted above, the straight part of the curve lay between strains of 1% and 3%, with a stiffness of 43.5 ± 18.6 N/mm and a breaking force of 188 ± 54 N ([Carrillo et al. 2020, Table 4](../appendix/sources.md#carrillo2020); read in full). A toe that ends at 6% does not describe that ligament. No such curve for an elbow collateral ligament was read for this book.

## What this model leaves out

- **Breaking.** The law goes on rising for ever. A use of the model that cares about injury has to compare the tension and the strain with measured limits itself.
- **Time.** The tension here depends on length alone. Two of the elbow models cited above also make it depend on how fast the ligament is being stretched, by adding a small resistance in proportion to the speed of stretch, 0.5 N·s/mm ([Rahman et al. 2018, section 2](../appendix/sources.md#rahman2018mcl); [Terzini et al. 2017, Materials and methods](../appendix/sources.md#terzini2017)).
- **Width.** One line stands for a band several millimetres wide: 4.0 to 7.6 mm for the anterior bundle in the studies gathered by [Labott et al. 2018, Table 1](../appendix/sources.md#labott2018). Its front fibres are reported to tighten as the elbow straightens and its back fibres as it bends ([Callaway et al. 1997](../appendix/sources.md#callaway1997); only the abstract was read). [Stage 3](whole-arm-1d.md) places ligaments on the bones of the whole arm.
- **Everything else that holds the joint.** There are no joint surfaces and no capsule here, and the pivot cannot move. For the capsule of the elbow, one modelling group reports finding no mechanical properties in the literature ([Rahman et al. 2018, Discussion](../appendix/sources.md#rahman2018msk)).
- **Bending and tipping together.** The second laboratory holds the elbow at one angle of bending. The measured lengths in the first laboratory show that the tension in a real collateral ligament changes as the elbow bends.

## Summary

- A ligament ties bone to bone and is passive: its tension depends only on its length.
- The law has three pieces: no tension below the slack length, a toe in which tension grows with the square of strain, and a straight line of stiffness $k$ beyond a strain of $2\varepsilon_l$. The pieces join with no step and no corner.
- Tension is very sensitive to the slack length. For a 20 mm ligament, 1 mm of error changes 101 N into 29 N or 176 N.
- A ligament acts on a joint through its moment arm, as a muscle does. A tie of stiffness $K$ at a distance $d$ from a pivot gives the joint a stiffness of $K d^2$.
- One tie at a fixed pivot gives about 40% of the elbow's measured valgus stiffness, and cannot account for its strength.

**Next:** every piece of the one-dimensional arm is now in place. [Stage 3](whole-arm-1d.md) puts bones, muscles and tendons together on a skeleton measured from one person's anatomy. Ligaments return in [Stage 4: the real elbow](../joints/real-elbow.md), where they hold a joint that is no longer a perfect hinge.
