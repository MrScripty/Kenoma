# Arm model build report

Written by `cargo run -p arm_builder`. Do not edit.

## Skeleton

- Centre of the ulnar head: mean of 36 surface points 5–15 mm short of the styloid tip.
- Knuckle: mean of 82 surface points within 8 mm of the far end of the third metacarpal.
- Wrist centre: mean of 78 surface points in the proximal third of the capitate.
- Reference pose, elbow_flexion: 11.90°
- Reference pose, forearm_pronation: -77.39°
- Reference pose, shoulder_abduction: 10.99°
- Reference pose, shoulder_flexion: -1.31°
- Reference pose, shoulder_rotation: -7.60°
- Reference pose, wrist_deviation: 1.92°
- Reference pose, wrist_flexion: 0.22°
- Segment lengths: shoulder–elbow 274.8 mm, elbow–wrist 252.6 mm, wrist–knuckle 78.0 mm.
- Segment masses: upper arm 1.761 kg, forearm 1.053 kg (ulna 0.869, radius 0.184), hand 0.397 kg.
- Angle between the elbow axis and the humerus long axis: 89.1°; between the elbow axis and the forearm axis: 79.2°.
- Joint centres: shoulder (75.5, 1314.7, 164.4) mm, elbow (69.3, 1045.0, 216.8) mm, wrist (120.4, 800.7, 255.7) mm; knuckle (136.1, 725.0, 265.1) mm.
- Elbow axis (-0.1276, 0.2069, 0.9700); forearm axis (-0.2029, 0.9783, -0.0417) from the head of the ulna (115.9, 814.7, 239.7) mm to the head of the radius (71.3, 1029.4, 230.6) mm.
- Wrist flexion axis (0.1089, 0.1449, 0.9834), deviation axis (0.9733, 0.1858, -0.1351).
- Subject: stature 1.72 m, body mass 65 kg (source `nict-voxel-models`).
- Forearm mass: Chosen. The source gives the forearm as one segment; its mass is split between the part that turns in pronation (carried by the radius) and the rest (carried by the ulna) in the ratio of the radius and ulna masses in the model of Saul et al. 2015, 0.2336 to 1.1053 kg (registry id saul2015).
- Grip: Chosen. The centre of a held object is taken midway between the wrist centre and the knuckle of the middle finger, 30 mm in front of the palm.
- Range of forearm_pronation: Zero is the thumb-up position; supination is negative.
- Range of shoulder_abduction: The lower limit, the arm at the side, is chosen.
- Range of shoulder_flexion: Flexion from the CDC study (114 men aged 20 to 44); extension from Moromizato et al. 2016 (42 men, registry id moromizato2016).
- Range of shoulder_rotation: Internal rotation is positive.
- Range of wrist_deviation: Ulnar deviation is positive. Active range of 120 Korean adults; only the abstract of the source was read.
- Range of wrist_flexion: Extension is negative.

## Muscles

- Level `flexor_retinaculum`: 7.9 mm beyond the wrist centre along the limb.
- Level `knuckle`: 78.0 mm beyond the wrist centre along the limb.
- Level `pronator_quadratus`: -74.7 mm beyond the wrist centre along the limb.
- Level `ulnar_head`: -16.9 mm beyond the wrist centre along the limb.
- **biceps_long** — origin: 1.2 cm² of surface on the scapula; insertion: 1.4 cm² of surface on the radius (far end of the contact area); shaft of the radius under the insertion: the bone's surface is 7.8 mm from its middle on average, the attachment area 8.2 mm, its centre 8.1 mm; the attachment is put 0.1 mm out and the cylinder has radius 8.0 mm; elbow wrapping radius 15.5 mm (a negative turn of 159° in the atlas pose and 26° to 172° over the range of elbow flexion, counted from -81°); winds round the shaft, radius 8.0 mm (a positive turn of -19° in the atlas pose and -27° to 139° over the range of forearm rotation, counted from -124°); path 340.2 mm in the atlas pose (centreline 428.0 mm); tendon slack length 207.2 mm.
- **biceps_short** — origin: 0.5 cm² of surface on the scapula; elbow wrapping radius 15.5 mm (a negative turn of 153° in the atlas pose and 20° to 166° over the range of elbow flexion, counted from -87°); winds round the shaft, radius 8.0 mm (a positive turn of -8° in the atlas pose and -16° to 149° over the range of forearm rotation, counted from -113°); path 334.8 mm in the atlas pose (centreline 361.3 mm); tendon slack length 183.5 mm.
- **brachialis** — origin: 63.9 cm² of surface on the humerus; insertion: 6.7 cm² of surface on the ulna (whole contact area); elbow wrapping radius 11.5 mm (a negative turn of 169° in the atlas pose and 37° to 182° over the range of elbow flexion, counted from -71°); path 122.3 mm in the atlas pose (centreline 221.5 mm); tendon slack length 26.3 mm.
- **brachioradialis** — origin: 6.1 cm² of surface on the humerus; insertion: 1.8 cm² of surface on the radius (far end of the contact area); elbow wrapping radius 13.2 mm (a negative turn of 172° in the atlas pose and 40° to 185° over the range of elbow flexion, counted from -68°); path 295.1 mm in the atlas pose (centreline 348.2 mm); tendon slack length 54.7 mm.
- **pronator_teres** — origin: 5.0 cm² of surface on the humerus; insertion: 1.0 cm² of surface on the radius (far end of the contact area); shaft of the radius under the insertion: the bone's surface is 6.2 mm from its middle on average, the attachment area 7.9 mm, its centre 7.8 mm; the attachment is put 0.1 mm out and the cylinder has radius 7.7 mm; elbow wrapping radius 10.5 mm (a negative turn of 140° in the atlas pose and 7° to 153° over the range of elbow flexion, counted from -100°); winds round the shaft, radius 7.7 mm (a negative turn of 170° in the atlas pose and 36° to 176° over the range of forearm rotation, counted from -74°); path 139.1 mm in the atlas pose (centreline 161.2 mm); tendon slack length 78.8 mm.
- **pronator_teres_ulnar** — origin: 0.8 cm² of surface on the ulna; insertion: 1.5 cm² of surface on the radius (far end of the contact area); shaft of the radius under the insertion: the bone's surface is 6.3 mm from its middle on average, the attachment area 8.3 mm, its centre 8.0 mm; the attachment is put 0.2 mm out and the cylinder has radius 8.1 mm; winds round the shaft, radius 8.1 mm (a negative turn of 164° in the atlas pose and 47° to 169° over the range of forearm rotation, counted from -72°); path 98.0 mm in the atlas pose (centreline 101.1 mm); tendon slack length 47.2 mm.
- **pronator_quadratus** — origin: 6.7 cm² of surface on the ulna; insertion: 12.2 cm² of surface on the radius (whole contact area); shaft of the ulna under the origin: the bone's surface is 5.3 mm from its middle on average, the attachment area 6.2 mm, its centre 5.5 mm; the attachment is put 0.7 mm out and the cylinder has radius 6.1 mm; winds round the shaft, radius 6.1 mm (a negative turn of 80° in the atlas pose and -52° to 85° over the range of forearm rotation, counted from -163°); path too short for its fibres at mid-range: tendon set to 1 mm, fibres at 0.85 of optimal length there; path 29.7 mm in the atlas pose (centreline 61.7 mm); tendon slack length 1.0 mm.
- **supinator** — origin: 5.7 cm² of surface on the ulna; insertion: 25.4 cm² of surface on the radius (whole contact area); shaft of the radius under the insertion: the bone's surface is 7.4 mm from its middle on average, the attachment area 9.7 mm, its centre 6.3 mm; the attachment is put 3.4 mm out and the cylinder has radius 9.5 mm; winds round the shaft, radius 9.5 mm (a positive turn of 89° in the atlas pose and 83° to 210° over the range of forearm rotation, counted from -34°); path too short for its fibres at mid-range: tendon set to 1 mm, fibres at 0.92 of optimal length there; path 24.2 mm in the atlas pose (centreline 77.8 mm); tendon slack length 1.0 mm.
- **anconeus** — origin: 1.1 cm² of surface on the humerus; insertion: 10.3 cm² of surface on the ulna (whole contact area); elbow wrapping radius 10.8 mm (a positive turn of 97° in the atlas pose and 84° to 230° over the range of elbow flexion, counted from -23°); path 57.6 mm in the atlas pose (centreline 59.4 mm); tendon slack length 30.5 mm.
- **extensor_carpi_radialis_longus** — origin: 4.6 cm² of surface on the humerus; insertion: 0.7 cm² of surface on the second_metacarpal (far end of the contact area); held on the radius at the level `ulnar_head` (second compartment under the extensor retinaculum); elbow wrapping radius 4.9 mm (a negative turn of 189° in the atlas pose and 56° to 201° over the range of elbow flexion, counted from -51°); wrist wrapping radius 9.8 mm on the back of the flexion axis (a positive turn of 128° in the atlas pose and 39° to 219° over the range of wrist flexion and deviation, counted from -51°); path 307.0 mm in the atlas pose (centreline 331.5 mm); tendon slack length 215.5 mm.
- **extensor_carpi_radialis_brevis** — origin: 3.0 cm² of surface on the humerus; insertion: 0.9 cm² of surface on the third_metacarpal (far end of the contact area); held on the radius at the level `ulnar_head` (second compartment under the extensor retinaculum); wrist wrapping radius 10.6 mm on the back of the flexion axis (a positive turn of 115° in the atlas pose and 32° to 203° over the range of wrist flexion and deviation, counted from -62°); path 293.2 mm in the atlas pose (centreline 308.7 mm); tendon slack length 230.3 mm.
- **extensor_carpi_ulnaris** — origin: 1.5 cm² of surface on the humerus; insertion: 1.9 cm² of surface on the fifth_metacarpal (far end of the contact area); held on the ulna at the level `ulnar_head` (sixth compartment, a sheath fixed to the head of the ulna); wrist wrapping radius 14.2 mm on the ulnar side of the deviation axis (a negative turn of 79° in the atlas pose and 31° to 113° over the range of wrist flexion, wrist deviation and forearm rotation, counted from -108°); path 285.0 mm in the atlas pose (centreline 293.6 mm); tendon slack length 223.3 mm.
- **extensor_carpi_ulnaris_ulnar** — origin: 15.7 cm² of surface on the ulna; insertion: 0.7 cm² of surface on the fifth_metacarpal (far end of the contact area); held on the ulna at the level `ulnar_head` (sixth compartment, a sheath fixed to the head of the ulna); wrist wrapping radius 15.5 mm on the ulnar side of the deviation axis (a negative turn of 76° in the atlas pose and 34° to 108° over the range of wrist flexion, wrist deviation and forearm rotation, counted from -109°); path 119.2 mm in the atlas pose (centreline 187.1 mm); tendon slack length 56.6 mm.
- **flexor_carpi_radialis** — origin: 1.1 cm² of surface on the humerus; insertion: 0.9 cm² of surface on the second_metacarpal (far end of the contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it); wrist wrapping radius 13.1 mm on the front of the flexion axis (a negative turn of 149° in the atlas pose and 57° to 230° over the range of wrist flexion and deviation, counted from -36°); path 287.1 mm in the atlas pose (centreline 298.3 mm); tendon slack length 211.0 mm.
- **flexor_carpi_ulnaris** — origin: 2.1 cm² of surface on the humerus; insertion: 2.4 cm² of surface on the pisiform (whole contact area); held on the ulna at the level `pronator_quadratus` (bound to the ulna by its ulnar head above the pronator quadratus; free below it); wrist wrapping radius 13.9 mm on the front of the flexion axis (a negative turn of 100° in the atlas pose and -31° to 203° over the range of wrist flexion, wrist deviation and forearm rotation, counted from -94°); path 261.5 mm in the atlas pose (centreline 268.5 mm); tendon slack length 216.1 mm.
- **flexor_carpi_ulnaris_ulnar** — origin: 24.5 cm² of surface on the ulna; held where `flexor_carpi_ulnaris` is held; wrist wrapping radius 12.5 mm on the front of the flexion axis (a negative turn of 100° in the atlas pose and -31° to 203° over the range of wrist flexion, wrist deviation and forearm rotation, counted from -94°); path 186.4 mm in the atlas pose (centreline 279.0 mm); tendon slack length 142.4 mm.
- **palmaris_longus** — origin: 0.9 cm² of surface on the humerus; insertion: 4.1 cm² of surface on the flexor_retinaculum (whole contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it); wrist wrapping radius 17.5 mm on the front of the flexion axis (a negative turn of 105° in the atlas pose and 15° to 185° over the range of wrist flexion and deviation, counted from -80°); path 274.0 mm in the atlas pose (centreline 277.8 mm); tendon slack length 202.0 mm.
- **flexor_digitorum_superficialis** — origin: 3.5 cm² of surface on the humerus; insertion: 2.6 cm² of surface on the middle_phalanges (far end of the contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it); held on the flexor_retinaculum at the level `flexor_retinaculum` (in the carpal tunnel); wrist wrapping radius 12.7 mm on the front of the flexion axis (a negative turn of 114° in the atlas pose and 19° to 195° over the range of wrist flexion and deviation, counted from -73°); path 383.0 mm in the atlas pose (centreline 405.3 mm); tendon slack length 309.0 mm.
- **flexor_digitorum_superficialis_radial** — origin: 8.6 cm² of surface on the radius; held where `flexor_digitorum_superficialis` is held; wrist wrapping radius 12.8 mm on the front of the flexion axis (a negative turn of 114° in the atlas pose and 19° to 195° over the range of wrist flexion and deviation, counted from -73°); path 300.1 mm in the atlas pose (centreline 329.3 mm); tendon slack length 229.2 mm.
- **flexor_digitorum_profundus** — origin: 27.6 cm² of surface on the ulna; insertion: 1.4 cm² of surface on the distal_phalanges (far end of the contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it; the carpal tunnel it runs on to turns with the radius); held on the flexor_retinaculum at the level `flexor_retinaculum` (in the carpal tunnel); wrist wrapping radius 9.1 mm on the front of the flexion axis (a negative turn of 129° in the atlas pose and 32° to 211° over the range of wrist flexion and deviation, counted from -59°); path 292.0 mm in the atlas pose (centreline 391.8 mm); tendon slack length 216.7 mm.
- **flexor_pollicis_longus** — origin: 22.4 cm² of surface on the radius; insertion: 1.1 cm² of surface on the thumb_distal_phalanx (far end of the contact area); held on the radius at the level `pronator_quadratus` (bound among the flexor bellies above the pronator quadratus; free below it); held on the flexor_retinaculum at the level `flexor_retinaculum` (in the carpal tunnel); wrist wrapping radius 8.3 mm on the front of the flexion axis (a negative turn of 135° in the atlas pose and 28° to 226° over the range of wrist flexion and deviation, counted from -53°); path 194.6 mm in the atlas pose (centreline 258.8 mm); tendon slack length 142.8 mm.
- **extensor_digitorum** — origin: 1.1 cm² of surface on the humerus; insertion: 2.6 cm² of surface on the middle_phalanges (far end of the contact area); held on the radius at the level `ulnar_head` (fourth compartment under the extensor retinaculum); held on the third_metacarpal at the level `knuckle` (the hoods of the knuckles); wrist wrapping radius 12.1 mm on the back of the flexion axis (a positive turn of 138° in the atlas pose and 59° to 225° over the range of wrist flexion and deviation, counted from -38°); path 394.2 mm in the atlas pose (centreline 413.6 mm); tendon slack length 326.6 mm.
- **extensor_digiti_minimi** — origin: 0.7 cm² of surface on the humerus; insertion: 0.8 cm² of surface on the little_proximal_phalanx (far end of the contact area); held on the radius at the level `ulnar_head` (fifth compartment under the extensor retinaculum); wrist wrapping radius 8.2 mm on the back of the flexion axis (a positive turn of 155° in the atlas pose and 75° to 245° over the range of wrist flexion and deviation, counted from -20°); path 332.3 mm in the atlas pose (centreline 336.7 mm); tendon slack length 269.7 mm.
- **extensor_indicis** — origin: 5.6 cm² of surface on the ulna; insertion: 0.5 cm² of surface on the distal_phalanges (far end of the contact area); held on the radius at the level `ulnar_head` (fourth compartment under the extensor retinaculum); held on the third_metacarpal at the level `knuckle` (the hood of the knuckle); wrist wrapping radius 11.9 mm on the back of the flexion axis (a positive turn of 142° in the atlas pose and 62° to 229° over the range of wrist flexion and deviation, counted from -34°); path 205.9 mm in the atlas pose (centreline 227.2 mm); tendon slack length 149.3 mm.
- **extensor_pollicis_longus** — origin: 10.6 cm² of surface on the ulna; insertion: 0.9 cm² of surface on the thumb_distal_phalanx (far end of the contact area); held on the radius at the level `ulnar_head` (third compartment under the extensor retinaculum, beside the tubercle of the radius); wrist wrapping radius 10.6 mm on the back of the flexion axis (a positive turn of 150° in the atlas pose and 69° to 243° over the range of wrist flexion and deviation, counted from -24°); path 200.8 mm in the atlas pose (centreline 241.1 mm); tendon slack length 150.9 mm.
- **extensor_pollicis_brevis** — origin: 6.0 cm² of surface on the radius; insertion: 0.6 cm² of surface on the thumb_proximal_phalanx (far end of the contact area); held on the radius at the level `ulnar_head` (first compartment under the extensor retinaculum, on the styloid process of the radius); wrist wrapping radius 22.6 mm on the radial side of the deviation axis (a positive turn of 89° in the atlas pose and 30° to 116° over the range of wrist flexion and deviation, counted from -107°); path 119.8 mm in the atlas pose (centreline 152.3 mm); tendon slack length 52.1 mm.
- **abductor_pollicis_longus** — origin: 15.9 cm² of surface on the radius; insertion: 0.8 cm² of surface on the first_metacarpal (far end of the contact area); held on the radius at the level `ulnar_head` (first compartment under the extensor retinaculum, on the styloid process of the radius); wrist wrapping radius 20.6 mm on the radial side of the deviation axis (a positive turn of 63° in the atlas pose and 36° to 89° over the range of wrist flexion and deviation, counted from -117°); path 116.0 mm in the atlas pose (centreline 186.4 mm); tendon slack length 50.0 mm.
- **triceps_long** — origin: 5.6 cm² of surface on the scapula; insertion: 4.8 cm² of surface on the ulna (whole contact area); elbow wrapping radius 21.8 mm (a positive turn of 90° in the atlas pose and 77° to 223° over the range of elbow flexion, counted from -30°); path 255.2 mm in the atlas pose (centreline 305.1 mm); tendon slack length 154.0 mm.
- **triceps_lateral** — origin: 33.2 cm² of surface on the humerus; insertion: 2.3 cm² of surface on the ulna (whole contact area); elbow wrapping radius 21.3 mm (a positive turn of 95° in the atlas pose and 82° to 227° over the range of elbow flexion, counted from -25°); path 162.2 mm in the atlas pose (centreline 275.8 mm); tendon slack length 77.9 mm.
- **triceps_medial** — origin: 58.0 cm² of surface on the humerus; insertion: 8.2 cm² of surface on the ulna (whole contact area); elbow wrapping radius 18.1 mm (a positive turn of 92° in the atlas pose and 79° to 225° over the range of elbow flexion, counted from -28°); path 88.0 mm in the atlas pose (centreline 274.4 mm); tendon slack length 3.8 mm.

## How the model compares with measurements

Written in the specification; each statement is held by a test in `crates/biomech_arm/tests`.

- Strength. Peak forces come from the volumes of the atlas subject's own muscles (see Muscle strength), so the model is as strong as a man of 1.72 m and 65 kg with these muscles. To compare it with strength measured in other people it is first scaled in proportion to their stature and body mass (lengths with stature, peak forces with body mass over stature, so that joint torque scales with body mass).
- Elbow strength (`atlas_arm.rs`). Scaled to the 30 men of Frey-Law et al. 2012 (1.801 m, 81.5 kg; registry id freylaw2012), the model holds 29.9, 48.5, 64.1, 57.7 and 44.8 N·m in flexion at 15, 40, 65, 90 and 110 degrees, against 56.4 (SD 13.5), 62.9 (14.8), 63.0 (12.9), 60.3 (12.6) and 56.4 (14.0) measured; and 34.1, 32.6, 32.6, 34.9 and 35.9 N·m in extension, against 40.2 (11.3), 50.5 (14.7), 52.8 (13.6), 50.7 (11.6) and 45.4 (10.8). Every point is within two standard deviations; the furthest, flexion at 15 degrees, is 1.96 below. Scaled to each of the five men of Holzbaur et al. 2007 (registry id holzbaur2007mom) in turn, it holds on average 0.80 of his elbow flexion moment (0.69 to 0.95) and 0.57 of his extension moment (0.44 to 0.74): the atlas triceps is small for extension as strong as theirs.
- Wrist strength (`atlas_forearm.rs`). Unscaled, against ten men of unrecorded size (Delp et al. 1996; registry id delp1996): extension 8.2 N·m at its greatest against 7.1 (SD 2.1) measured; radial deviation 8.7 against 11.0 (2.0); ulnar deviation 14.6 against 9.5 (2.2), above the strongest man measured, three quarters of it from flexor carpi ulnaris; flexion 13.0 N·m at 40 degrees of flexion, where the measured moment peaked at 12.2 (3.7), but rising to 19.4 N·m at full extension, where the measured moment fell. The model's flexors are near optimal length with the wrist straight and their leverage hardly changes with wrist angle, so they are strongest where they are longest; the passive flexion moment at full extension is 1.4 N·m against 1.2 measured. Scaled to each of the five men of Holzbaur et al. 2007, the model holds on average 0.88 of his wrist flexion moment and 0.57 of his wrist extension moment.
- Wrist moment arms (`atlas_forearm.rs`). Of the twelve measured in ten wrists by Garland et al. 2018 (six tendons, about flexion and about deviation; registry id garland2018), ten are within two standard deviations in the model. The two that are not are flexion moment arms of tendons that lie beside the wrist: extensor carpi ulnaris (model 2.7 mm flexing, measured 4.0 mm (SD 0.9) extending), whose tendon the model holds on the head of the ulna as its sheath does, so that it lies behind the flexion axis in supination, where the atlas draws it, and in front of it in neutral rotation, where it was measured; and abductor pollicis longus (model 2.5 mm extending, measured 6.8 mm (1.9) flexing), whose tendon the atlas draws 3 mm behind the flexion axis. Extensor pollicis brevis, in the same compartment, likewise extends in the model (7 mm) where a published figure shows it flexing (4 mm).
- The wrist's surfaces. Each tendon turns round one cylinder at the wrist: about the flexion axis, on the side (front or back) on which the atlas draws the tendon, or, for the four tendons beside the wrist, about the deviation axis. A tendon therefore cannot cross the axis its cylinder lies on, but nothing stops it crossing the other. The flexion moment arms of extensor carpi ulnaris, extensor pollicis brevis and abductor pollicis longus change sign within the wrist's range of flexion for that reason; no muscle's deviation moment arm changes sign within the range of deviation except those under 6 mm.
- Forearm rotation (`atlas_forearm.rs`). The moment arms of biceps, pronator teres, pronator quadratus, supinator and brachioradialis are within 3 mm of the range of three measured arms at three forearm positions (Ettema et al. 1998; registry id ettema1998), and the biceps' largest supination moment arm, 11.1 mm with the elbow flexed 85 degrees, is beside the 11.3 and 13.6 mm measured by Murray et al. 1995 (registry id murray1995). Flexor carpi radialis is the exception: it pronates with 0.1 mm in neutral rotation where 5.1 to 6.6 mm was measured, because its path runs straight from the medial epicondyle to the middle of the forearm, close to the forearm's axis.
- Fibre lengths (`atlas_forearm.rs`). On a grid over the full ranges of the joints each muscle crosses, with the tendon at slack length, every forearm, wrist and hand muscle's fibres stay between 0.4 and 1.7 of optimal length except four that shorten further with the elbow fully flexed: extensor carpi radialis longus (to 0.20) and brevis (0.27) with the wrist fully extended and turned towards the thumb, flexor carpi radialis (0.34) and palmaris longus (0.34) with the wrist fully flexed. The long radial extensor's elbow moment arm, which agrees with those measured, takes three quarters of its optimal fibre length over the elbow's range by itself. With the elbow at a right angle all four stay in range.
- Anconeus (`atlas_forearm.rs`). With its fibres at the length measured in living men at 90 degrees of elbow flexion (44 mm; Stevens et al. 2014, registry id stevens2014), the model's fascicles are within one standard deviation of those measured from 45 to 135 degrees. At full extension they are 26 mm where 38 mm (SD 7) was measured in the relaxed muscle: the atlas puts the origin 19 mm behind the elbow's axis, which gives the muscle up to 17 mm of leverage near extension.
- Until the shoulder muscles are built, the two heads of biceps and the long head of triceps run straight from the shoulder blade to the elbow. In poses with the shoulder raised their paths pass up to 19 mm inside the humerus and their fibre lengths are not meaningful (see the tables below).

## Muscle strength

Peak force is the specific tension, 50.8 N/cm² (source `saul2015`), times the muscle's cross-section: the volume enclosed by its atlas surface divided by its optimal fibre length. The source fitted one specific tension, 50.8 N/cm², for all 50 muscle-tendon units of its model to muscle volumes measured in living young men, with cross-section defined as volume over optimal fibre length. The atlas surface of a muscle includes whatever tendon the atlas draws as part of it, so the volume of a muscle with a long tendon, and with it its force, is somewhat too large.

| muscle | atlas surface | volume (cm³) | optimal fibre length (cm) | cross-section (cm²) | peak force (N) |
|---|---|---|---|---|---|
| biceps_long | FJ1478 | 95.5 | 11.6 | 8.23 | 418.0 |
| biceps_short | FJ1512 | 74.0 | 13.2 | 5.61 | 284.8 |
| brachialis | FJ1486 | 76.7 | 8.6 | 8.92 | 453.1 |
| brachioradialis | FJ1487 | 79.1 | 17.3 | 4.57 | 232.3 |
| pronator_teres | FJ1474 | 12.1 | 4.9 | 2.48 | 125.9 |
| pronator_teres_ulnar | FJ1516 | 4.9 | 4.9 | 1.01 | 51.2 |
| pronator_quadratus | FJ1503 | 6.6 | 2.8 | 2.34 | 118.9 |
| supinator | FJ1505 | 11.3 | 3.3 | 3.42 | 173.9 |
| anconeus | FJ1485 | 7.5 | 4.4 | 1.70 | 86.2 |
| extensor_carpi_radialis_longus | FJ1490 | 25.3 | 8.1 | 3.12 | 158.6 |
| extensor_carpi_radialis_brevis | FJ1489 | 19.8 | 5.9 | 3.35 | 170.2 |
| extensor_carpi_ulnaris | FJ1472 | 10.3 | 6.2 | 1.66 | 84.3 |
| extensor_carpi_ulnaris_ulnar | FJ1517 | 6.3 | 6.2 | 1.02 | 51.9 |
| flexor_carpi_radialis | FJ1496 | 22.0 | 6.3 | 3.49 | 177.1 |
| flexor_carpi_ulnaris | FJ1473 | 26.1 | 5.1 | 5.11 | 259.5 |
| flexor_carpi_ulnaris_ulnar | FJ1518 | 20.3 | 5.1 | 3.98 | 202.4 |
| palmaris_longus | FJ1502 | 15.7 | 6.4 | 2.46 | 125.0 |
| flexor_digitorum_superficialis | FJ1475 | 47.7 | 7.5 | 6.31 | 320.7 |
| flexor_digitorum_superficialis_radial | FJ1499 | 16.8 | 7.5 | 2.22 | 112.8 |
| flexor_digitorum_profundus | FJ1497 | 54.0 | 7.9 | 6.87 | 348.8 |
| flexor_pollicis_longus | FJ1498 | 5.4 | 5.5 | 0.99 | 50.3 |
| extensor_digitorum | FJ1492 | 29.1 | 6.8 | 4.30 | 218.5 |
| extensor_digiti_minimi | FJ1491 | 6.7 | 6.8 | 0.99 | 50.1 |
| extensor_indicis | FJ1493 | 3.0 | 5.9 | 0.51 | 26.0 |
| extensor_pollicis_longus | FJ1495 | 5.0 | 5.4 | 0.92 | 47.0 |
| extensor_pollicis_brevis | FJ1494 | 3.7 | 6.8 | 0.54 | 27.4 |
| abductor_pollicis_longus | FJ1484 | 15.9 | 7.1 | 2.24 | 114.0 |
| triceps_long | FJ1479 | 133.2 | 13.4 | 9.94 | 505.1 |
| triceps_lateral | FJ1477 | 129.9 | 11.4 | 11.39 | 578.8 |
| triceps_medial | FJ1480 | 64.1 | 11.4 | 5.63 | 285.8 |

The same, summed over the atlas surfaces that make up one muscle of the published tables. Measured volumes are the mean and standard deviation of ten young adults, five of them women, from magnetic resonance images (source `holzbaur2007vol`, Table 2); the published model's peak forces are those of a 50th-percentile man with a specific tension of 140 N/cm² at the shoulder and elbow and 45 N/cm² in the forearm and hand (source `holzbaur2005`, Table 1).

| muscle | atlas surfaces | atlas volume (cm³) | measured volume (cm³) | model peak force (N) | published model's peak force (N) |
|---|---|---|---|---|---|
| BIC | biceps_long, biceps_short | 169.5 | 143.7 (68.7) | 702.8 | 1059.9 (BIClong + BICshort) |
| BRA | brachialis | 76.7 | 143.7 (63.7) | 453.1 | 987.3 (BRA) |
| BRD | brachioradialis | 79.1 | 65.1 (36.0) | 232.3 | 261.3 (BRD) |
| PT | pronator_teres, pronator_teres_ulnar | 17.1 | 38.4 (17.2) | 177.1 | 566.2 (PT) |
| PQ | pronator_quadratus | 6.6 | 11.2 (5.8) | 118.9 | 75.5 (PQ) |
| SUP | supinator | 11.3 | 19.7 (8.4) | 173.9 | 476.0 (SUP) |
| ANC | anconeus | 7.5 | 10.8 (5.2) | 86.2 | 350.0 (ANC) |
| ECRL | extensor_carpi_radialis_longus | 25.3 | 37.5 (19.0) | 158.6 | 304.9 (ECRL) |
| ECRB | extensor_carpi_radialis_brevis | 19.8 | 21.6 (9.1) | 170.2 | 100.5 (ECRB) |
| ECU | extensor_carpi_ulnaris, extensor_carpi_ulnaris_ulnar | 16.6 | 17.0 (7.4) | 136.1 | 93.2 (ECU) |
| FCR | flexor_carpi_radialis | 22.0 | 34.8 (17.1) | 177.1 | 74.0 (FCR) |
| FCU | flexor_carpi_ulnaris, flexor_carpi_ulnaris_ulnar | 46.4 | 37.1 (13.6) | 461.9 | 128.9 (FCU) |
| PL | palmaris_longus | 15.7 | 10.0 (3.9) | 125.0 | 26.7 (PL) |
| FDS | flexor_digitorum_superficialis, flexor_digitorum_superficialis_radial | 64.4 | 74.2 (27.4) | 433.5 | 226.6 (FDSI + FDSL + FDSM + FDSR) |
| FDP | flexor_digitorum_profundus | 54.0 | 91.6 (39.3) | 348.8 | 293.8 (FDPI + FDPL + FDPM + FDPR) |
| FPL | flexor_pollicis_longus | 5.4 | 17.1 (6.3) | 50.3 | 77.2 (FPL) |
| EDC | extensor_digitorum | 29.1 | 28.6 (12.7) | 218.5 | 100.7 (EDCI + EDCL + EDCM + EDCR) |
| EDM | extensor_digiti_minimi | 6.7 | 7.0 (3.4) | 50.1 | 25.3 (EDM) |
| EIP | extensor_indicis | 3.0 | 4.2 (1.6) | 26.0 | 21.7 (EIP) |
| EPL | extensor_pollicis_longus | 5.0 | 6.6 (3.4) | 47.0 | 39.5 (EPL) |
| EPB | extensor_pollicis_brevis | 3.7 | 4.4 (2.2) | 27.4 | 14.2 (EPB) |
| APL | abductor_pollicis_longus | 15.9 | 11.9 (5.7) | 114.0 | 59.5 (APL) |
| TRI | triceps_long, triceps_lateral, triceps_medial | 327.3 | 372.1 (177.3) | 1369.8 | 2047.1 (TRIlat + TRIlong + TRImed) |

## Elbow flexion moment arms (mm), forearm pronation 0°

Other joints at zero. Positive flexes the elbow.

| muscle | 0° | 10° | 20° | 30° | 40° | 50° | 60° | 70° | 80° | 90° | 100° | 110° | 120° | 130° | peak (20–120°) | at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 15.4 | 15.4 | 15.4 | 18.6 | 24.8 | 30.5 | 35.5 | 39.7 | 43.0 | 45.1 | 46.1 | 45.6 | 43.6 | 40.1 | 46.1 | 102° |
| biceps_short | 15.4 | 15.4 | 15.8 | 22.2 | 28.2 | 33.5 | 38.0 | 41.7 | 44.4 | 45.8 | 46.0 | 44.7 | 41.8 | 37.4 | 46.1 | 96° |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 17.4 | 20.3 | 23.0 | 25.2 | 26.8 | 27.9 | 28.2 | 27.7 | 26.1 | 28.2 | 109° |
| brachioradialis | 13.0 | 13.0 | 17.3 | 24.2 | 30.8 | 36.7 | 41.9 | 46.2 | 49.4 | 51.4 | 52.0 | 51.0 | 48.2 | 43.6 | 52.0 | 99° |
| pronator_teres | 10.3 | 10.3 | 10.3 | 10.3 | 10.3 | 10.5 | 10.5 | 10.2 | 9.5 | 8.5 | 7.2 | 5.6 | 3.9 | 1.9 | 10.5 | 55° |
| anconeus | -16.7 | -15.8 | -14.6 | -13.2 | -11.5 | -10.2 | -10.3 | -10.3 | -10.3 | -10.3 | -10.4 | -10.4 | -10.4 | -10.4 | -14.6 | 20° |
| extensor_carpi_radialis_longus | 4.9 | 4.9 | 4.9 | 8.6 | 13.1 | 17.3 | 21.1 | 24.5 | 27.2 | 29.3 | 30.5 | 30.9 | 30.4 | 28.8 | 30.9 | 109° |
| extensor_carpi_radialis_brevis | -9.0 | -6.2 | -3.2 | -0.1 | 3.0 | 6.0 | 8.8 | 11.5 | 13.8 | 15.8 | 17.4 | 18.5 | 19.0 | 19.0 | 19.0 | 120° |
| extensor_carpi_ulnaris | -15.0 | -13.9 | -12.5 | -10.7 | -8.6 | -6.3 | -3.8 | -1.3 | 1.3 | 3.9 | 6.3 | 8.6 | 10.7 | 12.5 | -12.5 | 20° |
| flexor_carpi_radialis | 1.7 | 3.8 | 5.7 | 7.5 | 9.1 | 10.4 | 11.5 | 12.2 | 12.6 | 12.7 | 12.3 | 11.5 | 10.4 | 8.9 | 12.7 | 86° |
| flexor_carpi_ulnaris | -8.5 | -7.3 | -5.9 | -4.3 | -2.6 | -0.9 | 0.9 | 2.6 | 4.3 | 5.8 | 7.2 | 8.4 | 9.4 | 10.1 | 9.4 | 120° |
| palmaris_longus | -0.8 | 1.2 | 3.1 | 4.9 | 6.6 | 8.2 | 9.5 | 10.6 | 11.3 | 11.8 | 11.9 | 11.6 | 11.0 | 10.0 | 11.9 | 98° |
| flexor_digitorum_superficialis | -1.6 | -1.0 | -0.3 | 0.4 | 1.0 | 1.6 | 2.2 | 2.7 | 3.2 | 3.5 | 3.7 | 3.9 | 3.9 | 3.8 | 3.9 | 116° |
| extensor_digitorum | -12.9 | -11.4 | -9.6 | -7.6 | -5.3 | -3.0 | -0.5 | 2.0 | 4.4 | 6.7 | 8.8 | 10.7 | 12.3 | 13.6 | 12.3 | 120° |
| extensor_digiti_minimi | -11.5 | -11.4 | -11.0 | -10.3 | -9.3 | -8.1 | -6.6 | -4.9 | -3.1 | -1.3 | 0.6 | 2.5 | 4.4 | 6.1 | -11.0 | 20° |
| triceps_long | -22.1 | -22.2 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | 120° |
| triceps_lateral | -21.6 | -21.3 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | 120° |
| triceps_medial | -18.4 | -18.0 | -18.0 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | 120° |

## Elbow flexion moment arms (mm), forearm pronation -75°

Other joints at zero. Positive flexes the elbow.

| muscle | 0° | 10° | 20° | 30° | 40° | 50° | 60° | 70° | 80° | 90° | 100° | 110° | 120° | 130° | peak (20–120°) | at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 15.4 | 15.4 | 20.8 | 27.1 | 32.9 | 37.9 | 42.1 | 45.3 | 47.3 | 48.0 | 47.2 | 44.8 | 40.8 | 35.2 | 48.0 | 90° |
| biceps_short | 15.4 | 18.0 | 24.5 | 30.5 | 35.9 | 40.5 | 44.1 | 46.6 | 47.9 | 47.7 | 46.0 | 42.7 | 37.8 | 31.3 | 48.0 | 84° |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 17.4 | 20.3 | 23.0 | 25.2 | 26.8 | 27.9 | 28.2 | 27.7 | 26.1 | 28.2 | 109° |
| brachioradialis | 13.1 | 13.1 | 13.1 | 19.5 | 26.5 | 32.9 | 38.8 | 43.8 | 48.0 | 51.0 | 52.7 | 52.9 | 51.4 | 48.1 | 53.0 | 106° |
| pronator_teres | 10.1 | 10.1 | 10.1 | 10.1 | 10.1 | 10.1 | 10.2 | 10.2 | 9.8 | 9.1 | 8.1 | 6.8 | 5.2 | 3.4 | 10.2 | 63° |
| anconeus | -16.7 | -15.8 | -14.6 | -13.2 | -11.5 | -10.2 | -10.3 | -10.3 | -10.3 | -10.3 | -10.4 | -10.4 | -10.4 | -10.4 | -14.6 | 20° |
| extensor_carpi_radialis_longus | 4.9 | 4.9 | 4.9 | 4.9 | 9.5 | 14.0 | 18.2 | 22.0 | 25.3 | 27.9 | 29.9 | 31.0 | 31.3 | 30.6 | 31.3 | 118° |
| extensor_carpi_radialis_brevis | -11.3 | -8.6 | -5.7 | -2.7 | 0.5 | 3.6 | 6.6 | 9.4 | 12.0 | 14.4 | 16.3 | 17.8 | 18.8 | 19.3 | 18.8 | 120° |
| extensor_carpi_ulnaris | -15.0 | -13.9 | -12.5 | -10.7 | -8.6 | -6.3 | -3.8 | -1.3 | 1.3 | 3.9 | 6.3 | 8.6 | 10.7 | 12.5 | -12.5 | 20° |
| flexor_carpi_radialis | 2.6 | 4.6 | 6.5 | 8.2 | 9.7 | 10.9 | 11.9 | 12.5 | 12.7 | 12.6 | 12.0 | 11.1 | 9.8 | 8.1 | 12.7 | 81° |
| flexor_carpi_ulnaris | -8.5 | -7.3 | -5.9 | -4.3 | -2.6 | -0.9 | 0.9 | 2.6 | 4.3 | 5.8 | 7.2 | 8.4 | 9.4 | 10.1 | 9.4 | 120° |
| palmaris_longus | 0.6 | 2.6 | 4.4 | 6.2 | 7.8 | 9.2 | 10.3 | 11.2 | 11.7 | 11.9 | 11.8 | 11.2 | 10.3 | 9.1 | 11.9 | 91° |
| flexor_digitorum_superficialis | -1.3 | -0.6 | 0.0 | 0.7 | 1.3 | 1.9 | 2.5 | 3.0 | 3.3 | 3.6 | 3.8 | 3.9 | 3.8 | 3.7 | 3.9 | 111° |
| extensor_digitorum | -13.6 | -12.3 | -10.6 | -8.7 | -6.5 | -4.2 | -1.8 | 0.7 | 3.1 | 5.5 | 7.7 | 9.8 | 11.5 | 13.0 | 11.5 | 120° |
| extensor_digiti_minimi | -11.4 | -11.4 | -11.1 | -10.5 | -9.6 | -8.4 | -7.0 | -5.3 | -3.6 | -1.7 | 0.2 | 2.1 | 3.9 | 5.6 | -11.1 | 20° |
| triceps_long | -22.1 | -22.2 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | 120° |
| triceps_lateral | -21.6 | -21.3 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | 120° |
| triceps_medial | -18.4 | -18.0 | -18.0 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | 120° |

## Elbow flexion moment arms (mm), forearm pronation 60°

Other joints at zero. Positive flexes the elbow.

| muscle | 0° | 10° | 20° | 30° | 40° | 50° | 60° | 70° | 80° | 90° | 100° | 110° | 120° | 130° | peak (20–120°) | at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 15.4 | 15.4 | 15.4 | 15.4 | 17.0 | 23.4 | 29.4 | 34.8 | 39.5 | 43.3 | 46.0 | 47.5 | 47.6 | 46.2 | 47.7 | 116° |
| biceps_short | 15.4 | 15.4 | 15.4 | 15.4 | 20.7 | 26.9 | 32.6 | 37.6 | 41.8 | 45.0 | 47.0 | 47.7 | 47.0 | 44.7 | 47.7 | 110° |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 17.4 | 20.3 | 23.0 | 25.2 | 26.8 | 27.9 | 28.2 | 27.7 | 26.1 | 28.2 | 109° |
| brachioradialis | 12.7 | 12.7 | 13.9 | 20.7 | 27.2 | 33.2 | 38.5 | 43.0 | 46.5 | 48.9 | 49.9 | 49.5 | 47.5 | 43.7 | 50.0 | 102° |
| pronator_teres | 10.5 | 10.5 | 10.5 | 10.5 | 10.5 | 10.6 | 10.7 | 10.4 | 9.7 | 8.8 | 7.5 | 5.9 | 4.2 | 2.2 | 10.7 | 56° |
| anconeus | -16.7 | -15.8 | -14.6 | -13.2 | -11.5 | -10.2 | -10.3 | -10.3 | -10.3 | -10.3 | -10.4 | -10.4 | -10.4 | -10.4 | -14.6 | 20° |
| extensor_carpi_radialis_longus | 4.7 | 4.7 | 4.7 | 7.6 | 12.0 | 16.1 | 19.9 | 23.2 | 25.9 | 28.0 | 29.3 | 29.8 | 29.4 | 28.0 | 29.8 | 111° |
| extensor_carpi_radialis_brevis | -9.0 | -6.2 | -3.3 | -0.4 | 2.6 | 5.5 | 8.3 | 10.9 | 13.2 | 15.2 | 16.7 | 17.8 | 18.4 | 18.4 | 18.4 | 120° |
| extensor_carpi_ulnaris | -15.0 | -13.9 | -12.5 | -10.7 | -8.6 | -6.3 | -3.8 | -1.3 | 1.3 | 3.9 | 6.3 | 8.6 | 10.7 | 12.5 | -12.5 | 20° |
| flexor_carpi_radialis | 0.4 | 2.5 | 4.5 | 6.3 | 8.1 | 9.6 | 10.8 | 11.8 | 12.4 | 12.7 | 12.6 | 12.1 | 11.2 | 9.9 | 12.7 | 92° |
| flexor_carpi_ulnaris | -8.5 | -7.3 | -5.9 | -4.3 | -2.6 | -0.9 | 0.9 | 2.6 | 4.3 | 5.8 | 7.2 | 8.4 | 9.4 | 10.1 | 9.4 | 120° |
| palmaris_longus | -1.7 | 0.2 | 2.2 | 4.1 | 5.8 | 7.5 | 8.9 | 10.1 | 11.0 | 11.6 | 11.9 | 11.8 | 11.4 | 10.5 | 11.9 | 103° |
| flexor_digitorum_superficialis | -1.8 | -1.2 | -0.5 | 0.1 | 0.8 | 1.4 | 2.0 | 2.6 | 3.0 | 3.4 | 3.7 | 3.8 | 3.9 | 3.8 | 3.9 | 119° |
| extensor_digitorum | -12.5 | -11.0 | -9.2 | -7.1 | -4.9 | -2.5 | -0.1 | 2.4 | 4.8 | 7.0 | 9.1 | 10.9 | 12.5 | 13.7 | 12.5 | 120° |
| extensor_digiti_minimi | -11.4 | -11.3 | -10.9 | -10.1 | -9.0 | -7.7 | -6.2 | -4.5 | -2.7 | -0.8 | 1.1 | 3.0 | 4.8 | 6.4 | -10.9 | 20° |
| triceps_long | -22.1 | -22.2 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | 120° |
| triceps_lateral | -21.6 | -21.3 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | 120° |
| triceps_medial | -18.4 | -18.0 | -18.0 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | 120° |

## Forearm rotation moment arms (mm), elbow flexed 90°

Other joints at zero. Positive pronates the forearm; zero is the thumb-up position.

| muscle | -80° | -60° | -40° | -20° | 0° | 20° | 40° | 60° | 75° | mean |
|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | -1.9 | -5.1 | -7.6 | -9.2 | -10.0 | -10.8 | -11.2 | -11.3 | -11.0 | -8.7 |
| biceps_short | -2.1 | -5.3 | -7.8 | -9.3 | -10.2 | -11.0 | -11.4 | -11.4 | -11.1 | -8.8 |
| brachioradialis | 7.9 | 7.1 | 5.3 | 2.9 | 0.0 | -2.8 | -5.3 | -7.0 | -7.8 | 0.0 |
| pronator_teres | 2.2 | 3.7 | 5.1 | 6.0 | 6.5 | 6.3 | 5.6 | 4.2 | 2.7 | 4.7 |
| pronator_teres_ulnar | 1.2 | 2.5 | 3.7 | 4.6 | 5.2 | 5.4 | 5.0 | 4.1 | 3.0 | 3.9 |
| pronator_quadratus | 2.5 | 3.9 | 5.0 | 5.8 | 5.9 | 5.2 | 3.7 | 1.3 | -0.7 | 3.6 |
| supinator | -8.2 | -7.6 | -6.9 | -6.1 | -5.3 | -4.8 | -4.5 | -4.7 | -5.3 | -5.9 |
| extensor_carpi_radialis_longus | 4.1 | 3.8 | 3.0 | 1.8 | 0.4 | -1.1 | -2.4 | -3.4 | -3.9 | 0.3 |
| extensor_carpi_radialis_brevis | 2.1 | 1.9 | 1.4 | 0.7 | -0.0 | -0.8 | -1.4 | -1.9 | -2.1 | -0.0 |
| extensor_carpi_ulnaris | 1.5 | 1.1 | 0.7 | 0.1 | -0.5 | -1.0 | -1.4 | -1.6 | -1.6 | -0.3 |
| extensor_carpi_ulnaris_ulnar | 1.3 | 0.9 | 0.4 | -0.1 | -0.7 | -1.1 | -1.5 | -1.6 | -1.5 | -0.4 |
| flexor_carpi_radialis | 4.8 | 4.3 | 3.2 | 1.8 | 0.1 | -1.6 | -3.1 | -4.2 | -4.7 | 0.1 |
| flexor_carpi_ulnaris | 2.6 | 1.9 | 1.0 | 0.0 | -1.0 | -1.9 | -2.5 | -2.9 | -3.0 | -0.6 |
| flexor_carpi_ulnaris_ulnar | 2.5 | 1.9 | 1.0 | 0.0 | -1.0 | -1.9 | -2.5 | -2.8 | -2.9 | -0.6 |
| palmaris_longus | 4.4 | 3.0 | 1.2 | -0.7 | -2.6 | -4.1 | -5.1 | -5.4 | -5.2 | -1.6 |
| flexor_digitorum_superficialis | 3.1 | 2.3 | 1.3 | 0.0 | -1.2 | -2.3 | -3.0 | -3.4 | -3.5 | -0.7 |
| flexor_digitorum_profundus | 1.0 | 1.1 | 1.1 | 0.9 | 0.7 | 0.3 | -0.1 | -0.4 | -0.7 | 0.4 |
| extensor_digitorum | 0.4 | 0.5 | 0.5 | 0.4 | 0.3 | 0.2 | 0.0 | -0.2 | -0.3 | 0.2 |
| extensor_digiti_minimi | -0.1 | -0.1 | -0.1 | -0.1 | -0.1 | -0.0 | -0.0 | 0.0 | 0.0 | -0.0 |
| extensor_indicis | -2.5 | -2.6 | -2.3 | -1.8 | -1.2 | -0.4 | 0.5 | 1.3 | 1.8 | -0.8 |
| extensor_pollicis_longus | -3.3 | -3.0 | -2.5 | -1.6 | -0.6 | 0.5 | 1.5 | 2.4 | 2.9 | -0.4 |

## Wrist flexion moment arms (mm), elbow flexed 90°, forearm in neutral rotation

Other joints at zero. Positive flexes the wrist.

| muscle | -70° | -50° | -30° | -10° | 0° | 10° | 30° | 50° | 70° | mean |
|---|---|---|---|---|---|---|---|---|---|---|
| extensor_carpi_radialis_longus | -17.7 | -15.8 | -13.4 | -10.5 | -9.8 | -9.8 | -9.8 | -9.8 | -9.8 | -11.8 |
| extensor_carpi_radialis_brevis | -16.8 | -16.5 | -14.9 | -12.5 | -11.1 | -10.2 | -10.3 | -10.3 | -10.3 | -12.6 |
| extensor_carpi_ulnaris | -8.2 | -5.1 | -1.8 | 1.5 | 3.1 | 4.8 | 7.9 | 10.8 | 13.3 | 2.9 |
| extensor_carpi_ulnaris_ulnar | -8.2 | -5.3 | -2.3 | 0.8 | 2.3 | 3.8 | 6.7 | 9.5 | 11.9 | 2.1 |
| flexor_carpi_radialis | 13.0 | 13.0 | 13.0 | 13.0 | 13.0 | 12.9 | 15.6 | 18.9 | 20.5 | 14.7 |
| flexor_carpi_ulnaris | 13.8 | 13.7 | 13.7 | 13.7 | 14.1 | 14.5 | 14.0 | 11.5 | 7.0 | 12.9 |
| flexor_carpi_ulnaris_ulnar | 12.4 | 12.4 | 12.4 | 13.3 | 14.1 | 14.5 | 14.0 | 11.5 | 7.0 | 12.4 |
| palmaris_longus | 17.4 | 17.4 | 17.3 | 17.3 | 17.6 | 18.9 | 20.0 | 18.8 | 14.5 | 17.7 |
| flexor_digitorum_superficialis | 12.6 | 12.6 | 12.6 | 12.6 | 12.6 | 12.9 | 14.0 | 13.6 | 11.2 | 12.7 |
| flexor_digitorum_superficialis_radial | 12.7 | 12.7 | 12.7 | 12.7 | 12.7 | 12.9 | 14.0 | 13.6 | 11.2 | 12.8 |
| flexor_digitorum_profundus | 9.1 | 9.1 | 9.0 | 9.0 | 9.0 | 9.4 | 11.1 | 11.6 | 10.8 | 9.8 |
| flexor_pollicis_longus | 8.3 | 8.3 | 8.3 | 8.3 | 8.3 | 8.6 | 10.5 | 11.3 | 10.8 | 9.2 |
| extensor_digitorum | -21.8 | -21.3 | -18.6 | -14.5 | -12.1 | -12.1 | -12.1 | -12.1 | -12.1 | -15.2 |
| extensor_digiti_minimi | -18.8 | -16.9 | -13.5 | -9.1 | -8.0 | -8.0 | -8.0 | -8.0 | -8.0 | -10.9 |
| extensor_indicis | -18.7 | -18.1 | -15.7 | -11.9 | -11.6 | -11.6 | -11.6 | -11.7 | -11.7 | -13.6 |
| extensor_pollicis_longus | -19.2 | -17.9 | -14.9 | -10.6 | -9.4 | -9.4 | -9.5 | -9.5 | -9.6 | -12.2 |
| extensor_pollicis_brevis | -18.4 | -16.7 | -13.6 | -9.5 | -7.2 | -4.8 | 0.1 | 5.0 | 9.6 | -6.2 |
| abductor_pollicis_longus | -10.3 | -8.5 | -6.4 | -4.0 | -2.7 | -1.4 | 1.3 | 3.9 | 6.3 | -2.4 |

## Wrist deviation moment arms (mm), elbow flexed 90°, forearm in neutral rotation

Other joints at zero. Positive turns the hand towards the little finger (ulnar deviation).

| muscle | -18° | -10° | 0° | 10° | 20° | 28° | mean |
|---|---|---|---|---|---|---|---|
| extensor_carpi_radialis_longus | -20.2 | -19.2 | -17.8 | -16.2 | -14.4 | -12.9 | -16.8 |
| extensor_carpi_radialis_brevis | -12.9 | -11.7 | -10.1 | -8.4 | -6.7 | -5.3 | -9.2 |
| extensor_carpi_ulnaris | 20.8 | 22.3 | 24.0 | 25.6 | 26.9 | 27.8 | 24.6 |
| extensor_carpi_ulnaris_ulnar | 20.0 | 21.4 | 23.0 | 24.4 | 25.6 | 26.3 | 23.4 |
| flexor_carpi_radialis | -10.9 | -9.6 | -7.4 | -4.7 | -1.9 | 0.3 | -5.7 |
| flexor_carpi_ulnaris | 16.0 | 17.3 | 18.6 | 19.5 | 19.8 | 19.6 | 18.5 |
| flexor_carpi_ulnaris_ulnar | 16.0 | 17.3 | 18.6 | 19.5 | 19.8 | 19.6 | 18.5 |
| palmaris_longus | -0.8 | 0.5 | 2.1 | 3.6 | 5.0 | 6.1 | 2.7 |
| flexor_digitorum_superficialis | 1.7 | 2.7 | 4.0 | 5.1 | 6.1 | 6.8 | 4.4 |
| flexor_digitorum_superficialis_radial | 1.7 | 2.7 | 4.0 | 5.1 | 6.1 | 6.7 | 4.4 |
| flexor_digitorum_profundus | 1.5 | 2.6 | 3.8 | 5.0 | 6.1 | 6.8 | 4.3 |
| flexor_pollicis_longus | -12.9 | -12.2 | -11.1 | -9.8 | -8.2 | -6.8 | -10.2 |
| extensor_digitorum | -0.4 | 1.5 | 3.9 | 6.3 | 8.5 | 10.1 | 5.0 |
| extensor_digiti_minimi | 12.8 | 14.7 | 16.7 | 18.3 | 19.5 | 20.0 | 17.0 |
| extensor_indicis | -5.8 | -3.9 | -1.4 | 1.0 | 3.5 | 5.4 | -0.2 |
| extensor_pollicis_longus | -14.2 | -13.9 | -12.7 | -11.1 | -9.0 | -7.2 | -11.4 |
| extensor_pollicis_brevis | -23.5 | -23.5 | -22.8 | -21.5 | -21.6 | -21.7 | -22.4 |
| abductor_pollicis_longus | -25.2 | -25.2 | -24.7 | -23.7 | -22.4 | -21.1 | -23.7 |

## Fibre lengths over the ranges of motion

Fibre length divided by optimal fibre length with the tendon at its slack length, at its least and greatest over a grid of 7 values of each joint the muscle crosses (other joints at zero). A length marked * is outside 0.4 to 1.7.

| muscle | shortest | at | longest | at |
|---|---|---|---|---|
| biceps_long | 0.07* | shoulder_flexion 12°, shoulder_abduction 180°, shoulder_rotation -92°, elbow_flexion 145°, forearm_pronation -85° | 1.34 | shoulder_flexion 12°, shoulder_abduction 60°, shoulder_rotation -42°, elbow_flexion -1°, forearm_pronation 77° |
| biceps_short | 0.16* | shoulder_flexion -66°, shoulder_abduction 180°, shoulder_rotation -92°, elbow_flexion 145°, forearm_pronation -85° | 1.40 | shoulder_flexion -66°, shoulder_abduction 30°, shoulder_rotation -92°, elbow_flexion -1°, forearm_pronation 77° |
| brachialis | 0.54 | elbow_flexion 145° | 1.15 | elbow_flexion -1° |
| brachioradialis | 0.84 | elbow_flexion 145°, forearm_pronation -4° | 1.41 | elbow_flexion -1°, forearm_pronation -85° |
| pronator_teres | 0.61 | elbow_flexion 145°, forearm_pronation 77° | 1.29 | elbow_flexion -1°, forearm_pronation -85° |
| pronator_teres_ulnar | 0.83 | forearm_pronation 77° | 1.05 | forearm_pronation -85° |
| pronator_quadratus | 0.65 | forearm_pronation 77° | 1.05 | forearm_pronation -85° |
| supinator | 0.67 | forearm_pronation -85° | 1.18 | forearm_pronation 77° |
| anconeus | 0.58 | elbow_flexion -1° | 1.22 | elbow_flexion 145° |
| extensor_carpi_radialis_longus | 0.20* | elbow_flexion 145°, forearm_pronation -4°, wrist_flexion -79°, wrist_deviation -19° | 1.41 | elbow_flexion -1°, forearm_pronation 77°, wrist_flexion 87°, wrist_deviation 28° |
| extensor_carpi_radialis_brevis | 0.27* | elbow_flexion 145°, forearm_pronation -4°, wrist_flexion -79°, wrist_deviation -19° | 1.43 | elbow_flexion 23°, forearm_pronation 77°, wrist_flexion 87°, wrist_deviation 28° |
| extensor_carpi_ulnaris | 0.60 | elbow_flexion -1°, forearm_pronation -4°, wrist_flexion 87°, wrist_deviation 28° | 1.27 | elbow_flexion 72°, forearm_pronation 50°, wrist_flexion -51°, wrist_deviation -19° |
| extensor_carpi_ulnaris_ulnar | 0.73 | forearm_pronation -4°, wrist_flexion 87°, wrist_deviation 28° | 1.15 | forearm_pronation 77°, wrist_flexion -24°, wrist_deviation -19° |
| flexor_carpi_radialis | 0.34* | elbow_flexion 145°, forearm_pronation -4°, wrist_flexion 87°, wrist_deviation 28° | 1.54 | elbow_flexion -1°, forearm_pronation -85°, wrist_flexion -79°, wrist_deviation 28° |
| flexor_carpi_ulnaris | 0.43 | elbow_flexion 145°, forearm_pronation -85°, wrist_flexion 59°, wrist_deviation 28° | 1.47 | elbow_flexion 48°, forearm_pronation -85°, wrist_flexion -79°, wrist_deviation -19° |
| flexor_carpi_ulnaris_ulnar | 0.54 | forearm_pronation -85°, wrist_flexion 59°, wrist_deviation 28° | 1.36 | forearm_pronation -85°, wrist_flexion -79°, wrist_deviation -19° |
| palmaris_longus | 0.34* | elbow_flexion 145°, forearm_pronation -31°, wrist_flexion 87°, wrist_deviation 28° | 1.54 | elbow_flexion -1°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -11° |
| flexor_digitorum_superficialis | 0.63 | elbow_flexion 145°, forearm_pronation -31°, wrist_flexion 87°, wrist_deviation 28° | 1.25 | elbow_flexion 23°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -19° |
| flexor_digitorum_superficialis_radial | 0.69 | wrist_flexion 87°, wrist_deviation 28° | 1.19 | wrist_flexion -79°, wrist_deviation -19° |
| flexor_digitorum_profundus | 0.74 | forearm_pronation 50°, wrist_flexion 87°, wrist_deviation 28° | 1.14 | forearm_pronation -85°, wrist_flexion -79°, wrist_deviation -19° |
| flexor_pollicis_longus | 0.65 | wrist_flexion 87°, wrist_deviation -19° | 1.23 | wrist_flexion -79°, wrist_deviation 28° |
| extensor_digitorum | 0.51 | elbow_flexion 145°, forearm_pronation 50°, wrist_flexion -79°, wrist_deviation 13° | 1.37 | elbow_flexion 72°, forearm_pronation -85°, wrist_flexion 87°, wrist_deviation -11° |
| extensor_digiti_minimi | 0.54 | elbow_flexion -1°, forearm_pronation -85°, wrist_flexion -79°, wrist_deviation 28° | 1.34 | elbow_flexion 96°, forearm_pronation -4°, wrist_flexion 87°, wrist_deviation -19° |
| extensor_indicis | 0.56 | forearm_pronation -85°, wrist_flexion -79°, wrist_deviation 28° | 1.32 | forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 13° |
| extensor_pollicis_longus | 0.52 | forearm_pronation -85°, wrist_flexion -79°, wrist_deviation 13° | 1.37 | forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 28° |
| extensor_pollicis_brevis | 0.70 | wrist_flexion -79°, wrist_deviation -11° | 1.19 | wrist_flexion 32°, wrist_deviation 28° |
| abductor_pollicis_longus | 0.78 | wrist_flexion 87°, wrist_deviation -19° | 1.10 | wrist_flexion 32°, wrist_deviation 28° |
| triceps_long | 0.67 | shoulder_flexion -27°, shoulder_abduction 0°, shoulder_rotation -67°, elbow_flexion -1° | 1.60 | shoulder_flexion -27°, shoulder_abduction 150°, shoulder_rotation -92°, elbow_flexion 145° |
| triceps_lateral | 0.72 | elbow_flexion -1° | 1.18 | elbow_flexion 145° |
| triceps_medial | 0.72 | elbow_flexion -1° | 1.12 | elbow_flexion 145° |

## Paths and bones

The deepest any point of each path lies inside a bone, over a grid of 4 values of each joint the muscle crosses (other joints at zero). Points within 12 mm of one of the path's own points on that bone's body are left out, because a path ends on the bone it attaches to. Bones are named by atlas file.

| muscle | deepest (mm) | bone | at |
|---|---|---|---|
| biceps_long | 18.8 | FJ3368 | shoulder_flexion 12°, shoulder_abduction 60°, shoulder_rotation 8°, elbow_flexion -1°, forearm_pronation -85° |
| biceps_short | 15.8 | FJ3368 | shoulder_flexion 91°, shoulder_abduction 120°, shoulder_rotation -92°, elbow_flexion 96°, forearm_pronation -85° |
| brachialis | 0.9 | FJ3391 | elbow_flexion -1° |
| brachioradialis | 0.0 |  |  |
| pronator_teres | 2.5 | FJ3349 | elbow_flexion 145°, forearm_pronation -85° |
| pronator_teres_ulnar | 2.8 | FJ3349 | forearm_pronation -85° |
| pronator_quadratus | 0.0 |  |  |
| supinator | 0.0 |  |  |
| anconeus | 2.4 | FJ3391 | elbow_flexion 145° |
| extensor_carpi_radialis_longus | 4.7 | FJ3368 | elbow_flexion -1°, forearm_pronation 23°, wrist_flexion -79°, wrist_deviation -19° |
| extensor_carpi_radialis_brevis | 5.0 | FJ3368 | elbow_flexion 48°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -19° |
| extensor_carpi_ulnaris | 6.0 | FJ3349 | elbow_flexion 96°, forearm_pronation 23°, wrist_flexion -79°, wrist_deviation -19° |
| extensor_carpi_ulnaris_ulnar | 3.5 | FJ3390 | forearm_pronation 77°, wrist_flexion -24°, wrist_deviation -3° |
| flexor_carpi_radialis | 0.0 |  |  |
| flexor_carpi_ulnaris | 4.5 | FJ3391 | elbow_flexion 145°, forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 13° |
| flexor_carpi_ulnaris_ulnar | 4.5 | FJ3391 | forearm_pronation 23°, wrist_flexion 87°, wrist_deviation 13° |
| palmaris_longus | 0.9 | FJ3391 | elbow_flexion 96°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -19° |
| flexor_digitorum_superficialis | 3.4 | FJ3391 | elbow_flexion 145°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -19° |
| flexor_digitorum_superficialis_radial | 2.6 | FJ3374 | wrist_flexion -79°, wrist_deviation 28° |
| flexor_digitorum_profundus | 3.7 | FJ3391 | forearm_pronation 77°, wrist_flexion 87°, wrist_deviation 28° |
| flexor_pollicis_longus | 2.0 | FJ3349 | wrist_flexion 87°, wrist_deviation -19° |
| extensor_digitorum | 7.1 | FJ3349 | elbow_flexion 48°, forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -19° |
| extensor_digiti_minimi | 6.9 | FJ3349 | elbow_flexion 96°, forearm_pronation -31°, wrist_flexion -79°, wrist_deviation -19° |
| extensor_indicis | 3.1 | FJ3322 | forearm_pronation 77°, wrist_flexion 87°, wrist_deviation -3° |
| extensor_pollicis_longus | 3.3 | FJ3391 | forearm_pronation 77°, wrist_flexion -79°, wrist_deviation -19° |
| extensor_pollicis_brevis | 3.2 | FJ3350 | wrist_flexion 87°, wrist_deviation 13° |
| abductor_pollicis_longus | 3.7 | FJ3349 | wrist_flexion -79°, wrist_deviation -19° |
| triceps_long | 9.0 | FJ3368 | shoulder_flexion 169°, shoulder_abduction 60°, shoulder_rotation 8°, elbow_flexion -1° |
| triceps_lateral | 1.5 | FJ3368 | elbow_flexion 48° |
| triceps_medial | 2.2 | FJ3368 | elbow_flexion 145° |
