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
| Greatest grip, wrist at its best | 402.1 (SD 131.4) N | 344 N | passes |
| Each finger pressing its measured share when holding a weight | 26.3 / 36.8 / 23.8 / 13.1 % | the same, to 0.5 points | passes |
| An 8.5 kg curl held by the fingers | H1 runs it | cannot start | **fails** |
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

**The grip** (T-G1). Men squeezed a grip dynamometer with 402.1 N on average (SD 131.4 N; O'Driscoll et al. 1992, as quoted by [McFarland et al. 2023](../appendix/sources.md#mcfarland2023)). H2's fingers, posed on the measured grip and pushing within their friction cones, squeeze 344 N at their best, with the wrist bent back 80°: 0.44 standard deviations below. With the wrist straight they squeeze 301 N, and with it bent 40° towards the palm 265 N, 23 % weaker; about 27 % is measured. When the measured posture was first used, the same posture held 325 N with friction at the contacts and 194 N with contacts that could push only straight into the handle: friction at each phalanx is what lets the long flexors' pull reach the handle.

**How the fingers share the greatest grip.** At its greatest grip the model's fingers push 27, 44, 24 and 5 % of the total, from index to little finger. The middle finger takes more than measured and the little finger less. This is reported, not tested, because Kong's study gives no standard deviations of the shares. The model's last phalanges also carry less than measured: a third of the fingers' force when holding a weight, where Kong's fingertip pads carry about 55 %.

**The curl.** H1's hand holds an 8.5 kg weight through a curl by the grip law of [Holding a weight with the fingers](grasp.md). H2's cannot start it. To hold the fingers on the handle at the start, the controller needs nine muscles at their full strength, among them the ring and little fingers' FDS slips, and the run stops before its first step. The largest shortfalls are at the little finger's DIP and the middle finger's PIP. The integration is not forced past it: a start the muscles cannot hold is a result.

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

## Summary

- Each finger has three joints, the MCP, PIP and DIP. Their centres come from three living hands' CT, and their ranges are the means of 390 hands.
- The flexor tendons wrap held pulleys at every joint, with leverage that follows cadaver curves of the joint angle at the PIP and DIP. Past the knuckle they are held to the A2 pulley's measured far edge, and every path in the hand is continuous over every joint it crosses. In a fingertip press each tendon's tension is set by the joint it alone controls, and the model matches living FDP and FDS tensions.
- FDS and FDP take their measured shares of the forearm's muscle volume. The first dorsal interosseous is sized from living hands, 2.36 cm²; the other small muscles are scaled by its ratio of 1.57, which lies inside the spread of living to cadaver ratios of other muscles.
- The extensor sheet shares each input in fixed proportions. Measurements show the sharing changes with load, and two measurements of it conflict. It is the likeliest common cause of the fingertip's weak medial and dorsal forces.
- Posed on a measured grip and pressing in measured finger shares, the staged hand grips 344 N against 402 N measured, and spreads the index as people do with the hand held. It fails the fingertip test in three directions and cannot start a curl, so H1 stays the default.

**Next:** [The thumb](thumb.md) adds the thumb's saddle joint and its muscles, and shows why the staged hand cannot yet pinch.
