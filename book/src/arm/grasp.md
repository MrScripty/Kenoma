# Holding a weight with the fingers

**The question.** When a hand holds a weight, what keeps the weight from sliding out, and what does holding it ask of the muscles that close the fingers?

Until now the book's arm has carried its weights welded to the hand: the weight was part of the hand's body, and nothing had to grip it. That is the simplest way to put a load on an arm, and the earlier chapters keep it. A real hand holds a handle by squeezing it, and friction does the rest. The squeeze is made by the long finger flexors, whose tendons cross the wrist and one of them the elbow, so holding a weight loads joints that the welded hand left alone.

By the end you will be able to work out the least squeeze that holds a weight, the moment the fingers need to make it, and how the model shares that moment among the fingers' muscles.

## The idea, in small steps

**Friction.** Press a book against a wall with your palm and it stays put: friction at the contact holds it up. The largest sideways force a contact can hold before it slides is the **friction coefficient** $\mu$ (no unit) times the force pressing the two surfaces together, the **normal force** $N$ (in newtons):

$$F_{\text{friction}} \le \mu N.$$

In words: the harder you press, the more the contact can hold, in proportion.

**Two contacts.** A hand round a handle presses it from two sides: the palm on one side, the fingers on the other. Each presses with the **squeeze** $N$, and each can hold $\mu N$ along the handle. Together they hold a weight $W$ (in newtons) only while

$$2\mu N \ge W, \qquad\text{so}\qquad N \ge \frac{W}{2\mu}.$$

In words: the least squeeze that holds a weight is the weight divided by twice the friction coefficient. The ratio $2\mu N / W$ is the **friction margin**, or **slip margin**: at 1 the weight is about to slip.

**A hand round a cylinder.** A whole hand wrapped round a cylinder presses it all the way round, not at two points. Round a 48 mm handle the pressures of ten men's hands added up to 2.43 times the grip a split handle measures ([Welcome et al. 2004](../appendix/sources.md#welcome2004)), so the hand can hold $2.43\,\mu N$ where two contacts hold $2\mu N$: a **wrap factor** $w = 2.43/2 = 1.22$. The arm model counts it, $N \ge W/(2w\mu)$; the laboratory below keeps the two contacts and leaves it out.

**The model's hand.** The model's hand is one rigid body with the palm and the thumb. Its four fingers are a second body that turns on it about one axis through the knuckles, the **grasp**. Fingers that bend together at the knuckles and nowhere else are the simplest grip there is: a lumped grasp ([McFarland et al. 2023](../appendix/sources.md#mcfarland2023)). The handle is a cylinder 48 mm across, the size of a common grip dynamometer, and the fingers meet it when they are bent 61° at the knuckles. Skin on the handle has $\mu = 0.45$, a judgement for a dry palm and fingers on a smooth metal or hard plastic handle, held still: fingertip pads measured 0.33 to 0.6 ([Buchholz et al. 1988](../appendix/sources.md#buchholz1988); [Seo and Armstrong 2009](../appendix/sources.md#seo2009b)), a bare palm on aluminium 0.80 ([Seo et al. 2010](../appendix/sources.md#seo2010)), and skin sliding 0.25 to 0.34 ([Tomlinson 2009](../appendix/sources.md#tomlinson2009)). Until 19 November 2026 the model used 0.29, a sliding fingertip's value ([McFarland et al. 2023, Table I](../appendix/sources.md#mcfarland2023)).

**The muscles that close the fingers.** Three muscles close the model's fingers. **Flexor digitorum superficialis** (FDS) runs from the elbow and the forearm to the middle bones of the fingers. **Flexor digitorum profundus** (FDP) runs from the ulna to the end bones. The **interossei**, small muscles between the metacarpals, are lumped into one. Each tendon passes the knuckles over a pulley whose radius is its measured moment arm there: 12.4 mm for FDS and 11.5 mm for FDP ([Lee et al. 2015](../appendix/sources.md#lee2015-finger)), and 2.57 mm for the interossei: the dorsal interossei's 2.0 mm and the palmar ones' 4.0 mm, measured on an index finger at 45° of knuckle bend ([An et al. 1983, through Valero-Cuevas et al. 1998](../appendix/sources.md#valerocuevas1998)), averaged by the muscles' sizes (hand round H2s; 6.6 mm before, below). The long finger extensors open the fingers over pulleys of 7.4 mm.

**From squeeze to moment.** The squeeze acts on the fingers a distance $\ell$ (in metres) from the knuckles' axis. To hold it the closing muscles must make a moment $M = N\ell$ at the knuckles.

**Sharing the moment.** Many muscles can make the same moment. The model shares it as its controller shares any load ([Many muscles, one joint](../muscle/load-sharing.md)): the activations whose squares add up to least. For muscle $i$ of strength $F_i$ and moment arm $r_i$, that gives each a force

$$f_i = M\,\frac{F_i^2\, r_i}{\sum_j F_j^2\, r_j^2}.$$

In words: a strong muscle with a long lever takes more of the load, by the square of its strength.

## A worked example

Hold 2 kg, a weight of $W = 2 \times 9.807 = 19.61$ N, with $\mu = 0.45$, at the slip limit and with the two contacts alone.

- **Least squeeze:** $N = 19.61 / (2 \times 0.45) = 21.8$ N at the palm and 21.8 N at the fingers.
- **Moment at the knuckles:** the squeeze acts $\ell = 33.7$ mm from the axis, so $M = 21.8 \times 0.0337 = 0.74$ N·m.
- **Shared:** FDS takes 18.4 N, FDP 42.4 N and the interossei 8.8 N.

So the long finger flexors pull 61 N, 3.1 N for every newton held, to hold a 2 kg weight still. Welded to the hand, the same weight asked nothing of them.

## Try it

The laboratory holds the forearm level with the elbow at a right angle and the fingers closed on the handle. The arrows are the squeeze at the palm and the fingers and the weight at the handle. **Squeeze ÷ the least that holds** sets how far above the slip limit the hand squeezes.

<kenoma-lab name="grasp"></kenoma-lab>

1. **Check the worked example.** The lab opens with 2 kg at $\mu = 0.45$ and the least squeeze: 21.8 N, 0.74 N·m at the knuckles, FDS 18.4 N, FDP 42.4 N, the interossei 8.8 N, a friction margin of exactly 1.
2. **Strength.** The fingers can squeeze at most 295 N with the wrist straight (354 N before hand round H2s, 392 N before hand round H2r), every muscle that closes them at the voluntary ceiling of 0.96, as a person drives a maximal effort ([Stage 3](../muscle/whole-arm-1d.md)). The weight uses 7 % of that.
3. **Predict, then check: the wrist.** Bend the wrist 40° toward the palm and predict whether the grip will weaken. It falls to 195 N: the long flexors, already short, are too short to pull hard. At their strongest, with the wrist bent back 80°, the end of the lab's range, the fingers squeeze 353 N (253 and 411 N before hand round H2s; 360 and 434 N before hand round H2r).
4. **A margin.** People do not hold a weight at the edge of slipping. Set the squeeze to 1.67 times the least. The squeeze becomes 36.4 N and the flexors' pull rises in proportion, to 5.2 N for every newton held. The arm model's own law, with the wrap factor, asks 29.8 N for the same margin.
5. **The old friction.** Set the squeeze back to the least and the friction to 0.29, the sliding fingertip's value the model used before: the least squeeze rises to 33.8 N.

## Check against measurement

**Grip strength.** Young and middle-aged men and women squeezed a grip dynamometer with 402 N on average, with a standard deviation of 131 N, with the wrist where they chose to hold it, about 35° bent back ([O'Driscoll et al. 1992, abstract](../appendix/sources.md#odriscoll1992grip), as quoted by [McFarland et al. 2023](../appendix/sources.md#mcfarland2023); the split between the sexes is not given). Driven as a person drives a maximal effort, its muscles at the voluntary activation of 0.96 ([Stage 3](../muscle/whole-arm-1d.md)), the model squeezes 323 N with the wrist bent back 35°, 0.60 standard deviations below that mean; its strongest squeeze is 353 N, with the wrist bent back 80°, the end of the laboratory's range. Before hand round H2s (below) it squeezed 382 and 411 N; before hand round H2r, 415 and 434 N; before hand round H2p, with the lumped interossei at their cadaver size, 386 and 406 N. The laboratory's curve is driven the same way; with every muscle fully active it would be about 4 % higher.

**The wrist bent toward the palm.** Until hand round H2m the book compared the model with "about 27 % less with the wrist bent toward the palm". That figure is McFarland's reading of O'Driscoll's wrist at 15° of extension against 35°: O'Driscoll's subjects bent no wrist toward the palm. Studies that did, find much more:

| Study | Subjects | The wrist | Grip lost | The model |
|---|---|---|---|---|
| [Bhardwaj et al. 2011](../appendix/sources.md#bhardwaj2011) | 100 adults, 60 men and 40 women, results not split by sex | held by a splint; 30° toward the palm against straight | 46 % (right and left hands) | 23 % (the laboratory's curve, which leaves the wrist's balance out, as a splint does; 19 % before hand round H2s, 6 % before hand round H2r): **fails** |
| [Mogk and Keir 2003](../appendix/sources.md#mogk2003) | 5 men, 5 women | held by the subject; 45° toward the palm against straight | men 46 %, women 41 %; 44 % with the sexes weighted equally | 29 % (the wrist held by the model's own muscles; 23 % before hand round H2s, 12 % before hand round H2r, 13 % before hand round H2p): **fails** |
| [Caumes et al. 2019](../appendix/sources.md#caumes2019) | 8 men, 8 women | held by the subject; about 28° toward the palm against about 16° back | about 33 % | (not tested) |

**Why the model lost so little, and what hand round H2r changed.** Until hand round H2r the laboratory's grip fell only 6 % from the straight wrist to 30° toward the palm. A research lane, R45a, found two gaps in the model, both measurable, and one rule that was not a measurement. Hand round H2r closed all three; each is labelled.

1. **The finger flexors' leverage at the wrist (measured).** Four cadaver hands, with the flexor retinaculum in place, give a mean lever of 14.9 mm for FDS and 14.8 mm for FDP from the straight wrist to 40° toward the palm, but only 10.3 and 9.3 mm to 40° back ([Rolecki 1978](../appendix/sources.md#rolecki1978); [Armstrong and Chaffin 1978](../appendix/sources.md#armstrong1978) is very probably the same four hands). Bent toward the palm, the tendons rest on the retinaculum's roof, farther from the joint; bent back, they lie on the carpal floor. The model held each tendon on one cylinder, so its lever was the same both ways: 11.7 and 8.9 mm, right going back and short going forward. The cylinder now carries a **cam**, a radius that changes with the wrist's angle, so that the tendon's mean lever each way is the measured one. The two reports disagree on which hands were men's (one says three women and a man, the other three men and a woman), so the sexes cannot be weighted equally: the mean is by hand.
2. **The fingers' middle and end joints (derived).** The default hand closes its fingers by one turn at the knuckles. In a real grip the middle and end joints bend too, and each pulls the long flexors' tendons further. In the measured grip posture on the handle ([Shimawaki et al. 2019](../appendix/sources.md#shimawaki2019), 10 men) the staged hand with its own finger joints shortens FDS 5.1 mm and FDP 8.5 mm more than the lumped turn does. The lumped tendons now take that up in their slack length, so that at the grip their fibres are as long as the staged hand's. The knuckle's moment arm still sets the moments; with the fingers open the fibres are that much too short (**judged** acceptable: the grip and the curls are at the closure).
3. **Where the flexors work on their force–length curve (FDS derived from measured, FDP and FPL judged).** The flexors' operating length came from a rule, the middle of each one's range of length. The one measurement of it in living people ([Hauraix et al. 2018](../appendix/sources.md#hauraix2018), 11 men; ultrasound of the index FDS) puts FDS at its optimal length at its maximal effort with the wrist straight, the fingers straight and the elbow bent 60°. The model now sets FDS there, with the tendon stretched by that effort. No one has measured FDP or FPL in any posture, so they take the same rule by judgement. FDS barely moved (it was at 0.99 of optimal there); FDP's fibres are now 0.03 of their optimal length shorter, and FPL's 0.07. The study had no women, so the rule is men's.

**What each step did** (the laboratory's braced curve, loss at 30° toward the palm; the grip held by the model's own muscles, loss at 45°):

| Model | Braced, 30° | Held, 45° | Neutral grip, held |
|---|---|---|---|
| Before hand round H2r | 5.7 % | 12.3 % | 335 N |
| Steps 2 and 3 | (not run) | 17.1 % | 321 N |
| All three | 19.4 % | 22.9 % | 281 N (−0.39 SD) |
| Hand round H2s: the interossei's measured lever | 23.2 % | 28.9 % | 223 N (−0.96 SD) |
| Measured | 46.3 % | 43.6 % | 321 (102) N |

Both still fail by more than their 10-point windows. Where does the rest go? The trace by muscle answers it. From the straight wrist to 30° toward the palm the two long flexors' share of the braced grip falls from 257 to 189 N, 27 %; at 45°, 45 %, about the measured loss. The lumped interossei do not cross the wrist, so they add the same force at every wrist angle and dilute the loss. Until hand round H2s they added 97 N, 27 % of the straight-wrist grip; they now add 39 N, 13 %, and the whole grip falls 23 and 40 %.

**The interossei's lever (hand round H2s).** The lump's lever at the knuckle was 6.6 mm, which Lee et al. computed in their model for the index's first dorsal interosseous. Their figure plots An's measured curves under the wrong names: the curve they call the first dorsal interosseous's is An's lumbrical, as three other reproductions of An's data and An's own table agree ([Deshpande et al. 2008](../appendix/sources.md#deshpande2008); [Mirakhorlo et al. 2018](../appendix/sources.md#mirakhorlo2018); [Valero-Cuevas et al. 1998](../appendix/sources.md#valerocuevas1998)). An measured the dorsal interosseous at 2.0 mm and the palmar one at 4.0 mm with the knuckle bent 45° (one cadaver index finger whose curves are published; the staged hand already used these). The lump now takes them, averaged by the seven muscles' sizes: 2.57 mm. This is the measurement, not a fit to the wrist tests; it also moves the squeeze test below. Bent further, as in a grip, An's curve gives the dorsal interosseous less, about 1 mm at 61°, and the lump would have 2.0 mm (a sensitivity, not used).

**What is left at 30° (not explained).** Even the long flexors alone lose only 27 % at 30° toward the palm, where Bhardwaj's subjects lost 46 %. No intrinsic share closes that. What remains is not in the model or not measured: the posture (the lump holds its 61° closure at every wrist angle, while a flexed wrist lets the fingers open, which no grip study measured), the splint (Bhardwaj's splint itself cost 19 to 25 % of the grip, each posture was tried once in a fixed order, and no spread of the loss is printed; [Di Domizio et al. 2008](../appendix/sources.md#didomizio2008), 5 men and 5 women, read from a graph, lost about 24 % braced at 30°, the model's 23 %), and the drive (FDS's EMG falls 18 to 24 % with the wrist flexed, a lead not in the model). The finger extensors' passive resistance with the wrist and fingers flexed ([Keir et al. 1996, abstract](../appendix/sources.md#keir1996passive)) is also not in the numbers. With the wrist held by the model's own muscles, the wrist's extensors limit the grip at every angle; the strongest grip is with the wrist bent back 45° (people's: 15 to 35°). Nothing was tuned to the targets.

**The fingers close as the wrist bends back.** With every muscle at rest, bending the wrist back stretches the long flexors, and they close the fingers; bending it forward opens them. This is **tenodesis**, and the model shows it ([Knutson et al. 2000, abstract](../appendix/sources.md#knutson2000)). In the model it is abrupt, because the finger joints' own passive stiffness is not there ([Kuo & Deshpande 2012, abstract](../appendix/sources.md#kuo2012)).

**The tenodesis test passes** (`the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest`). With every muscle at rest, the fingers come to rest at 0°, 11.5°, 28.3°, 53.7° and 85.0° of the grasp as the wrist goes from 60° bent toward the palm to 60° bent back. From passive round M1 to hand round H2j it failed, and the cause was not the passive curve but the path. Each long tendon is held on a pulley at the knuckles, and the path takes its turn round the pulley within one full turn; that window was centred on the hand's and the fingers' lines, not on the tendon's own end points, so with the fingers fully open the extensors wound one full turn more and extensor indicis grew 46 mm in a quarter of a degree. Centred on the end points, the paths are smooth over the whole range (a test steps them in quarter degrees). With the wrist bent 60° toward the palm and the fingers closed, extensor indicis is still stretched to 1.39 times its optimal length, beyond the 1.34 to which its passive curve was measured ([Why a relaxed elbow resists](../joints/passive-elbow.md#which-passive-curve)); the test flags it, and the tendon finds its balance at 0.11 of its greatest active force.

**FDP against FDS.** In living hands FDP carries about 1.6 times the tension of FDS when the index presses with its tip (15 people, 10 women and 5 men, transducers on the tendons at surgery; the ratio of the two means, [Kursa et al. 2005](../appendix/sources.md#kursa2005)). No one has measured the ratio in a power grip. In the model FDP carries 2.3 times the tension of FDS, more than measured, for another reason. FDP works harder in life because it alone bends the fingers' last joints, and the model's fingers have no last joints. But the model shares the squeeze among the muscles so that the sum of their squared activations is least, which loads each muscle in proportion to the square of its strength. At their measured shares of the forearm's muscle volume, with the fibre lengths measured in cadavers, FDP is the stronger, 559 N against 452 N for the two parts of FDS. **Does the squeeze test rest on that share?** No (hand round H2q): their levers at the knuckle are close, 12.4 and 11.5 mm, so the share hardly changes their sum. **It rested on the interossei's lever.** With the lump on its measured 2.57 mm (hand round H2s) the interossei take less of the knuckle's moment, and holding 2 kg asks FDS and FDP for 4.24 N per newton (4.21 at the measured share of 1.6), above the measured band of 1.5 to 3.9: **the squeeze test fails**. It passed (3.62) on the 6.6 mm lever, which was not the interosseous's; by the project's rule a pass that rests on a fault does not count.

**A curl held by friction.** The arm model's 2 kg curl, 20° to 110° of elbow bend in a second, holds the weight in the handle without slipping, its squeeze following the load by the law below. The slip margin of the weaker contact never falls below 1.59, at 0.6 s; the law plans 1.67, and in the hold the margin is 1.73 to 1.74. The elbow keeps to its path as closely as with the weight welded on, within 0.022°. FDS and FDP together pull 24 to 110 N, most at 0.3 s, with the forearm still low, where the weight pulls the fingers open across the handle, and the interossei 11 to 53 N (hand round H2r; 25 to 115 N and 10 to 45 N before it; FDS and FDP 26 to 125 N and the interossei 7 to 26 N before hand round H2p, when the lump had its cadaver size). The tension of all the tendons that cross the wrist reaches 156 N, and of those that cross the elbow 474 N (161 and 472 N before hand round H2r, 171 and 474 N before hand round H2p; an earlier round measured 165 and 520 N with the weight welded).

**The load along the squeeze.** Part of the load presses one contact harder and eases the other. The object is carried half at each, so the weaker contact has half that load less, and it is the one that slips first. In the curl the load along the squeeze is 6 to 17 N, against 7 to 20 N across it, so the law adds half of it to the squeeze.

## How hard people squeeze, and how the model does it

Until 19 November 2026 the model's squeeze was constant through a movement, at the least that held the weight where the load across the handle was largest, and the friction margin touched 1. People do otherwise.

- **They keep a margin.** Healthy adults hold a grip some 20 to 50 % above the force at which the object would slip ([Hiramatsu et al. 2015](../appendix/sources.md#hiramatsu2015)): a squeeze 1.25 to 2 times the least.
- **The grip follows the load.** In lifting and moving an object, the grip rises and falls with the load, at a ratio set by the friction of the surface ([Westling & Johansson 1984, abstract](../appendix/sources.md#westling1984)). When the object slips, the grip rises by reflex about 74 ms later ([Johansson & Westling 1987, abstract](../appendix/sources.md#johansson1987)).

The model now squeezes by a law of this kind, the **grip law**:

$$N = \frac{S\,L_\perp}{2w\mu} + \frac{|L_\parallel|}{2},$$

where $L_\perp$ is the load across the squeeze, $L_\parallel$ the load along it and $S = 1.67$ the margin, between the 1.25 and 2 people keep. Two properties of the law are proved ([Proofs: Holding a handle](../appendix/proofs.md#holding-a-handle)). While the squeeze it asks for is below the hand's greatest grip, the weaker contact's margin against slipping is at least $S$. And for a still weight $W$, written with the gain $g = S/(2w\mu)$, the squeeze it asks is never more than $W\sqrt{g^2 + 1/4}$, the squeeze of the worst way the weight can hang. Neither holds where the squeeze is held at the hand's greatest grip. The squeeze is planned from the move's load ahead of time, and in the curl it leads the load by 11 ms, inside the −12 to +17 ms measured in people lifting and moving objects ([Toma et al. 2020](../appendix/sources.md#toma2020)). If the object slips anyway, a **slip reflex** raises the squeeze 70 ms later, over 150 ms, by the ratio of the load felt to the load planned; given an object heavier than it expected, the model's hand has its margin back above 1 after 122 ms. For 2 kg held still the law asks 29.8 N, 1.01 N·m at the knuckles, FDS 25.2 N, FDP 58.0 N and the interossei 12.1 N: 4.2 N of the long flexors for every newton held, above the band of 1.5 to 3.9 derived from measurement (the top of it from [Kursa et al. 2005, abstract](../appendix/sources.md#kursa2005)); the test fails. Until hand round H2p sized the lumped interossei as the staged hand's, the flexors asked 3.9 N, just above the band; from H2p to H2s they asked 3.6 N, on the interossei's mistaken 6.6 mm lever; the share among the muscles is still set by least squared activation in one lumped joint, which gives FDP 2.3 times FDS's tension against 1.6 measured. No measured trace of grip force in a whole-hand grip during an elbow curl has been found to test the curl against.

## What this model leaves out

- **The joints of the fingers.** The four fingers bend only at the knuckles, together. FDP's share and the pulleys along each finger need the finger joints. A hand with them is built and staged ([The fingers](fingers.md)).
- **The thumb.** It is part of the hand's body; its long flexor does not help the grip. The staged hand's thumb has its own joints and cannot yet pinch ([The thumb](thumb.md)): posed at one study's measured pulp pinch it holds 0.21 kg against 5.80 kg, the index's extensors giving out first.
- **The interossei as one muscle.** Since hand round H2p the lump is the staged hand's seven interossei taken together: their PCSAs summed, 9.20 cm², and their fibre lengths averaged by PCSA, 32.0 mm, so that it keeps their volume. Each is on the model's 2.7 µm basis, pooled over two dissection series and scaled to living size ([The fingers](fingers.md)), a derived value. Before, it was the seven cadaver PCSAs summed, 6.71 cm², and about 25 mm, both on Jacobson's 2.2 µm and unscaled. The same data now follow the same rule in both hands. Its lever is the staged hand's measured levers averaged by size, 2.57 mm (hand round H2s).
- **The fingers' own passive stiffness**, which makes tenodesis gradual.
- **A grip under control of a nervous system.** The grip law is a rule fitted to what people do, not a model of how they learn the load; the reflex's size is chosen, and its 150 ms rise is the middle of the 100 to 200 ms that the triggered grip responses of a pinch grip last ([Cole & Abbs 1988, abstract](../appendix/sources.md#cole1988)).
- **Soft pads, as pads.** The handle meets the fingers through a spring of 27 N/mm, the palm and fingers in series as measured on a cylinder handle ([Dong et al. 2013](../appendix/sources.md#dong2013)). Those values were measured vibrating; the stiffness held still is probably lower. Holding 2 kg still, the fingers close 2.0° past the handle's surface.
- **In the laboratories of earlier chapters**, a weight is still welded to the hand: the simpler step.

## Summary

- Two opposed contacts with friction $\mu$ hold a weight $W$ only while the squeeze $N \ge W/(2\mu)$; for 2 kg at $\mu = 0.45$ that is 21.8 N. A whole hand round a cylinder holds 1.22 times as much.
- The model's four fingers turn together at the knuckles on a handle; FDS, FDP and the lumped interossei close them, sharing the moment of the squeeze by least squared activation.
- The model squeezes by a grip law, $N = S L_\perp/(2w\mu) + |L_\parallel|/2$ with a margin of 1.67, as people keep a margin of 1.25 to 2 and follow the load; holding 2 kg asks FDS and FDP for 4.2 N per newton held, above the measured band (failing since the interossei took their measured lever).
- The model's grip strength, 323 N with the wrist bent back 35°, lies within one standard deviation of the measured 402 N. With the wrist bent 30° toward the palm and held by a splint it falls 23 %, and held by the model's own muscles at 45° it falls 29 %, where people lose 44 to 46 % (both failing).
- With an ulnar nerve block at the wrist (the interossei off), the model's grip falls 14 % held and 12 % braced; people lose 27 to 38 % with the block's numbness included, at least about 6 to 14 % of it motor (abstracts; printed, not yet a test).
- At 60° of wrist flexion with the fingers closed, extensor indicis is stretched beyond the measured part of its passive curve (flagged; tenodesis passes).

**Next:** [The fingers: joints, tendons and the extensor sheet](fingers.md) gives every finger its three joints, in a staged hand that is not yet the default.
