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

**The muscles that close the fingers.** Three muscles close the model's fingers. **Flexor digitorum superficialis** (FDS) runs from the elbow and the forearm to the middle bones of the fingers. **Flexor digitorum profundus** (FDP) runs from the ulna to the end bones. The **interossei**, small muscles between the metacarpals, are lumped into one. Each tendon passes the knuckles over a pulley whose radius is its measured moment arm there: 12.4 mm for FDS, 11.5 mm for FDP, 6.6 mm for the interossei ([Lee et al. 2015](../appendix/sources.md#lee2015-finger)). The long finger extensors open the fingers over pulleys of 7.4 mm.

**From squeeze to moment.** The squeeze acts on the fingers a distance $\ell$ (in metres) from the knuckles' axis. To hold it the closing muscles must make a moment $M = N\ell$ at the knuckles.

**Sharing the moment.** Many muscles can make the same moment. The model shares it as its controller shares any load ([Many muscles, one joint](../muscle/load-sharing.md)): the activations whose squares add up to least. For muscle $i$ of strength $F_i$ and moment arm $r_i$, that gives each a force

$$f_i = M\,\frac{F_i^2\, r_i}{\sum_j F_j^2\, r_j^2}.$$

In words: a strong muscle with a long lever takes more of the load, by the square of its strength.

## A worked example

Hold 2 kg, a weight of $W = 2 \times 9.807 = 19.61$ N, with $\mu = 0.45$, at the slip limit and with the two contacts alone.

- **Least squeeze:** $N = 19.61 / (2 \times 0.45) = 21.8$ N at the palm and 21.8 N at the fingers.
- **Moment at the knuckles:** the squeeze acts $\ell = 33.7$ mm from the axis, so $M = 21.8 \times 0.0337 = 0.74$ N·m.
- **Shared:** FDS takes 17.1 N, FDP 39.3 N and the interossei 11.2 N.

So the long finger flexors pull 56 N, 2.9 N for every newton held, to hold a 2 kg weight still. Welded to the hand, the same weight asked nothing of them.

## Try it

The laboratory holds the forearm level with the elbow at a right angle and the fingers closed on the handle. The arrows are the squeeze at the palm and the fingers and the weight at the handle. **Squeeze ÷ the least that holds** sets how far above the slip limit the hand squeezes.

<kenoma-lab name="grasp"></kenoma-lab>

1. **Check the worked example.** The lab opens with 2 kg at $\mu = 0.45$ and the least squeeze: 21.8 N, 0.74 N·m at the knuckles, FDS 17.1 N, FDP 39.3 N, the interossei 11.2 N, a friction margin of exactly 1.
2. **Strength.** The fingers can squeeze at most 363 N with the wrist straight, every muscle that closes them at the voluntary ceiling of 0.96, as a person drives a maximal effort ([Stage 3](../muscle/whole-arm-1d.md)). The weight uses 5 % of that.
3. **Predict, then check: the wrist.** Bend the wrist 40° toward the palm and predict whether the grip will weaken. It falls to 332 N: the long flexors, already short, are too short to pull hard. At their strongest, with the wrist bent back 80°, the end of the lab's range, the fingers squeeze 406 N.
4. **A margin.** People do not hold a weight at the edge of slipping. Set the squeeze to 1.67 times the least. The squeeze becomes 36.4 N and the flexors' pull rises in proportion, to 4.8 N for every newton held. The arm model's own law, with the wrap factor, asks 29.8 N for the same margin.
5. **The old friction.** Set the squeeze back to the least and the friction to 0.29, the sliding fingertip's value the model used before: the least squeeze rises to 33.8 N.

## Check against measurement

**Grip strength.** Men squeezed a grip dynamometer with 402 N on average, with a standard deviation of 131 N, with the wrist where they chose to hold it, and about 27 % less with the wrist bent toward the palm (O'Driscoll et al. 1992, as quoted by [McFarland et al. 2023](../appendix/sources.md#mcfarland2023)). Driven as a person drives a maximal effort, its muscles at the voluntary activation of 0.96 ([Stage 3](../muscle/whole-arm-1d.md)), the model's strongest squeeze is 406 N, with the wrist bent back 80°: 0.03 standard deviations above that mean (412 N before passive round M1 gave the muscles a softer passive curve). Bent 40° toward the palm it squeezes 332 N, 18 % less, where the men lost 27 %; the test asks for 20 to 30 % and has failed since passive round M1, when the loss was 20 % (412 and 328 N). On the softer passive curve the strongest squeeze fell by 6 N and the bent wrist's rose by 4 N; which muscles' passive pull moved them has not been traced. The laboratory's curve is driven the same way; with every muscle fully active it would be about 4 % higher.

**The fingers close as the wrist bends back.** With every muscle at rest, bending the wrist back stretches the long flexors, and they close the fingers; bending it forward opens them. This is **tenodesis**, and the model shows it ([Knutson et al. 2000, abstract](../appendix/sources.md#knutson2000)). In the model it is abrupt, because the finger joints' own passive stiffness is not there ([Kuo & Deshpande 2012, abstract](../appendix/sources.md#kuo2012)).

**The tenodesis test fails** (`the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest`), since passive round M1 gave the line muscles a passive curve measured on a whole human muscle. With the wrist bent 60° toward the palm, extensor indicis finds no balance below 5 times its greatest active force, the stretching tendon's search limit. Passive round M1 put that on the curve's extrapolation beyond 1.34 times optimal length ([Why a relaxed elbow resists](../joints/passive-elbow.md#which-passive-curve)). Passive round M2 traced it further, and found a fault in the grasp's paths.

- **Where the search fails.** To find the fingers' resting angle, the test searches between two bounds: the fingers fully open (0°) and closed. The failure is at the open bound, 15.8° more open than the fingers as the atlas draws them.
- **What happens there.** Between 5° and 0°, extensor indicis lengthens by 46 mm, from 1.23 to 2.01 times its optimal fibre length, at every wrist angle, and extensor digitorum by about as much. One full turn round the extensors' 7.4 mm knuckle pulley is $2\pi \times 7.4 = 46.5$ mm. The tendon has wound once more round the pulley.
- **Why.** A tendon's wrap round a cylinder is taken between a least turn and one full turn more. The extensors' knuckle cylinders have a least turn of +45°, so as opening the fingers takes their wrap below 45°, the path jumps to a full turn more. The flexors' pulleys, whose least turn is −45°, do not do this.
- **What is not at fault.** With the fingers closed, extensor indicis is stretched to 1.39 to 1.42 times its optimal length: beyond the curve's measured range, and flagged, but in balance at 0.11 of its greatest force.

So the tenodesis test fails from an artefact of the path, which the steep extrapolated curve only makes impossible to balance. The wrap is being corrected in hand round H2j; whether the test then passes has not been run. The search limit was not raised and the curve was not capped.

**FDP against FDS.** In living hands FDP carries about 1.6 times the tension of FDS in a grip ([Kursa et al. 2005, abstract](../appendix/sources.md#kursa2005)). In the model FDP carries 2.3 times the tension of FDS, more than measured, for another reason. FDP works harder in life because it alone bends the fingers' last joints, and the model's fingers have no last joints. But the model shares the squeeze among the muscles so that the sum of their squared activations is least, which loads each muscle in proportion to the square of its strength. At their measured shares of the forearm's muscle volume, with the fibre lengths measured in cadavers, FDP is the stronger, 559 N against 452 N for the two parts of FDS.

**A curl held by friction.** The arm model's 2 kg curl, 20° to 110° of elbow bend in a second, holds the weight in the handle without slipping, its squeeze following the load by the law below. The slip margin of the weaker contact never falls below 1.59, at 0.6 s; the law plans 1.67, and in the hold the margin is 1.72 to 1.73. The elbow keeps to its path as closely as with the weight welded on, within 0.018°. FDS and FDP together pull 34 to 132 N, most at 0.3 s, with the forearm still low, where the weight pulls the fingers open across the handle, and 34 to 39 N with it raised; welded, they pulled 35 to 39 N. The tension of all the tendons that cross the wrist reaches 266 N, and of those that cross the elbow 551 N, against 165 N and 520 N with the weight welded.

**The load along the squeeze.** Part of the load presses one contact harder and eases the other. The object is carried half at each, so the weaker contact has half that load less, and it is the one that slips first. In the curl the load along the squeeze is 6 to 17 N, against 7 to 20 N across it, so the law adds half of it to the squeeze.

## How hard people squeeze, and how the model does it

Until 19 November 2026 the model's squeeze was constant through a movement, at the least that held the weight where the load across the handle was largest, and the friction margin touched 1. People do otherwise.

- **They keep a margin.** Healthy adults hold a grip some 20 to 50 % above the force at which the object would slip ([Hiramatsu et al. 2015](../appendix/sources.md#hiramatsu2015)): a squeeze 1.25 to 2 times the least.
- **The grip follows the load.** In lifting and moving an object, the grip rises and falls with the load, at a ratio set by the friction of the surface ([Westling & Johansson 1984, abstract](../appendix/sources.md#westling1984)). When the object slips, the grip rises by reflex about 74 ms later ([Johansson & Westling 1987, abstract](../appendix/sources.md#johansson1987)).

The model now squeezes by a law of this kind, the **grip law**:

$$N = \frac{S\,L_\perp}{2w\mu} + \frac{|L_\parallel|}{2},$$

where $L_\perp$ is the load across the squeeze, $L_\parallel$ the load along it and $S = 1.67$ the margin, between the 1.25 and 2 people keep. Two properties of the law are proved ([Proofs: Holding a handle](../appendix/proofs.md#holding-a-handle)). While the squeeze it asks for is below the hand's greatest grip, the weaker contact's margin against slipping is at least $S$. And for a still weight $W$, written with the gain $g = S/(2w\mu)$, the squeeze it asks is never more than $W\sqrt{g^2 + 1/4}$, the squeeze of the worst way the weight can hang. Neither holds where the squeeze is held at the hand's greatest grip. The squeeze is planned from the move's load ahead of time, and in the curl it leads the load by 11 ms, inside the −12 to +17 ms measured in people lifting and moving objects ([Toma et al. 2020](../appendix/sources.md#toma2020)). If the object slips anyway, a **slip reflex** raises the squeeze 70 ms later, over 150 ms, by the ratio of the load felt to the load planned; given an object heavier than it expected, the model's hand has its margin back above 1 after 122 ms. For 2 kg held still the law asks 29.8 N, 1.01 N·m at the knuckles, FDS 25.1 N, FDP 53.2 N and the interossei 13.2 N: 4.0 N of the long flexors for every newton held. No measured trace of grip force in a whole-hand grip during an elbow curl has been found to test the curl against.

## What this model leaves out

- **The joints of the fingers.** The four fingers bend only at the knuckles, together. FDP's share and the pulleys along each finger need the finger joints. A hand with them is built and staged ([The fingers](fingers.md)).
- **The thumb.** It is part of the hand's body; its long flexor does not help the grip. The staged hand's thumb has its own joints and cannot yet pinch ([The thumb](thumb.md)).
- **The fingers' own passive stiffness**, which makes tenodesis gradual.
- **A grip under control of a nervous system.** The grip law is a rule fitted to what people do, not a model of how they learn the load; the reflex's size is chosen, and its 150 ms rise is the middle of the 100 to 200 ms that the triggered grip responses of a pinch grip last ([Cole & Abbs 1988, abstract](../appendix/sources.md#cole1988)).
- **Soft pads, as pads.** The handle meets the fingers through a spring of 27 N/mm, the palm and fingers in series as measured on a cylinder handle ([Dong et al. 2013](../appendix/sources.md#dong2013)). Those values were measured vibrating; the stiffness held still is probably lower. Holding 2 kg still, the fingers close 2.0° past the handle's surface.
- **In the laboratories of earlier chapters**, a weight is still welded to the hand: the simpler step.

## Summary

- Two opposed contacts with friction $\mu$ hold a weight $W$ only while the squeeze $N \ge W/(2\mu)$; for 2 kg at $\mu = 0.45$ that is 21.8 N. A whole hand round a cylinder holds 1.22 times as much.
- The model's four fingers turn together at the knuckles on a handle; FDS, FDP and the lumped interossei close them, sharing the moment of the squeeze by least squared activation.
- The model squeezes by a grip law, $N = S L_\perp/(2w\mu) + |L_\parallel|/2$ with a margin of 1.67, as people keep a margin of 1.25 to 2 and follow the load; holding 2 kg asks FDS and FDP for 3.9 N per newton held, and in a curl 34 to 132 N.
- The model's grip strength, 406 N, lies within one standard deviation of men's 402 N, and falls by 18 % with the wrist bent forward, short of the 27 % measured (a failing test since passive round M1).
- Tenodesis fails at 60° of wrist flexion, because the extensors' wrap round their knuckle pulley winds a full extra turn with the fingers open, a fault in the paths that is being corrected. With the fingers closed, extensor indicis is beyond the measured part of its passive curve but in balance.

**Next:** [The fingers: joints, tendons and the extensor sheet](fingers.md) gives every finger its three joints, in a staged hand that is not yet the default.
