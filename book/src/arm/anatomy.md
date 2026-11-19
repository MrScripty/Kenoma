# The arm, piece by piece

**The question.** What is in the arm model, bone by bone, joint by joint and muscle by muscle, what does each piece do in a living arm, and how faithfully does the model copy it?

The earlier parts of this book built the simulator's machinery one law at a time, and used the arm to try it out. This part looks at the arm itself. A reader who wants to trust a number the model gives, or to change the model, has to know which muscle is which, what it pulls on and what it is supposed to do. The model was built by fixed rules from one man's anatomy atlas ([Stage 3](../muscle/whole-arm-1d.md)); this chapter goes through what came out, and says piece by piece where the result is known to be wrong.

By the end you will be able to name every bone, joint and muscle of the model, say what each muscle does at each joint it crosses, and work out how hard it turns a joint in a given pose.

## Bones

The model has six rigid parts. Each is made of the atlas's bone surfaces, and each feature named below is a place on those surfaces where something is fastened or something turns.

**The shoulder blade and the collar bone.** The **scapula**, or shoulder blade, is the flat triangular bone on the back of the chest. The **clavicle**, or collar bone, is the long bone, curved like an italic *f*, that runs across the top of the chest from the breastbone to the shoulder ([Gray 1918, p. 200](../appendix/sources.md#gray1918)). In the model the two are one body, fixed to the trunk. The scapula carries four features that recur below:

- the **glenoid cavity**, the socket on its outer corner against which the head of the humerus turns, shallow for the size of the head ([Gray 1918, pp. 209 and 319](../appendix/sources.md#gray1918));
- the **spine of the scapula**, a plate of bone across the upper part of its back that divides it into a hollow above and a hollow below ([Gray 1918, p. 203](../appendix/sources.md#gray1918));
- the **acromion**, the large flat end of that plate, which forms the summit of the shoulder ([Gray 1918, p. 203](../appendix/sources.md#gray1918));
- the **coracoid process**, a thick curved projection from the upper part of the scapula, beside the socket ([Gray 1918, p. 207](../appendix/sources.md#gray1918)).

**The humerus**, the bone of the upper arm, is the second body. At its top is the **head of the humerus**, nearly half a sphere, which turns against the glenoid cavity. Beside the head stand two knobs, the **greater tubercle** on the outer side and the smaller **lesser tubercle** in front, with a deep groove between them, the **intertubercular groove** ([Gray 1918, p. 209](../appendix/sources.md#gray1918)). In the middle of the outer side of the shaft is a raised patch, the **deltoid tuberosity**, where the deltoid ends ([Gray 1918, p. 440](../appendix/sources.md#gray1918)). At the lower end the bone widens into a joint surface with a projection on either side, the **medial epicondyle** on the inner side and the **lateral epicondyle** on the outer side; you can feel both at your own elbow. The joint surface between them has two parts, which [Joint surfaces](../joints/surfaces.md) fitted: the [trochlea](../joints/surfaces.md), a pulley on which the ulna turns, and the [capitellum](../joints/surfaces.md), a rounded knob on which the radius turns ([Gray 1918, p. 212](../appendix/sources.md#gray1918)).

**The ulna** is the forearm bone on the little-finger side. Its top end has two curved projections that grip the trochlea between them: the **olecranon**, the large thick one behind, which makes the point of your elbow, and the **coronoid process**, the triangular one in front ([Gray 1918, p. 214](../appendix/sources.md#gray1918)). The [trochlear notch](../joints/surfaces.md) is the hollow between them.

**The radius** is the forearm bone on the thumb side. Its top end is the [head of the radius](../joints/contact.md), a short cylinder with a shallow cup on top that bears on the capitellum. Below the head, on the inner side, is the **radial tuberosity**, where the biceps ends ([Gray 1918, p. 219](../appendix/sources.md#gray1918)). The lower end runs out on the thumb side into a strong cone, the **styloid process of the radius** ([Gray 1918, p. 220](../appendix/sources.md#gray1918)).

**The hand** is the fifth body. Its skeleton has three parts: the **carpal bones**, the eight small bones of the wrist; the **metacarpals**, the five bones of the palm, numbered from the thumb as the first to the little finger as the fifth; and the **phalanges**, the bones of the fingers, three in each finger and two in the thumb ([Gray 1918, pp. 221, 227 and 230](../appendix/sources.md#gray1918)). The model keeps the atlas's 27 bone surfaces of the wrist and hand, and the hand carries 23 of them as one body. The other four, the scaphoid, the lunate, the triquetrum and the pisiform, are the wrist bones next to the forearm, and they are the sixth body. It has no freedom of its own and no muscle acts on it: it turns with the hand by fixed shares of the hand's two angles, worked out from four-dimensional CT scans of two living wrists ([Andreassen et al. 2026, data](../appendix/sources.md#andreassen2026data)). It bends 0.61° towards the palm for each degree the hand bends that way, tilts 0.32° towards the little finger for each degree the hand tilts that way, and bends back 0.70° for each degree of that tilt ([The wrist as two rows of bones](carpus.md)).

## Joints

Five joints connect the six bodies, and seven [joint coordinates](../skeleton/joints.md) describe what they let the bones do. [Stage 3](../muscle/whole-arm-1d.md) gives each coordinate's axis and its measured range; here is what each stands for.

**The shoulder** is the joint between the head of the humerus and the glenoid cavity. It allows every kind of movement: raising the arm forward and drawing it back, raising it sideways and bringing it back down, and turning it about its own length ([Gray 1918, p. 319](../appendix/sources.md#gray1918)). **Adduction** is the opposite of abduction: it brings the arm back towards the body. The model's shoulder is a [ball and socket](../skeleton/joints.md) with three coordinates: shoulder flexion (raising forward; negative values draw the arm back), shoulder abduction (raising sideways) and shoulder rotation (turning inward; negative values turn the arm outward).

**The elbow** is three joints inside one capsule: the ulna on the trochlea, the radius on the capitellum, and the head of the radius against the side of the ulna ([Gray 1918, pp. 322–323](../appendix/sources.md#gray1918)). The joint between ulna and humerus is a hinge that allows bending and straightening only. The model's elbow is one [hinge](../skeleton/joints.md), the coordinate elbow flexion.

**The forearm** turns the palm down and up by rolling the radius round the ulna. At the elbow the head of the radius spins in a ring of ligament against the ulna; at the wrist the lower end of the radius swings round the head of the ulna ([Gray 1918, pp. 325–327](../appendix/sources.md#gray1918)). The model's forearm is one [pivot](../skeleton/joints.md), the coordinate forearm pronation. Its zero is the thumb-up position; negative values turn the palm up.

**The wrist** lets the hand bend towards the palm and back, and tilt towards the thumb and towards the little finger, but not turn: turning the hand is done by the forearm ([Gray 1918, p. 330](../appendix/sources.md#gray1918)). Tilting the hand towards the thumb is **radial deviation**; tilting it towards the little finger is **ulnar deviation**. The model's wrist has two coordinates: wrist flexion (towards the palm; negative values bend it back) and wrist deviation (towards the little finger; negative values tilt it towards the thumb). It is two joints that share them: one between the radius and the sixth body, which takes 61 % of the bending and 32 % of the tilt, and one between the sixth body and the hand, which takes the rest. The hand still turns about one centre, in the head of the central wrist bone.

## What holds the bones together

In a living arm the bones are held at the joints by capsules and ligaments, and cushioned by cartilage. The atlas draws none of these ([Stage 3](../muscle/whole-arm-1d.md)). In the arm of this part the shoulder, the forearm and the wrist are ideal joints: nothing but the joint's own definition keeps the bones together, and nothing but the limits of the coordinates stops them at the ends of their ranges.

The elbow can be replaced by a real one. [Stage 4: the real elbow](../joints/real-elbow.md) built it: two pairs of joint surfaces fitted to the atlas humerus, with the surfaces of the ulna and of the radius constructed as their mates because the atlas does not seat those bones on the humerus; one layer of [cartilage](../joints/contact.md) of published thickness on each pair; and five ligament bundles, three on the inner side and two on the outer side, placed from published measurements of other people's elbows ([Ligaments between real bones](../joints/ligaments-3d.md)). Every number in it comes from published descriptions, not from this man.

## How to read a muscle

The **action** of a muscle is the movement it produces at a joint it crosses. [Leverage](../muscle/moment-arms.md) gave the rule that turns this into a number: a muscle's moment arm about a joint coordinate is the rate at which its path shortens as the coordinate increases. A positive moment arm means the muscle, pulling, turns the joint the way the coordinate's name says; a negative one means it turns it the other way; zero means it does nothing to that joint in that pose. Since a moment arm changes with the pose, so can an action. A muscle that crosses two joints has an action at each.

For each muscle below the text gives where it starts and ends, what an anatomy textbook says it does, and how the model represents it. The tables give, for every path, what it bends round on its way and the two numbers of [What a muscle is](../muscle/anatomy.md): its optimal fibre length, from a published table of dissected arms or, for a few muscles, from the average of several studies of dissected and living arms, and its maximum isometric force, from the volume of its atlas surface or, for the main elbow muscles, from that volume brought to its measured share (below). The name in the first column is the name the laboratories use.

The muscles are grouped by the joint they mainly move, as in the table of [Stage 3](../muscle/whole-arm-1d.md). Many cross more than one joint, and the groups say so.

## Muscles that move the shoulder

All of these start on the trunk, the scapula or the clavicle and end on the humerus. In the model each bends round a ball centred on the head of the humerus, except where the table says otherwise, so that it cannot cut through the joint.

**Deltoid.** The thick triangular muscle that caps the shoulder. It starts on the outer third of the clavicle, on the acromion and on the spine of the scapula, and its fibres converge on the deltoid tuberosity ([Gray 1918, pp. 439–440](../appendix/sources.md#gray1918)). The whole muscle raises the arm sideways; its front fibres draw the arm forward and its back fibres draw it back ([Gray 1918, p. 440](../appendix/sources.md#gray1918)). The model has three paths, one for each part. The middle and rear parts are held at the lower edge of the head of the humerus, where the muscle closes round the bone; without that point the middle part slides over the head and changes from drawing the arm back to drawing it forward over a small movement of the arm. The front part runs free over the head, and draws the arm forward at every height, with about half the leverage of measured shoulders when the arm is raised 120°. The price of the held points, set out in [Stage 3](../muscle/whole-arm-1d.md), is that the thick rear part turns the arm outward with a leverage that is probably several times too large. The atlas deltoid is also smaller than the average of ten measured adults.

**Supraspinatus, infraspinatus, teres minor and subscapularis.** Four short muscles that wrap the head of the humerus from above, behind and in front; their tendons blend with the joint's capsule. **Supraspinatus** fills the hollow above the spine of the scapula and ends on the top of the greater tubercle; **infraspinatus** fills the hollow below the spine and ends on the middle of the greater tubercle; **teres minor** starts on the outer border of the scapula and ends on the lowest part of the greater tubercle; **subscapularis** fills the front face of the scapula and ends on the lesser tubercle ([Gray 1918, pp. 440–441](../appendix/sources.md#gray1918)). Supraspinatus helps the deltoid raise the arm sideways; infraspinatus and teres minor turn the arm outward; subscapularis turns it inward; and all four hold the head of the humerus in its socket ([Gray 1918, pp. 440 and 442](../appendix/sources.md#gray1918)). Together they are called the **rotator cuff** ([Ward et al. 2006, title](../appendix/sources.md#ward2006cuff)). In the model each is one path, and theirs are the only shoulder tendons whose length rests on fibre lengths measured in a stated posture. Their failures are failures of a single line: measured shoulders raise the arm forward with supraspinatus and subscapularis, and the model's lines give them little or none of that action; the line of subscapularis passes just on the wrong side of the joint's centre at the start of the movement. The atlas subscapularis is also far smaller than the measured average.

**Teres major.** A thick muscle from the lower corner of the scapula to the ridge below the lesser tubercle ([Gray 1918, p. 442](../appendix/sources.md#gray1918)). It helps latissimus dorsi draw a raised arm down and back, and turns the arm inward ([Gray 1918, p. 442](../appendix/sources.md#gray1918)). In the model it winds round the shaft of the humerus as the arm turns. Its fibres are given the length of the whole muscle measured by MRI in ten living adults, 10.9 cm ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)), since fibres cannot be longer than the muscle they lie in; what is left of the path, 37 mm, is its tendon.

**Pectoralis major.** The fan-shaped muscle of the front of the chest. It starts on the inner half of the clavicle, on the breastbone, on the cartilages of the ribs and on the sheath of the belly muscles, and ends in one broad tendon on the ridge below the greater tubercle ([Gray 1918, pp. 436–437](../appendix/sources.md#gray1918)). It brings the arm forward and across the chest, turns it inward, and with latissimus dorsi and teres major pulls a raised arm down to the side ([Gray 1918, p. 439](../appendix/sources.md#gray1918)). The model has three paths, from the clavicle, the breastbone and the lower ribs, each round the shoulder ball and then round the shaft of the humerus. With the arm raised forward, the lower part pulls it back several times harder than measured; the upper part differs from measurement by more than 20 mm of leverage. The atlas muscle is larger than the measured average, and its middle part has the largest force of any path in the model.

**Latissimus dorsi.** The broad flat muscle of the lower back. It starts on the spines of the lower six chest vertebrae and on the sheet of tissue over the lower back and pelvis, twists on itself, and ends in a flat tendon at the bottom of the intertubercular groove ([Gray 1918, pp. 433–434](../appendix/sources.md#gray1918)). It draws the arm down and back and turns it inward ([Gray 1918, p. 435](../appendix/sources.md#gray1918)). The atlas release used here does not draw it. Its three paths, with their fibre lengths, are copied from a published model of the shoulder and laid on the atlas skeleton ([Seth et al. 2019, Table 1 and the model file](../appendix/sources.md#seth2019)). Their forces follow the rule every other muscle follows: the volume of the whole muscle, measured by MRI in ten living adults, 262.3 cm³ ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)), is shared among the three bundles and turned into force with the specific tension. Its points on the spine land in front of the atlas spine, and at the ends of the shoulder's ranges the paths pass well inside the humerus. The lowest bundle's first point on the trunk is moved back along its line, so that the path has room for its measured fibres and for a tendon of 63 mm at the humerus, the average of two dissection studies ([Kwon et al. 2026](../appendix/sources.md#kwon2026); [Lin et al. 2025](../appendix/sources.md#lin2025)); the added length lies between two points fixed to the trunk and changes no moment arm.

**Coracobrachialis.** A small muscle from the tip of the coracoid process to the middle of the inner side of the humerus ([Gray 1918, pp. 442–443](../appendix/sources.md#gray1918)). It draws the arm forward and inward ([Gray 1918, p. 444](../appendix/sources.md#gray1918)). One path in the model.

| Path | Bends round | Optimal fibre length (cm) | Maximum isometric force (N) |
|---|---|---|---|
| deltoid clavicular | the shoulder ball | 9.8 | 285 |
| deltoid acromial | held below the head of the humerus; the shoulder ball | 10.8 | 438 |
| deltoid spinal | held below the head of the humerus; the shoulder ball | 13.7 | 631 |
| supraspinatus | the shoulder ball | 5.5 | 311 |
| infraspinatus | the shoulder ball | 7.6 | 710 |
| teres minor | the shoulder ball | 7.4 | 225 |
| subscapularis | the shoulder ball | 6.2 | 381 |
| teres major | the shaft of the humerus | 10.9 | 174 |
| pectoralis major clavicular | the shoulder ball; the shaft of the humerus | 14.4 | 167 |
| pectoralis major sternocostal | the shoulder ball; the shaft of the humerus | 13.8 | 1462 |
| pectoralis major abdominal | the shoulder ball; the shaft of the humerus | 13.8 | 92 |
| latissimus dorsi superior | the shaft of the humerus | 21.1 | 129 |
| latissimus dorsi middle | the shaft of the humerus | 26.6 | 201 |
| latissimus dorsi inferior | the shaft of the humerus | 30.6 | 172 |
| coracobrachialis | the shoulder ball | 9.3 | 115 |

The two muscles that move the shoulder most visibly by their names, biceps and triceps, belong to the next group, but their long heads cross the shoulder too.

## Muscles that bend and straighten the elbow

**Biceps.** The muscle on the front of the upper arm. Its short head starts on the tip of the coracoid process; its long head starts just above the glenoid cavity, and its tendon arches over the head of the humerus inside the joint and runs down the intertubercular groove, where a ligament holds it. The two bellies join above the elbow into one tendon on the radial tuberosity ([Gray 1918, p. 443](../appendix/sources.md#gray1918)). It bends the elbow, bends the shoulder a little, and is a powerful supinator, turning the palm up ([Gray 1918, p. 444](../appendix/sources.md#gray1918)). In the model each head is a path. The long head is held in the groove; both bend round the shoulder ball, round a cylinder in front of the elbow, and round the shaft of the radius, which they wind on as the palm turns down. The atlas surface of the short head stops where it joins the long head, so the short head borrows the long head's insertion and its surfaces at the elbow and on the radius. With the arm straight up and the elbow fully bent, the path of the long head is shorter than its tendon, and the muscle model has no answer there.

**Brachialis.** It lies under biceps, starting on the lower half of the front of the humerus and ending on the coronoid process of the ulna ([Gray 1918, p. 444](../appendix/sources.md#gray1918)). It bends the elbow ([Gray 1918, p. 444](../appendix/sources.md#gray1918)). One path, round the cylinder in front of the elbow. The atlas brachialis is about half the measured average volume, a proportion that [What a muscle is](../muscle/anatomy.md) showed scaling cannot repair. The model therefore does not take the volumes of the main elbow muscles from the atlas as they are. Biceps, brachialis, brachioradialis, pronator teres and triceps together keep the atlas man's total, and each is given its share of that total as measured by MRI in ten young adults ([Holzbaur et al. 2007, Table 2](../appendix/sources.md#holzbaur2007vol)). That multiplies the volume of biceps by 0.74, of brachialis by 1.67, of brachioradialis by 0.71 and of pronator teres by 1.97, and leaves triceps, already at its share, as it is. The atlas draws biceps 2.2 times the size of brachialis; the model's two are about the same size, as in the measured adults. The forces in the table follow from those volumes.

**Brachioradialis.** The muscle on the thumb side of the forearm, from the ridge above the lateral epicondyle to the base of the styloid process of the radius ([Gray 1918, p. 451](../appendix/sources.md#gray1918)). It bends the elbow ([Gray 1918, p. 456](../appendix/sources.md#gray1918)). One path, round the front cylinder. The atlas puts its origin closer to the elbow's axis than in any of ten measured arms, and the model's leverage is short in proportion; the laboratory below shows by how much.

**Triceps.** The muscle on the back of the upper arm, with three heads. The long head starts just below the glenoid cavity; the lateral head and the medial head start on the back of the humerus, above and below the groove of the radial nerve. All three end on the olecranon ([Gray 1918, pp. 444–445](../appendix/sources.md#gray1918)). Triceps is the great straightener of the elbow, and its long head also helps draw the arm back and in ([Gray 1918, p. 445](../appendix/sources.md#gray1918)). The model has a path for each head, each round a cylinder behind the elbow; the long head also bends round the shoulder ball. The paths lie on their cylinders at every bend, so their leverage hardly changes, where measured arms had most leverage at 31° to 62° of bend ([Murray et al. 2002, Table 3](../appendix/sources.md#murray2002)). No dissection table measures the medial head's own fibres apart from the lateral head's. Its fibre length, 8.5 cm, is worked out from studies that measured all three heads in the same arms ([Fridén and Lieber 2001](../appendix/sources.md#friden2001deltoid) among them): the ratio of the medial head's fibres to the other heads' in those arms, applied to the model's other two heads. It is a derived length, not a measurement. That leaves its path a tendon of 25.0 mm. The model's triceps is weaker than every group of people it has been set beside ([Fitting the arm to a person](scaling.md)).

**Anconeus.** A small triangular muscle behind the elbow, from the back of the lateral epicondyle to the side of the olecranon ([Gray 1918, p. 454](../appendix/sources.md#gray1918)). It helps triceps straighten the elbow ([Gray 1918, p. 456](../appendix/sources.md#gray1918)). One path, on a cylinder the size of the capitellum. Its fibre length is the one measured in living men, not the table's. Near the straight elbow it has more leverage, and so more change of fibre length, than the living muscle showed.

| Path | Bends round | Optimal fibre length (cm) | Maximum isometric force (N) |
|---|---|---|---|
| biceps long | the shoulder ball; held in the intertubercular groove; front of the elbow; the shaft of the radius | 11.6 | 310 |
| biceps short | the shoulder ball; front of the elbow; the shaft of the radius | 13.2 | 211 |
| brachialis | front of the elbow | 8.6 | 757 |
| brachioradialis | front of the elbow | 17.3 | 165 |
| triceps long | the shoulder ball; back of the elbow | 13.4 | 505 |
| triceps lateral | back of the elbow | 9.0 | 733 |
| triceps medial | back of the elbow | 8.5 | 383 |
| anconeus | back of the elbow | 4.4 | 86 |

## Muscles that turn the forearm

**Pronator teres.** Two heads: a large one from just above the medial epicondyle and a thin one from the coronoid process of the ulna. They cross the front of the forearm obliquely to the middle of the outer side of the radius ([Gray 1918, p. 446](../appendix/sources.md#gray1918)). It turns the palm down and helps bend the elbow ([Gray 1918, p. 450](../appendix/sources.md#gray1918)). Two paths, both winding round the shaft of the radius; the humeral head also bends round the front cylinder at the elbow. Its leverage at the elbow is smaller than in any measured arm, for the same reason as that of brachioradialis.

**Pronator quadratus.** A small flat square muscle across the front of the lower ends of the ulna and the radius ([Gray 1918, pp. 449–450](../appendix/sources.md#gray1918)). It turns the palm down ([Gray 1918, p. 451](../appendix/sources.md#gray1918)). One path, winding round the shaft of the ulna. Its fibres are as long as its path, so its tendon is 1 mm.

**Supinator.** A broad muscle curled round the upper third of the radius. It starts on the lateral epicondyle, on the ligaments at the outer side of the elbow and on a ridge of the ulna, and ends on the outer side of the radius from its tuberosity downwards ([Gray 1918, pp. 454–455](../appendix/sources.md#gray1918)). It helps biceps turn the palm up ([Gray 1918, p. 456](../appendix/sources.md#gray1918)). One path, from the ulna, winding round the shaft of the radius; the part that starts on the humerus is left out, so the model's supinator does nothing at the elbow. Like pronator quadratus it has a tendon of 1 mm.

| Path | Bends round | Optimal fibre length (cm) | Maximum isometric force (N) |
|---|---|---|---|
| pronator teres | front of the elbow; the shaft of the radius | 4.9 | 248 |
| pronator teres ulnar | the shaft of the radius | 4.9 | 101 |
| pronator quadratus | the shaft of the ulna | 2.8 | 119 |
| supinator | the shaft of the radius | 3.3 | 174 |

Biceps is the strongest of the muscles that turn the palm up, and brachioradialis has a small leverage either way: about the forearm's axis they are as much in this group as in the last.

## Muscles that move the wrist

The tendons of this group and the next cross the wrist close to the bones, most of them under bands of tissue that hold them there. In the model each tendon is held by a via point or two where the atlas shows it bound to the bones, and bends round one cylinder at the wrist, on the side of the wrist where the atlas draws it: in front of the axis of wrist flexion for a muscle that bends the wrist towards the palm, behind it for one that bends it back, and beside the axis of deviation for the four tendons that lie at the sides of the wrist. Most of these muscles start on one of the two epicondyles, close to the elbow's axis, and run straight past the elbow with no surface there; they have small actions at the elbow too.

**The wrist's bending muscles.** Three start on the medial epicondyle by a shared tendon: **flexor carpi radialis**, which ends on the base of the second metacarpal; **palmaris longus**, which ends in the tough sheet of the palm; and **flexor carpi ulnaris**, which also has a second head from the olecranon and the back border of the ulna, and ends on the pisiform, a small round bone that lies in front of the other bones of the wrist ([Gray 1918, pp. 225 and 446–448](../appendix/sources.md#gray1918)). All three bend the wrist towards the palm and help bend the elbow; flexor carpi radialis also tilts the hand towards the thumb and helps turn the palm down, and flexor carpi ulnaris tilts it towards the little finger ([Gray 1918, p. 450](../appendix/sources.md#gray1918); [p. 330](../appendix/sources.md#gray1918)). In the model flexor carpi radialis runs so close to the forearm's axis that it hardly turns the palm at all, where measured arms gave it several millimetres of leverage ([Ettema et al. 1998, Table 2](../appendix/sources.md#ettema1998)). Flexor carpi ulnaris, with two paths, makes the model's wrist stronger at tilting towards the little finger than the strongest of ten men measured ([Delp et al. 1996, abstract](../appendix/sources.md#delp1996)). With the elbow fully bent and the wrist fully bent towards the palm, the fibres of flexor carpi radialis and palmaris longus are squeezed to about four tenths of their optimal length.

**The wrist's straightening muscles.** **Extensor carpi radialis longus** starts on the lower part of the ridge above the lateral epicondyle, **extensor carpi radialis brevis** on the lateral epicondyle itself; they end on the bases of the second and third metacarpals. **Extensor carpi ulnaris** starts on the lateral epicondyle and on the back border of the ulna, runs in a groove beside the head of the ulna, and ends on the base of the fifth metacarpal ([Gray 1918, pp. 452 and 454](../appendix/sources.md#gray1918)). All three bend the wrist back. The two radial ones also tilt the hand towards the thumb, and the longer one may help bend the elbow; extensor carpi ulnaris tilts the hand towards the little finger ([Gray 1918, p. 456](../appendix/sources.md#gray1918)). In the model extensor carpi radialis longus is the one of the three with a cylinder in front of the elbow, because it starts well above the epicondyle, and its elbow leverage agrees with measurement. Its fibres and those of the short one shorten to a third and a half of their optimal length with the elbow fully bent and the wrist bent fully back and towards the thumb. Extensor carpi ulnaris has two paths, from the humerus and from the ulna. Its tendon lies so close to the axis of wrist flexion that in the model it bends the wrist towards the palm with the thumb up, where the measured tendon bent it back ([Garland et al. 2018, Table 1](../appendix/sources.md#garland2018)).

| Path | Bends round | Optimal fibre length (cm) | Maximum isometric force (N) |
|---|---|---|---|
| flexor carpi radialis | front of the wrist | 6.3 | 177 |
| palmaris longus | front of the wrist | 6.4 | 125 |
| flexor carpi ulnaris | front of the wrist | 5.1 | 259 |
| flexor carpi ulnaris ulnar | front of the wrist | 5.1 | 202 |
| extensor carpi radialis longus | front of the elbow; back of the wrist | 8.1 | 159 |
| extensor carpi radialis brevis | back of the wrist | 5.9 | 170 |
| extensor carpi ulnaris | the side of the wrist, at the little finger | 4.1 | 127 |
| extensor carpi ulnaris ulnar | the side of the wrist, at the little finger | 4.1 | 78 |

## Muscles that move the fingers and thumb

These muscles start in the forearm and send their tendons to the fingers and the thumb. The model's hand is one rigid piece, so the laboratories of this part show only what they do at the wrist and, for the ones that start on the humerus, at the elbow. When the arm holds a weight, the four fingers turn together on the hand about the knuckles and close on a handle: flexor digitorum superficialis and profundus, with one muscle that stands for the small muscles between the metacarpals, hold them closed, and the long extensors of the fingers open them ([Holding a weight with the fingers](grasp.md)). In a living arm that is their lesser work: they move the fingers and thumb first, and act on the wrist and the elbow after them or along with them ([Gray 1918, pp. 450–451 and 456](../appendix/sources.md#gray1918)).

**Bending the fingers and thumb.** **Flexor digitorum superficialis** starts by three heads, on the medial epicondyle, the coronoid process and the front of the radius, and sends a tendon to the middle bone of each finger; **flexor digitorum profundus** starts on the front of the ulna and ends on the last bone of each finger; **flexor pollicis longus** starts on the front of the radius and ends on the last bone of the thumb ([Gray 1918, pp. 448–449](../appendix/sources.md#gray1918)). They bend the fingers and the thumb and help bend the wrist; flexor digitorum superficialis helps bend the elbow ([Gray 1918, pp. 450–451](../appendix/sources.md#gray1918)). In the model their tendons pass under the band across the front of the wrist and are then carried by the hand. Flexor digitorum superficialis has two paths, from the humerus and from the radius.

**Straightening the fingers and moving the thumb.** **Extensor digitorum** starts on the lateral epicondyle and sends four tendons over the back of the hand to the fingers; **extensor digiti minimi**, from the same tendon, goes to the little finger; **extensor indicis** starts on the back of the ulna and goes to the index finger. For the thumb, **abductor pollicis longus** starts on the backs of the ulna and the radius and ends on the base of the first metacarpal; **extensor pollicis brevis** starts on the back of the radius and ends on the first bone of the thumb; **extensor pollicis longus** starts on the back of the ulna and ends on the last bone of the thumb ([Gray 1918, pp. 452 and 454–456](../appendix/sources.md#gray1918)). They straighten the fingers, carry the thumb out from the palm and straighten it, and by their continued action help bend the wrist back and tilt it towards the thumb ([Gray 1918, p. 456](../appendix/sources.md#gray1918)). In the model the tendons of abductor pollicis longus and extensor pollicis brevis lie in the groove on the outer side of the radius and bend round the side of the wrist. The atlas draws both behind the axis of wrist flexion, so in the model both bend the wrist back; the measured tendon of abductor pollicis longus bent it towards the palm ([Garland et al. 2018, Table 1](../appendix/sources.md#garland2018)).

| Path | Bends round | Optimal fibre length (cm) | Maximum isometric force (N) |
|---|---|---|---|
| flexor digitorum superficialis | front of the wrist | 7.5 | 321 |
| flexor digitorum superficialis radial | front of the wrist | 7.5 | 113 |
| flexor digitorum profundus | front of the wrist | 7.9 | 349 |
| flexor pollicis longus | front of the wrist | 5.5 | 50 |
| extensor digitorum | back of the wrist | 6.8 | 218 |
| extensor digiti minimi | back of the wrist | 6.8 | 50 |
| extensor indicis | back of the wrist | 5.9 | 26 |
| extensor pollicis longus | back of the wrist | 5.4 | 47 |
| extensor pollicis brevis | the side of the wrist, at the thumb | 3.7 | 50 |
| abductor pollicis longus | the side of the wrist, at the thumb | 3.8 | 213 |

## A worked example

How hard does each of the main elbow muscles turn the elbow at a right angle, with the upper arm hanging and the forearm in its thumb-up position? Every muscle is fully active and held still, with its tendon at its slack length. The force is read from the model, as the worked example of [Stage 3](../muscle/whole-arm-1d.md) worked it out for the long head of biceps; the torque is the force times the moment arm.

| Path | Moment arm | Force | Torque about the elbow |
|---|---|---|---|
| biceps long | 45.45 mm | 280.0 N | $279.95 \times 0.04545 = 12.72$ N·m |
| brachioradialis | 51.43 mm | 162.2 N | $162.18 \times 0.05143 = 8.341$ N·m |
| brachialis | 26.84 mm | 737.2 N | $737.24 \times 0.026836 = 19.78$ N·m |
| triceps long | −21.79 mm | 496.0 N | $496.0 \times (-0.02179) = -10.81$ N·m |

Three things can be read from it. Brachialis gives the most torque of the four, because it is the strongest, though its leverage is the shortest of the bending muscles; brachioradialis, with less than a quarter of its force, gives almost half as much, because its leverage is nearly twice as great. The long head of triceps pulls harder than the long head of biceps, and still gives less torque, because its leverage is less than half. And the sign does the bookkeeping: positive torques bend the elbow, negative ones straighten it, and the torque a joint feels is their sum.

## Try it

The laboratory lists every muscle path that crosses the chosen joint, in the pose the sliders set, from the one that turns it hardest the way its name says to the one that turns it hardest the other way. Each bar is a moment arm, read against the numbered ruler; beside it is the torque the path gives fully active, and the readouts give its force. On a screen as narrow as a phone's, each bar has only its path's name and moment arm above it, and the torques are in the readouts; when not every row fits, the paths with the smallest moment arms are counted together on the last line. **Play** sweeps the chosen joint through its range.

<kenoma-lab name="joint-levers"></kenoma-lab>

1. **Check the worked example.** The lab opens on the elbow at 90°. The rows for biceps long, brachioradialis, brachialis and triceps long read the numbers of the table. 18 paths cross the elbow. Fully active, those on the positive side would give 67.27 N·m together and those on the negative side −34.27 N·m.
2. **Read the comparison.** For each elbow muscle that was measured, the readouts give the model's largest moment arm between 20° and 120°, with the forearm thumb-up, and the mean of the largest moment arms of ten cadaver arms ([Murray et al. 2002, Table 3](../appendix/sources.md#murray2002)). The plot sets the two side by side, with the smallest and largest measured beside each; a muscle that agreed exactly would lie on the dashed line. Brachioradialis is the point furthest to the right and furthest below the line: 52.03 mm in the model against a mean of 77 mm and a range of 70 to 90 mm.
3. **Predict, then check.** A textbook says the extensors of the wrist and fingers help straighten the elbow ([Gray 1918, p. 323](../appendix/sources.md#gray1918)). Which side of the list are extensor carpi radialis brevis, extensor carpi ulnaris and extensor digitorum on at 90°? On the positive side: in the model they bend the elbow. Now set the elbow to 20°. All three have moved to the negative side, with −3.171 mm, −12.48 mm and −9.632 mm. They start on the lateral epicondyle, close to the elbow's axis, and a few millimetres of path decide which way they pull.
4. **The shoulder at the side.** Choose "Shoulder: raise sideways" and set the elbow back to 90°. The two paths that raise the arm hardest are deltoid acromial, 24.13 mm, and supraspinatus, 19.54 mm, as the textbook says. Two paths are on the positive side that the textbook lists among the muscles that bring the arm down: subscapularis, 7.340 mm, and latissimus dorsi superior, 6.394 mm. The front and back parts of the deltoid are on the negative side, with −30.52 mm and −15.26 mm.
5. **Turning the arm.** Choose "Shoulder: turn inward". Subscapularis, the front of the deltoid and the parts of pectoralis major turn it inward; infraspinatus and teres minor turn it outward, as the textbook says. At the foot of the list, deltoid spinal turns it outward with −42.79 mm, twice the leverage of any other path: this is the leverage Stage 3 judged too large.
6. **A muscle of two joints.** Choose "Forearm: turn the palm down". The two heads of biceps are at the foot of the list, with −10.41 and −10.20 mm: they turn the palm up, with more leverage than any other path. Now choose "Elbow: bend" again: the same two paths are near the top.
7. **Predict, then check.** Choose "Wrist: bend toward the palm". Extensor carpi ulnaris is on the positive side, with 3.145 mm: with the thumb up it bends the wrist towards the palm. Set the forearm to −75°, palm up. It moves to the negative side, with −4.684 mm, and bends the wrist back, as the textbook says.

The whole-arm laboratory of [Stage 3](../muscle/whole-arm-1d.md) shows the same muscles in place on the bones. With **Other muscles drawn** set to "shoulder", "elbow", "forearm and wrist" or "fingers and thumb", it draws only the muscles of the group chosen beside the one being read.

<kenoma-lab name="whole-arm"></kenoma-lab>

## Check against measurement

The arm model of this part is compared with three sets of measurements: leverage, fibre travel and strength.

**Leverage.** Of the nine elbow paths measured in cadaver arms, seven have a largest moment arm inside the measured range; brachioradialis and pronator teres are below it, because the atlas attaches them closer to the elbow's axis ([Murray et al. 2002, Table 3 and Fig. 2](../appendix/sources.md#murray2002)). [Stage 3](../muscle/whole-arm-1d.md) makes the same comparison at the forearm, the wrist and the shoulder. Ten of twelve wrist moment arms agree with measurement; the two that do not are the side tendons described above. At the shoulder, two of thirty measured moment arms have the opposite sign in the model and eight differ by over 20 mm.

**Actions.** Steps 3 to 7 set the model's actions beside a textbook's lists ([Gray 1918, pp. 319, 323, 325 and 330](../appendix/sources.md#gray1918)). With the arm at the side and the elbow at a right angle, every muscle the textbook names as raising the arm forward, drawing it back, bringing it down or turning it does so in the model, with four exceptions. Subscapularis and the top bundle of latissimus dorsi raise the arm sideways a little, where they should bring it down. The bottom bundle of latissimus dorsi raises the arm forward and turns it slightly outward. And the front and back parts of the deltoid bring the arm down where the textbook, which treats the deltoid as one muscle, has it raising the arm; in the model only the middle part raises it. At the elbow at a right angle, every muscle that starts on the medial epicondyle bends the elbow, as the textbook says, but so do three of the four that start on the lateral epicondyle, which the textbook has straightening it. Near the straight arm those three straighten it.

**Fibre travel and strength.** [Stage 3](../muscle/whole-arm-1d.md) compares how far the elbow muscles' fibres travel through a bend with measured fibre bundles, and the strength of the elbow, the wrist and the shoulder with groups of people. Strength depends on the size of the person, so the next chapter but one takes it up person by person.

## What this model leaves out

- **A moving shoulder blade.** The scapula and clavicle are fixed, and the muscles that move them in a living shoulder are absent. [What the model leaves out](limits.md) returns to it.
- **Fingers.** The hand is one rigid piece. The four fingers turn only together, about the knuckles, to grip a held weight ([Holding a weight with the fingers](grasp.md)); the thumb does not move, and the finger joints beyond the knuckles are not modelled.
- **The small muscles of the hand,** which start and end inside it.
- **Width.** Each muscle, head or part is one line between two points. A broad muscle like the deltoid or pectoralis major has fibres with different actions, and one line for each part can pass on the wrong side of a joint's centre. [Stage 5: a muscle in three dimensions](../tissue/muscle-3d.md) gives a muscle its volume.
- **Ligaments and capsules away from the elbow.** The shoulder, the forearm and the wrist are ideal joints.
- **Variation between people.** Every attachment is where one man's atlas has it. [Fitting the arm to a person](scaling.md) asks what can be done about that.

## Summary

- The model has six bodies, the scapula and clavicle fixed, the humerus, the ulna, the radius, the hand and the four wrist bones next to the forearm, which follow the hand. They are joined by a ball and socket at the shoulder, hinges at the elbow and the forearm, and two joints at the wrist that share two axes: seven coordinates in all.
- It has 32 muscles on 45 paths, sorted here by the joint they mainly move: 15 paths at the shoulder, 8 at the elbow, 4 turning the forearm, 8 at the wrist and 10 for the fingers and thumb, which in the model act only at the wrist and the elbow.
- A muscle's action at a joint is the sign of its moment arm there, and its torque is its force times that moment arm. Both change with pose: a muscle that starts close to a joint's axis can change sides.
- Most of the model's actions agree with an anatomy textbook and most of its leverage with measurement. The failures are in the broad muscles of the shoulder, which are one line each, in tendons that run close to an axis, and in attachments that the atlas puts closer to the elbow than measured arms have them.

**Next:** with every piece named, the next chapter puts the pieces together in three dimensions: [The whole arm in three dimensions](whole-arm-3d.md).
