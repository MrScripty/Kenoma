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

- **biceps_long** — origin: 1.2 cm² of surface on the scapula; insertion: 1.4 cm² of surface on the radius (far end of the contact area); elbow wrapping radius 15.5 mm; path 340.2 mm in the atlas pose (centreline 428.0 mm); tendon slack length 203.7 mm.
- **biceps_short** — origin: 0.5 cm² of surface on the scapula; elbow wrapping radius 15.5 mm; path 334.8 mm in the atlas pose (centreline 339.2 mm); tendon slack length 179.5 mm.
- **brachialis** — origin: 63.9 cm² of surface on the humerus; insertion: 6.7 cm² of surface on the ulna (whole contact area); elbow wrapping radius 11.5 mm; path 122.3 mm in the atlas pose (centreline 221.5 mm); tendon slack length 23.8 mm.
- **brachioradialis** — origin: 6.1 cm² of surface on the humerus; insertion: 1.8 cm² of surface on the radius (far end of the contact area); elbow wrapping radius 13.2 mm; path 295.1 mm in the atlas pose (centreline 348.2 mm); tendon slack length 54.7 mm.
- **pronator_teres** — origin: 5.0 cm² of surface on the humerus; insertion: 1.0 cm² of surface on the radius (far end of the contact area); elbow wrapping radius 10.5 mm; path 137.7 mm in the atlas pose (centreline 161.2 mm); tendon slack length 77.3 mm.
- **extensor_carpi_radialis_longus** — origin: 4.6 cm² of surface on the humerus; insertion: 0.7 cm² of surface on the second_metacarpal (far end of the contact area); elbow wrapping radius 4.9 mm; path 306.7 mm in the atlas pose (centreline 331.5 mm); tendon slack length 212.9 mm.
- **triceps_long** — origin: 5.6 cm² of surface on the scapula; insertion: 4.8 cm² of surface on the ulna (whole contact area); elbow wrapping radius 21.8 mm; path 255.2 mm in the atlas pose (centreline 305.1 mm); tendon slack length 154.0 mm.
- **triceps_lateral** — origin: 33.2 cm² of surface on the humerus; insertion: 2.3 cm² of surface on the ulna (whole contact area); elbow wrapping radius 21.3 mm; path 162.2 mm in the atlas pose (centreline 275.8 mm); tendon slack length 77.9 mm.
- **triceps_medial** — origin: 58.0 cm² of surface on the humerus; insertion: 8.2 cm² of surface on the ulna (whole contact area); elbow wrapping radius 18.1 mm; path 88.0 mm in the atlas pose (centreline 274.4 mm); tendon slack length 3.8 mm.

## Elbow flexion moment arms (mm), forearm pronation 0°

Other joints at zero. Positive flexes the elbow.

| muscle | 0° | 10° | 20° | 30° | 40° | 50° | 60° | 70° | 80° | 90° | 100° | 110° | 120° | 130° | peak (20–120°) | at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 15.4 | 15.4 | 15.4 | 18.6 | 24.8 | 30.5 | 35.6 | 39.8 | 43.1 | 45.3 | 46.2 | 45.7 | 43.7 | 40.2 | 46.2 | 102° |
| biceps_short | 15.4 | 15.4 | 15.9 | 22.3 | 28.2 | 33.5 | 38.1 | 41.8 | 44.5 | 45.9 | 46.1 | 44.8 | 41.9 | 37.5 | 46.2 | 96° |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 17.4 | 20.3 | 23.0 | 25.2 | 26.8 | 27.9 | 28.2 | 27.7 | 26.1 | 28.2 | 109° |
| brachioradialis | 13.0 | 13.0 | 17.3 | 24.2 | 30.8 | 36.7 | 41.9 | 46.2 | 49.4 | 51.4 | 52.0 | 51.0 | 48.2 | 43.6 | 52.0 | 99° |
| pronator_teres | 10.3 | 10.3 | 10.3 | 10.3 | 10.3 | 10.5 | 10.5 | 10.2 | 9.5 | 8.6 | 7.3 | 5.8 | 4.0 | 2.1 | 10.5 | 55° |
| extensor_carpi_radialis_longus | 4.9 | 4.9 | 4.9 | 8.4 | 12.9 | 17.2 | 21.1 | 24.5 | 27.2 | 29.3 | 30.5 | 30.9 | 30.3 | 28.7 | 30.9 | 109° |
| triceps_long | -22.1 | -22.2 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | 120° |
| triceps_lateral | -21.6 | -21.3 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | 120° |
| triceps_medial | -18.4 | -18.0 | -18.0 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | 120° |

## Elbow flexion moment arms (mm), forearm pronation -75°

Other joints at zero. Positive flexes the elbow.

| muscle | 0° | 10° | 20° | 30° | 40° | 50° | 60° | 70° | 80° | 90° | 100° | 110° | 120° | 130° | peak (20–120°) | at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 15.4 | 15.4 | 20.7 | 27.0 | 32.8 | 37.9 | 42.1 | 45.3 | 47.3 | 48.0 | 47.2 | 44.9 | 40.9 | 35.3 | 48.0 | 90° |
| biceps_short | 15.4 | 17.9 | 24.4 | 30.5 | 35.8 | 40.4 | 44.1 | 46.6 | 47.9 | 47.7 | 46.1 | 42.8 | 37.9 | 31.3 | 48.0 | 84° |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 17.4 | 20.3 | 23.0 | 25.2 | 26.8 | 27.9 | 28.2 | 27.7 | 26.1 | 28.2 | 109° |
| brachioradialis | 13.1 | 13.1 | 13.1 | 19.5 | 26.5 | 32.9 | 38.8 | 43.8 | 48.0 | 51.0 | 52.7 | 52.9 | 51.4 | 48.1 | 53.0 | 106° |
| pronator_teres | 10.2 | 10.2 | 10.2 | 10.2 | 10.2 | 10.1 | 10.3 | 10.3 | 10.0 | 9.4 | 8.5 | 7.3 | 5.8 | 4.1 | 10.3 | 66° |
| extensor_carpi_radialis_longus | 4.9 | 4.9 | 4.9 | 5.1 | 9.8 | 14.4 | 18.6 | 22.4 | 25.6 | 28.2 | 30.1 | 31.1 | 31.2 | 30.4 | 31.3 | 116° |
| triceps_long | -22.1 | -22.2 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | 120° |
| triceps_lateral | -21.6 | -21.3 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | 120° |
| triceps_medial | -18.4 | -18.0 | -18.0 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | 120° |

## Elbow flexion moment arms (mm), forearm pronation 60°

Other joints at zero. Positive flexes the elbow.

| muscle | 0° | 10° | 20° | 30° | 40° | 50° | 60° | 70° | 80° | 90° | 100° | 110° | 120° | 130° | peak (20–120°) | at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| biceps_long | 15.4 | 15.4 | 15.4 | 15.4 | 19.9 | 26.3 | 32.2 | 37.4 | 41.7 | 45.0 | 47.2 | 48.0 | 47.5 | 45.3 | 48.1 | 111° |
| biceps_short | 15.4 | 15.4 | 15.4 | 17.1 | 23.7 | 29.8 | 35.3 | 40.0 | 43.7 | 46.4 | 47.9 | 47.9 | 46.4 | 43.3 | 48.1 | 105° |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 17.4 | 20.3 | 23.0 | 25.2 | 26.8 | 27.9 | 28.2 | 27.7 | 26.1 | 28.2 | 109° |
| brachioradialis | 12.7 | 12.7 | 13.9 | 20.7 | 27.2 | 33.2 | 38.5 | 43.0 | 46.5 | 48.9 | 49.9 | 49.5 | 47.5 | 43.7 | 50.0 | 102° |
| pronator_teres | 10.5 | 10.5 | 10.5 | 10.5 | 10.5 | 10.6 | 10.7 | 10.4 | 9.7 | 8.8 | 7.5 | 5.9 | 4.2 | 2.2 | 10.7 | 56° |
| extensor_carpi_radialis_longus | 4.8 | 4.8 | 4.8 | 7.3 | 11.8 | 16.0 | 19.8 | 23.2 | 26.0 | 28.1 | 29.4 | 29.9 | 29.5 | 28.2 | 29.9 | 111° |
| triceps_long | -22.1 | -22.2 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | -21.8 | 120° |
| triceps_lateral | -21.6 | -21.3 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | -21.2 | 120° |
| triceps_medial | -18.4 | -18.0 | -18.0 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | -18.1 | 120° |
