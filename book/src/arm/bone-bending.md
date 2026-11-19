# How much does a bone bend?

**The question.** The model treats every bone as rigid. How much do the arm's long bones really bend and twist under the loads of everyday use, and when does that matter?

[Bones as rigid bodies](../skeleton/rigid-body.md) argued that a bone changes shape far less than the soft tissue round it, so treating it as rigid loses almost nothing. That claim can be given numbers. A rigid skeleton still knows every force on every bone: the muscles' pulls, the weights, the joints' reactions. From those, the strain in each bone can be worked out after a run, and so can how far the hand would have moved had the bones bent. This chapter does that, and says where the answer is small enough to ignore and where it is not.

By the end you will be able to estimate the strain in a long bone from the bending moment on it, say what makes a hollow bone stiff, and read an error budget for treating bones as rigid.

## The idea, in small steps

**Strain.** When a rod is pulled, it lengthens. The **strain** $\varepsilon$ (no unit) is the change of length divided by the original length. Bone strains are small, so they are counted in **microstrain** (µε): one millionth. A strain of 1000 µε is a lengthening of one part in a thousand, 0.1 %.

**Stiffness of the material.** For small strains, the stress in bone (force per area) is proportional to its strain, $\sigma = E\varepsilon$, with **Young's modulus** $E$ (in pascals). The hard outer layer of a long bone, **cortical bone**, has $E = 17.9$ GPa along the shaft; it yields at a strain of 0.67 % in tension and 0.98 % in compression ([Morgan et al. 2018, Table 1](../appendix/sources.md#morgan-bone-2018)).

**Bending.** A beam bent by a moment $M$ (in N·m) curves. Beam theory takes each cross-section to stay flat as it turns, so the strain across a section varies in a straight line: zero on a middle line, the **neutral axis**, stretched on one side and squeezed on the other. If the section turns by an angle per unit length $\kappa$ (the **curvature**, in radians per metre), the strain a distance $y$ from the neutral axis is

$$\varepsilon = \kappa\,y.$$

The moment the section carries is

$$M = E\,I\,\kappa,$$

where $I$ (in m⁴) is the section's **second moment of area**, the sum over its area of each piece times the square of its distance from the neutral axis. So the largest strain, at the farthest point $c$ from the neutral axis, is

$$\varepsilon_{\max} = \frac{M\,c}{E\,I}.$$

In words: strain grows with the moment and with the section's reach, and falls with its stiffness $EI$.

**A hollow bone.** A long bone's shaft is a tube: a wall of cortical bone round a hollow filled with marrow. For a round outline of radius $R$, the solid disc has $I = \pi R^4/4$. A wall that leaves a hollow of radius $sR$ ($0 \le s \le 1$) removes the inner disc, so

$$I_{\text{tube}} = \frac{\pi}{4}\left(R^4 - s^4R^4\right) = \frac{\pi R^4}{4}\,(1 - s^4).$$

Its area is the disc's times $1 - s^2$. Because $s^4 \le s^2$, the tube keeps a larger share of the disc's stiffness than of its area: material far from the middle does most of the work. The model takes each bone's outline from the atlas surface, a wall of measured thickness inside it, and the factor $1 - s^4$, with $s$ chosen so that the hollow leaves exactly the wall's area. The humerus's wall is 4.4 mm thick ([Tingart et al. 2003, abstract](../appendix/sources.md#tingart2003)); the forearm bones' is taken as 2.5 mm, within 1.5 to 3.5 mm. The thick wall runs over the middle three fifths of each bone ([Drew et al. 2019](../appendix/sources.md#drew2019)) and thins toward the ends.

**From curvature to the hand.** Each section turns relative to the next by its curvature times the distance between them. Adding up those small turns along the bone gives how far its far end turns on its near end; adding up their effect on a point beyond the bone gives how far that point moves. For the arm the point is the hand's grip. Twist about the bone's length is added the same way. This sum is the **error budget** of the rigid model: how far the hand would be from where rigid bones put it.

## A worked example

The upper arm hangs down, the forearm is level, and 2 kg is held in the hand, with no muscle helping the bones. The weight is $2 \times 9.807 = 19.6$ N, 0.314 m in front of the elbow.

- **Bending moment on the humerus:** $M = 19.6 \times 0.314 = 6.16$ N·m.
- **The humerus's section at mid-shaft:** an outline of 327 mm², whose second moment about its weaker axis is 7291 mm⁴ solid. Its wall takes 0.699 of the area, so $s^2 = 1 - 0.699 = 0.301$, $s^4 = 0.091$, and the tube keeps $1 - 0.091 = 0.909$ of the stiffness: $I = 6630$ mm⁴, or $6.63 \times 10^{-9}$ m⁴.
- **Stiffness:** $EI = 17.9 \times 10^9 \times 6.63 \times 10^{-9} = 119$ N·m².
- **Largest strain,** with the outline 11 mm from the neutral axis: $\varepsilon = 6.16 \times 0.011 / 119 = 5.7 \times 10^{-4}$, or 570 µε.

That is about a quarter of what living bone reaches in vigorous running (below), and a twelfth of the strain at which cortical bone yields in tension.

## Try it

The laboratory holds the arm still with the weight in the hand and works out the strain in every section of the humerus, the ulna and the radius, from the loads the rigid skeleton carries. **What loads the bones** adds the arm's own weight; **Bone walls and stiffness** moves the wall thicknesses and modulus to either end of their measured range.

<kenoma-lab name="bone-bending"></kenoma-lab>

1. **Check the worked example.** The lab opens on 2 kg at 90° of elbow bend, the weight alone. The humerus's largest strain is 662 µε, more than the worked example's 570, because along the shaft the section is narrower in places, and the atlas humerus leans a little forward so that it also twists. The forearm's is 789 µε. The humerus's far end turns 0.82° and the forearm's 1.37°, and the hand moves 8.4 mm.
2. **The range of the bone.** Choose the soft set: thin walls and $E = 14$ GPa. The forearm's strain rises to 1272 µε and the hand moves 14.3 mm. The stiff set gives 604 µε and 5.4 mm. The forearm's wall, known least well, moves the answer most.
3. **Predict, then check.** Before doubling the weight to 4 kg, predict the strain. It doubles exactly: beam theory is linear.
4. **The arm's own weight.** Add it. The forearm and hand weigh more than the 2 kg, and the hand moves 11.5 mm.

## Check against measurement

No strain gauge has ever been fixed to a living person's humerus, ulna or radius shaft ([Al Nazer et al. 2012, abstract](../appendix/sources.md#alnazer2012)). Measured strains elsewhere set the scale:

- the shin bone of two people running uphill and downhill reached nearly 2000 µε ([Burr et al. 1996, abstract](../appendix/sources.md#burr1996)), a value the lab draws as a reference;
- the lower end of the radius of ten women doing push-ups and falling on their hands reached 1345 to 3146 µε in compression ([Földhazy et al. 2005, abstract](../appendix/sources.md#foldhazy2005)).

**The model's 2 kg curls.** Applied to the recorded tissue curl of [When tissue's own inertia matters](../solving/inertia.md), with the bodies' pulls along their muscles, the post-processor finds the humerus's largest shaft strain at 513 µε and the forearm's at 1098 µε, about a quarter and a half of the running ceiling. The hand is at most 3.8 mm from where rigid bones put it. Across the range of wall and modulus it is 2.6 to 5.7 mm. In the line model's own curl the strains are 449 and 775 µε and the hand moves 4.4 mm, less than with the weight alone because the elbow flexors' pull relieves the humerus.

## When rigid bones are enough, and when not

The joint angles themselves are untouched: bending only adds a small extra "joint" in the middle of each bone, of 0.5 to 1.5° in these curls.

| Result | What bending does | Rigid bones |
|---|---|---|
| Joint angles | an extra turn of about 1° per bone in daily tasks | fine; report the error |
| Moment arms and muscle forces | attachments move under 1 mm against the joint | fine |
| Where the hand is, for reaching tasks | a few millimetres for 2 kg, more at full effort | not enough: add the error budget |
| Throwing | the humerus twists about 2° per 10 N·m, and pitchers reach some 92 N·m ([Sabick et al. 2004, abstract](../appendix/sources.md#sabick2004)) | elastic bone needed |
| Impacts, falls on the hand | strain rates of 18,000 to 46,000 µε per second ([Földhazy et al. 2005, abstract](../appendix/sources.md#foldhazy2005)); the bones' lowest bending vibrations are near 14 to 16 Hz | elastic bone needed |

## What this model leaves out

- **Elastic bones in motion.** The strain is worked out after the run; the skeleton that moved was rigid. An elastic bone, a few vibration shapes riding on each rigid body, is planned but not built.
- **Fleshy attachments.** A muscle pulls at points; a muscle that arises along a shaft, as brachialis does, is one point, which overstates the bending next to it.
- **Muscles that relieve the bones.** In the tissue curl's post-processing only the elbow's muscles pull; the wrist and finger flexors, which lie along the forearm bones, are left out.
- **The forearm as a frame.** The ulna and radius are two tubes twisting side by side; joined at both ends and by the membrane between them, they resist twist together, so the forearm's twist here is an upper bound.
- **Arm bone itself.** The material constants are the thigh bone's; no tests of arm cortical bone were found.

## Summary

- Strain in a bent bone is $\varepsilon = Mc/(EI)$; a tube's second moment is the solid outline's times $1 - s^4$, so a hollow bone keeps more of its stiffness than of its area.
- Holding 2 kg with no muscle help strains the humerus by about 660 µε and the forearm by about 790 µε, and would move the hand 8.4 mm.
- In the model's 2 kg curls the bones reach a quarter to a half of the 2000 µε measured in running, and the hand moves 3 to 6 mm.
- Rigid bones are enough for joint angles, moment arms and muscle forces; for where the hand is, an error budget of a few millimetres goes with them, and throwing and impacts need elastic bone.

**Next:** [What the model leaves out](limits.md) gathers what this part has found missing.
