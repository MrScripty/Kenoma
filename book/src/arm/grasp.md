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

In words: the least squeeze that holds a weight is the weight divided by twice the friction coefficient. The ratio $2\mu N / W$ is the **friction margin**: at 1 the weight is about to slip.

**The model's hand.** The model's hand is one rigid body with the palm and the thumb. Its four fingers are a second body that turns on it about one axis through the knuckles, the **grasp**. Fingers that bend together at the knuckles and nowhere else are the simplest grip there is: a lumped grasp ([McFarland et al. 2023](../appendix/sources.md#mcfarland2023)). The handle is a cylinder 48 mm across, the size of a common grip dynamometer, and the fingers meet it when they are bent 61° at the knuckles. Skin on the handle has $\mu = 0.29$ ([McFarland et al. 2023, Table I](../appendix/sources.md#mcfarland2023)).

**The muscles that close the fingers.** Three muscles close the model's fingers. **Flexor digitorum superficialis** (FDS) runs from the elbow and the forearm to the middle bones of the fingers. **Flexor digitorum profundus** (FDP) runs from the ulna to the end bones. The **interossei**, small muscles between the metacarpals, are lumped into one. Each tendon passes the knuckles over a pulley whose radius is its measured moment arm there: 12.4 mm for FDS, 11.5 mm for FDP, 6.6 mm for the interossei ([Lee et al. 2015](../appendix/sources.md#lee2015-finger)). The long finger extensors open the fingers over pulleys of 7.4 mm.

**From squeeze to moment.** The squeeze acts on the fingers a distance $\ell$ (in metres) from the knuckles' axis. To hold it the closing muscles must make a moment $M = N\ell$ at the knuckles.

**Sharing the moment.** Many muscles can make the same moment. The model shares it as its controller shares any load ([Many muscles, one joint](../muscle/load-sharing.md)): the activations whose squares add up to least. For muscle $i$ of strength $F_i$ and moment arm $r_i$, that gives each a force

$$f_i = M\,\frac{F_i^2\, r_i}{\sum_j F_j^2\, r_j^2}.$$

In words: a strong muscle with a long lever takes more of the load, by the square of its strength.

## A worked example

Hold 2 kg, a weight of $W = 2 \times 9.807 = 19.61$ N, with $\mu = 0.29$.

- **Least squeeze:** $N = 19.61 / (2 \times 0.29) = 33.8$ N at the palm and 33.8 N at the fingers.
- **Moment at the knuckles:** the squeeze acts $\ell = 33.8$ mm from the axis, so $M = 33.8 \times 0.0338 = 1.14$ N·m.
- **Shared:** FDS takes 42.1 N, FDP 41.1 N and the interossei 22.5 N.

So the long finger flexors pull 83 N, 4.2 N for every newton held, to hold a 2 kg weight still. Welded to the hand, the same weight asked nothing of them.

## Try it

The laboratory holds the forearm level with the elbow at a right angle and the fingers closed on the handle. The arrows are the squeeze at the palm and the fingers and the weight at the handle. **Squeeze ÷ the least that holds** sets how far above the slip limit the hand squeezes.

<kenoma-lab name="grasp"></kenoma-lab>

1. **Check the worked example.** The lab opens with 2 kg at $\mu = 0.29$ and the least squeeze: 33.8 N, 1.14 N·m at the knuckles, FDS 42.1 N, FDP 41.1 N, the interossei 22.5 N, a friction margin of exactly 1.
2. **Strength.** The fingers can squeeze at most 293 N with the wrist straight. The weight uses 12 % of that.
3. **Predict, then check: the wrist.** Bend the wrist 40° toward the palm and predict whether the grip will weaken. It falls to 253 N: the long flexors, already short, are too short to pull hard. At their strongest, with the wrist bent far back, the fingers squeeze 341 N.
4. **A margin.** People do not hold a weight at the edge of slipping. Set the squeeze to 1.67 times the least. The squeeze becomes 56.5 N and the flexors' pull rises in proportion. Now raise the friction to 0.45, a drier palm on a smooth handle: the squeeze falls to 36.4 N, close to the first step's.

## Check against measurement

**Grip strength.** Men squeezed a grip dynamometer with 402 N on average, with a standard deviation of 131 N, with the wrist where they chose to hold it, and about 27 % less with the wrist bent toward the palm (O'Driscoll et al. 1992, as quoted by [McFarland et al. 2023](../appendix/sources.md#mcfarland2023)). The model's strongest squeeze, 341 N, is 0.46 standard deviations below that mean; bent 40° toward the palm it is 26 % weaker.

**The fingers close as the wrist bends back.** With every muscle at rest, bending the wrist back stretches the long flexors, and they close the fingers; bending it forward opens them. This is **tenodesis**, and the model shows it ([Knutson et al. 2000, abstract](../appendix/sources.md#knutson2000)). In the model it is abrupt, because the finger joints' own passive stiffness is not there ([Kuo & Deshpande 2012, abstract](../appendix/sources.md#kuo2012)).

**FDP against FDS.** In living hands FDP carries about 1.6 times the tension of FDS in a grip ([Kursa et al. 2005, abstract](../appendix/sources.md#kursa2005)). In the model the two carry nearly the same, 0.98: FDP works harder in life because it alone bends the fingers' last joints, and the model's fingers have no last joints.

**A curl held by friction.** The arm model's 2 kg curl, 20° to 110° of elbow bend in a second, holds the weight in the handle without slipping: the friction margin never falls below 1.003. The elbow keeps to its path as closely as with the weight welded on, within 0.018°. FDS and FDP together pull 58 to 119 N, most with the forearm low, where the weight pulls the fingers open across the handle; welded, they pulled 28 to 33 N. The tension of all the tendons that cross the wrist reaches 234 N, against 148 N with the weight welded.

## How hard people squeeze, and what the model does instead

The model's squeeze is constant through a movement, at the least that holds the weight where the load across the handle is largest, and the friction margin touches 1. People do otherwise.

- **They keep a margin.** Healthy adults hold a grip some 20 to 50 % above the force at which the object would slip ([Hiramatsu et al. 2015](../appendix/sources.md#hiramatsu2015)): a squeeze 1.25 to 2 times the least.
- **The grip follows the load.** In lifting and moving an object, the grip rises and falls with the load, at a ratio set by the friction of the surface ([Westling & Johansson 1984, abstract](../appendix/sources.md#westling1984)). When the object slips, the grip rises by reflex about 74 ms later ([Johansson & Westling 1987, abstract](../appendix/sources.md#johansson1987)).

A law of this kind, a squeeze of the margin times the predicted load over $2\mu$, has been worked out for the model but is not built. With a margin of 1.67 and the model's friction, the 2 kg hold needs 56.5 N, two thirds more than now; with the same margin and a palm's friction of 0.45, 36.4 N, close to now (step 4 of the laboratory). No measured trace of grip force in a whole-hand grip during an elbow curl has been found to test it against.

## What this model leaves out

- **The joints of the fingers.** The four fingers bend only at the knuckles, together. FDP's share and the pulleys along each finger need the finger joints.
- **The thumb.** It is part of the hand's body; its long flexor does not help the grip.
- **The fingers' own passive stiffness**, which makes tenodesis gradual.
- **A grip that follows the load**, and a safety margin. The squeeze is the least that holds, at the movement's largest load.
- **Soft pads.** The handle meets the fingers through a stiff spring of 200 N/mm, a value chosen without a measurement of the pads.
- **In the laboratories of earlier chapters**, a weight is still welded to the hand: the simpler step.

## Summary

- Two opposed contacts with friction $\mu$ hold a weight $W$ only while the squeeze $N \ge W/(2\mu)$; for 2 kg at $\mu = 0.29$ that is 33.8 N.
- The model's four fingers turn together at the knuckles on a handle; FDS, FDP and the lumped interossei close them, sharing the moment of the squeeze by least squared activation.
- Holding 2 kg asks FDS and FDP for 83 N together, 4.2 N per newton held; in a curl, 58 to 119 N, and the tension across the wrist rises by more than half.
- The model's grip strength, 341 N, lies within one standard deviation of men's 402 N, and falls by a quarter with the wrist bent forward, as measured.
- The model squeezes at the slip limit; people keep a margin of 1.25 to 2 and follow the load, a law planned for the model but not built.

**Next:** [The moving shoulder girdle](shoulder-girdle.md) sets the shoulder blade and collar bone moving.
