# Leverage: moment arms and wrapping paths

**The question.** A muscle bends round bones on its way from one attachment to the other. How strongly does its pull turn the joint it crosses?

The same pull turns a joint strongly or weakly, depending on how far from the joint the muscle passes. A simulator needs that leverage for every muscle at every pose: it converts muscle tension into the torque that moves the bones, and it converts joint motion into the lengthening and shortening that the muscle's fibres feel. For a muscle drawn as one straight line the leverage is easy to find. Real muscles are not straight lines.

By the end you will be able to find the leverage of a muscle from its path alone, whatever shape the path has, and to route a path round the rounded end of a bone.

## A path is a chain of points

[What a muscle is](anatomy.md) described a muscle–tendon unit: fibres and tendon in series, fastened to bone at both ends. The end nearer the trunk is the **origin** and the far end is the **insertion**.

The simulator describes where the unit runs by a **muscle path**: a chain of points, each fixed to one bone, visited in order from origin to insertion. A point in the middle of the chain is a **via point**. It stands for a place where the muscle is held against a bone, the way a cord is held by an eyelet. Between neighbouring points the path is a straight line. The **path length** $L$ is the total of the straight distances between neighbours, in metres.

When a joint turns, the points fixed to one bone move with it and the points fixed to the other stay where they are, so the path length changes. That change is all the muscle ever learns about the joint.

Take the simplest case, the one [Stage 1](muscle-on-bone.md) used. The elbow is a hinge. The origin is a distance $a$ up the upper arm from the hinge and the insertion is a distance $b$ down the forearm. The **elbow angle** $\theta$ is zero when the arm is straight and grows as the elbow bends. Measure positions from the hinge, with the upper arm pointing up. The muscle's origin is at $(0,\ a)$ and its insertion is at $(b\sin\theta,\ -b\cos\theta)$, so by Pythagoras' theorem

$$ L^2 = (b\sin\theta)^2 + (a + b\cos\theta)^2 = a^2 + b^2 + 2ab\cos\theta $$

In words: the squared length is the two squared distances plus a term that is largest when the arm is straight and shrinks as the elbow bends. The last step uses $\sin^2\theta + \cos^2\theta = 1$, which is Pythagoras' theorem for a point on a circle of radius 1.

## Leverage from work

[Torque](../rigid/torque.md) is the turning effect of a force about an axis, in newton-metres (N·m). [Stage 1](muscle-on-bone.md) found that a straight muscle under tension $T$ gives the joint a torque of $T$ multiplied by the perpendicular distance from the hinge to the muscle's line. That distance is the **moment arm**, written $r$, in metres. A drawing gives it for one straight line. For a path with via points and bends, there is no single line to measure to. A different argument gives the moment arm of any path.

[Work](../rigid/energy.md) is force multiplied by the distance moved along the force, in joules (J). Count the work done by the muscle in two ways while the joint turns through a small angle $\Delta\theta$, measured in [radians](../math/derivatives.md).

**At the muscle.** The path shortens by some small amount. Call the change of length $\Delta L$, which is negative when the path shortens. The unit pulls with tension $T$ along its whole length, and its path has shortened by $-\Delta L$. Like a rope hauled in by that amount, it has done work $-T\,\Delta L$.

**At the joint.** The muscle's pull gives the joint some torque $\tau$. A torque that turns a joint through an angle does work $\tau\,\Delta\theta$.

The bones are rigid and the path slides over its points without friction, so no work is stored or lost in between. The two counts are the same work:

$$ \tau\,\Delta\theta = -T\,\Delta L \qquad\text{so}\qquad \tau = T \times \left(-\frac{\Delta L}{\Delta\theta}\right) $$

As the step shrinks, $\Delta L/\Delta\theta$ becomes the [derivative](../math/derivatives.md) of length with respect to angle. The torque is the tension multiplied by a length that depends only on the path:

$$ r = -\frac{dL}{d\theta} \qquad\qquad \tau = T\,r $$

In words: **the moment arm is the rate at which the path shortens as the joint turns, and it is also the joint torque produced by each newton of tension.** Comparing work over an imagined small movement in this way is called the method of **virtual work**.

Nothing in the argument used the shape of the path. It holds for a straight line, for a path through ten via points and for a path that lies on a curved bone. The sign carries meaning: a positive moment arm means that tension bends the elbow, and a negative one means that tension straightens it. When a path crosses several joints, the same argument applied to one joint while the others are held still gives one moment arm for each joint, a [partial derivative](../math/derivatives.md): $r_j = -\partial L/\partial q_j$, where $q_j$ is the angle of joint $j$.

The simulator computes moment arms from the torque side: it adds up the pull of the path on each bone and reads off the torque at each joint (`MusclePath::state` in `crates/biomech/src/path.rs`). Laboratories that measure moment arms on arms from donors use the length side. They keep a small constant tension on the tendon, move the joint slowly and record how far the tendon travels, then take the slope of travel against angle. [Murray et al. 2002, equation 1](../appendix/sources.md#murray2002) state the rule in this form, and credit the method to An and co-authors, whose 1984 paper lists it as one of three ways to find a moment arm ([An et al. 1984, abstract](../appendix/sources.md#an1984-moment-arms)).

### The two definitions agree

For the straight path, differentiate $L = \sqrt{a^2 + b^2 + 2ab\cos\theta}$. The derivative of a square root $\sqrt{u}$ is the derivative of $u$ divided by $2\sqrt{u}$, and the derivative of $\cos\theta$ is $-\sin\theta$:

$$ \frac{dL}{d\theta} = \frac{-2ab\sin\theta}{2L} \qquad\text{so}\qquad r = \frac{ab\sin\theta}{L} $$

Now measure the perpendicular distance directly. The hinge, the origin and the insertion are the corners of a triangle. Its area is half of one side times the height above that side. Taking the upper arm as the side, the height is $b\sin\theta$ and the area is $\tfrac12 ab\sin\theta$. Taking the muscle as the side, the height is the perpendicular distance $d$ from the hinge and the area is $\tfrac12 L d$. The two areas are equal, so $d = ab\sin\theta/L$, which is the same expression.

### Tendon travel is the moment arm added up

The moment arm is a rate of change of length. By the [fundamental theorem of calculus](../math/integrals.md), adding a rate up gives back the change. Between two elbow angles $\theta_1$ and $\theta_2$ the path shortens by

$$ L(\theta_1) - L(\theta_2) = \int_{\theta_1}^{\theta_2} r\,d\theta $$

In words: the shortening is the area under the curve of moment arm against angle. This shortening is called the **tendon excursion**, because it is how far the tendon end would travel if the muscle belly were held still. Dividing it by the angle turned gives the average moment arm over that range.

The same rate also sets the speed of the muscle. Write $\dot\theta$ for the rate at which the elbow angle changes, in radians per second; a dot over a symbol marks its rate of change with time. The path then changes length at $-r\,\dot\theta$ metres per second, which is the speed that the [force–velocity curve](force-velocity.md) needs.

## A worked example

A muscle has its origin 20 cm above the elbow and its insertion 4.5 cm below it. The elbow is bent to 90°, so the two attachments and the hinge form a right-angled triangle with sides 4.5, 20 and 20.5 cm.

| Quantity | Calculation | Result |
|---|---|---|
| Path length at 90° | $\sqrt{20^2 + 4.5^2}$ | 20.5 cm |
| Moment arm at 90° | $20 \times 4.5 \div 20.5$ | 4.39 cm |
| Torque from 100 N of tension | $100 \times 0.0439$ | 4.39 N·m |
| Path length at 85° | $\sqrt{420.25 + 180\cos 85°}$ | 20.879 cm |
| Path length at 95° | $\sqrt{420.25 + 180\cos 95°}$ | 20.114 cm |
| Shortening over those 10° | $20.879 - 20.114$ | 0.765 cm |
| Shortening ÷ angle turned | $0.765 \div 0.17453$ rad | 4.385 cm |
| Path length with the arm straight | $20 + 4.5$ | 24.5 cm |
| Tendon excursion from 0° to 90° | $24.5 - 20.5$ | 4.0 cm |
| Average moment arm from 0° to 90° | $4.0 \div 1.5708$ rad | 2.55 cm |

The slope taken over a step of 10° is within 0.005 cm of the exact moment arm. The average over the first 90° is far below the value at 90°, because the moment arm starts from nothing when the arm is straight.

## Try it: a moment arm found two ways

<kenoma-lab name="path-moment-arm"></kenoma-lab>

1. **Check the worked example.** With the controls as they are, the path length reads 20.5 cm. The moment arm reads 4.390 cm as torque per unit of tension and 4.385 cm as shortening ÷ angle turned. The shortening since the straight elbow is 4 cm.
2. **Shrink the step.** Set the step $\Delta\theta$ to 1°. The second reading becomes 4.390 cm. Now set it to 90°: the chord on the length plot spans 45° to 135° and the reading falls to 4.000 cm. The slope of a chord is the moment arm only when the chord is short.
3. **Predict, then check.** Before moving the elbow: what is the moment arm with the arm straight? Set the angle to 0°. It is zero. The straight path runs down the middle of both bones and through the hinge, so pulling on it turns nothing.
4. **Find the largest moment arm.** The readouts give 4.5 cm at 103°. The largest moment arm of a straight path is the shorter of its two distances from the hinge, here the 4.5 cm to the insertion, because no line through the insertion can pass farther from the hinge than the insertion itself. It is reached where the muscle meets the forearm at a right angle. Set the insertion to 2.2 cm and predict the new largest value before you look. It is 2.2 cm, whatever the distance to the origin.
5. **Bend the path.** Put the insertion back to 4.5 cm, choose the path through a via point and straighten the elbow. The via point holds the muscle 3 cm in front of the upper arm, and the moment arm at 0° is now 1.355 cm. The two readings still agree at every angle: the rule holds for a path of any shape.
6. **Press Play** and watch the bar on the ruler shorten as the elbow bends. Its speed along the ruler, for each radian per second of elbow speed, is the moment arm.

## Where the straight line goes wrong

Step 3 showed a path with no leverage at all when the arm is straight. Living elbows do not behave like that. In two arms measured over the range 25° to 120°, the moment arm of biceps, the muscle on the front of the upper arm, varied by 40% and 52% of its largest value ([Murray et al. 1995, Table 2](../appendix/sources.md#murray1995)). A straight line from the top of the upper arm to a point 4.7 cm down the forearm varies by 63% over the same range, because it has fallen to 1.7 cm by 25° and keeps falling towards zero.

A whole model built from straight lines does worse. The Arm26 model of the arm ([Arm26](../appendix/sources.md#arm26-osim)) is normally used with wrapping surfaces. In a copy with those surfaces removed, the OpenSim program that the model was made for computes a moment arm of −0.26 cm with the arm straight for brachialis, the muscle that lies under biceps: a muscle whose job is to bend the elbow would straighten it. The triceps of that copy, the muscle on the back of the upper arm that straightens the elbow, has a moment arm of −2.41 cm at 20° that shrinks to −0.76 cm at 130°.

The cause is the same in each case. Bone is in the way and the straight line ignores it. The lower end of the upper arm bone is rounded like a spool: in ten arms the two rounded surfaces that the forearm bones turn on had radii of 0.9 to 1.2 cm and 0.6 to 0.9 cm ([Murray et al. 2002, Table 1](../appendix/sources.md#murray2002)). A muscle crossing the joint has to pass round that spool and round whatever tissue lies on it.

## The taut string

A muscle under tension pulls itself as short as its surroundings allow. One published method treats the path as a frictionless elastic band stretched over obstacles that stand for bones and neighbouring muscles, and gives the obstacles simple shapes such as spheres and cylinders ([Garner and Pandy 2000, abstract](../appendix/sources.md#garner2000-obstacle-set)). Such an obstacle is a **wrapping surface**. The simulator does the same (`crates/biomech/src/wrap.rs`).

Picture a string pulled tight between two points with a round post between them. The string runs straight from the first point until it just touches the post, lies against the post for a while, and leaves it in a straight line towards the second point. Each straight piece touches the post without cutting into it. A line that touches a circle at one point is a **tangent** to the circle, and the place where it touches is a **tangent point**.

Look along the axis of the post, so that it appears as a circle of radius $R$. Let the first point be at distance $a$ from the centre and the second at distance $b$, and let $\varphi$ be the angle at the centre from one point round to the other, measured the way the string goes round. The length of the taut string follows in four steps.

**Step 1: the first straight piece.** A tangent meets the radius drawn to its tangent point at a right angle. So the centre, the tangent point and the first point form a right-angled triangle whose long side is $a$ and one of whose short sides is $R$. By Pythagoras' theorem the straight piece has length $\sqrt{a^2 - R^2}$. The angle $\alpha$ at the centre of that triangle has cosine $R/a$, because the cosine is the side next to the angle divided by the long side.

**Step 2: the second straight piece.** In the same way its length is $\sqrt{b^2 - R^2}$, and the angle $\beta$ at the centre has cosine $R/b$.

**Step 3: the arc.** Of the whole angle $\varphi$ at the centre, $\alpha$ is used up before the string reaches the post and $\beta$ after it leaves. The string lies on the post through the angle $\varphi - \alpha - \beta$. An arc of a circle is its radius multiplied by its angle in radians, so the arc has length $R\,(\varphi - \alpha - \beta)$.

**Step 4: add them.**

$$ L = \sqrt{a^2 - R^2} + \sqrt{b^2 - R^2} + R\,(\varphi - \alpha - \beta) $$

In words: tangent, plus arc, plus tangent. If $\varphi$ is smaller than $\alpha + \beta$ the arc would have a negative length. That means the straight line between the points already clears the post, and the path is that straight line.

Now let the post be the rounded end of the upper arm bone, centred on the elbow's hinge, with a muscle passing in front of it. The origin is fixed to the upper arm and the insertion swings round the hinge at a fixed distance, so $a$, $b$, $R$, $\alpha$ and $\beta$ never change. Bending the elbow by $\Delta\theta$ reduces $\varphi$ by $\Delta\theta$ and nothing else. Only the arc changes, by $-R\,\Delta\theta$:

$$ r = -\frac{dL}{d\theta} = R $$

In words: **while the muscle lies on a cylinder centred on the hinge, its moment arm is the radius of the cylinder**, at every angle. This is a cord over a pulley. The torque side agrees: the pull on the forearm acts along the last straight piece, which is tangent to the circle, and a tangent passes the centre at a distance of exactly one radius.

Two more facts complete the picture.

- **Points at different heights along the cylinder.** The string then climbs the cylinder as it goes round, in a screw-shaped curve. Slit the cylinder lengthways and unroll it flat, and the whole taut string becomes one straight line on the flat sheet. Its length is $\sqrt{L_\text{flat}^2 + h^2}$, where $L_\text{flat}$ is the length found in step 4 and $h$ is the difference in height. Turning the joint still lengthens the flat part by $R$ per radian, but only the share of that change along the climbing line shortens the path, so the moment arm is $R \cos\gamma$, where $\gamma$ is the angle at which the string climbs, measured from the circle round the post: $\cos\gamma = L_\text{flat} / \sqrt{L_\text{flat}^2 + h^2}$. A cord whose ends are level has the radius for its moment arm; one that climbs has less, never more ([Proved properties, Muscle paths](../appendix/proofs.md#muscle-paths)).
- **A sphere.** The taut string over a ball lies in the flat plane that contains the two points and the centre of the ball. In that plane the ball is a circle, and steps 1 to 4 apply unchanged.

The shortest path between two points that stays on a surface is called a **geodesic**. The screw-shaped curve on the cylinder and the arc on the ball are the geodesics of those surfaces.

**Worked example.** Give the muscle of the first example a cylinder of radius 1.5 cm at the elbow and bend the elbow to 10°. The attachments are $180° - 10° = 170°$ apart at the hinge.

| Quantity | Calculation | Result |
|---|---|---|
| First straight piece | $\sqrt{20^2 - 1.5^2}$ | 19.944 cm |
| Second straight piece | $\sqrt{4.5^2 - 1.5^2}$ | 4.243 cm |
| Angle $\alpha$ | angle whose cosine is $1.5 \div 20$ | 85.70° |
| Angle $\beta$ | angle whose cosine is $1.5 \div 4.5$ | 70.53° |
| Angle of the arc | $170 - 85.70 - 70.53$ | 13.77° = 0.2404 rad |
| Length of the arc | $1.5 \times 0.2404$ | 0.361 cm |
| Path length | $19.944 + 4.243 + 0.361$ | 24.547 cm |
| Moment arm | the radius | 1.5 cm |
| Straight line, for comparison | length 24.444 cm | moment arm 0.639 cm |

The path round the cylinder is one millimetre longer than the straight line, and has more than twice the leverage.

## Try it: a path round the end of a bone

<kenoma-lab name="wrapping"></kenoma-lab>

1. **Check the worked example.** The view is a close-up of the elbow; the origin is 20 cm up the upper arm, beyond its top edge. The arc on the cylinder reads 13.77° and 0.361 cm. Round the cylinder the path is 24.547 cm long with a moment arm of 1.5 cm. The straight line is 24.444 cm long with a moment arm of 0.639 cm.
2. **Straighten the elbow.** Set the angle to 0°. The straight line passes through the hinge and has no moment arm. The path round the cylinder keeps 1.5 cm.
3. **Predict, then check.** As the elbow bends, the straight line moves away from the hinge. At what angle does it stop touching the cylinder? It must be where the straight line's own moment arm reaches 1.5 cm. The readout gives 23.77°. Set the angle to 30°: the two paths are now the same line, with a moment arm of 1.875 cm.
4. **Change the radius** to 2.3 cm and straighten the elbow. The moment arm is 2.3 cm and the path stays on the cylinder until 37.3°.
5. **Switch to the extensor.** Choose the extensor and set the radius to 2 cm. This muscle runs down the back of the upper arm to the hook of the forearm bone that you feel as the point of your elbow. With the arm straight it does not touch the cylinder, and its moment arm is −2.16 cm. Bend the elbow slowly. The moment arm peaks at −2.42 cm near 26°, and from 61.4° onward the tendon lies on the cylinder and the moment arm stays at −2.00 cm.
6. **Read the thin line.** Keep the extensor and go to 120°. The straight line through the bone has a moment arm of −0.11 cm, and at 130° it is +0.26 cm: the straight line has passed to the other side of the hinge. Press **Play** from 0° to watch it happen.

## Muscles that cross two joints

Some muscles cross two joints. Both heads of biceps start on the shoulder blade ([Murray et al. 2002, Methods](../appendix/sources.md#murray2002)) and end on the forearm, so they cross both the shoulder and the elbow. Such a muscle is a **two-joint muscle**. It has one path length that depends on both angles, and one moment arm for each joint:

$$ r_\text{shoulder} = -\frac{\partial L}{\partial q_\text{shoulder}} \qquad r_\text{elbow} = -\frac{\partial L}{\partial q_\text{elbow}} $$

In words: hold one joint still, turn the other, and take the rate at which the path shortens. Two things follow. One tension turns both joints at once, with torque $T\,r_\text{shoulder}$ at the shoulder and $T\,r_\text{elbow}$ at the elbow. And for small movements the change of length is the sum of what each joint contributes: $\Delta L \approx -r_\text{shoulder}\,\Delta q_\text{shoulder} - r_\text{elbow}\,\Delta q_\text{elbow}$.

In the Arm26 model with straight-line paths, with the upper arm hanging and the elbow at 90°, the long head of biceps has moment arms of 1.67 cm about the shoulder and 4.88 cm about the elbow (computed by OpenSim from [Arm26](../appendix/sources.md#arm26-osim)). A tension of 100 N therefore gives 1.67 N·m at the shoulder and 4.88 N·m at the elbow together. Raising the upper arm forward by 30°, which is 0.524 rad, shortens the muscle by $1.67 \times 0.524 = 0.87$ cm. Straightening the elbow by $0.87 \div 4.88 = 0.179$ rad, about 10°, lengthens it again by the same amount. The length of a two-joint muscle, and with it the [force its fibres can give](force-length.md), cannot be known from one joint alone.

## Check against measurement

Murray and co-authors measured elbow moment arms in ten arms from donors by the tendon travel method: each muscle was loaded with a constant 7.5 N, the forearm was moved slowly, and the slope of tendon travel against elbow angle was taken ([Murray et al. 2002, Methods](../appendix/sources.md#murray2002)). They report the largest moment arm of each muscle, the elbow angle at which it occurred, and the range of both across the ten arms ([Murray et al. 2002, Table 3](../appendix/sources.md#murray2002)), and the average moment arm over 20° to 120° ([Murray et al. 2000, Table 2](../appendix/sources.md#murray2000)).

**The largest moment arm.** Step 4 of the first laboratory found that the largest moment arm of a straight path is the shorter of its two distances from the hinge. The same study measured that shorter distance on the bones of every arm and compared it with the largest measured moment arm, in 58 muscles in all. The best straight line through the measurements is

$$ \text{largest moment arm} = 0.957 \times \text{shorter distance} + 0.16\ \text{cm} $$

and the shorter distance accounts for 97% of the variation between muscles ([Murray et al. 2002, Results and Fig. 2](../appendix/sources.md#murray2002)). The straight-path rule says the slope is 1 and the offset is 0. For a shorter distance of 4.7 cm the measured line gives 4.66 cm, and for 2 cm it gives 2.08 cm.

**The shape over the range.** The table compares three straight paths and one wrapped path with the measurements. For each flexor the shorter distance is set to the measured mean of the largest moment arm, so the largest value agrees by construction. The longer distance is a plain choice: 30 cm for biceps, near the top of a 32 cm upper arm bone; 10 cm for brachialis; and 23 cm for brachioradialis, a slender muscle that runs from just above the elbow to the wrist end of the forearm, near the far end of a 24 cm forearm bone. The two bone lengths are the means of the ten measured arms ([Murray et al. 2002, Table 1](../appendix/sources.md#murray2002)). The extensor is the one in the second laboratory with a 2 cm cylinder.

| Muscle | Model: largest, at angle | Measured: largest, at angle (range of angle) | Model: average | Measured: average |
|---|---|---|---|---|
| Biceps | 4.7 cm at 99° | 4.7 ± 0.4 cm at 88° (80°–93°) | 3.73 cm | 3.7 ± 0.3 cm |
| Brachialis | 2.6 cm at 105° | 2.6 ± 0.3 cm at 88° (76°–102°) | 2.00 cm | 2.1 ± 0.3 cm |
| Brachioradialis | 7.7 cm at 109.5° | 7.7 ± 0.7 cm at 108° (100°–118°) | 5.77 cm | 5.4 ± 0.6 cm |
| Triceps | −2.42 cm at 26° | −2.3 ± 0.3 cm at 44° (31°–62°) | −2.09 cm | −2.0 ± 0.2 cm |

Averages are over 20° to 120° for the flexors and 30° to 120° for triceps, as in the measurements. Each ± is one standard deviation across the measured arms.

The averages all fall within one standard deviation of the measured means. The angle of the largest moment arm is right for brachioradialis and wrong for the other three. A straight path always peaks beyond 90°, and the measured peaks of biceps and brachialis come at 88°: the model is 11° and 17° late, and later than any measured arm. The wrapped triceps peaks 18° early, before any measured arm, and is then constant once the tendon lies on the cylinder. In two measured arms the triceps moment arm varied by 38% and 29% of its largest value over the range ([Murray et al. 1995, Table 2](../appendix/sources.md#murray1995)). A round cylinder centred on the hinge cannot reproduce that. This is the second laboratory's teaching model; the arm itself, since elbow round E4, wraps each head of triceps on a surface fixed to the olecranon, read off the bone, and its lever falls with the bend inside Murray's ten arms ([below](#research-update-the-tricepss-lever-falls-as-the-olecranon-turns)).

## Research update: where a muscle is held decides which way it turns

*From tissue round 20 (`tissue-round20-ecrb.md`, sections 2 and 9.5), merged on 28 November 2026. The body it describes was staged then; since 1 December 2026 it is in the default arm.*

Extensor carpi radialis brevis, a muscle that bends the wrist back, starts at the lateral epicondyle, close to the elbow's axis. So a few millimetres decide which way it turns the elbow. In three embalmed arms whose muscles were replaced by strings, it bent the elbow at every angle measured. Its moment arms were 0.7 to 13.9 mm at 60° of flexion, 1.3 to 17.0 mm at 85° and 3.4 to 19.7 mm at 110° ([Ettema et al. 1998, Table 2](../appendix/sources.md#ettema1998); the angle convention is **judged** from the paper's methods). Until own-mesh stage 4b the line model agreed, with +6.4, +13.1 and +17.7 mm, from the origin the atlas drew.

**From own-mesh stage 4b to elbow round E2 the line model disagreed.** Stage 4b moved the line's origin to the middle of the footprint measured on the bone ([Bernholt et al. 2020](../appendix/sources.md#bernholt2020)), and from there the line straightened the elbow: −2.2 mm at 60°, about −4.9 mm at 85° and −6.6 mm at 110°, with the forearm midway. All three of Ettema's arms bent the elbow there. Two other sources seemed to point the other way, and research lane R50a read both again:

- **The textbook.** Gray's muscle-by-muscle account of actions gives extensor carpi ulnaris and extensor digitorum an action at the elbow, straightening it, and gives extensor carpi radialis brevis none ([Gray 1918, p. 456](../appendix/sources.md#gray1918)). The sentence earlier quoted, on p. 323, groups "the Extensors of the wrist" as helping to straighten the elbow; that group includes extensor carpi radialis longus, which the same book, and every measurement, make a muscle that bends it.
- **The sarcomeres in surgery.** In thirteen patients with tennis elbow, laser light diffracted by the muscle's fibres gave their sarcomere length at several elbow angles ([Lieber et al. 1997](../appendix/sources.md#lieber1997acta)). The paper pools two groups of patients whose curves are shifted by 30°, so its "3.34 then 3.81 µm" are one 30° step apart, not the two ends of the bend. Read from its figure, the group whose shortest length came at 30° changed by −0.17 µm from 0° to about 95°, and the other group by +0.21 µm (**derived**, R50a): together, near zero. A sarcomere change this small rules out a large lever held over the whole bend, but cannot fix the sign of a lever of a few millimetres.

So no measurement shows the muscle straightening the elbow, and the only direct measurements of its excursion, Ettema's, all show it bending it. Why did the line and the tissue body differ? Only by the origin point. A string from a point a few millimetres from the axis has a lever that changes with the point's place, and the footprint runs 28 mm, from the epicondyle down across the joint line. Its lower fifth lies on the joint's capsule over the head of the radius, not on bone, and the capsule is not fixed to the humerus as the elbow turns, so averaging it into a point fixed to the humerus is not supported by the anatomy (**judged**, R50a).

**Since elbow round E2 the line agrees.** Its origin is now the footprint's first point, 0.1 mm above, 5.5 mm in front of and 3.7 mm towards the middle from the lateral epicondyle in Bernholt's ten male arms, the same point the body below is held at; the point is **measured**, and taking it as the line's origin is **judged**. The women's half of the average is missing: all ten arms were men's. From there the line bends the elbow by +4.58, +4.96 and +4.40 mm at 60°, 85° and 110° with the forearm midway, and by +4.55, +4.95 and +4.42 mm averaged over 30° either way, as Ettema's fit averages it: inside all three arms' range at every angle (`the_ecrb_line_turns_the_elbow_as_ettemas_three_arms_do`). Near the straight arm it bends the elbow by 0.7 mm. Set beside Lieber's patients with the forearm turned palm down, as theirs were, the model's sarcomeres shorten by 0.26 µm from the straight elbow to 95°, just beyond the group that shortened; that is printed, not tested, because the patients had tennis elbow, their wrists were not checked and the paper gives no spread (`ecrb_sarcomere_change_with_elbow_beside_lieber_1997`).

**What went wrong.** As first built, it straightened the elbow: −10.7 mm at 60°. The atlas binds the body's origin to the humerus over 31 mm behind and above the lateral epicondyle. That patch is where the neighbouring extensor carpi radialis longus arises, according to the attachments measured in 10 male arms ([Bernholt et al. 2020, Table 2](../appendix/sources.md#bernholt2020)). In those arms the shorter muscle's own footprint runs from the epicondyle (5.5 mm in front of it) down to 20.7 mm below it and 18.2 mm in front. A body bound over a long patch acts like a clamp. The binding can hold a twisting load, so the line of the pull need not pass through the origin, as a tendon's must. Held there, the pull ran 10 to 12 mm behind the elbow's axis.

**What the model does now.** The body is cut through the measured footprint's first point and held there by a short **tendon of origin**, a tendon by which a muscle arises from bone, 12.6 to 12.9 mm long, instead of a bound patch. Its moment arms become +4.2, +4.9 and +4.7 mm at 60°, 85° and 110°, half active (+4.3, +5.0 and +4.7 mm since elbow round E2, whose line sets the direction of the cut). All three are inside the three measured arms' range and below their means (5.7, 9.9 and 13.0 mm). The test `the_staged_ecrb_body_turns_the_elbow_as_ettemas_three_arms_do` compares them with Ettema's arms and passes. The longer muscle keeps its long bound origin, because that origin is measured.

**Staged, then the default.** With its tendon of origin the body's 2 kg curl was first run to the end in tissue round 20. It followed its path, ending 0.12° from 110°, but its contact check failed: a pair of bodies meant to be kept apart went 1.06 mm into each other, beyond the 1 mm the curl allows, and the surfaces of extensor carpi radialis longus and this body overlapped by 1.83 mm. The atlas had drawn the two muscles into each other; once the builder pushed this body out of its neighbours (tissue round 21) and the triceps' starting shapes were freed of each other (tissue round 22), its curl met every check, and since 1 December 2026 the body is part of the default arm ([Line muscles beside tissue bodies](../solving/line-and-tissue.md)).

## Research update: every forearm muscle beside the same strings

*From elbow round E3 (`elbow-e3.md`), 30 November 2026.*

Ettema's three arms give more than extensor carpi radialis brevis. Of the forearm muscles that cross the elbow, the study strung brachioradialis (its most proximal and most distal fibres as two strings), pronator teres, flexor carpi radialis, flexor carpi ulnaris, both radial wrist extensors and extensor carpi ulnaris ([Ettema et al. 1998, Table 2](../appendix/sources.md#ettema1998)). Each string ran from a screw at the muscle's marked origin to a screw at its insertion, or, for the wrist's muscles, to the forearm bone at the level of the wrist's grooves, with the hand plated straight. That is what the line model is: a string from point to point. So each line is held to the test that extensor carpi radialis brevis passes: at 60°, 85° and 110° of flexion, with the forearm midway and averaged over 30° either way, its moment arm must lie within the three arms' range.

| Muscle | Model at 60° / 85° / 110°, forearm midway (mm) | Three arms (mm) | Test |
|---|---|---|---|
| brachioradialis | 56.6 / 71.6 / 76.8 | 29.6–79.9 / 49.7–115.7 / 52.4–175.5 (both strings) | passes |
| extensor carpi radialis longus | 19.1 / 24.3 / 25.4 | 14.1–26.9 / 20.4–35.7 / 23.6–51.1 | passes |
| extensor carpi radialis brevis | 4.6 / 5.0 / 4.4 | 0.7–13.9 / 1.3–17.0 / 3.4–19.7 | passes |
| pronator teres | 14.7 / 18.1 / 18.6 | 17.4–37.4 / 17.3–25.0 / 10.5–24.8 | fails at 60° |
| flexor carpi radialis | 11.4 / 12.7 / 11.6 | −4.1–4.0 / 5.4–7.8 / 6.2–11.9 | fails at 60° and 85° |
| flexor carpi ulnaris | 0.8 / 5.0 / 8.4 | −1.6–1.4 / 3.7–5.4 / 5.6–7.3 | fails at 110° |
| extensor carpi ulnaris | −5.5 / −4.9 / −3.4 | 1.3–4.4 / 4.2–14.4 / 3.2–15.9 | fails at all three, on direction |

The averages over the forearm's turn differ from these by 0.7 mm or less. Ettema's arms were embalmed and their sex and age are not reported. Two muscles that do not cross the elbow at all, pronator quadratus and the lower parts of supinator, still showed "levers" of up to 4.4 mm in the same table, so a value within about 4 mm of zero is within the method's own scatter (**judged**).

**Why a line fails: the place it starts.** As for extensor carpi radialis brevis, a string that starts h mm above the elbow's axis and a mm in front of it, and runs down the forearm, has a moment arm of about $h \sin\theta + a \cos\theta$ at flexion $\theta$. Fitting that to each of Ettema's arms says where each screw effectively sat (**derived**, `tools/research/e3/strings.py`). The model's flexion axis lies 4.7 mm below and 5.7 mm in front of the lateral epicondyle.

- **Extensor carpi ulnaris.** Its attachment was measured in ten male arms 8.5 to 13.8 mm below the lateral epicondyle ([Bernholt et al. 2020](../appendix/sources.md#bernholt2020)): all of it 3.7 to 9.0 mm below the model's axis. A string from any point of that footprint straightens the elbow, by 1.9 to 8.9 mm (**derived**). The strings fitted to Ettema's arms start 3.8 to 13 mm *above* the axis, next to where their strings for extensor carpi radialis brevis started: at the common tendon on the epicondyle, not on the muscle's own footprint (**judged**). Nor is the model's axis the cause. In fifteen elbows measured by CT the axis left the bone 9.2 ± 5.2 mm below and 11.4 ± 4.1 mm in front of the lateral epicondyle ([Gan et al. 2024, Table 2](../appendix/sources.md#gan2024); eight men, seven women), lower and further forward than the model's, but within 1.4 standard deviations; moved there, every point of the footprint still straightens the elbow at 60° (by 4.4 to 7.3 mm) and at 85° (by 0.3 to 5.0 mm) (**derived**). So the test fails on a disagreement between two measurements of where the muscle arises, not on a fault in the line, and the origin was not moved. The textbook has the muscle straighten the elbow ([Gray 1918, p. 456](../appendix/sources.md#gray1918)); a textbook does not stand against a measurement, so the textbook's check now asks only extensor digitorum, which Ettema did not measure.
- **Flexor carpi radialis.** Its origin is still where the atlas draws it, 12.7 mm above the axis and 1 mm in front. Ettema's strings start 4 to 8 mm above it and 2 to 12 mm behind it, so their lever is near zero at 60° and grows as the elbow bends. The only measured place is the centre of the whole common flexor tendon's footprint ([Frangiamore et al. 2018](../appendix/sources.md#frangiamore2018), ten men); a line from there gives 6.9, 8.4 and 8.5 mm: nearer, but still outside at 60° and 85° (**derived**). The muscle's own part of that footprint has not been measured, so the origin was not moved.
- **Flexor carpi ulnaris.** 1.1 mm above the three arms at 110° only, from the atlas's origin, which lies a little further behind the axis than Ettema's strings. The common footprint's centre would put it outside at every angle (**derived**), so it was not moved.
- **Pronator teres.** Its origin is the measured centre of its footprint (Frangiamore). Its largest lever, 18.8 mm at 101°, matches the mean of Murray's ten arms, 17 ± 3 mm at 100° ([Murray et al. 2002](../appendix/sources.md#murray2002)); Ettema's three arms are larger, and stay large down to 60°, where the model is 14.7 mm. The two measurements disagree, and the model sits with the larger, sexed study.

Tests: `the_brachioradialis_line_…`, `the_ecrl_line_…`, `the_pronator_teres_line_…`, `the_fcr_line_…`, `the_fcu_line_…` and `the_ecu_line_turns_the_elbow_as_ettemas_three_arms_do` in `atlas_forearm.rs`. Four of the six fail, and are reported as failures in [Where the model disagrees](../accuracy/disagreements.md).

## Research update: the triceps's lever falls as the olecranon turns

*From elbow round E4 (`elbow-e4.md`), 30 November 2026.*

**What was measured.** Murray's ten arms (five from men, five from women, unembalmed) give the triceps's moment arm at every angle from 30° to 120° as ten curves ([Murray et al. 2002, Fig. 5](../appendix/sources.md#murray2002)). The triceps was measured as one muscle: one wire from the lateral head's origin to the olecranon, the bony point of the elbow, under a steady 7.5 N. The curves are only drawn, not tabulated, so this round read the figure twice, independently, by tracing its pixels (**derived**; the two readings agree within 0.11 mm, and the sorted ten values within 0.02 mm from 40° to 110°). Every arm's lever falls as the elbow bends. Their mean is 22.5 mm at 40°, 21.8 at 60°, 18.9 at 90° and 16.5 at 120°, and the ten arms span 17.6 to 27.6 mm at 40° and 10.7 to 19.0 mm at 120°. The curves are not labelled. Matching each curve's peak to the per-arm peaks of the paper's Fig. 4 and Table 1 gives eight of the ten their arm and sex; two remain one man's and one woman's, in unknown order. With five arms of each sex, the plain mean of the ten weights the sexes equally.

**Why the old model could not follow.** Each head's path wrapped a cylinder centred on the elbow's axis, fixed to the upper arm. A cord on such a cylinder has the cylinder's radius as its lever at every angle (step 4 of the second laboratory), so the levers were 24.5, 22.8 and 18.5 mm everywhere. The long and lateral heads lay above every one of Murray's arms at 90° and beyond.

**The new surface.** The tendon actually rides over the back of the olecranon. The olecranon belongs to the forearm's ulna and turns forward and down about the axis as the elbow bends. So each head now wraps a cylinder **fixed to the ulna**, parallel to the axis but not on it. Its size and place are read off the model's own ulna, and nothing is fitted to a lever curve:

1. Take the ulna's surface within half the tendon's measured width (23.7 mm) of the insertion's level, seen along the axis. Its **convex outline** is the shape a tendon can lie on, since a tendon bridges hollows.
2. Take the stretch of that outline from the olecranon's tip to the insertion.
3. For each angle the elbow reaches, take how far that stretch lies behind the axis in the direction square to the upper arm. This is its *support*: the lever a tendon pressed onto it would have. Where the back of the trochlea lies further behind the axis, take that instead. The trochlea is the humerus's pulley-shaped end, and in deep flexion the tendon lies on it, covered by 0.79 mm of cartilage ([Miyamura et al. 2019](../appendix/sources.md#miyamura2019)). The trochlea is a circle about the axis, so as the ulna turns it stays put, seen from the ulna. Add half the tendon's measured thickness at its insertion, 6.8 mm ([Keener et al. 2010](../appendix/sources.md#keener2010)).
4. Find the circle through the insertion whose own support matches that best (least squares). The tendon's line of action then lies on the circle and meets the bone at its insertion.

The circle matches the bone's support within 2.8 to 3.5 mm, worst near full extension, where it cannot both pass through the insertion and reach half a tendon's thickness beyond the bone (**constructed**). The two surfaces, the olecranon and the trochlea, could not be wrapped one after the other: the path solver needs each surface's end points to lie outside the next surface, and these two overlap. One circle stands for both.

| Head | 30° | 60° | 90° | 120° | Murray's ten arms at 30 / 60 / 90 / 120° |
|---|---|---|---|---|---|
| long | 24.7 | 22.6 | 19.7 | 16.7 | 17.1–28.0 / 18.0–25.6 / 15.0–20.5 / 10.7–19.0 mm |
| lateral | 24.5 | 23.0 | 19.9 | 16.0 | |
| medial | 24.5 | 23.8 | 20.5 | 15.6 | |

Each head now lies inside the ten arms' range at every 10° from 30° to 120°. Its peak over Murray's range, 24.5 to 24.7 mm at 30° to 38°, lies within Table 3's 18 to 28 mm and within 10° of its 31° to 62° (`atlas_arm.rs`, `the_triceps_lines_turn_the_elbow_as_murrays_ten_arms_do`, passes). The medial head touches the top of the range at 90° (20.5 mm). From the peak to 120° the levers fall by 32 to 37%, more than the median arm's 21%. In deep flexion the circle undershoots the trochlea: at 145° the lateral and medial lines pass 5.2 and 3.9 mm into the bone (**judged**: beyond the measured range).

The same three heads as tissue bodies were already held to Table 3 (tissue round 21). Their test now also holds the whole muscle to Fig. 5's ten curves at each of its angles. On E4's model the bodies' lever lay inside the ten arms at 30°, 44°, 60°, 75° and 90° (23.7 mm falling to 15.5 mm), and the long and lateral bodies, which wrap the bone by contact and know nothing of the lines' cylinders, followed the new lines within about a millimetre to 75°. The medial body lay 5 to 11 mm inside its line: its deep insertion puts its pull nearer the axis than the surface rule, which gives it the superficial tendon's thickness, allows (**judged**). The run then stopped on the solver, before 120°: relaxing the bodies after 90° did not settle. It is not yet known whether E4's change caused that.

**The supinator's humeral part.** Supinator, the muscle that turns the palm up, also arises from the humerus: from the base of the lateral epicondyle, along the lateral collateral ligament, in 15 of 18 elbows ([Calixto Ballesteros et al. 2015](../appendix/sources.md#calixto2015)). The model's supinator arose from the ulna only. A line for the humeral part now exists, **staged**: it is built only in the variant `supinator-humeral`. It arises at the ligament's measured humeral centre ([Bernholt et al. 2020](../appendix/sources.md#bernholt2020), ten men) and takes a third of the muscle's volume, which is Ettema's assumption, not a measurement. Ettema strung the part's most proximal fibres. Those strings turned the forearm by 2.4 to 9.6 mm and the elbow by 4.5 to 21.8 mm. The model's line turns the forearm by only 0.9 to 2.0 mm, and the elbow by 0.1 mm, because the ligament's centre lies about 1 mm from the elbow's axis. Both tests fail, so the part stays staged. Ettema does not say where on the humerus his string started; that is a data request.

## What this model leaves out

- **The true shape of the bones.** A cylinder centred on the hinge is the simplest obstacle. The measured peak angles show that it is too simple. [Stage 3](whole-arm-1d.md) builds each path from an anatomy atlas: attachments where the muscle's surface meets the bone, and a wrapping surface sized from the muscle's own course past the joint.
- **Muscles with width.** A muscle that attaches along a broad area is given one path through one point. Different fibres of the same muscle have different moment arms.
- **Turning of the forearm.** The laboratories keep the elbow in one plane. Turning the palm up moved the peak moment arm of biceps by 5 to 7 mm in the measured arms ([Murray et al. 1995, Results](../appendix/sources.md#murray1995)).
- **Differences between people.** Across ten arms the largest moment arm of one muscle varied with a standard deviation of 9% to 18% of its mean ([Murray et al. 2002, Table 3](../appendix/sources.md#murray2002)). [Scaling a skeleton to a person](../skeleton/scaling.md) and Stage 3 return to this.
- **More than one muscle.** Leverage says what one muscle does to a joint. The next chapter asks what happens when several pull at once.

## Summary

- A muscle path is a chain of points fixed to bones. Its length is the sum of the distances between them.
- The moment arm is $r = -dL/d\theta$: the shortening of the path per radian of joint motion. By equal work it is also the joint torque per newton of tension, for a path of any shape.
- The shortening of a path between two angles is the area under its moment-arm curve.
- A straight path loses its leverage where it passes through the joint. A taut path round a wrapping surface runs tangent, arc, tangent; round a cylinder centred on a hinge its moment arm is the cylinder's radius.
- A muscle that crosses two joints has a moment arm about each, and turns both with one tension.

**Next:** several muscles cross the elbow, each with its own moment arm, so one wanted torque can be produced in many ways: [Many muscles, one joint](load-sharing.md).
