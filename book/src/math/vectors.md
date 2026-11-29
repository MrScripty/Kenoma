# Vectors: arrows with length and direction

**The question.** How do you tell a computer where your elbow is, which way a muscle pulls on it, and how hard?

A simulator works with numbers only, so every place and every pull must be written as numbers. One kind of object does both jobs: an arrow with a length and a direction. Every place, every speed with its direction, and every push or pull in this book is such an arrow. Two ways of multiplying arrows then answer the questions a body simulator asks most often: how much of this pull acts along that bone, and how strongly does this pull turn it?

By the end you will be able to add arrows, measure them, find the part of one arrow that lies along another, and build the arrow at right angles to two others.

## Where things are

Positions are measured from a fixed point, the **origin**, along three fixed directions at right angles to one another, the **axes** $x$, $y$ and $z$. Together they make a **coordinate frame**. This book uses one frame throughout, the world frame: $y$ points up, $x$ and $z$ are level, and distances are in metres (m).

A **position** is the place of a point, written as three numbers: how far to go from the origin along $x$, then along $y$, then along $z$. Put the origin at a person's shoulder and let them face along $x$. An elbow 0.1 m in front of the shoulder and 0.3 m below it is at $(0.1,\ -0.3,\ 0)$ m.

A **vector** is an arrow: a length together with a direction. We write it in bold and describe it by its three **components**, the distances it reaches along $x$, $y$ and $z$:

$$ \mathbf{a} = (a_x,\ a_y,\ a_z) $$

A **displacement** is the vector from one point to another. The upper arm, from shoulder to elbow, is the displacement $\mathbf{a} = (0.1,\ -0.3,\ 0)$ m. A position is the displacement from the origin. A plain number with no direction, such as a length or a temperature, is called a **scalar**.

## Adding and scaling

Follow one arrow, then a second that starts where the first ended. The single arrow from start to finish is their **sum**:

$$ \mathbf{a} + \mathbf{b} = (a_x + b_x,\ a_y + b_y,\ a_z + b_z) $$

In words: add component by component, because the distance covered along each axis is what the first arrow covers plus what the second covers.

Hold the forearm level, pointing forward. From elbow to wrist it is $\mathbf{b} = (0.3,\ 0,\ 0)$ m, so the wrist is at

$$ \mathbf{a} + \mathbf{b} = (0.1 + 0.3,\ -0.3 + 0,\ 0 + 0) = (0.4,\ -0.3,\ 0)\ \text{m} $$

from the shoulder.

Multiplying a vector by a number $s$ multiplies every component: $s\,\mathbf{a} = (s\,a_x,\ s\,a_y,\ s\,a_z)$. The arrow keeps its direction and becomes $s$ times as long; a negative $s$ turns it to point the opposite way. Subtracting means adding the reversed arrow, $\mathbf{a} - \mathbf{b} = \mathbf{a} + (-1)\,\mathbf{b}$.

## Length and direction

The **length** of a vector, written $|\mathbf{a}|$, comes from Pythagoras' theorem. On flat paper, an arrow reaching $a_x$ across and $a_y$ up is the long side of a right-angled triangle, so its length is $\sqrt{a_x^2 + a_y^2}$. In space, that flat arrow and the reach $a_z$ form a second right-angled triangle. Applying the theorem again gives

$$ |\mathbf{a}| = \sqrt{a_x^2 + a_y^2 + a_z^2} $$

In words: square the components, add them, and take the square root. The wrist is $\sqrt{0.4^2 + 0.3^2} = \sqrt{0.25} = 0.5$ m from the shoulder.

A **unit vector** is a vector of length 1. Dividing any vector by its own length gives the unit vector that points the same way, written with a hat: $\hat{\mathbf{a}} = \mathbf{a} / |\mathbf{a}|$. It keeps the direction and discards the length. From shoulder to wrist the direction is $(0.4,\ -0.3,\ 0) / 0.5 = (0.8,\ -0.6,\ 0)$, and indeed $0.8^2 + 0.6^2 = 1$.

Every vector is therefore a length multiplied by a unit vector: how much, times which way.

## Try it: adding arrows

<kenoma-lab name="vector-sum"></kenoma-lab>

1. **Check the worked example.** Leave the controls alone. The sum reads (0.4, −0.3, 0) m, its length 0.5 m and its direction (0.8, −0.6, 0). Press **Play**: the marker follows $\mathbf{a}$, then $\mathbf{b}$, and arrives at the tip of $\mathbf{a} + \mathbf{b}$.
2. **Predict, then check.** Point the forearm straight up: set $\mathbf{b}$ to (0, 0.3, 0). Where is the wrist now, and how far from the shoulder? It is at (0.1, 0, 0) m, only 0.1 m away.
3. **Leave the flat page.** Set $\mathbf{b}$ to (0.3, 0, 0.3). Predict the length of the sum before you look: $\sqrt{0.4^2 + 0.3^2 + 0.3^2} \approx 0.583$ m. Drag the picture to turn it and see the arrow leave the plane of the other two.
4. **Swap the arrows.** Set $\mathbf{a}$ to (0.3, 0, 0) and $\mathbf{b}$ to (0.1, −0.3, 0). The marker takes a different route to the same place. Adding arrows gives the same sum in either order.

## How much of one arrow lies along another

A pull has a strength and a direction, so it is a vector too. Its strength is measured in newtons (N), a unit that [the next part](../rigid/force.md) introduces. When a muscle pulls on the forearm, part of the pull runs along the bone and presses it into the elbow. Only the rest, running across the bone, turns it. How much runs along?

The **dot product** of two vectors is the number

$$ \mathbf{a}\cdot\mathbf{b} = a_x b_x + a_y b_y + a_z b_z $$

In words: multiply matching components and add. Two facts make it useful.

**It measures length.** The dot product of a vector with itself is $a_x^2 + a_y^2 + a_z^2$, the square of its length: $\mathbf{a}\cdot\mathbf{a} = |\mathbf{a}|^2$.

**It detects right angles.** Draw $\mathbf{a}$ and $\mathbf{b}$ from one point. The arrow $\mathbf{a} - \mathbf{b}$ joins their tips and closes a triangle. Multiplying out its squared length one component at a time, $(a_x - b_x)^2 = a_x^2 + b_x^2 - 2 a_x b_x$ and so on, gives

$$ |\mathbf{a} - \mathbf{b}|^2 = |\mathbf{a}|^2 + |\mathbf{b}|^2 - 2\,\mathbf{a}\cdot\mathbf{b} $$

By Pythagoras' theorem the corner between $\mathbf{a}$ and $\mathbf{b}$ is a right angle exactly when $|\mathbf{a} - \mathbf{b}|^2 = |\mathbf{a}|^2 + |\mathbf{b}|^2$, and by the line above that means $\mathbf{a}\cdot\mathbf{b} = 0$. Two vectors are **perpendicular**, at right angles, exactly when their dot product is zero.

Now take a unit vector $\hat{\mathbf{u}}$ along the bone, and from the tip of $\mathbf{a}$ drop a line that meets the line of $\hat{\mathbf{u}}$ at a right angle. It lands a distance $s$ along it. That distance is the **projection** of $\mathbf{a}$ on $\hat{\mathbf{u}}$: the shadow $\mathbf{a}$ casts along the bone. The dropped line is the arrow $\mathbf{a} - s\,\hat{\mathbf{u}}$, and it is perpendicular to $\hat{\mathbf{u}}$, so their dot product is zero. Multiplied out component by component, that reads

$$ (\mathbf{a} - s\,\hat{\mathbf{u}})\cdot\hat{\mathbf{u}} = \mathbf{a}\cdot\hat{\mathbf{u}} - s\,(\hat{\mathbf{u}}\cdot\hat{\mathbf{u}}) = \mathbf{a}\cdot\hat{\mathbf{u}} - s = 0 $$

In words: **the dot product with a unit vector is the part of the arrow that lies along it**, $s = \mathbf{a}\cdot\hat{\mathbf{u}}$.

The arrow, its shadow and the dropped line form a right-angled triangle. If $\theta$ is the angle between $\mathbf{a}$ and $\hat{\mathbf{u}}$, the shadow is the side next to that angle, and the **cosine** $\cos\theta$ is by definition the ratio of that side to the long side: $s = |\mathbf{a}|\cos\theta$. Writing $\hat{\mathbf{u}} = \mathbf{b}/|\mathbf{b}|$ gives the general rule

$$ \mathbf{a}\cdot\mathbf{b} = |\mathbf{a}|\,|\mathbf{b}|\cos\theta $$

In words: the dot product is the two lengths multiplied together, reduced according to how far apart the arrows point. It is largest when they point the same way, zero when they are perpendicular, and negative when they are more than 90° apart, because the shadow then falls behind the starting point. These results are theorem 10.3.7 and the orthogonal projection of [Hartman 2017, section 10.3](../appendix/sources.md#hartman-apex-calculus).

**Worked example.** A pull $\mathbf{F} = (3,\ 4,\ 0)$ N acts on a bone that lies along $\mathbf{d} = (4,\ 0,\ 0)$.

| Quantity | Calculation | Result |
|---|---|---|
| Dot product | $3 \times 4 + 4 \times 0 + 0 \times 0$ | 12 |
| Length of $\mathbf{F}$ | $\sqrt{3^2 + 4^2}$ | 5 N |
| Length of $\mathbf{d}$ | $\sqrt{4^2}$ | 4 |
| Part of $\mathbf{F}$ along $\mathbf{d}$ | $12 \div 4$ | 3 N |
| Cosine of the angle | $12 \div (5 \times 4)$ | 0.6, so the angle is 53.13° |

Of the 5 N pull, 3 N runs along the bone.

## Try it: the part of a pull along a bone

<kenoma-lab name="dot-product"></kenoma-lab>

1. **Check the worked example.** The dot product reads 12, the angle 53.13° and the part of $\mathbf{F}$ along $\mathbf{d}$ 3 N. On the ruler beside $\mathbf{d}$, the shadow of $\mathbf{F}$ ends at the 3 N mark.
2. **Predict, then check.** Tilt the bone to $\mathbf{d} = (4,\ 3,\ 0)$. The dot product becomes $12 + 12 = 24$ and the length of $\mathbf{d}$ is 5, so 4.8 N of the pull now runs along the bone.
3. **Shorten the bone arrow.** Set $\mathbf{d} = (2,\ 1.5,\ 0)$, the same direction at half the length. The dot product halves to 12, but the part of $\mathbf{F}$ along $\mathbf{d}$ stays 4.8 N. Only the direction of $\mathbf{d}$ decides it.
4. **Find a right angle.** Before trying it, work out $\mathbf{F}\cdot\mathbf{d}$ for $\mathbf{d} = (4,\ -3,\ 0)$. It is $12 - 12 = 0$: the arrows are perpendicular and none of the pull runs along the bone.
5. **Turn the bone all the way round.** Press **Play**. The plot traces a cosine curve: zero at 90° and at 270°, and most negative at 180°, where the pull points straight against $\mathbf{d}$.

## The arrow at right angles to two arrows

Hold your forearm level and hang a shopping bag from your hand. The bag pulls straight down and tries to turn the forearm about the elbow. How strongly it turns depends on the pull, on the distance from elbow to hand, and on the angle between them: the same pull directed along the forearm would not turn it at all.

The **cross product** packs all of this into one vector:

$$ \mathbf{a}\times\mathbf{b} = (a_y b_z - a_z b_y,\ \ a_z b_x - a_x b_z,\ \ a_x b_y - a_y b_x) $$

In words: each component is built from the other two axes, and the pattern repeats as $x \to y \to z \to x$. It has three properties.

- **It is perpendicular to both arrows.** Test it with the dot product: $(\mathbf{a}\times\mathbf{b})\cdot\mathbf{a} = a_x a_y b_z - a_x a_z b_y + a_y a_z b_x - a_y a_x b_z + a_z a_x b_y - a_z a_y b_x$. The six terms cancel in pairs, leaving zero. The same happens with $\mathbf{b}$.
- **The right-hand rule picks which way.** Two directions are perpendicular to both arrows. Point the fingers of your right hand along $\mathbf{a}$ and curl them toward $\mathbf{b}$: your thumb points along $\mathbf{a}\times\mathbf{b}$. Swapping the arrows reverses the result.
- **Its length is $|\mathbf{a}|\,|\mathbf{b}|\sin\theta$**, the area of the parallelogram, the slanted four-sided figure, with sides $\mathbf{a}$ and $\mathbf{b}$. The **sine** $\sin\theta$ is the ratio of the side opposite the angle to the long side of a right-angled triangle. It is 1 at a right angle and 0 when the arrows are parallel.

The rule and the length are given in [Long and Keller 2026, section 9.5](../appendix/sources.md#long-keller-active-calculus-multi) and [Hartman 2017, section 10.4](../appendix/sources.md#hartman-apex-calculus). The world frame obeys the same rule: with $x$ and $y$ as the two arrows, the thumb points along $z$. Such a frame is **right-handed**.

**Worked example.** From elbow to hand the forearm is $\mathbf{r} = (0.3,\ 0,\ 0)$ m, and the bag pulls with $\mathbf{F} = (0,\ -20,\ 0)$ N.

$$ \mathbf{r}\times\mathbf{F} = (0 \times 0 - 0 \times (-20),\ \ 0 \times 0 - 0.3 \times 0,\ \ 0.3 \times (-20) - 0 \times 0) = (0,\ 0,\ -6) $$

Its length is 6, which equals $0.3 \times 20 \times \sin 90°$. Because it multiplies metres by newtons, its unit is the newton-metre (N·m). It points along $-z$: with your fingers along $+x$ and curling down toward $-y$, your thumb points away from you. That line is the hinge of the elbow, and [the next part](../rigid/torque.md) names this vector the torque of the pull.

## Try it: the turning leverage of a pull

<kenoma-lab name="cross-product"></kenoma-lab>

1. **Check the worked example.** The cross product reads (0, 0, −6) N·m and its length 6 N·m. The shaded parallelogram is the one spanned by $\mathbf{r}$ and $\mathbf{F}$.
2. **Predict, then check.** Add a 10 N pull along the forearm by setting the $x$ component of $\mathbf{F}$ to 10. The cross product does not change. Only the part of the pull that runs across the forearm turns it.
3. **Halve the lever.** Put the $x$ component of $\mathbf{F}$ back to 0 and set the $x$ component of $\mathbf{r}$ to 0.15. Predict the length first: it halves to 3 N·m.
4. **Pull upward.** Restore $\mathbf{r}$ and set the $y$ component of $\mathbf{F}$ to 20. The arrow flips to point along $+z$, toward you. Check it with your right hand.
5. **Pull sideways.** Set $\mathbf{F} = (0,\ 0,\ 20)$. The cross product becomes (0, −6, 0): still perpendicular to both arrows. Confirm it by working out its dot product with each.
6. **Turn the pull all the way round.** Press **Play**. The plotted length follows a sine curve: greatest at 90°, zero at 180° where the pull lines up with the forearm, and reversed beyond that.

## What this model leaves out

- **Where an arrow is attached.** The same pull applied at the hand and at the elbow is the same vector, with different effects. [Torque](../rigid/torque.md) accounts for the point of application.
- **Turning and stretching whole shapes.** One arrow describes one point. Moving every point of a bone at once is the subject of [the next chapter](matrices.md).
- **Arrows that change.** Positions and pulls change from moment to moment. [Rates of change](derivatives.md) measures how fast.

## Summary

- A vector is a length with a direction, written as three components. Positions, displacements and pulls are all vectors.
- Vectors add component by component. The length is $\sqrt{a_x^2 + a_y^2 + a_z^2}$, and dividing by it leaves a unit vector, the pure direction.
- The dot product $\mathbf{a}\cdot\mathbf{b} = |\mathbf{a}|\,|\mathbf{b}|\cos\theta$ is a number. With a unit vector it gives the part of one arrow along another, and it is zero for perpendicular arrows.
- The cross product $\mathbf{a}\times\mathbf{b}$ is a vector perpendicular to both, pointing by the right-hand rule, with length $|\mathbf{a}|\,|\mathbf{b}|\sin\theta$. It measures turning leverage.

**Next:** a vector places one point, but a bone is made of many, so we need a rule that moves them all at once: [matrices](matrices.md).
