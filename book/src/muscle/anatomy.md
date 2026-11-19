# What a muscle is

**The question.** What is a muscle made of, and which few numbers does a simulator need to know about one?

A simulated arm moves because its muscles pull on its bones. Before any rule for that pull can be written down, the simulator needs a description of each muscle that is short enough to compute with: where it is fastened, how far it can shorten, and how hard it can pull. All three follow from the way a muscle is built, and every later chapter of this part uses them.

By the end you will be able to turn a muscle's volume and the length of its fibres into the greatest force it can hold, and say how far that number can be trusted.

## A muscle only pulls

Rest your forearm on a table with the palm up, and lay your other hand on the front of your upper arm. Bend the elbow against a little resistance and the muscle under your hand hardens. Now press the back of your hand down into the table, as if to straighten the elbow. The front of the upper arm goes soft and the back of it hardens.

A muscle is fastened at its two ends, and when it is switched on it pulls those ends toward each other. That is all it can do. It cannot push them apart, any more than a rope can. A joint that one muscle has bent is straightened by something else: by gravity, or by another muscle on the other side of the joint. At the elbow the muscles in front, the biceps, the brachialis and the brachioradialis, bend it, and the triceps behind straightens it ([Gray 1918, pp. 323 and 442](../appendix/sources.md#gray1918)). That is why muscles come in opposing groups, and why a simulator needs both groups before it can move a joint both ways.

Why a muscle can pull and cannot push is a matter of its smallest parts, which only ever draw together. [The next chapter](force-length.md) opens them up.

## From the whole muscle to its smallest part

Take a muscle apart, from large to small ([Gray 1918, pp. 373–375](../appendix/sources.md#gray1918)).

- The thick red middle of a muscle is its **belly**.
- The belly is made of bundles lying side by side, the strands that a piece of cooked meat pulls apart into. One bundle is a **fascicle**.
- A fascicle is a strand of fibres lying side by side. A **muscle fibre** is one muscle cell ([Bolaños & Calderón 2022, section 3.1](../appendix/sources.md#bolanos2022)): a thread between 0.01 and 0.1 mm across ([Gray 1918, p. 373](../appendix/sources.md#gray1918)).
- Inside a fibre run many thinner strands, the **fibrils**. Each fibril is a chain of identical short units joined end to end, and one unit is a **sarcomere**. The sarcomere is the smallest part that pulls.

A sarcomere is a few thousandths of a millimetre long. Lengths this small are given in micrometres (µm), millionths of a metre. The studies of the human arm used in this book take the length at which a sarcomere pulls hardest as 2.7 or 2.8 µm ([Holzbaur et al. 2005, Table 1](../appendix/sources.md#holzbaur2005); [Murray et al. 2000, Methods](../appendix/sources.md#murray2000)). The fibres of the long head of the biceps, the muscle this chapter works through, are 11.6 cm long, which is 116,000 µm. Dividing by 2.7 µm gives about 43,000 sarcomeres in a row.

One caution about the word "fibre". A single fibre does not always run the whole length of its fascicle. Some end part of the way along, joined to the end of the next ([Gray 1918, p. 373](../appendix/sources.md#gray1918); [Lieber & Fridén 2000, p. 1648](../appendix/sources.md#lieber2000)). Fibres joined end to end can act as one long fibre, and the lengths in published tables are as a rule measured on bundles of 5 to 50 fibres, not on single ones ([pp. 1649 and 1652](../appendix/sources.md#lieber2000)). This book follows the tables: **fibre length** means the length of a bundle of fibres from one of its ends to the other.

## Two rules of scale

Everything else in this chapter rests on two facts about joining parts together.

### End to end: shortenings add, force does not

Parts are **in series** when they are joined end to end, so that the same pull passes through each in turn. The sarcomeres of a fibril are in series.

Suppose each sarcomere of a chain shortens by 0.5 µm, and takes a tenth of a second to do it, so that each one shortens at 5 µm per second.

| Sarcomeres in the chain | Chain shortens by | Its end moves at | Force along the chain |
|---|---|---|---|
| 1 | 0.5 µm | 5 µm/s | that of one sarcomere |
| 4 | $4 \times 0.5 = 2$ µm | $4 \times 5 = 20$ µm/s | that of one sarcomere |
| 8 | $8 \times 0.5 = 4$ µm | $8 \times 5 = 40$ µm/s | that of one sarcomere |
| 43,000 | $43{,}000 \times 0.5 = 21{,}500$ µm, or 2.15 cm | 21.5 cm/s | that of one sarcomere |

The shortenings add, and so do the speeds. The force does not. Think of a bucket hanging on a chain: every link carries the whole weight of the bucket, and a longer chain does not hold a heavier bucket.

So a fibre twice as long shortens twice as far and twice as fast, and pulls no harder. Two measurements bear this out. In single fibres of frog muscle, where the sarcomeres in series can be counted, the greatest speed of shortening was in direct proportion to the fibre's length. And a muscle of the cat that is built as two parts end to end shortened, with both parts stimulated, at the sum of the speeds of each part stimulated alone ([Lieber & Fridén 2000, pp. 1651–1652](../appendix/sources.md#lieber2000)). The review adds that, when it was written, no comprehensive study had confirmed the rule in numbers for the muscles of mammals.

### Side by side: forces add, shortening does not

Parts are **in parallel** when they lie side by side and are fastened to the same two things. The fibres of a muscle are in parallel.

Suppose three fibres run between the same two tendons and each pulls with 2 thousandths of a newton. Together they pull with $3 \times 2 = 6$ thousandths of a newton. They shorten together, so the three shorten by exactly as much as one does. Three people hauling on one rope pull three times as hard as one, and the rope moves no further.

So a muscle with twice as many fibres side by side pulls twice as hard, and moves no further and no faster. Fibres are much the same thickness from one muscle to the next, so what makes a muscle strong is the number of them side by side: the total area of all their cut ends. When that area was worked out for muscles of the guinea pig and set beside the greatest force each muscle could produce, the two were in proportion for every muscle but one ([Lieber & Fridén 2000, pp. 1648 and 1650](../appendix/sources.md#lieber2000)).

### One amount of muscle, two ways to spend it

The two rules pull against each other. A given amount of muscle can be laid out as a few long fibres or as many short ones. An anatomy textbook of a century ago put it in one sentence: muscles whose fibres are long and few have great range and less strength, and muscles whose fibres are short and numerous have great power and less range ([Gray 1918, p. 361](../appendix/sources.md#gray1918)). The rest of this chapter turns that sentence into numbers.

## Tendon, origin and insertion

A muscle is joined to bone either directly or through a tendon ([Gray 1918, p. 361](../appendix/sources.md#gray1918)). A **tendon** is the cord, band or sheet of tough tissue that joins a muscle to a bone. It is made almost entirely of fibres of the protein collagen ([p. 376](../appendix/sources.md#gray1918)), and it does not pull of its own accord: it passes on the pull of the fibres.

A muscle's fibres and its tendon, joined end to end from one bone attachment to the other, make a **muscle–tendon unit**. Fibres and tendon are in series, so the first rule applies to them too. The same force passes through both, and their changes of length add: when the two attachments move 1 cm closer, that centimetre is shared between the fibres and the tendon. How it is shared is the subject of [Tendon: a stiff spring in series](tendon.md) and the chapters after it.

The two attachments have names. The attachment nearer the trunk, usually on the bone that stays still, is the **origin**. The attachment farther from the trunk, usually on the bone that moves, is the **insertion**. "Usually" matters: most muscles can act from either end ([Gray 1918, p. 362](../appendix/sources.md#gray1918)). The muscles that lift the forearm toward the shoulder when you raise a cup lift the shoulder toward the forearm when you pull yourself up on a bar.

Some muscles begin as two or three separate parts, each with its own origin, that join into one. Each part is a **head**. The biceps has two heads and the triceps three ([Holzbaur et al. 2005, Table 1](../appendix/sources.md#holzbaur2005)), which is what their names say ([Gray 1918, p. 362](../appendix/sources.md#gray1918)).

## The numbers a simulator keeps

The simulator stores no fascicles and no sarcomeres. For each muscle it keeps a handful of numbers.

| Number | Symbol and unit | Where it comes from |
|---|---|---|
| Optimal fibre length | $l_0$, in cm here | measured on arms from cadavers |
| Volume | $V$, in cm³ | scans of living people, or the surface of an atlas |
| Physiological cross-sectional area | PCSA, in cm² | worked out: $V \div l_0$ |
| Specific tension | $\sigma_0$, in N/cm² | fitted or assumed |
| Maximum isometric force | $F_0$, in newtons | worked out: $\sigma_0 \times$ PCSA |
| Pennation angle | $\alpha$, in degrees | measured on arms from cadavers |
| Tendon slack length | $l_s$, in cm | worked out for each model |

### Optimal fibre length

A fibre can pull hardest at one particular length; [the next chapter](force-length.md) shows why. The **optimal fibre length**, $l_0$, is the fibre length at which a fully active fibre holds its greatest force. By the first rule it sets how far the muscle can shorten and how fast.

It is measured on arms from cadavers. The muscle is preserved, taken off the skeleton and teased apart into small bundles, and the bundles are measured. A muscle preserved while stretched has long fibres and one preserved while slack has short ones, so the sarcomeres are measured as well, and the bundle length is scaled to what it would be with every sarcomere at its best length ([Lieber & Fridén 2000, p. 1649](../appendix/sources.md#lieber2000)).

### Volume

The **volume** of a muscle, $V$, is the space its tissue takes up. In living people it comes from magnetic resonance imaging: the scanner makes pictures of the arm in slices, here 3 mm apart, the muscle is outlined in each, and its volume is found from the outlines ([Holzbaur et al. 2007, Methods](../appendix/sources.md#holzbaur2007vol)). In an arm from a cadaver the muscle is weighed, and its mass is divided by the density of muscle, 1.06 grams per cubic centimetre ([Murray et al. 2000, Methods](../appendix/sources.md#murray2000)).

### Physiological cross-sectional area

Now put the two rules to work. Picture the muscle as $N$ fibres side by side, each of length $l$, in centimetres, and each with a cut end of area $a$, in square centimetres.

**Step 1: count the muscle.** One fibre is a thread of volume $a \times l$. The muscle is $N$ of them:

$$ V = N \times a \times l $$

In words: volume equals number of fibres, times the area of one fibre's cut end, times fibre length.

**Step 2: solve for the area.** Divide both sides by $l$:

$$ N \times a = \frac{V}{l} $$

In words: the total area of all the cut ends is the volume divided by the fibre length. No fibre has been counted or cut to find it.

**Step 3: choose the length.** Muscle hardly changes its volume when it changes length ([Tissue keeps its volume](../tissue/volume.md)), so a fibre that shortens gets thicker, and the area depends on the length at which it is taken. The agreed length is the optimal one:

$$ \text{PCSA} = \frac{V}{l_0} $$

In words: **the physiological cross-sectional area is the muscle's volume divided by its optimal fibre length.** It stands for the total cross-section of all the fibres ([Lieber & Fridén 2000, p. 1650](../appendix/sources.md#lieber2000)). With $V$ in cm³ and $l_0$ in cm it comes out in cm².

It is a different thing from the area of a slice. Cut straight across a muscle, at right angles to its length, and measure the cut: that is the **anatomical cross-sectional area**, the area a scan shows. If every fibre ran straight from one end of the belly to the other, a straight cut would pass through each fibre once and the two areas would be equal. Real fibres do not. In human limb muscles the fibres are between 20 and 60 % as long as the muscle. Even where they run along it they reach only about 60 % of its length, and they are staggered, so any one cut meets only some of them; where the fibres slant, the cut also crosses them at an angle. The physiological area is almost never the area of any slice ([Lieber & Fridén 2000, pp. 1649–1650 and 1653](../appendix/sources.md#lieber2000)).

### Specific tension and maximum isometric force

The greatest force a muscle's fibres can hold, fully switched on, at their optimal length and without moving, is the muscle's **maximum isometric force**, $F_0$, in newtons. Isometric means at fixed length.

By the second rule that force is the force of one fibre times the number of fibres. If each square centimetre of cut fibre can hold a force $\sigma_0$ (the Greek letter sigma), one fibre holds $\sigma_0 \times a$ and the muscle holds $N$ times that:

$$ F_0 = \sigma_0 \times N \times a = \sigma_0 \times \text{PCSA} $$

In words: **maximum isometric force equals specific tension times physiological cross-sectional area.** The **specific tension**, $\sigma_0$, is the maximum isometric force of muscle per unit of physiological cross-sectional area, in newtons per square centimetre (N/cm²). The arm of this book uses one value for every muscle, 58.7 N/cm², fitted to the strength of the men of nine published studies ([Stage 3](whole-arm-1d.md)). That is roughly the weight of 6 kg hanging from each square centimetre.

Putting the last two formulas together,

$$ F_0 = \sigma_0 \times \frac{V}{l_0} \qquad\text{and so}\qquad F_0 \times l_0 = \sigma_0 \times V $$

In words: force times fibre length is fixed by the volume. Volume is what a muscle has to spend. Halve the fibre length and the same volume gives twice the force over half the range, which is the old textbook's sentence as a formula.

### Two more numbers

The last two rows of the table are only named here.

- In many muscles the fibres do not run along the line of pull but slant across it. The **pennation angle**, $\alpha$ (the Greek letter alpha), is the angle between a muscle's fibres and the line of pull of its tendon. [Fibres at an angle](pennation.md) shows what the slant costs and what it buys.
- A tendon hangs loose until it is pulled taut. Its **slack length**, $l_s$, is the longest length at which it carries no force. [Tendon: a stiff spring in series](tendon.md) explains why this one length decides how much of a joint's movement the fibres feel.

## A worked example

The arm of this book is built on an **anatomy atlas**, a set of labelled three-dimensional shapes of the parts of a body. The atlas, BodyParts3D, is one adult man. It was made from magnetic resonance images taken 2 mm apart, and medical illustrators then filled in missing details and sharpened blurred outlines from textbooks and other atlases ([Mitsuhashi et al. 2009, Construction process of BodyParts3D](../appendix/sources.md#bodyparts3d-2009)). Each muscle in it is a closed surface made of flat triangles.

Take the long head of the biceps. Its surface is made of some 1,400 triangles, and the volume they enclose is 95.5 cm³. The atlas shows no fibres, so the fibre length is taken from the table of a published arm model, which gives 11.6 cm ([Holzbaur et al. 2005, Table 1](../appendix/sources.md#holzbaur2005)). The specific tension is the book's arm's own, 58.7 N/cm²: the method of a later version of that model ([Saul et al. 2015, section 2.1.3](../appendix/sources.md#saul2015)), which found 50.8 N/cm², refitted to the strength of the men of nine studies ([Stage 3](whole-arm-1d.md)). The laboratory below reads it from the arm.

| Quantity | Calculation | Result |
|---|---|---|
| Volume, $V$ | enclosed by the atlas surface | 95.5 cm³ |
| Optimal fibre length, $l_0$ | from the published table | 11.6 cm |
| Sarcomeres in series | $116{,}000 \div 2.7$ | about 43,000 |
| Physiological cross-sectional area | $95.5 \div 11.6$ | 8.23 cm² |
| Specific tension, $\sigma_0$ | the arm's own | 58.7 N/cm² |
| Maximum isometric force, $F_0$ | $8.23 \times 58.7$ | 483 N |

A force of 483 N is the weight of about 49 kg. With the published model's 50.8 N/cm² it would be $8.23 \times 50.8 = 418$ N. That is the pull along the tendon, not what the hand can lift: the hand is much farther from the elbow than the tendon is, and [Stage 1](muscle-on-bone.md) works out what reaches it.

One thing in this sum is known to be off. The atlas draws each tendon as part of its muscle's surface, so the 95.5 cm³ includes tendon. The surface is 35.3 cm long. For the first 9.5 cm at the shoulder end and the last 7.6 cm at the elbow end it is a cord: its cut there is a tenth of the belly's largest or less, except where it flares onto the shoulder blade. Those two ends hold 5.6 cm³, about 6 % of the whole. The thick part between them is 18.2 cm long, and the fibres, at 11.6 cm, are about two thirds of that.

## Try it

The lab shows one muscle of the atlas on the bones of the same arm, seen from the outer side. A grey plate cuts the muscle at right angles to its length, and the ruler beside the muscle measures where, from the muscle's origin end. The purple shape to the right is the cut itself, seen from the origin end and drawn three times life size. **Play** slides the cut along the muscle.

<kenoma-lab name="muscle-cross-section"></kenoma-lab>

1. **Check the worked example.** With the long head of the biceps chosen, the readouts give a volume of 95.46 cm³, an optimal fibre length of 11.60 cm, a physiological cross-sectional area of 8.229 cm² and a maximum isometric force of 483.0 N.
2. **Find the belly and the tendons.** The cut starts halfway along, 17.63 cm from the origin end, with an area of 7.840 cm². Before moving it, say where the cut will be largest and how small it will be near the ends. Slide it. The largest cut is 7.886 cm², at 51.5 % of the length, 18.15 cm along. At 10 % of the length the cut is 0.181 cm²: that is tendon.
3. **Add up the slices.** Press **Play**. The first plot is the area of the cut at every position. The second adds those areas up from the origin end, a thin slice at a time, as in [Adding up small pieces](../math/integrals.md). It climbs fastest where the cut is largest, and it ends at the muscle's volume: a volume is the sum of its slices.
4. **Predict, then check.** If the fibres were half as long, what would the cross-section and the force be? Set the fibre length to 50 %. The area doubles to 16.46 cm² and the force to 966.1 N. On the first plot the dashed block, which has the same volume as the muscle and is one fibre long, becomes half as long and twice as tall.
5. **Compare the two kinds of cross-section.** Put the fibre length back to 100 %. The dashed block is 8.229 cm² tall, higher than any point of the curve: no straight cut through this muscle is as large as its physiological cross-section, because the fibres are shorter than the belly.
6. **Try the measured spread of fibre length.** In six arms from cadavers the fibres of this muscle were between 7.8 and 16.6 cm long ([Murray et al. 2000, Table 3](../appendix/sources.md#murray2000)). Set the slider to 67 % and then to 143 % of the published value: the force goes from 721.0 N to 337.8 N.
7. **A short, thick muscle.** Choose the brachialis. Its volume is smaller than the biceps head's, 76.71 cm³, and its fibres are shorter, 8.600 cm. Predict which of the two is stronger, then read it off: 8.920 cm² and 523.6 N.
8. **A long, thin muscle.** Choose the brachioradialis: 79.09 cm³ of muscle with fibres 17.30 cm long gives 4.572 cm² and 268.4 N. It has about the brachialis's volume, half its force and twice its range.
9. **Compare with living people.** For each muscle the markers at the right of the second plot are the volume measured in ten adults: the mean, and one standard deviation (SD) either side of it. The standard deviation is the typical distance of one person's value from the group's mean ([Scaling a skeleton to a person](../skeleton/scaling.md)). The measurements are of whole muscles, so for the long heads of the biceps and of the triceps a dashed line shows the atlas's whole muscle, all heads together. Find the muscle whose atlas volume falls outside the markers.

## Check against measurement

**Volume.** The muscles of the right arm were measured by magnetic resonance imaging in ten healthy adults, five women and five men aged 24 to 37, from 1.58 to 1.88 m tall and from 50 to 93 kg ([Holzbaur et al. 2007, Table 1 and Table 2](../appendix/sources.md#holzbaur2007vol)). The body model on which the atlas was built is listed at 1.728 m and 65.0 kg ([NICT voxel models, comparison of average and model physique](../appendix/sources.md#nict-voxel-models)).

| Muscle | Atlas | Ten adults, mean ± SD | Atlas as a share of the mean |
|---|---|---|---|
| Biceps, both heads ($95.5 + 74.0$) | 169.5 cm³ | 143.7 ± 68.7 cm³ | 118 % |
| Brachialis | 76.7 cm³ | 143.7 ± 63.7 cm³ | 53 % |
| Brachioradialis | 79.1 cm³ | 65.1 ± 36.0 cm³ | 121 % |
| Triceps, three heads ($133.2 + 129.9 + 64.1$) | 327.3 cm³ | 372.1 ± 177.3 cm³ | 88 % |

Three of the four are within half a standard deviation of the mean. The brachialis is the exception: the atlas has about half the mean volume, just below the mean less one standard deviation.

The standard deviations are large because the ten people were of very different sizes: their total arm muscle ranged from 1,427 to 4,426 cm³. Proportions are a sharper test. Each muscle was nearly the same share of the total in everyone, and the biceps and the brachialis were the same size on average: 5.6 ± 0.5 % and 5.7 ± 0.7 % of the arm's muscle ([Table 2 and Results](../appendix/sources.md#holzbaur2007vol)). In the atlas the brachialis is 45 % of the biceps. Either this man's brachialis is unusually small, or the illustrators drew the boundary between it and its neighbours in a different place from the people who traced the scans. The atlas cannot say which.

This is what it means to build a model on one person. Force follows volume, so the model inherits that person's proportions, and they cannot be corrected by scaling the whole arm up or down. With the atlas volume the brachialis gets $76.7 \div 8.6 \times 58.7 = 524$ N. With the measured mean it would get $143.7 \div 8.6 \times 58.7 = 981$ N. The arm of [Stage 3](whole-arm-1d.md) therefore does not keep the atlas proportions for the main elbow muscles: it gives each its measured share of their combined volume, which with its specific tension of 58.7 N/cm² brings its brachialis to 874 N and the long head of its biceps to 359 N.

**Fibre length.** The 11.6 cm of the worked example is one value from a range. In those six arms the long head's fibres averaged 12.8 cm with a standard deviation of 3.2 cm ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)), and in eleven living adults, seen by ultrasound at three elbow angles, the bundles at the front of the muscle were between 8.3 and 15.5 cm long ([Nelson et al. 2016, Results](../appendix/sources.md#nelson2016)). Force is in inverse proportion to fibre length, so this spread alone moves the answer by tens of percent, as step 6 showed.

**Specific tension.** Published values, in newtons per square centimetre:

| Value | What it is | Source |
|---|---|---|
| 15.0 and 15.5 | A calf muscle and a shin muscle of six living men | [Maganaris et al. 2001](../appendix/sources.md#maganaris2001), abstract only |
| 22.5 | Guinea-pig muscles: the greatest force of each, set against its cross-section; offered as a nominal value for mammals | [Lieber & Fridén 2000, p. 1650](../appendix/sources.md#lieber2000), reporting an earlier study |
| 22.5 | Assumed for the forearm muscles that bend the fingers | [Ward et al. 2006, Methods](../appendix/sources.md#ward2006) |
| 22 to 33 | Single frog fibres at 3–4 °C | [Gordon et al. 1966, Table 1](../appendix/sources.md#gordon1966) |
| 45 and 140 | Chosen for an arm model: 45 for the forearm and hand, 140 for the elbow and shoulder | [Holzbaur et al. 2005, Methods](../appendix/sources.md#holzbaur2005) |
| 50.8 | The one value that best turned the muscle volumes of five young men into their measured joint strengths | [Saul et al. 2015, section 2.1.3](../appendix/sources.md#saul2015) |
| 58.7 | This book's arm: the one value that brings its strength closest to 67 measurements of men in nine studies, each study counted once, with each study's way of driving the muscles; standard error 5.9 | [Stage 3](whole-arm-1d.md) |
| 55 and 57 | The muscles at the front of the thigh, in living men and in living women | [O'Brien et al. 2010](../appendix/sources.md#obrien2010), abstract only |
| 43 to 91, and 99 to 148 | The muscles that straighten the elbow, and those that bend it, worked back from the measured strength of five men | [Buchanan 1995, Results](../appendix/sources.md#buchanan1995) |
| about 98 | An estimate of 10 kg per square centimetre quoted in 1918 | [Gray 1918, p. 365](../appendix/sources.md#gray1918) |

The values for people span a factor of ten, from 15 to 148. In a living person a specific tension cannot be measured directly. It is a force divided by an area, and neither can be reached: the force is worked back from the strength of a joint through the leverage of every muscle that crosses it, and the area is a volume divided by a fibre length. An error in any of those lands in the specific tension. Specific tension is among the least certain numbers in the whole model, and since $F_0$ is in proportion to it, every force the simulator produces carries that uncertainty. [The next chapter](force-length.md) shows that a specific tension also has to be used with the kind of cross-section it was derived for.

**The same muscle, five answers.** For the long head of the biceps, the next chapters use 350 N, which is a cross-section of 2.5 cm² from cadaver arms times 140 N/cm² ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000); [Holzbaur et al. 2005, Methods](../appendix/sources.md#holzbaur2005)). This chapter found 483 N from the atlas, by the rule that [Stage 3](whole-arm-1d.md) applies to the muscles of the book's arm; with the measured share of volume that Stage 3 gives the main elbow muscles and the arm's own specific tension of 58.7 N/cm², the same rule gives 359 N. The model fitted to five young men gives 525.1 N ([Saul et al. 2015, Table 3](../appendix/sources.md#saul2015)), and the model before it 624.3 N ([Holzbaur et al. 2005, Table 1](../appendix/sources.md#holzbaur2005)), the value that [Stage 1](muscle-on-bone.md) and [Stage 2](muscle-tendon-bone.md) use. Each follows from published numbers by a stated rule, and the largest is twice the smallest.

## What this model leaves out

- **Tendon inside the measured volume.** The atlas does not show where muscle ends and tendon begins, so each volume includes its tendon, about 6 % for the long head of the biceps. [Stage 3](whole-arm-1d.md) says how the model divides each muscle's length between fibre and tendon.
- **Tendon sheets inside the belly.** In many muscles the tendon runs on into the belly as a sheet to which the fibres attach. The atlas draws none. [Fibres at an angle](pennation.md) puts a simple version of them back.
- **Fibres of different lengths.** One muscle gets one fibre length. In a real muscle the bundles differ in length, and single fibres can end inside a bundle ([Lieber & Fridén 2000, pp. 1648–1649](../appendix/sources.md#lieber2000)). No chapter adds this.
- **Which way the fibres run.** A muscle here is a volume and a length. The direction of its fibres through the belly enters with [Fibres in three dimensions](../tissue/fibres.md).
- **Kinds of fibre.** Fibres come in several types, which switch on and off at different speeds ([Bolaños & Calderón 2022, section 3.1](../appendix/sources.md#bolanos2022)), and the one guinea-pig muscle that did not fit the rule of force in proportion to cross-section was the one made mostly of slow fibres ([Lieber & Fridén 2000, p. 1650](../appendix/sources.md#lieber2000)). The model gives every fibre of every muscle the same specific tension.
- **Fatigue, blood and fuel.** Muscle is densely supplied with fine blood vessels ([Gray 1918, p. 376](../appendix/sources.md#gray1918)), and it tires when it works. The model's muscle needs no supply and holds its greatest force for ever. No chapter adds this.
- **Nerves.** A muscle does nothing until it is told to. The simulator stands in for the nervous system with one number per muscle, in [Switching a muscle on and off](activation.md), and chooses those numbers in [Many muscles, one joint](load-sharing.md).

## Summary

- A muscle pulls its two ends together and cannot push; to move a joint both ways takes muscles on both sides.
- A muscle is bundles of fibres, and a fibre is a chain of sarcomeres. Parts end to end add their shortening and their speed; parts side by side add their force.
- The simulator keeps a few numbers for each muscle. Optimal fibre length sets range and speed. Volume divided by optimal fibre length is the physiological cross-sectional area, and that area times the specific tension is the maximum isometric force.
- For the long head of the biceps in the atlas: $95.5 \div 11.6 = 8.23$ cm², and $8.23 \times 58.7 = 483$ N.
- Volume and fibre length differ between people by tens of percent, and published specific tensions differ tenfold. A muscle's force in a model is an estimate.

**Next:** why a fibre has a best length at all: [How a fibre makes force: length](force-length.md).
