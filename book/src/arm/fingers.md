# The fingers: joints, tendons and the extensor sheet

**The question.** A finger has three joints, turned by long tendons from muscles in the forearm and by small muscles inside the hand. How does each tendon reach the joint it turns, how is the work shared among them, and how close does a model built from measurements of each part come to what living fingers do?

**This hand is staged.** [Holding a weight with the fingers](grasp.md) describes the default hand, called H1, whose four fingers bend together at the knuckles as one body. This chapter and [The thumb](thumb.md) describe a second hand, H2, with every joint of every digit. H2 is built and kept, but switched off by default, because it does not yet pass all of its measured tests: the fingertip's force in three of five directions, the three pinches of the next chapter, and a curl with a held weight, which cannot start. Until it passes them, H1 stays the default, and every grip number quoted in the other chapters is H1's.

By the end you will be able to name a finger's joints and the muscles that turn them, say how a tendon's leverage is built from measurement, size a small muscle of the hand from a measurement of its neighbour, and follow why the sheet of tendon on the back of the finger is the model's weakest part.

## The idea, in small steps

**Three joints.** Each finger has three bones, the **phalanges**, and three joints. The **metacarpophalangeal joint** (MCP), the knuckle, joins the finger to its metacarpal in the palm. The **proximal interphalangeal joint** (PIP) is the middle joint, and the **distal interphalangeal joint** (DIP) the last one. The PIP and DIP only bend and straighten. The knuckle also turns sideways, towards the thumb or towards the little finger.

**Joints from living hands.** The joints come from CT scans of three living hands, two women's and one man's, 29 to 39 years old, which are openly published ([Andreassen et al. 2026, data](../appendix/sources.md#andreassen2026data)). A sphere fitted to each metacarpal head gives the knuckle's centre; the axis of each PIP and DIP is the line through the centres of spheres fitted to the two knobs, the **condyles**, on the head of the bone before it. The base of the next bone sits concentric with these centres, scattering about them by less than 0.8 mm (one standard deviation). The three hands' mean weights the sexes equally: the man's hand counts 0.5 and each woman's 0.25, so that the one man counts as much as the two women together. Each hand's sex, age and side stay in the table, so that the sexes can be separated later. (Until hand round H2j it was the plain mean of the three, which counted the women twice; the change moved the mean by at most 1.0 mm and 2.3°.) The mean is laid on the atlas hand, scaled by the length of its third metacarpal (×1.0745). The index's bones, joint to joint and to the tip, are then 46.1, 24.6 and 20.7 mm long.

**The knuckle's sideways turn.** The knuckle turns sideways about an axis that bends with the finger, as the International Society of Biomechanics (ISB) defines the joint ([Wu et al. 2005](../appendix/sources.md#wu-isb-upper-limb-2005)). An axis carried along by the joint's first turn, square to that turn and to the bone's own length, is called a **floating axis**.

**How far each joint turns.** The joints stop at the mean active ranges of 390 hands, measured with a goniometer (116 men and 79 women, 32 (SD 11) years; [B K et al. 2024](../appendix/sources.md#bk2024)):

| Finger | Flexion: MCP / PIP / DIP | Extension beyond straight: MCP / PIP / DIP |
|---|---|---|
| Index | 86.0 / 97.2 / 81.6° | 25.7 / 13.7 / 6.0° |
| Middle | 86.6 / 96.2 / 84.5° | 24.7 / 15.6 / 8.4° |
| Ring | 84.2 / 96.0 / 82.1° | 22.3 / 16.2 / 8.1° |
| Little | 85.0 / 91.8 / 84.6° | 26.3 / 13.2 / 6.8° |

The standard deviations are 6 to 17°, and women have more range than men; both are kept for fitting the model to a person. No measured range of the knuckle's sideways turn was found, so it is 20° each way, a judgement. Each joint resists being turned by its own passive moment: the knuckle's is the mean of four healthy people's measured curves ([Shi et al. 2020](../appendix/sources.md#shi2020)), the PIP's a stiffness of 0.029 N·m per radian ([Dionysian et al. 2005, abstract](../appendix/sources.md#dionysian2005)).

**Tendons held to the bone.** Along the front of each finger the flexor tendons run in a sheath held to the bones by bands, the **pulleys**. In the model each joint has a **held pulley**: a cylinder on the joint's axis that the tendon cannot leave. A tendon wrapped on a cylinder moves along by the cylinder's radius for every radian the joint turns, so the radius is its moment arm ([Leverage: moment arms and wrapping paths](../muscle/moment-arms.md)).

**Where the pulley's ends are.** A held pulley needs a point on the bone before the joint and one on the bone after it, where the tendon enters and leaves the sheath. If the two points are placed too close to the joint, a large bend can bring them level with each other about the joint's axis, and then the path's length jumps ([Holding tendons down: retinacula](../muscle/retinacula.md#when-a-held-tendons-ends-pass-each-other)). Until hand round H2l the points lay at a set distance either side of each joint, and the flexors' paths jumped by 0.4 to 4.2 mm at 71 to 84° of knuckle flexion. They are now placed where the sheath holds the tendon. Past the knuckle, the finger flexors are held to the far edge of the **A2 pulley**, the band of the sheath that lies over the first phalanx: measured by calliper and ultrasound, its far edge lies 16.2 (SD 1.8) mm from the phalanx's head, whose length is 39.5 (5.5) mm, so 0.59 of the phalanx from its base (**derived** from the pooled means; [Iruretagoiena et al. 2024](../appendix/sources.md#iruretagoiena2024a2us), 36 fingers of 9 hands, donors aged 74 to 80, sex not reported). Before the knuckle the point stays 10 mm from the joint, a **judgement**: no open source places the palm's band or the A1 pulley on the bone. The leverage is unchanged; only the ends moved.

**Leverage that changes with the angle.** A tendon's leverage at a finger joint is not constant. Franko and colleagues measured, in six cadaver arms (four women's; mean age 80.6 years), how far each flexor tendon moves as each joint turns, and fitted curves to it ([Franko et al. 2011](../appendix/sources.md#franko2011)). Their curves dip by 3 to 4 mm from straight to about 35° and rise again beyond. At the PIP and DIP each pulley carries a **cam**: its moment arm follows the measured curve of the joint angle. At the knuckle the moment arms are constant, the index's measured values (flexor digitorum superficialis 12.4 mm, profundus 11.5 mm, the extensor −7.4 mm; [Lee et al. 2015](../appendix/sources.md#lee2015-finger)), scaled to the other fingers by the ratios measured by MRI in living hands, 1, 0.996, 0.920 and 0.839 from index to little finger ([Martin et al. 2012](../appendix/sources.md#martin2012)).

**The two long flexors.** **Flexor digitorum superficialis** (FDS) ends on the middle phalanx, so it crosses the knuckle and the PIP. **Flexor digitorum profundus** (FDP) ends on the last phalanx and crosses all three joints. Each sends a tendon to every finger. In the model each muscle is split into four **tendon slips**, one per finger, each taking its finger's share of the muscle's force as a published model's cadaver compartments share it ([Holzbaur et al. 2005](../appendix/sources.md#holzbaur2005)).

**Their size, from living arms.** The two muscles take their measured shares of the forearm muscles' volume in ten young adults (five women and five men, 28.6 years, by MRI; [Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007vol)): 0.1666 of the set for FDS and 0.2057 for FDP. That puts FDP's volume at 1.234 times FDS's, as measured: 80.4 cm³ against 65.1 cm³, where the ten adults had means of 91.6 (SD 39.3) and 74.2 (SD 27.4) cm³. With the fibre lengths measured in cadavers, 8.45 cm for FDS and 8.44 cm for FDP, their strengths are 334.7 N and 117.7 N for the two paths of FDS and 559.1 N for FDP ([Stage 3](../muscle/whole-arm-1d.md)).

**Two tendons, three joints.** Press the index fingertip on a surface. Only FDP crosses the DIP, so FDP's tension is whatever holds the DIP: the press's moment there divided by FDP's moment arm there. Then only FDS and FDP cross the PIP, and FDS makes up the rest. Each tendon's tension is set by the joint it alone controls, not by how strong the muscles are. In a one-joint hand like H1 the sharing rule decides instead, and loads each muscle by the square of its strength ([Many muscles, one joint](../muscle/load-sharing.md)).

**The small muscles.** Seven **interossei** lie between the metacarpals. The four dorsal ones spread the fingers apart; the three palmar ones bring them together. Both kinds also bend the knuckle and, through the sheet on the back of the finger, straighten the PIP and DIP. The four **lumbricals** start on the FDP tendons in the palm and end in the same sheet. A lumbrical's origin moves with FDP's tendon, so the model gives it a **riding origin**: its path includes FDP's path from the lumbrical's origin to FDP's end, counted negatively, so that when the lumbrical pulls it slackens FDP ([Wang et al. 2014](../appendix/sources.md#wang2014-lumbrical)).

**Sizing the small muscles from a living hand.** A muscle's strength is its **physiological cross-sectional area** (PCSA), the area cut square to its fibres, times a specific tension; the model uses 58.7 N per cm² throughout ([Stage 3](../muscle/whole-arm-1d.md)). The hand's small muscles were measured in cadavers ([Jacobson et al. 1992, through Wang et al. 2014](../appendix/sources.md#jacobson1992)), and cadaver muscles are smaller than living young adults'. Only one has been measured in living hands. The **first dorsal interosseous**, which spreads the index from the middle finger, was measured by ultrasound in 27 young adults (13 men and 14 women, 22 years; [Nishikawa et al. 2024](../appendix/sources.md#nishikawa2024)): 2.80 (SD 0.97) cm² in the men's dominant hands and 1.95 (SD 0.40) cm² in the women's. Their mean, 2.36 cm², makes it 139 N, where the cadaver's 1.50 cm² made it 90 N.

That ultrasound area is an **anatomical cross-section**, cut square to the muscle's length, taken as the physiological one. For a muscle whose fibres run at an angle the physiological cross-section is the larger, so 2.36 cm² is a lower bound on it.

**The ratio carried to the others.** No living size of the other interossei or of the lumbricals was found. The model scales them by the first dorsal interosseous's ratio of living to cadaver size, 2.36 / 1.50 = 1.573: a **derived** value, computed from measurements plus a stated assumption, that the ratio carries over. The assumption was checked against muscles where both sizes exist. For sixteen forearm muscles, living volumes over cadaver volumes range from 1.29 to 3.45, with a mean of 1.96 (SD 0.57); summed, they give 1.93 ([Holzbaur et al. 2007](../appendix/sources.md#holzbaur2007vol), against the cadaver series behind [Holzbaur et al. 2005](../appendix/sources.md#holzbaur2005)). The thumb's muscles of the palm, by MRI in 18 people against one donor, give about 1.50 ([Yi et al. 2021, record](../appendix/sources.md#yi2021thenar); [Mirakhorlo et al. 2016](../appendix/sources.md#mirakhorlo2016)). So 1.57 lies inside the spread, 0.7 standard deviations below the forearm's mean, and is the hand's own ratio, from the same cadaver series as the sizes it scales.

**One sarcomere length for every muscle** (hand round H2o). A fibre's optimal length is its measured length rescaled to a standard **sarcomere length**, the length of the repeating unit of a muscle fibre. Jacobson's cadaver series rescaled to 2.2 µm. The rest of the model, and the forearm's force per cm², is on 2.7 µm. The small muscles' fibres therefore get longer by 2.7 / 2.2, and their PCSAs, a volume over a fibre length, get smaller by 2.2 / 2.7. Each is then pooled with the one donor Mirakhorlo dissected, whose values are already on 2.7 µm, nine limbs to one. This is the rule hand round H2n applied to the thumb's short muscles. The 1.573 still scales them: summed over the hand, it is also living volume over cadaver volume (1.56 in young women's MRI, [Hsu 2009](../appendix/sources.md#hsu2009thesis)), and a ratio of volumes does not depend on the sarcomere length. The interossei's fibres go from 23.6–31.7 mm to 27.8–38.0 mm and the lumbricals' from 50.1–56.2 mm to 61.4–69.0 mm. The PCSAs fall by 9 to 20 per cent; the first dorsal interosseous keeps its living 2.36 cm². Jacobson did not report his donors' sex, so the sexes cannot be weighted equally. One muscle could not take the rule: flexor digiti minimi's pooled fibre, 48.2 mm, is longer than its whole path, which is the same donor's measured line, so it keeps her 33.6 mm.

**The same rule in the default hand** (hand round H2p). The default hand, H1, closes its fingers with one lumped interosseous ([Holding a weight with the fingers](grasp.md)). It was the seven cadaver PCSAs summed, 6.71 cm², on Jacobson's 2.2 µm, unscaled. Since the same data should follow the same rule, it is now the seven interossei above taken together: their PCSAs summed, 9.20 cm² (540 N), and their fibre lengths averaged by PCSA, 32.0 mm, which keeps their summed volume. The default grip rises from 406 to 434 N at its strongest.

**The extensor sheet.** On the back of each finger the long extensor's tendon spreads into a sheet, the **extensor mechanism**, or **hood**. The interossei and lumbricals join it from the sides. It ends in two places: the **central slip**, on the middle phalanx, which straightens the PIP, and the **terminal tendon**, on the last phalanx, which straightens the DIP. The **lateral bands** run along the sides from the hood, past the PIP, and join to form the terminal tendon.

**The sheet in the model.** Each tendon that feeds the hood is split there in fixed shares:

| Input | Central slip | Terminal tendon | The rest, to the first phalanx | Source |
|---|---|---|---|---|
| The long extensors (extensor digitorum, indicis and digiti minimi) | 0.1456 | 0.2416 | 0.613 | the index's extensor loaded alone in cadavers, summed over nine postures ([Lee et al. 2008](../appendix/sources.md#lee2008-extensor)) |
| The palmar interossei and the lumbricals | 0.7779 | 0.2701 | −0.048 | the angles of a published network's bands ([Valero-Cuevas et al. 1998](../appendix/sources.md#valerocuevas1998)) |
| The second to fourth dorsal interossei, abductor digiti minimi | half of the row above | | | a judgement: most dorsal interossei have more than one head ([Eladoumikdachi et al. 2002, abstract](../appendix/sources.md#eladoumikdachi2002a)) |
| The first dorsal interosseous | none | none | all | it ends on the bone, not in the hood |

The long extensor sends little to the end joints: most of its pull straightens the knuckle. The small muscles send most of theirs to the central slip.

**Why fixed shares are not enough.** A tendon sheet that kept its shape would share every input in fixed proportions, so the tension at its two ends would simply follow the mix of what is pulling on it. Valero-Cuevas and colleagues loaded two cadaver middle fingers, held in the posture of the fingertip test below, through the extensor and two interossei together, 40 N in all, and swept the interossei's share of it from twelve times the extensor's to none ([Valero-Cuevas et al. 2007](../appendix/sources.md#valerocuevas2007)). The tension in the central slip stayed about twice the terminal tendon's throughout, from 2.05 through 1.85 to 2.25 times. The model's fixed shares, given the same sweep, run from 2.59 down to 0.60. A real hood changes shape under load, its bands sliding and its fibres changing angle, and so it shares the load differently as the load changes.

**Two measurements that conflict.** Loaded alone, the extensor sends 0.63 (SD 0.09) of what reaches the hood's two ends to the terminal tendon in Lee's index fingers, over nine postures. At the end of Valero-Cuevas's sweep, the extensor alone in middle fingers sends about 0.31 of it there. The two are not like for like: different fingers, loads and ways of holding the finger. A sheet whose sharing changes with load can be built and tested only once it is settled which applies, because a model built from one measurement cannot also be tested on it. Lee's sharing, moreover, was not measured directly: it was worked back from the finger's balance (inverse statics). Valero-Cuevas's was measured with small gauges clipped onto the two slips.

**A sharing law, built and set aside.** A law that divides the hood's tension at Valero-Cuevas's measured ratio for each mix is now written down. Every input keeps what it sends to the two slips, and the slips share it at about 1.7 to 2.3 to 1. Dividing only the extensor's share differently cannot do it: at twelve parts interossei to one of extensor, the interossei alone already give 2.9 to 1, more than the 1.9 measured. The law reproduces Valero-Cuevas by construction, so that is no test of it. No other measurement of the two slips' tensions was found, so the law is not yet in the model.

**Holding a handle with every phalanx.** H2 grips H1's handle, a cylinder 48 mm across. Its fingers are posed as ten young men's were, measured by CT while gripping cylinders (21 to 25 years, hand length 185.8 (SD 8.1) mm; [Shimawaki et al. 2019](../appendix/sources.md#shimawaki2019)). No one has published the angles on a 48 mm handle, so they are interpolated between the 10 and 60 mm cylinders, a derived value:

| Finger | MCP | PIP | DIP |
|---|---|---|---|
| Index | 45.9° | 61.8° | 38.3° |
| Middle | 53.4° | 61.7° | 41.8° |
| Ring | 47.8° | 63.5° | 34.3° |
| Little | 42.1° | 47.2° | 38.6° |

The handle is then placed where it fits the twelve phalanges best. It lies 23.3° across the line of the knuckles, as a handle lies across a gripping palm, and every phalanx's pad is within 2.4 mm of its surface. Each contact can push in any direction within its **friction cone**: the set of directions in which a contact can push without slipping, here with the handle's friction coefficient of 0.45.

**How a hand shares a grip.** In a full grip of a cylinder, measured with a sensor under every phalanx in 24 adults (12 men and 12 women, 20 to 43 years; [Kong and Lowe 2005](../appendix/sources.md#kong2005grip)), the middle finger pushes most. Interpolated to 48 mm from the 45 and 50 mm cylinders, the shares are 26.3 % for the index, 36.8 % for the middle finger, 23.8 % for the ring finger and 13.1 % for the little finger. When H2 holds a weight, each finger presses with its share.

## A worked example

**Sizing a palmar interosseous.** The first palmar interosseous measured 0.75 cm² in Jacobson's cadavers, on fibres rescaled to 2.2 µm. On the model's 2.7 µm that is $0.75 \times 2.2/2.7 = 0.611$ cm². Mirakhorlo's donor had 0.517 cm². Pooled, nine limbs to one, and scaled by the living ratio:

$$\frac{9 \times 0.611 + 0.517}{10} \times 1.573 = 0.95 \text{ cm}^2,$$

and at 58.7 N per cm² it can pull about 56 N (69 N before hand round H2o). The first lumbrical goes from 0.11 to 0.138 cm² the same way.

**What the long extensor does at each joint.** The index's extensor reaches the PIP through the central slip, which wraps a pulley of 6.51 mm on the back of the joint, and reaches the DIP through the terminal tendon, on a pulley of 4.52 mm. Its leverage at each is its share times the pulley's radius:

- **PIP:** $0.1456 \times 6.51 = 0.948$ mm;
- **DIP:** $0.2416 \times 4.52 = 1.093$ mm;
- **MCP:** 7.4 mm, the whole tendon on the knuckle.

So the long extensor straightens the knuckle about seven times as strongly as it straightens either end joint. Those joints are straightened mainly by the interossei and lumbricals, through the central slip. Without the hood the small muscles could not straighten them at all: before the hood was built, the fingertip could push backwards with 1.0 N.

**The lumbrical's net pull.** The first lumbrical bends the knuckle with its own 7.0 mm of leverage ([An et al. 1983, abstract](../appendix/sources.md#an1983), through [Valero-Cuevas et al. 1998](../appendix/sources.md#valerocuevas1998)). But it pulls on FDP's tendon, which bends the knuckle with 11.5 mm, so it slackens more knuckle-bending than it adds. In the model its net leverage at the knuckle is −4.7 mm: it straightens the knuckle. This is what the riding origin gives; no measurement of a living lumbrical's net leverage was found to check it against.

## Try it

There is no laboratory for the staged hand yet.

## Check against measurement

| Test | Measured | Model | Verdict |
|---|---|---|---|
| Tendon leverage at the PIP and DIP, at 98 angles along the measured curves | [Franko et al. 2011](../appendix/sources.md#franko2011), within 2 SD | every sample within 2 SD | passes |
| The index fingertip press, FDP and FDS tension per newton | 2.4 (SD 0.7) and 1.5 (SD 1.0) | 1.98 and 1.57 | passes |
| The index fingertip's greatest force in five directions | below | three directions more than 1 SD off | **fails** |
| The index spreading from the middle finger, hand held fixed | 26.8 (SD 14.1) N | 21.7 N | passes |
| Greatest grip, wrist at its best | 402.1 (SD 131.4) N | 337 N (−0.49 SD; 344 N before hand round H2r) | passes, provisionally |
| Each finger pressing its measured share when holding a weight | 26.3 / 36.8 / 23.8 / 13.1 % | the same, to 0.5 points | passes |
| An 8.5 kg curl held by the fingers | H1 runs it | starts since hand round H2w; not yet run to its end (about 17 hours) | **not known** |
| Every tendon's path in the hand, stepped a quarter of a degree over every joint it crosses (1,492 sweeps; a check of the model's construction, not a measurement) | no step longer than twice the lever times the step | no break since hand round H2q placed the thumb's short flexor's insertion on the first phalanx's base ([The thumb](thumb.md)); in hand round H2p it jumped 1.6 mm near the knuckle's full flexion when turned 17.8° sideways; none from hand round H2l to H2o, 85 before | passes |

**The fingertip press** ([Kursa et al. 2005, abstract](../appendix/sources.md#kursa2005)). Kursa's group measured the tension in FDP and FDS directly, in 15 patients, while the index tip pressed with the finger at MCP 34°, PIP 54° and DIP 20°. The model gives 1.98 N of FDP and 1.57 N of FDS per newton pressed, −0.6 and +0.1 standard deviations from the means. FDP carries 1.26 times FDS, against the 1.6 of Kursa's means; that ratio is reported, not tested. With constant moment arms the model gave only 1.64 N of FDP: at the press's 20° of DIP flexion Franko's curve gives FDP a moment arm of 6.4 mm, against its 7.7 mm mean, and FDP's tension goes as one over its DIP moment arm. The press is decided by leverage, not by strength.

**The fingertip's force in five directions** (T-F2; [Valero-Cuevas et al. 1998](../appendix/sources.md#valerocuevas1998)). Eight people (27 (SD 6) years) pushed their index fingertip as hard as they could in five directions, the finger at MCP 45°, PIP 45° and DIP 10°, the wrist fully extended. The model is posed the same way, with the wrist at the end of its measured extension, 79°. Its greatest force in each direction is found by a **linear programme**: the largest force that some pattern of muscle forces can hold, each muscle between zero and its full strength, with every joint of the finger in balance.

| Direction | Measured, N | Model, N | Standard deviations off |
|---|---|---|---|
| Palmar (pressing down) | 27.9 (SD 4.1) | 37.7 | +2.4 |
| Distal (along the finger) | 24.3 (SD 8.3) | 24.3 | −0.0, passes |
| Medial (towards the middle finger) | 22.9 (SD 7.8) | 2.2 | −2.7 |
| Lateral (towards the thumb) | 14.7 (SD 4.8) | 11.5 | −0.7, passes |
| Dorsal (backwards) | 7.5 (SD 1.5) | 4.1 | −2.3 |

The model's values are hand round H2g's, with the palmar force as hand round H2j measured it after re-weighting the CT table (38.8 N before; the other directions moved by under 0.4 N, so the table keeps H2g's), and the distal force as hand round H2o measured it once every small muscle was on the 2.7 µm basis (30.0 N before; the interossei, which hold this direction with FDS, are 13 to 18 per cent smaller now). The distal force still passes, and no other direction moved by more than 0.1 N. The test asks every direction to fall within one standard deviation, and it fails in three. Each failure has a different cause:

- **Palmar is too strong.** FDP and FDS run out first, and their index slips are strong. When this was examined, they were 1.4 to 2.2 times as strong as the cadaver compartments of the published model whose shares they take; scaled down to those compartments, the palmar force fell to 19.2 N, too weak instead. The slips belong to forearm muscles sized by their measured share of volume, and how a muscle's force divides among its four slips has not been measured in living hands.
- **Medial and dorsal are too weak.** In both, the index's long extensors run out first: extensor digitorum at 35 N and extensor indicis at 30 N. With the wrist fully extended they are short and weak, and they must hold the PIP and DIP straight against the flexors. Both directions ask the extensor sheet to straighten the end joints under load, which is where the fixed shares stand in for a sheet that should share differently.

Valero-Cuevas himself placed "little confidence" in his own model's sideways forces, because his subjects used all their muscles, the interossei working against each other, which a greatest-force calculation cannot reproduce. That is a limit of his model, not of the measurement, so the test stays as it is.

**Spreading the index.** The index pressed sideways, away from the middle finger, against a force meter at the PIP, with the finger straight. Three studies measured it and disagree by about two times:

| Study | People | How the hand was held | Force at the PIP |
|---|---|---|---|
| [Tracy et al. 2015](../appendix/sources.md#tracy2015) | 27 (12 men, 15 women), 18 to 30 years | strapped in an orthosis at 5° of spread; the other fingers held | 41.0 (SD 12.7) N |
| [Cho et al. 2026](../appendix/sources.md#cho2026himdna) | 48 (21 men, 27 women), 20 to 39 years | palm on a plate, the back of the hand strapped | men 23.4 (SD 6.4), women 15.3 (SD 3.8) N |
| [Sars et al. 2018](../appendix/sources.md#sars2018) | 51 (26 men, 25 women), 19 to 77 years | not fixed: the subject holds the meter, the thumb taped to the other fingers | men 43.0 (SD 11.2), women 32.0 (SD 6.6) N |

The model holds the hand fixed and balances only the index's own joints, as Tracy and Cho held their subjects. Those two are pooled, weighting each group by its number of people: 26.8 (SD 14.1) N from 75 people. The model gives 21.7 N, 0.37 standard deviations below: it passes (22.3 N before hand round H2j re-weighted the CT table). Against Sars's subjects, who held the meter themselves, it would be 1.50 below; that is printed, not tested. Before the first dorsal interosseous was sized from living hands, the model spread the index with 14.1 N.

**The grip** (T-G1). Men squeezed a grip dynamometer with 402.1 N on average (SD 131.4 N; O'Driscoll et al. 1992, as quoted by [McFarland et al. 2023](../appendix/sources.md#mcfarland2023)). H2's fingers, posed on the measured grip and pushing within their friction cones, squeeze 337 N at their best, with the wrist bent back 80°: 0.49 standard deviations below, a pass. With the wrist straight they squeeze 295 N, and with it bent 40° towards the palm 227 N, 33 % weaker. With contacts that could push only straight into the handle they would squeeze 204 N, 1.51 standard deviations below: a third of the grip is friction at the phalanges, each contact pushing at the edge of its friction cone, which the model allows and no measurement checks. That third is what is lost when friction is taken away and the grip solved again (hand round H2s, 337 − 204 N). Counted another way, as the part of the dynamometer's reading that the contacts' sideways (tangential) forces make, friction gives 47 % of the grip (hand round H2t); both are readings of one model, not measurements. **The pass is provisional** (the lead's decision after research lane R46a), for the reasons below.

**How the fingers share the greatest grip.** At its greatest grip the model's fingers push 27, 44, 24 and 5 % of the total, from index to little finger. The middle finger takes more than measured and the little finger less. This is reported, not tested, because Kong's study gives no standard deviations of the shares. The model's last phalanges also carry less than measured: a third of the fingers' force when holding a weight, where Kong's fingertip pads carry about 55 %.

**How each phalanx is loaded** (hand round H2s). At the greatest grip with the wrist straight, H2's proximal phalanges carry 3, 73, 20 and 0 N, index to little finger. A pressure mat on a 47.75 mm cylinder ([Neumann 2019](../appendix/sources.md#neumann2019grip), 76 adults, 38 men and 38 women) puts 21 % of the index finger's force on its proximal phalanx and 13, 9 and 9 % on the others'. Summed over the four fingers the model is close to it: proximal, middle and distal phalanges carry 22, 30 and 47 % of the fingers' normal force, against 16, 25 and 59 %. Finger by finger it is not: the index's proximal phalanx carries 6 % of its finger's force, the middle finger's 37 %, and the little finger presses with its tip alone. The test prints it beside Neumann's shares.

Why (traced, not fixed). Posed at the measured grip on the 48 mm handle with a flat palm, each proximal phalanx touches the handle on the palm's side, 118 to 130° round from the squeeze's direction: a phalanx turned 46° from the palm's plane meets a cylinder there. Its push therefore presses the handle away from the palm and counts against the squeeze, and the strongest grip loads it only where a knuckle has flexion to spare. The middle phalanges lie near the top of the handle, 65 to 90° round, and add little; the grip comes from the distal phalanges, which the PIP and DIP must hold. That is where H2's grip is limited: FDS is at its capacity at the PIP while the knuckles have flexion to spare, so a muscle that only bends the knuckle adds nothing. Two other readings of the grip were tried. A handle split along its axis, as an instrumented split handle reads it, gives 310 N with the wrist straight, and the intrinsics still add nothing. The summed normal force, as a pressure mat reads it, gives 532 N, with the interossei carrying 310 N and the proximal phalanges 46 % of it, more than Neumann measured. Neither is the dynamometer's reading, so neither was adopted. **Choosing among equal optima** (hand round H2t). The greatest grip is the answer to a linear programme, and many sets of muscle forces give the same greatest grip. Since hand round H2t the model picks, among them, the one with the least sum of squared activations, the rule its controller already uses to share a load among muscles. It changes the muscles' forces a little (the summed squared activation falls from 15.55 to 15.22 at the strongest wrist), and the phalanges' loads not at all: at the greatest squeeze the contact forces are unique, the same as the programme's first answer. So the finger-by-finger loads are not an arbitrary choice; they follow from asking for the greatest squeeze in this posture. Every loaded contact pushes at the edge of its friction cone, and friction gives 47 % of the grip.

**Against Neumann, phalanx by phalanx** (`the_phalanx_loads_of_the_least_activation_grip_against_neumann2019grip`). Neumann's figure gives each region's share of the whole hand's force with its spread. Both are normal forces on the phalanges of a cylinder about 48 mm across, in a maximal grip with the elbow at 90° and the wrist where the subject puts it. The model's handle touches no MCP pad, thumb or palm, so each phalanx is compared as its share of the twelve finger phalanges' force (derived: Neumann's twelve shares sum to 53.3 % of the hand). With the wrist bent back 35°, 7 of the 12 phalanges lie more than 1 SD from the measured mean: the index's proximal phalanx carries 0.6 % against 7.3 (3.0), its middle phalanx 13.5 % against 6.6 (3.2), the middle finger's proximal phalanx 17.4 % against 4.9 (2.3), the ring and little fingers' tips too little, and the little finger presses with its tip alone. In the index the middle phalanx carries more than the distal one, where every subject group's distal phalanx carried the most. **The test fails.**

**On a dynamometer's two bars** (hand round H2t). Every grip strength the model is compared with was measured on a two-bar dynamometer, not a cylinder: O'Driscoll's, Bhardwaj's and the ulnar blocks' on a Jamar, Mogk's on another with a 5.0 cm span. The palm rests on one bar and the fingers close round the other; the space between holds nothing. A Jamar's second position, the standard one, is 47.6 mm across at the middle of its grip ([Wimer et al. 2009](../appendix/sources.md#wimer2009cyl); 47 mm, [McDowell et al. 2012](../appendix/sources.md#mcdowell2012handle)), almost the handle's 48 mm. The bars' shape and the fingers' angles on them have not been measured that we could find, by either sex. So the model's two-bar handle keeps the measured cylinder posture and a round face for the moving bar (both judged), and changes what is measured: only the pads on the moving bar's half press, and the reading is their push along the squeeze. The proximal phalanges, on the palm's side, then touch nothing. The grip is 299 N at its best, with the wrist bent back 80° (0.78 SD below 402.1 N, a pass), 289 N at the self-selected 35°, and 268 N straight (re-measured in hand round H2u on the merged model; hand round H2t read 301, 289 and 266 N). Friction now gives 20 % of the grip, and pushing straight into the bar alone gives 193 N. Bent 30° towards the palm it is 13.4 % weaker, where Bhardwaj's splinted subjects lost 46.3 %: **that test fails**, as the default hand's does. The ulnar block still costs H2 nothing.

**Pulling the flexors' tendons by hand.** Kaufmann's group pulled the FDS and FDP tendons of 11 cadaver arms with 142 N each, gathered in two clamps, on a Jamar with the wrist wired at 35° of extension ([Kaufmann et al. 2007](../appendix/sources.md#kaufmann2007jamar)): the dynamometer read 11.4 (1.2) kgf. Posed at the measured grip, H2 reads 10.3 kgf with both clamps (−0.88 SD), but with either flexor alone its fingers cannot balance on the bar, and the reading is 0. (Hand rounds H2t and H2u read 0 with both clamps as well; that was the old solver's answer, below.) The cadaver's fingers close until they balance at the handle's best tilt, which H2's fixed posture cannot do, so the default hand carries this comparison ([Holding a weight with the fingers](grasp.md)). With the fingers left to close on the bar under the pull (below), H2 reads 16.5 kgf with both clamps (+4.3 SD; 14.8 before hand round H2v), 8.0 kgf with FDP alone (+3.0 SD) and 6.1 kgf with FDS alone (−0.6 SD): it balances, but reads too much, because it picks each finger's knuckle for the largest reading where a cadaver's fingers settle where the handle's tilt puts them.

**Fingers that close on the handle under load** (hand round H2u; staged, off). Until this round the staged hand held the measured cylinder posture at every wrist angle, on the cylinder and on the two bars alike. A living hand squeezing a handle is not posed: each finger closes until its phalanges meet the handle, and where along the handle it settles is up to the person. The model now has that as an option. Each finger's middle and last joints close from straight until their pads touch the handle, within their measured ranges, so the finger stays wrapped on it; the knuckle, the one angle left free, goes where the greatest grip is largest, the same rule that chooses the muscles' forces. No study we could find measured the fingers' angles on a two-bar dynamometer, or how they change as the wrist bends in a power grip (one measured the index and did not report it). In a maximal pinch and press the index's joints moved less than 10 to 15° across wrist postures from 68° bent back to 38° bent forward ([Goislard de Monsabert et al. 2023](../appendix/sources.md#goislard2023forcelength), 9 men and 9 women); the solved posture on the two bars moves at most 5.5° from 0 to 45°.

What it changes. On the cylinder, almost nothing: 340 N at best against 337, and 34 % weaker at 40° against 33 %; the handle leaves each finger little room. On the two bars, much: 409 N at best (+0.06 SD), 354 N straight, and 18.8 % weaker at 30° of flexion (13.4 % in the measured posture) against Bhardwaj's 46.3 %, so that test still fails; 33.6 % at 45°. Most of the gain is friction: every loaded pad pushes at the edge of its friction cone, friction gives 44 % of the reading (20 % in the measured posture), and with the pads pushing straight into the bar the solved posture reads 218 N against 193. Against Neumann's pressure mat 8 of the 12 phalanges lie beyond 1 SD (7 in the measured posture), though every finger's tip is now its most loaded phalanx, as measured. Solved on the 48 mm cylinder with the wrist straight, 3 of the 12 joints lie more than 1 SD from Shimawaki's measured posture: the index's last joint 19° against 38 (11)°, and the ring finger's middle and last joints (`the_posture_solved_under_load_against_the_measured_grip_posture`; **fails**).

**The wrist held by its own muscles** (hand round H2u). Mogk's subjects held the wrist themselves, with a 5.0 cm dynamometer ([Mogk and Keir 2003](../appendix/sources.md#mogk2003), 5 men and 5 women, weighted equally: 43.6 % weaker at 45° of flexion). The staged hand now meets it like for like: the wrist's flexion and tilt balanced by every muscle that crosses it, the handle adding nothing there, and each muscle at least its passive force (`the_grip_with_the_wrist_held_on_an_mie_handle_against_mogk2003`). In the measured posture it grips 249 N straight (−0.70 SD of the pooled 321 (102) N, a pass) and loses 30.9 % at 45°: **fails**. With the posture solved under load it grips 305 N and loses 37.7 %, inside the 10-point window. Holding the wrist costs the bent wrist more than the straight one: braced, on the Jamar's 47.6 mm, the solved hand loses 33.6 % at 45°.

**A second splinted study** (hand round H2v). Di Domizio's 5 women and 5 men gripped a 50 mm dynamometer with the wrist held at 30° toward the palm or straight by a dorsal splint, in random order, and lost 23.1 % ([Di Domizio et al. 2008](../appendix/sources.md#didomizio2008); the bars of its figure read from the figure's pixels). Like for like, on two bars 50 mm apart with the elbow at 105° as in their protocol, the staged hand loses 14.1 % in the measured posture, inside the 10-point window, and 18.4 % solved (`the_braced_grip_on_an_mie_handle_at_30_degrees_of_flexion_against_didomizio2008`; **passes**). The default hand loses 23.9 % there ([Holding a weight with the fingers](grasp.md)). Bhardwaj's 46.3 % stays a test of its own, still failing: the two studies disagree by twice the model's whole loss, and why is set out in [Where the model and the measurements disagree](../accuracy/disagreements.md).

**What still separates the bent wrist from Bhardwaj's.** Splinted at 30°, the loss is 13.4 % in the measured posture and 18.8 % solved, against 46.3 %. The muscles' passive forces and the finger joints' passive moments change it by less than half a point; the finger flexors' own strength falls as they shorten (in the solved posture the middle finger's FDP slip can pull 0.73 of its peak straight and 0.47 at 30°, its FDS slip 0.88 and 0.78). Held by its muscles at 30° the solved hand loses 30 %, near the 33 % at 28° of Caumes's subjects, who held the wrist themselves ([Caumes et al. 2019](../appendix/sources.md#caumes2019)). What is left lies with the splint and the drive: Bhardwaj tested each posture once, in a fixed order, and the splint itself cost 19 to 25 %; a robot holding the wrist raised a maximal pinch by 20 % at every posture ([Popp et al. 2023, abstract](../appendix/sources.md#popp2023wrist)), so a braced wrist is not simply a free one.

**The intrinsics' share and the ulnar block.** H2's interossei, lumbricals and hypothenar muscles add nothing to its greatest grip at any wrist angle. An ulnar nerve block at the wrist, which paralyses those muscles and spares FDP, cost healthy volunteers 38 % ([Kozin et al. 1999, abstract](../appendix/sources.md#kozin1999), 21 people) and 26.9 % ([Wachter et al. 2018, abstract](../appendix/sources.md#wachter2018ulnar), 25 people) of their grip, the block's numbness included; a median block, which paralyses muscles that barely work in a power grip, cost 32 and 13.4 %, so the muscles' own share is at least about 6 to 14 points (derived, rough). Fine-wire EMG finds the interossei working at "extremely low levels" in a maximal cylinder grip ([Buchholz et al. 2001](../appendix/sources.md#buchholz2001)). H2 gives 0 % at the self-selected wrist, below the floor; the default hand gives 14 % with the wrist held and 12 % braced. Both are printed against the blocks, not tested: the two studies are read only as abstracts. T-G1 does not rest on H2's zero: the intrinsics could only add to its grip.

**How the strength tests are solved** (hand round H2v). Every greatest grip, pinch and fingertip force above is a linear programme: the largest load the muscles, each between nothing and its strength, and the contacts, each pushing within its friction cone, can hold with every joint balanced. Until hand round H2v a small solver written for the tests found them, and hand round H2u caught it breaking a joint's balance by up to 0.04 N·m on some of the posture searches' programmes, and on others stopping at a balanced answer that was not the largest. The tests now use a tested solver ([microlp](https://crates.io/crates/microlp), a bounded dual simplex), and check each answer before using it: every joint balanced to a billionth of its largest moment, every force within its bounds, and the answer shown to be the largest by the solver's dual values, the bound on what any balanced set of forces could hold. A test whose programme fails a check stops; none has. Since hand round H2w the thumb's tests also say when a reading rests on a muscle stretched past the range its passive force was measured over, or on the thumb's base outside its measured range; such a reading cannot pass ([The thumb](thumb.md), "Readings beyond the measured ranges"). Over the hand tests' 21,297 answers the largest imbalance was 9 × 10⁻¹¹ N·m. What moved: no verdict; the cadaver pull above (0 → 10.3 kgf in the measured posture, 14.8 → 16.5 solved); with the wrist held by its muscles, the measured posture now has an answer at 45°, 179 N (it had none); and the muscles' share of some pinches, which the greatest load does not fix.

**The curl.** H1's hand holds an 8.5 kg weight through a curl by the grip law of [Holding a weight with the fingers](grasp.md). To hold H2's fingers on the handle at the start, the controller needs ten muscles at their full strength, among them the ring and little fingers' FDS slips, and still falls short at some joints (most at the middle finger's PIP, 0.23 N·m of 0.62, and the little finger's DIP). From hand round H2d to H2v the run stopped before its first step, and the reports read that as the muscles' shortfall. It was not (hand round H2w). The integrator works out how the state's rate changes by nudging each part of the state up by a ten-millionth; nudged, an activation held at 1 became 1.0000001, which the muscle model refuses. That part is now nudged down instead, from inside the range; the muscle model's check is unchanged. The run now starts and goes on: in its first 10 ms the elbow strays 0.003°, the weight does not slip (margin 1.65, 1 is slipping), and the fingers squeeze 159.5 N against the law's 159.6 N. But the fingers' fast motions need steps of about 18 µs, against about 240 µs for H1, and each step costs a Jacobian of the whole hand: the 1.5 s curl would take about 17 hours on this machine, so it has not been run to its end. Whether H2 holds the weight is not yet known.

## What this model leaves out

- **A sheet that changes with load.** The hood's shares are fixed. The design for its replacement is a network of strings that only pull, with nodes that slide, settled at least energy; it waits on the conflict between Lee's and Valero-Cuevas's measurements.
- **The slips' own operating lengths.** Since hand round H2r FDS's operating length comes from its one measurement in living people: optimal at maximal effort with the wrist and fingers straight ([Hauraix et al. 2018](../appendix/sources.md#hauraix2018), 11 men). The builder sets it in this hand, with every finger joint at zero, and FDP and FPL take the same rule by judgement. Each slip keeps its muscle's fibre length in the atlas posture, so the slips of one muscle sit 0.01 to 0.03 of their optimal length apart in that posture; none is set on its own. This hand also gives the default hand's lumped tendons the excursion of the PIP and DIP that one turn at the knuckles leaves out: FDS 5.1 mm and FDP 8.5 mm from the atlas posture to the measured grip ([Holding a weight with the fingers](grasp.md)).
- **How a slip's force is shared.** The slips of FDS and FDP take shares from a published model's cadaver table, not from a measurement of each slip in living hands. Those slips decide the palmar fingertip force and the curl's start.
- **The knuckle's ligaments.** The collateral ligaments that tighten as the knuckle bends are not built. Under a small sideways load the index's knuckle moves 18 to 40° before they take hold ([Dy et al. 2013](../appendix/sources.md#dy2013b)), and their stiffness beyond that is in a closed paper ([Werner et al. 2003, abstract](../appendix/sources.md#werner2003)).
- **The knuckle's leverage changing with angle.** At the MCP the moment arms are constant.
- **The other pulleys' ends.** At the PIP and DIP the points beside each pulley still lie a set distance from the joint and pass each other inside the joints' ranges. With no sideways offset between them the path stays continuous; placing them at the edges of the A2 and A4 pulleys would follow the same rule, and is not done.
- **The fourth and fifth metacarpals' motion.** The palm is rigid, so opponens digiti minimi, which moves the fifth metacarpal, is left out.
- **Friction in the sheet.** The tendons' friction in their sheaths is built for the main paths of the flexors, as an option; in a fist, shortening, it takes 15.6 % off FDP's pull at the DIP. The hood's bands and a lumbrical's carrier tendon are frictionless.
- **A living lumbrical.** Its net leverage at the knuckle is a model result, not checked.

## The hand's pulleys, ligaments and sheaths, as bodies to look at

The simulation holds the tendons with wraps and held points, and the finger joints with laws of resistance. The dissection view shows the parts themselves: 86 bodies laid on the atlas's bones and tendons from published attachments and sizes. They are **drawn, not simulated**, and carry no force.

- **28 pulleys**: A1 to A5 and C1 of each finger, and the thumb's four.
- **28 collateral ligaments**, on both sides of every joint of the digits, and **14 palmar plates** under them.
- **3 cords** that tie the four fingers' knuckles together across the palm (the deep transverse metacarpal ligament).
- **12 tendon sheaths**, one round the flexors of each digit, one round the finger flexors in the wrist and six over the back of it.
- **1 band** over the back of the wrist, the extensor retinaculum. The band on its front was already in the atlas.

**How a pulley is shaped.** Take a slice across the finger. There is a section of bone, and in front of it the section of the tendons in their sheath. Pull a string tight round both: it lies on the back of the bone, leaves it at the sides and passes over the tendons. The part that is off the bone is the pulley's section. Slices side by side, over the measured length, make the pulley. A sheath is the string round the tendons alone.

**How long, and where.** Three studies measured the lengths, in 48, 39 and 20 hands: [De las Heras et al. 2024](../appendix/sources.md#delasheras2024), [So et al. 2026](../appendix/sources.md#so2026pulley) and [Dinç et al. 2021](../appendix/sources.md#dinc2021). The drawn length is their mean, weighted by hands: for the index's A2, 16.4 mm out of 15.7, 15.5 and 19.8. A2 is then placed by its far edge ([Iruretagoiena et al. 2024](../appendix/sources.md#iruretagoiena2024a2us)), and A4 by its distance from there ([Altman et al. 2020](../appendix/sources.md#altman2020), abstract).

**What was kept back.** These readings were not used in the drawing, so they test it.

| Reading | Measured | Drawn: index, middle, ring, little |
| --- | --- | --- |
| A1 lies over the knuckle | yes ([Kamacı et al. 2026](../appendix/sources.md#kamaci2026)) | it spans it in every finger, from 2.6 to 5.4 mm before to 3.2 to 4.2 mm beyond |
| Middle joint to A4's near edge | 8.4, 10.4, 9.8, 6.5 mm ([Dinç et al. 2021](../appendix/sources.md#dinc2021)) | 7.5, 8.5, 7.6, 6.3 mm |
| A5's far edge lies before the end joint | yes ([Katzman et al. 1998](../appendix/sources.md#katzman1998)) | 0.5 mm beyond, 0.6 before, 1.6 before, 0.3 beyond |
| A5's width across the finger | 8.9 mm (the same) | 9.7, 10.1, 9.6, 9.1 mm |
| Width of the band over the wrist | 13.6 mm by MRI ([Massaki et al. 2013](../appendix/sources.md#massaki2013)), 20 to 30 by dissection ([Azad et al. 2022](../appendix/sources.md#azad2022), used) | 26 mm |

- **Pulleys differ between people.** Only A1, A2 and A4 were in every one of 192 fingers; A5 was in half and C2 in 14 %. C2 and C3 are therefore not drawn, and A3, A5 and C1 are.
- **The books disagree about the little finger.** Textbooks say its sheath usually runs on into the palm's. In 60 hands filled with dye it did in 19 ([Phillips et al. 1995](../appendix/sources.md#phillips1995), abstract). It is drawn ending.
- **The sheaths are drawn too thick**, 0.25 mm, so that they can be seen. How far they reach above the wrist's band was found in no study: 5 mm is a choice.

**When the wrist bends.** A sheath goes with the lines of its own tendons, and at 60° either way they stay in it.

Drawing the sheaths found a fault in the model. The thumb's long abductor and short extensor share the first tunnel, yet with the wrist bent the model led them up to 10 mm apart. The short extensor's line had been left where the atlas draws it, behind the axis the wrist bends about, and so it bent the wrist backwards with a lever of 8.2 mm. Measured, it bends the wrist forwards, with a lever of 4.0 mm ([Brand & Hollister](../appendix/sources.md#brand1993)'s value, read to about 1.5 mm from a figure in [Gonzalez et al. 1997](../appendix/sources.md#gonzalez1997); we have not read the book itself). The line is now held at the tip of the radius, 4.0 mm in front of the axis, and its lever is 3.7 mm. Two things that were not used to place it agree. Its lever for tilting the hand towards the thumb is 22.8 mm, against 24.0 measured, and both tendons now stay in the sheath, within 2.4 mm at every angle. The old lever had also hidden part of a weakness: without its help the model bends the wrist backwards with 0.41 of the torque five men gave ([where the model disagrees](../accuracy/disagreements.md)).

The drawing also showed a fault in the view itself. A muscle's line was rounded at corners by the thickness of the muscle's belly, all the way down its thin tendon, so that the tendons stood off the back of a wrist bent backwards and went into the bones of one bent forwards. Each place on a line is now rounded by its own thickness.

The ligaments between the bones of the wrist are drawn too: see [The wrist as two rows of bones](carpus.md#the-wrists-ligaments-as-bodies-to-look-at).

### The two flexors and the vincula

Each finger is bent by two long tendons. The **superficial flexor** ends on the middle bone, the **deep flexor** on the last one. The deep one starts out nearer the bone, so it has to get past the other. It goes *through* it. Over the first bone the superficial tendon splits in two; the slips go round the deep tendon to either side, meet again behind it, and end on the sides of the middle bone ([Gray 1918](../appendix/sources.md#gray1918), p. 448).

The atlas shows none of this. It keeps the superficial flexor as one cord in front of the deep one, and lays the deep one straight on the bone. Both are therefore laid anew from just before the knuckle.

**How they are laid.** The deep tendon is a string over the bones and joint plates. It is held down in two places, by the pulleys A2 and A4, and runs taut between them. The superficial one is then wrapped on the deep one: in front of it, round it, behind it.

| Part | Measured | Source |
| --- | --- | --- |
| The split, the crossing, the two ends | placed finger by finger along the tendon | [Dinç et al. 2021](../appendix/sources.md#dinc2021), 80 fingers |
| Breadth and thickness of the slips and of the deep tendon | the same table | the same |
| Both tendons together over A1 | 3.34 ± 0.29 mm thick | [Klauser et al. 2004](../appendix/sources.md#klauser2004), 40 middle fingers, abstract |
| Tendon to bone at A2 | 0.95 mm, 0.77 to 1.33 | [Iruretagoiena et al. 2023](../appendix/sources.md#iruretagoiena2023), five cadaver fingers |
| Plate under the middle joint | 2.48 ± 0.48 mm thick | [Lutter et al. 2023](../appendix/sources.md#lutter2023), 23 people |
| The deep tendon's end | begins 7.7 mm beyond A5 | [Katzman et al. 1998](../appendix/sources.md#katzman1998), 31 pulleys, abstract |

**What was kept back.** None of these was used to lay the tendons.

| Reading | Measured | Drawn: index, middle, ring, little |
| --- | --- | --- |
| Breadth of the crossing | 5.6, 6.4, 5.7, 4.7 mm ([Dinç et al. 2021](../appendix/sources.md#dinc2021)) | 5.9, 6.5, 5.3, 3.9 mm |
| The split, placed from A2 and again from A4 | the two should agree | 0.0, 2.0, 0.6 and 0.0 mm apart |
| Both tendons together under A2 | 3.4 ± 0.27 mm, middle finger ([Klauser et al. 2004](../appendix/sources.md#klauser2004)) | 3.2 mm |
| The deep tendon's lever at the middle joint | 10.7, 11.8, 9.5, 8.6 mm ([Franko et al. 2011](../appendix/sources.md#franko2011), six arms); 6.5 for the index ([An et al. 1983](../appendix/sources.md#an1983), as [Valero-Cuevas et al. 1998](../appendix/sources.md#valerocuevas1998) lists it) | 7.5, 8.0, 7.8, 6.7 mm |
| Tendon to bone at A2 | 0.49 to 1.51 mm, the five fingers' range | 1.5 to 1.8 mm |

The last two do not match cleanly. The tendon stands a little too far off the middle of the first bone, whose palm side is hollow lengthwise: the string spans the hollow. And its lever at the middle joint is 18 to 32 % shorter than Franko's, though for the index finger it is longer than An's. The two studies differ by more than the drawing differs from either, and we don't know why. The simulation takes its levers from Franko, not from this drawing.

**The vincula** are small bands that carry blood vessels from the bone to the tendons. If they tear, that stretch of tendon loses blood. Each finger is drawn with three:

- A **short one for each tendon**, near its end. The superficial flexor's was a cord in 95 of 160 fingers and a membrane in 65 ([Ichigaya et al. 2026](../appendix/sources.md#ichigaya2026)). The commoner shape for each finger is drawn: a membrane in the little finger, a cord in the others.
- A **long one**, from the crossing to the deep tendon. There are none to three for each tendon ([Shao et al. 1995](../appendix/sources.md#shao1995), 53 hands, abstract). One is drawn. The superficial tendon's own are left out, because no source we read says where they lie.

No study we read gives the size of a vinculum. Their breadths and thicknesses are choices, and the view's panel says so.

### The extensor hoods

The [extensor sheet](#the-idea-in-small-steps) described above is drawn too, on each of the four fingers: twelve bodies. The atlas has no hood. It draws the extensors on the fingers as round cords, up to 3 mm thick, which hang as far as 5 mm over the bone; and it ends them on the middle bone in three fingers of four. No tendon reaches the last bone there, though every finger has one.

**How they are laid.** At each place along the finger a string is pulled tight round its bones and joint ligaments. A place on the hood is given by how far along the finger it is and how far round that string. The atlas's cords are brought down onto it, thinned to the measured thickness and ended on the base of the middle bone: that is the central slip. The course of the rest is [Gray's](../appendix/sources.md#gray1918) (p. 452).

| Part | Measured | Source |
| --- | --- | --- |
| Tendon over the knuckle | 2.21 ± 0.54 mm thick | [Qian et al. 2014](../appendix/sources.md#qian2014), 19 hoods |
| Central band, central slip | 1.38 ± 0.29 and 1.20 ± 0.31 mm thick | the same |
| Sagittal and lateral bands, end tendon | 1.19 ± 0.33, 1.20 ± 0.39 and 1.07 ± 0.20 mm thick | the same |
| Lateral bands across the middle joint | 12.2 ± 1.6 mm between their outer margins | [Houston et al. 2021](../appendix/sources.md#houston2021), 13 fingers |
| Triangular ligament | begins 19.8 mm further on, 5.9 ± 1.4 mm broad | the same |
| End tendon | ends 1.4 mm short of the nail's matrix | [Schweitzer & Rayan 2004](../appendix/sources.md#schweitzer2004), 56 fingers, abstract |

The sagittal bands go round the metacarpal's head to the palmar plate ([Rayan et al. 1997](../appendix/sources.md#rayan1997), abstract), square to the tendon while the hand is straight ([Young & Rayan 2000](../appendix/sources.md#young2000), abstract).

**What is a choice.** No study read gives how far the sagittal bands reach along the finger, how broad one lateral band is, or how thick the triangular ligament is. They are drawn 12 mm long, 3 mm broad and 0.5 mm thick, and the view's panel says so. Houston's fingers were middle and ring fingers of people about 80 years old, and the paper does not give the two sexes apart; index and little are scaled from them by the breadth of the joint.

**What came of it.** The tendon on the first bone now stands at most 2.1 mm over it. The skin no longer has to pass over a hanging cord, and the little finger's girth at its middle joint came from 19 % over the measured one to 9 %, and has since come down further ([below](#the-skin-and-fat-of-the-fingers-as-layers-to-look-at)). That is a check: no girth was used to lay the hoods. The simulation does not read these bodies. Its hood is the set of strings with fixed shares described above.

### The retinacular ligaments

What keeps the lateral bands from sliding off the finger's back when the middle joint bends, or from riding up when it straightens? Two thin ligaments tie them to the front of the finger. Twelve bodies are drawn.

- The **oblique** one runs on each side from the first bone forward and up to the lateral band. It was there on both sides of all 48 fingers in one study ([Borgström et al. 2024](../appendix/sources.md#borgstrom2024), abstract), and began in the middle third of the bone in 73 %. It ends 4 to 6 mm beyond the joint's line ([El-Gammal et al. 1993](../appendix/sources.md#elgammal1993), 20 index fingers, abstract).
- The **transverse** one goes from one lateral band to the other round the palm side, in front of the A3 pulley. It is 4.5 mm broad in the index and middle finger, 3.75 in the ring finger and 2.5 in the little one ([Balakrishnan et al. 2019](../appendix/sources.md#balakrishnan2019), 100 fingers).

**What does the oblique one do?** It crosses two joints. With the middle joint straight it is taut and resists bending of the end joint: 25 % of that resistance is its share, and only 3 % once the middle joint is bent to a right angle ([Ueba et al. 2011](../appendix/sources.md#ueba2011), 40 fingers, abstract). Try it. Hold a finger's middle joint straight and push the tip down; then let the middle joint bend and push again.

**Where the studies disagree.** Balakrishnan's team saw the two oblique ligaments of a finger cross in front of the A3 pulley. No other study we read describes that, so it is not drawn. An older one gives them a length of about 15 mm (Shrewsbury and Johnson, quoted by [Adkinson et al. 2014](../appendix/sources.md#adkinson2014)); between the places the newer ones give, ours come out 22 to 27 mm long. No study measured how thick they are: 0.4 and 0.3 mm are choices.

**Not drawn:** the walls between the six tunnels under the wrist's band; the cords that tie the skin to the bones (Cleland's and Grayson's ligaments), for which we found no sizes.


## The joint cartilage of the hand, the wrist and the shoulder, as layers to look at

Cartilage is the smooth, slippery layer on the end of a bone where it meets another. The atlas has none in its joints. The elbow's is built and simulated ([Stage 4: the real elbow](../joints/real-elbow.md)); the dissection view also shows 45 layers elsewhere: 2 at the shoulder, 2 at the lower ends of the forearm's bones, 8 on the wrist's bones, 5 on the bases of the metacarpals and 28 in the knuckles and finger joints. They are **drawn, not simulated**, and press on nothing.

**Where a layer lies.** Stand on a bone's surface and look straight out. If the next bone's end is close by and faces you, that place has cartilage. When the joint moves, the next bone's end sweeps over more of the surface, so we turn it through the model's whole range and cover all it passes over. That is why a knuckle's cartilage reaches round to the palm and hardly to the back. In the shoulder, the head's cartilage ends at an angle read off the atlas's bone, and the socket's just inside its rim.

**How far "close by" is.** That one number sets the size of every layer of the wrist and hand, so we took it from measured sizes. Laser scans of five hands give the knuckles' cartilage ([Hollenbeck et al. 2026](../appendix/sources.md#hollenbeck2026)), and 117 joints of 30 hands the fingers' ([Faymonville et al. 2017](../appendix/sources.md#faymonville2017), abstract). Our first choice, 2.2 mm beyond the closest places, drew them 21 % too large on average. With 1.2 mm the average is right within 1 %.

| Reading | Measured | Drawn |
| --- | --- | --- |
| *Used, as one average* | | |
| Heads of the metacarpals, thumb to little finger | 274, 341, 380, 288, 238 mm² | 275, 353, 367, 295, 201 mm² |
| Middle joints of the fingers: head, base | 92.5, 52.4 mm² | 90, 65 mm² |
| End joints: head, base | 56.1, 30.9 mm² | 48, 35 mm² |
| *Not used* | | |
| Base of the thumb's metacarpal | 184 mm² in women, 239 in men ([Kovler et al. 2004](../appendix/sources.md#kovler2004), abstract) | 202 mm² |
| Share of the scaphoid that is covered | about 80 % ([Geissler et al. 2012](../appendix/sources.md#geissler2012), a review) | 75 % |
| The shoulder's socket, as a share of its head | 28 % ([Mansat & Bonnevialle 2013](../appendix/sources.md#mansat2013), a review) | 30 % |

**How thick.** Each layer has the thickness that was measured on that bone, where someone measured it.

| Where | Thickness | From |
| --- | --- | --- |
| Head of the humerus | 1.42 to 1.77 mm, thickest in the middle | 16 cut shoulders, women and men weighted alike ([Carlson et al. 2023](../appendix/sources.md#carlson2023)) |
| The shoulder's socket | 1.69 to 2.61 mm, thinnest in the middle | the same |
| Lower end of the radius | 0.64 to 0.75 mm | [Miyamura et al. 2020](../appendix/sources.md#miyamura2020), abstract |
| Scaphoid, lunate, triquetral, trapezoid | 0.66 to 0.86 mm | two women's wrists ([Moore et al. 2011](../appendix/sources.md#moore2011carpal)) |
| Hamate | 0.73 mm | [Podolsky et al. 2019](../appendix/sources.md#podolsky2019) |
| Trapezium and the thumb's metacarpal | 0.8 and 0.7 mm | [Koff et al. 2003](../appendix/sources.md#koff2003), abstract |
| Finger joints, both layers together | 0.7 to 1.5 mm | MRI of ten healthy people ([Waszczykowski et al. 2023](../appendix/sources.md#waszczykowski2023)) |

- **Living and cut shoulders differ.** By MRI, 38 living people of about 25 years had 1.2 to 1.5 mm in both the head and the socket ([Schleich et al. 2017](../appendix/sources.md#schleich2017)). The cut shoulders came from people of 61 to 95. We drew the cut ones because they were measured directly; the socket may therefore be too thick.
- **Some bones have no measurement that we found or could read:** the ulna's head, the pisiform, the capitate and the bases of the four fingers' metacarpals. Each was given the value of a neighbour, and says so when it is chosen in the view.
- **How a finger joint's cartilage is shared** between its two bones was measured only at the base of the middle phalanx, 0.40 mm. Elsewhere it is halved.

**The drawn bones stand too close.** Two layers need as much room as they are thick. In the atlas's finger joints the bones are typically 0.3 to 0.7 mm apart where 0.7 to 1.5 is needed, and the fifth metacarpal overlaps the hamate by up to 1.6 mm. A CT or a drawn atlas shows bone, and a layer that is not seen is easily left without its space. The layers therefore meet halfway, and the rest of each is set into the bone: 0.16 of 0.37 mm on average in the fingers, and 0.49 of 1.48 in the shoulder's socket. The bones were not moved to hide it (issue I66).

## The skin and fat of the fingers, as layers to look at

The model's tissue volume ends at the knuckles. For the dissection view the skin, the fat and the fascia are carried on to the finger tips. Like the layers above, they are a drawing: they carry no force.

**How thick is a finger?** Take a tape measure. In a survey of the US Army the index finger's middle joint measured 68.4 mm round and 23.0 mm across in the mean of 1,003 men, and 61.2 and 19.9 mm in 1,304 women ([Greiner 1991](../appendix/sources.md#greiner1991); the circumferences were computed from the breadths by a line fitted to a smaller group). A joint that wide and that far round, drawn as an ellipse, must be 20.5 mm deep. So two measured numbers give the third. The men's are used, because the atlas's bones are a man's.

**A shorter hand has shorter fingers, but hardly thinner ones.** The atlas's hand is about 183 mm long and the men's mean is 194. It would be easy to shrink everything by the same 6 %. The survey says otherwise: for each millimetre of hand, the index finger is 0.38 mm longer but its middle joint only 0.16 mm further round. Eleven millimetres of hand then take 4 mm off the finger's length and 1.8 mm, under 3 %, off its girth. The drawing uses those slopes, joint by joint.

**From the outside in.**

- The pulp under the last bone is 7.0 mm thick and 4.5 mm beyond its end, from X-rays of 19 healthy fingers ([Hoigné et al. 2014](../appendix/sources.md#hoigne2014), abstract).
- On the back, 2.9 mm of soft tissue lies over the bone, from ultrasound in ten people ([Pejović-Milić et al. 2002](../appendix/sources.md#pejovic2002), abstract). The abstract does not say which side was measured; that it was the back is an assumption.
- The skin is 1.06 mm thick on the index finger ([Smith et al. 2025](../appendix/sources.md#smith2025us), abstract). On the palm side its outer layer alone is 0.62 mm in men ([Jones et al. 2027](../appendix/sources.md#jones2027oct)). No study read measured the deeper layer there, so it is given the back's.
- A nerve of the finger lies 2.4 mm under the skin ([Anthony et al. 2019](../appendix/sources.md#anthony2019), 360 nerves, abstract). The nerves' courses are constructed, so this is kept as a least depth.
- The fascia is the outside of the tendons, their sheaths and the joints' ligaments. The palm's fascia runs into those sheaths ([Gray 1918](../appendix/sources.md#gray1918), p. 461).

**Check against measurement.** A tape round the finished drawing (26 December 2026), against the survey at this hand's length:

| Joint | Drawn (mm) | Measured (mm) | |
|---|---|---|---|
| Thumb | 70.2 | 70.4 | 0 % |
| Index, middle joint | 67.1 | 66.6 | +1 % |
| Index, end joint | 56.3 | 55.8 | +1 % |
| Middle finger, middle joint | 68.0 | 67.4 | +1 % |
| Middle finger, end joint | 56.3 | 56.1 | 0 % |
| Ring, middle joint | 65.1 | 62.9 | +3 % |
| Ring, end joint | 53.7 | 53.8 | 0 % |
| Little, middle joint | 60.1 | 56.5 | **+6.4 %** |
| Little, end joint | 49.7 | 49.2 | +1 % |

This is mostly a check that the drawing kept the sizes it was given, not an independent test. The little finger keeps them least well: since its retinacular ligaments were added it is over the 6 % the test allows, and the test is left failing (issue I75). On the palm side of its middle joint the A3 pulley alone already reaches the measured outline, so the skin has to go outside it. The atlas's little finger is not an average one, or our pulley stands too far out; which, we can't tell.

An earlier drawing had six of the nine joints 3 to 9 % too thick. Two faults in the view had caused most of that. The layers were averaged over 2 mm, which is more than a finger's skin is thick; they are now worked out in half-millimetre voxels and averaged over 1 mm. And a step that keeps the arm's skin off its moving muscles was pushing the fingers' skin out too.

### The nails

A nail is a thin plate, bent across like a roof tile. Three numbers fix the part that shows: its length, its breadth and the radius of its curve.

[Jung et al. 2015](../appendix/sources.md#jung2015nail) measured all three on every finger of 150 men and 150 women in Korea. The length runs along the back, from the fold of skin at the nail's root to the finger's tip. The breadth goes straight across between the two grooves. The radius was found by trying steel gauges against the nail.

| Nail | Length, men / women (mm) | Breadth | Radius | Thickness |
|---|---|---|---|---|
| Thumb | 14.7 / 14.6 | 15.2 / 13.2 | 11.4 / 9.6 | 0.48 |
| Index | 13.0 / 12.1 | 12.3 / 11.1 | 8.9 / 7.4 | 0.47 |
| Middle | 13.4 / 12.6 | 12.6 / 11.5 | 8.8 / 7.3 | 0.47 |
| Ring | 12.4 / 11.8 | 11.7 / 10.7 | 7.3 / 6.8 | 0.45 |
| Little | 10.5 / 9.8 | 9.8 / 8.8 | 5.8 / 5.2 | 0.42 |

The thicknesses are from ultrasound of 27 people ([Bellinato et al. 2023](../appendix/sources.md#bellinato2023)). The men's sizes are drawn, as for the rest of the fingers. They are not scaled: the atlas's hand is about 183 mm long and these men's were 187, and in any case a nail hardly goes with the hand's length (r between 0.05 and 0.28).

**How deep is the curve?** A nail of breadth \\(w\\) and radius \\(r\\) falls from its middle to its edges by \\(r - \sqrt{r^2 - w^2/4}\\). For the index finger that is \\(8.9 - \sqrt{79.2 - 37.8} = 2.5\\) mm. The finger's own back falls less over the same breadth, so the nail's edges sink into the skin beside it. Those are the grooves.

**Do other studies agree?** Partly.

- **Size.** The nails of 18 Japanese men of 21 were 1.0 mm shorter and 1.6 mm narrower at the thumb, and 0.7 and 1.7 mm at the index finger, by the same method ([Shirato et al. 2017](../appendix/sources.md#shirato2017nail)). In 320 Chinese students the index finger's nail was 12.1 by 10.0 mm ([Li et al. 2025](../appendix/sources.md#li2025hand)). The drawn nails are therefore at the broad end. Both groups were young; Jung's men were 45 on average.
- **Curve.** An English study found the same order, with the thumb flattest and the little finger most curved ([Murdan 2011](../appendix/sources.md#murdan2011), abstract). Jung reports that the English radii are all larger.
- **Thickness.** 0.40 to 0.48 mm in 34 people ([Wollina et al. 2001](../appendix/sources.md#wollina2001), abstract), but only 0.3 mm in 210 ([Shu et al. 2026](../appendix/sources.md#shu2026nail)).

**What lies under it.** Only the nail's bed, 0.9 to 1.4 mm of tissue between nail and bone ([Shu et al. 2026](../appendix/sources.md#shu2026nail)). There is no fat, so half of the bed is drawn as skin and half as the layer under it. No nail is drawn nearer the bone than that. All five come out 1.0 to 1.5 mm farther off, because the finger's back, which was measured separately, lies higher.

**What is judged.** The nails are straight lengthwise, for we found no measurement of that curve. They are cut level with the finger's tip. The root under the fold is not drawn, because we found no length for it. The skin's surface is averaged over 1 mm, which rounds the tip off, so each nail's free edge stands 1.5 to 1.8 mm clear of the skin.

**What is not there.** The cords that tie a finger's skin to its bones are not drawn either, and the creases are not modelled.

## Summary

- Each finger has three joints, the MCP, PIP and DIP. Their centres come from three living hands' CT, and their ranges are the means of 390 hands.
- The flexor tendons wrap held pulleys at every joint, with leverage that follows cadaver curves of the joint angle at the PIP and DIP. Past the knuckle they are held to the A2 pulley's measured far edge, and every path in the hand is continuous over every joint it crosses. In a fingertip press each tendon's tension is set by the joint it alone controls, and the model matches living FDP and FDS tensions.
- FDS and FDP take their measured shares of the forearm's muscle volume. The first dorsal interosseous is sized from living hands, 2.36 cm²; the other small muscles are scaled by its ratio of 1.57, which lies inside the spread of living to cadaver ratios of other muscles.
- The extensor sheet shares each input in fixed proportions. Measurements show the sharing changes with load, and two measurements of it conflict. It is the likeliest common cause of the fingertip's weak medial and dorsal forces.
- Posed on a measured grip and pressing in measured finger shares, the staged hand grips 337 N against 402 N measured (344 N before hand round H2r), and spreads the index as people do with the hand held. On a dynamometer's two bars it grips 299 N, with friction giving a fifth of it; phalanx by phalanx its loads disagree with a pressure mat's, and with the wrist bent it loses too little. With its fingers closing on the handle under load (an option) it loses more, as much as measured with the wrist held by its muscles, but its strength then leans on friction and its posture strays from the measured one, so the measured posture stays. It fails the fingertip test in three directions and cannot start a curl, so H1 stays the default.

**Next:** [The thumb](thumb.md) adds the thumb's saddle joint and its muscles, and shows why the staged hand cannot yet pinch.
