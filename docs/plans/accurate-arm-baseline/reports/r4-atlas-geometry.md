# R4 — Right-upper-limb atlas geometry (BodyParts3D)

Research task R4 of the accurate-arm-baseline plan. Acquired 2026-11-14 UTC (2026-11-13 local). Everything described here is under `models/_staging/atlas/`; apart from this report, the task wrote nothing else in the repository.

## Outcome

- **278 mesh files downloaded, none failed.** 138 from the current release 4.0 (99 % polygon reduction, 28.4 MB) and 140 from the older release 3.0 at 95 % reduction (210.9 MB), which is the highest-detail version the official archive distributes.
- **The atlas has every requested bone and every requested muscle except one.** Latissimus dorsi is missing from release 4.0 and exists only in release 3.0. Palmaris brevis is in neither.
- **The atlas has no ligament, no articular cartilage, no labrum, no articular disc, no joint capsule, no separate tendon, no aponeurosis, no extensor retinaculum and no nerve of the upper limb**, in any release. The only non-bone, non-muscle tissue is the forearm interosseous membrane and the wrist flexor retinaculum. This confirms issue I1.
- **Licence: release 4.0 is usable.** It is CC BY 4.0 and derived meshes may be redistributed in the Apache-2.0 repository as attributed third-party data that stays CC BY 4.0. **Release 3.0 is unresolved**: its own README still states CC BY-SA 2.1 Japan, so do not publish anything derived from it until the licensor confirms.
- **The meshes are sealed but not simulation-ready.** After merging duplicate vertices 137 of 138 release-4.0 surfaces are closed manifolds, but they are coarse (mean edge about 3 mm, up to 8.8 mm), carry 562 specks of decimation debris, fuse each tendon into its muscle surface, and interpenetrate their neighbours widely (see [Interpenetration](#interpenetration)).
- **Specimen size:** stature 1.72 m; humerus 0.310 m, radius 0.238 m, ulna 0.255 m. The humerus is short for that stature.

## Sources and identity

BodyParts3D is published by the Database Center for Life Science through the NBDC Life Science Database Archive. All files came from `https://dbarchive.biosciencedbc.jp/data/bodyparts3d/`.

| Set | Archive | Bytes | Server ETag, date | Identity recorded |
|---|---|---|---|---|
| Release 4.0, IS-A tree, 99 % | `20130619/isa_BP3D_4.0_obj_99.zip` | 142,903,898 | `"8848a5a-4dd48ec9df000"`, 2013-05-22 | SHA-256 of the whole archive `40665852c49f218326590e204db91064a1ecfc3c6f8cbd7bbbcaac62c7cd409e`; central-directory SHA-256 `edde15c7…bcde96b` |
| Release 4.0, PART-OF tree, 99 % | `20130619/partof_BP3D_4.0_obj_99.zip` | 64,888,505 | `"3de1eb9-4dd48e9fe8d00"`, 2013-05-22 | SHA-256 of the whole archive `9fbc713fffeee924a5a657d9813d84d7eb957bded63adb854931dd5e3eb61c97` |
| Release 3.0, 95 % | `20110915/BodyParts3D_3.0_obj_95.zip` | 547,270,545 | recorded in `audit/older_release_archive_identity.json` | central-directory SHA-256 only; the whole archive was not downloaded |

Method, the same as the earlier `education/data/elbow-v1` scripts: read the ZIP central directory by byte range, fetch each wanted member by one byte-range request, inflate it, and accept it only when its size and CRC-32 equal the central directory's values. Files are stored byte-for-byte as distributed.

Two checks went beyond the earlier method:

- Both complete release-4.0 archives were also downloaded to a scratch directory outside the repository (not kept). All 2,234 and 1,258 members pass CRC, the central directories equal the range-fetched ones, and all 138 range-fetched files equal the members of the complete archive (`audit/full_archive_verification.json`). The earlier package could not state a whole-archive hash; it is now pinned.
- The PART-OF archive is a subset of the IS-A archive (1,258 of 2,234 element ids). For the 83 selected elements that are in both, the geometry lines are identical; only the comment header differs. The other 55 selected elements, which include most arm and forearm muscles and the interosseous membrane, exist only in the IS-A archive. So the IS-A archive is the single source.

The `LATEST/` path used before reports the same length and ETag as the dated `20130619/` path used here.

## Is there a higher-resolution release?

Yes, with conditions.

| Release | Date | Reductions offered | Right upper limb content |
|---|---|---|---|
| 4.0 | 2013-05-16 | 99 % only | all bones; all requested muscles except latissimus dorsi |
| 3.0 | 2011-06-20 | 95 % and 99 % | all bones; all requested muscles including latissimus dorsi |
| 2.0 | 2010-04-28 | 95 % and 99 % | not examined beyond its index |

The release-3.0 README states that the 95 % files have five times the triangles of the 99 % files. Measured against the release-4.0 files the ratio is about 4.3 for bones and about 15 to 20 for arm and shoulder muscles (median over all 138 compared elements 4.6): humerus 16,268 against 3,784 triangles.

Release 3.0 is not simply a denser copy of release 4.0. The release-4.0 note says the skeleton was altered to make room for the torso organs and that many parts were shifted. A rigid fit of each release-4.0 mesh onto its release-3.0 counterpart (`release3_to_release4_registration.json`) shows:

- **Humerus, radius, ulna, all 27 hand bones, the interosseous membrane and the flexor retinaculum are the same shapes**, moved by a pure translation of (+0.66, −3.70, −10.30) mm from release 3.0 to release 4.0, with residuals of 0.3 mm or less. The dense release-3.0 versions of these can be placed in release-4.0 coordinates exactly.
- **Clavicle and scapula were re-posed** (rotated 5.8° and 4.5°), and the sternum, ribs and vertebrae moved by 11 to 22 mm.
- **Most muscles were reshaped to follow.** Only 57 of 138 elements pass the same-shape rule (residual RMS under 0.5 mm and 95th percentile under 1 mm). Arm muscles differ by about 1 mm RMS and up to 11 mm locally; shoulder and scapular muscles by 1 to 4 mm RMS and up to 22 mm.

The consequence: the two sets cannot be mixed muscle by muscle. Either use release 4.0 throughout (coarse, complete licence clarity, no latissimus dorsi), or use release 3.0 throughout (dense, self-consistent, has latissimus dorsi, licence unresolved).

The original web site (`lifesciencedb.jp/bp3d`) lists newer model versions up to 5.3 (2018) in its interactive viewer and advertises an OBJ download for selected parts. That route was not used: it is a session-based web application rather than a published archive, an automated attempt to follow it was stopped by the permission system, and the site's licence page still states CC BY-SA 2.1 Japan. Whether it yields unreduced meshes is therefore **not established**. A person can check it in a browser in a few minutes.

## Presence and absence

File ids are element ids for release 4.0 (`FJ…`) and concept ids for release 3.0 (`FMA…`, or the atlas's own `BP…`). The complete per-file list with concept ids and names is in `bodyparts3d/manifest.json`; the list is declared in `scripts/selection.py`.

The list was checked two ways. By name, against the comment header of every one of the 2,234 release-4.0 elements. Spatially, by listing every release-4.0 element whose bounding box lies in the right arm and shoulder region: 163 elements, of which 85 are selected, 77 are blood vessels, and one is a hip muscle (tensor fasciae latae) whose box reaches the level of the hanging hand. Nothing in the region is unaccounted for. The other 53 selected elements (thorax, vertebrae, and the muscles that run to the trunk) lie outside that box and were found by name.

### Bones

| Structure | Required? | Release 4.0 | Release 3.0 |
|---|---|---|---|
| clavicle | required | FJ3362 | FMA13322 |
| scapula | required | FJ3384 | FMA13395 |
| humerus | required | FJ3368 | FMA23130 |
| radius | required | FJ3349 | FMA23464 |
| ulna | required | FJ3391 | FMA23467 |
| eight carpals (scaphoid, lunate, triquetral, pisiform, trapezium, trapezoid, capitate, hamate) | required | FJ3383, FJ3374, FJ3390, FJ3382, FJ3388, FJ3389, FJ3361, FJ3367 | FMA24435, 24437, 24439, 24441, 24443, 23725, 24446, 24448 |
| five metacarpals | required | FJ3350, FJ3352, FJ3354, FJ3356, FJ3358 | FMA24464, 24466, 24468, 24470, 24472 |
| fourteen phalanges | required | FJ3327, 3322, 3325, 3326, 3323 (proximal); FJ3303, 3306, 3292, 3304 (middle); FJ3198, 3193, 3196, 3197, 3194 (distal) | FMA24450 to FMA24463 |
| sternum | required | manubrium FJ3290; body FJ3178; xiphoid process FJ3153 | FMA7486; FMA7487; FMA7488 |
| right ribs 1 to 12 | optional | FJ3334, 3336, 3338, 3340, 3342, 3344, 3346, 3347, 3348, 3330, 3331, 3332 | FMA7857, 7882, 7909, 7957, 8066, 8175, 8229, 8283, 8364, 8445, 8531, 8533 |
| right costal cartilages 1 to 7 | optional | FJ3333, 3335, 3337, 3339, 3341, 3343, 3345 | FMA7875, 7886, 7913, 7976, 8070, 8194, 8248 |
| right costal cartilage 8 to 10 (one fused piece) | optional | **absent** | BP28 |
| cervical vertebrae 1 to 7 | optional | FJ3176, 3177, 3161, 3164, 3167, 3170, 3172 | FMA12519 to FMA12525 |
| thoracic vertebrae 1 to 12 | optional | FJ3158, 3160, 3163, 3166, 3169, 3171, 3173, 3174, 3175, 3154, 3155, 3156 | FMA9165, 9187, 9209, 9248, 9922, 9945, 9968, 9991, 10014, 10037, 10059, 10081 |
| sesamoid bones of the hand | — | **absent** | **absent** |

The sternum is marked required because pectoralis major needs it; say so if it should move to the optional group. Lumbar vertebrae, sacrum, hip bone and occipital bone (the remaining origins of latissimus dorsi and trapezius) exist in the atlas and were **not** downloaded because they were not asked for.

### Muscles

| Muscle | Required? | Release 4.0 | Release 3.0 |
|---|---|---|---|
| deltoid | required | clavicular FJ1468; acromial FJ1467; spinal FJ1513 | FMA34680; FMA34682; FMA34684 |
| supraspinatus | required | FJ1506 | FMA32544 |
| infraspinatus | required | FJ1500 | FMA32547 |
| teres minor | required | FJ1508 | FMA32553 |
| teres major | required | FJ1507 | FMA32551 |
| subscapularis | required | FJ1504 | FMA13414 |
| pectoralis major | required | clavicular FJ1447; sternocostal FJ1464; abdominal FJ1446 | FMA34690; FMA79979; FMA45874 |
| pectoralis minor | required | FJ1456 | FMA13375 |
| **latissimus dorsi** | required | **absent** | FMA13358 |
| coracobrachialis | required | FJ1488 | FMA37665 |
| biceps brachii | required | long head FJ1478; short head FJ1512 | FMA37686; FMA37684 |
| brachialis | required | FJ1486 | FMA37668 |
| triceps brachii | required | long FJ1479; lateral FJ1477; medial FJ1480 | FMA37699; FMA37697; FMA37695 |
| anconeus | required | FJ1485 | FMA37705 |
| brachioradialis | required | FJ1487 | FMA38486 |
| pronator teres | required | humeral head FJ1474; ulnar head FJ1516 | FMA38560; FMA38562 |
| pronator quadratus | required | FJ1503 | FMA38454 |
| supinator | required | FJ1505 | FMA38513 |
| flexor carpi radialis | required | FJ1496 | FMA38460 |
| flexor carpi ulnaris | required | humeral head FJ1473; ulnar head FJ1518 | FMA38617; FMA38619 |
| palmaris longus | required | FJ1502 | FMA38463 |
| flexor digitorum superficialis | required | humero-ulnar head FJ1475; radial head FJ1499 | FMA38638; FMA38640 |
| flexor digitorum profundus | required | FJ1497 | FMA38479 |
| flexor pollicis longus | required | FJ1498 | FMA38482 |
| extensor carpi radialis longus | required | FJ1490 | FMA38495 |
| extensor carpi radialis brevis | required | FJ1489 | FMA38498 |
| extensor carpi ulnaris | required | humeral head FJ1472; ulnar head FJ1517 | BP45; BP47 |
| extensor digitorum | required | FJ1492 | FMA38501 |
| extensor digiti minimi | required | FJ1491 | FMA38504 |
| extensor indicis | required | FJ1493 | FMA38525 |
| extensor pollicis longus | required | FJ1495 | FMA38522 |
| extensor pollicis brevis | required | FJ1494 | FMA38519 |
| abductor pollicis longus | required | FJ1484 | FMA38516 |
| abductor pollicis brevis | optional | FJ1483 | FMA37386 |
| flexor pollicis brevis | optional | superficial head FJ1514; deep head FJ1469 | FMA65198; FMA46110 |
| opponens pollicis | optional | FJ1501 | FMA37390 |
| adductor pollicis | optional | oblique head FJ1481; transverse head FJ1515 | FMA46121; FMA46123 |
| abductor digiti minimi | optional | FJ1466 | FMA37396 |
| flexor digiti minimi brevis | optional | FJ1470 | FMA37398 |
| opponens digiti minimi | optional | FJ1482 | FMA37400 |
| lumbricals (all four in one file) | optional | FJ1510 | FMA42398 |
| dorsal interossei (all four in one file) | optional | FJ1509 | FMA42404 |
| palmar interossei (all in one file) | optional | FJ1511 | FMA42402 |
| palmaris brevis | — | **absent** | **absent** |
| trapezius | optional | descending FJ1521; transverse FJ1554; ascending FJ1520 | FMA33586; FMA33584; FMA33581 |
| rhomboid major | optional | FJ1536 | FMA13381 |
| rhomboid minor | optional | FJ1537 | FMA13383 |
| levator scapulae | optional | FJ1532 | FMA32540 |
| serratus anterior | optional | FJ1459 | FMA13398 |
| subclavius | optional | FJ1460 | FMA13412 |

Three labelling points in release 4.0:

- **FJ1469 is mislabelled.** Its header and the index call it "Left flexor pollicis brevis", but it lies on the right side (x from −301 to −256 mm); the mirrored file FJ1469M carries the "right" label and lies on the left. It matches release 3.0's "deep head of right flexor pollicis brevis" to 0.2 mm.
- **The two heads of flexor digitorum superficialis and of extensor carpi ulnaris share one name each** in release 4.0. Which file is which head was settled by matching against release 3.0, where they are named separately.
- Left-side muscles in release 4.0 are mirror copies of the right (`…M` files), so the right limb is the modelled one.

### Other tissue

| Structure | Release 4.0 | Release 3.0 |
|---|---|---|
| interosseous membrane of forearm | FJ1476 | FMA23707 |
| flexor retinaculum of wrist | FJ1471 | FMA40120 |

Everything below is **absent from every official release** (releases 3.0 and 4.0 were searched by element name):

| Kind | Absent structures |
|---|---|
| Tendon | every upper-limb tendon as a separate element (biceps long, short and distal tendons, triceps tendon, rotator-cuff tendons, all wrist and digital flexor and extensor tendons). Tendon exists only as the thin ends of muscle surfaces. |
| Aponeurosis | bicipital aponeurosis, triceps aponeurosis, palmar aponeurosis, extensor expansions of the fingers |
| Retinaculum | extensor retinaculum of the wrist |
| Ligament, shoulder girdle | sternoclavicular and interclavicular, costoclavicular, acromioclavicular, coracoclavicular (conoid, trapezoid), coracoacromial, superior transverse scapular |
| Ligament, shoulder | superior, middle and inferior glenohumeral, coracohumeral, transverse humeral |
| Ligament, elbow and forearm | ulnar collateral, radial collateral and lateral ulnar collateral, annular, quadrate, oblique cord |
| Ligament, wrist and hand | distal radio-ulnar, palmar and dorsal radiocarpal and ulnocarpal, wrist collaterals, intercarpal, carpometacarpal, intermetacarpal, finger collaterals and palmar plates, flexor-sheath pulleys |
| Capsule | every joint capsule of the limb |
| Cartilage | articular cartilage of every upper-limb joint surface. The only cartilage in the atlas near the limb is costal. |
| Labrum | glenoid labrum |
| Disc | sternoclavicular, acromioclavicular and distal radio-ulnar (triangular fibrocartilage) discs |
| Bursa, sheath, fascia | all bursae, synovial sheaths, deep fascia and intermuscular septa |
| Nerve | every upper-limb nerve and the brachial plexus (the atlas has only cranial nerves) |
| Skin, fat | no separate skin or fat of the limb; one whole-body skin surface exists (FJ2810, not downloaded) |

Present in the atlas but outside this task and not downloaded: the arteries and veins of the right upper limb (about 70 elements).

## Download summary

| Set | Files | Bytes | Vertices | Triangles |
|---|---|---|---|---|
| Release 4.0 (`original/release4.0_isa_obj99/`) | 138 | 28,389,749 | 258,223 | 389,666 |
| Release 3.0 at 95 % (`original/release3.0_obj95/`) | 140 | 210,870,938 | 1,747,387 | 2,918,172 |
| **Total** | **278** | **239,260,687** | | |

| Set | Required | Optional |
|---|---|---|
| Release 4.0 | 80 files (35 bone, 43 muscle, 2 other), 11.8 MB | 58 files (31 bone, 20 muscle, 7 costal cartilage), 16.6 MB |
| Release 3.0 | 81 files (35 bone, 44 muscle, 2 other), 129.6 MB | 59 files (31 bone, 20 muscle, 8 costal cartilage), 81.3 MB |

Release 3.0 has two files more than release 4.0: latissimus dorsi and the fused costal cartilage 8 to 10. Per file, `manifest.json` gives file id, concept id and name, group, required or optional, byte size, SHA-256, ZIP CRC-32, vertex and triangle counts, bounding box in millimetres and metres, source archive and download time.

Network use: 8.6 MB of byte ranges for release 4.0, 60.8 MB for release 3.0, about 5 MB of indexes and documents, and 207.8 MB for the one-off complete copies of the two release-4.0 archives (hashed and checked outside the repository, then discarded).

## Licence verdict

Full record: `models/_staging/atlas/bodyparts3d/LICENSE-AND-ATTRIBUTION.md`.

- **Release 4.0: CC BY 4.0.** Stated on the archive's licence page (last updated 2025-02-27) and in the README inside the release-4.0 directory. Required attribution, verbatim: "BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International". Modified and derived meshes may be redistributed in the Apache-2.0 repository provided they stay marked as CC BY 4.0 third-party data, carry that attribution, a link to the licence, and a statement of what was changed. They do not become Apache-2.0.
- **Release 3.0: unresolved.** The archive-level licence page covers "this database", but the README in the release-3.0 directory still says CC BY-SA 2.1 Japan and requires derivatives to carry that licence. Until the licensor answers, treat release 3.0 as share-alike and keep it out of anything published. This matters most for latissimus dorsi. *Decided by the owner, 2026-11-16 (issue I48): release 3.0 is not used, is treated as CC BY-SA 2.1 Japan, and is kept only in the git-ignored `local/bodyparts3d-release3/`; it was removed from the branch's history.*
- The comment header inside every OBJ file still names CC BY-SA 2.1 Japan. The release-4.0 headers cite the archive licence page as their authority, and that page is now CC BY 4.0. The files are stored untouched.
- This is a provenance finding, not legal advice. The decision belongs to the repository owner.

## Mesh quality

Per-element numbers: `bodyparts3d/quality.csv` (278 rows, SI units). Extra detail per element: `audit/quality_details.json`; debris census: `audit/component_census.json`.

Every topological number is measured after merging vertices with identical coordinates. The files repeat a vertex wherever its normal differs (24 % of release-4.0 vertices are such repeats), so the raw files look full of open edges; merged, they are not.

| Measure | Release 4.0 (138) | Release 3.0 at 95 % (140) |
|---|---|---|
| Closed manifold after merging | 137 | 137 |
| Open (boundary) edges | 0 in every file | 0 in every file |
| Files with non-manifold edges | 1: trapezius descending part (4 edges) | 3: latissimus dorsi (32 edges, 29 pinch vertices), rhomboid minor (4), pectoralis minor (3) |
| Inconsistently oriented | the same files | the same files |
| Duplicate vertices | 62,571 of 258,223 | 287,482 of 1,747,387 |
| Zero-area triangles | 0 | 2 |
| Files with coincident back-to-back triangle pairs | 52 | 43 |
| Files with more than one connected piece | 52 | 47 |
| Debris pieces (volume under 0.01 cm³) | 562 pieces, 2,650 triangles | 600 pieces, 4,938 triangles |
| Mean edge length, median over files | 2.89 mm (1.56 to 8.75 mm) | 1.22 mm (0.71 to 3.61 mm) |
| Shortest edge, median over files | 0.10 mm; smallest 0.0013 mm | 0.034 mm; smallest 0.0014 mm |
| Files with an edge under 0.01 mm | 35 | 45 |

The worst problems, in order of how much repair they need:

1. **Tendon is fused into muscle.** Not a mesh defect, but the largest gap for the model: see the next section.
2. **Interpenetration in the atlas pose** is widespread: see [Interpenetration](#interpenetration).
3. **Coarseness of release 4.0.** The radius has 672 triangles and a mean edge of 7.6 mm; the ulna 834 and 6.8 mm; arm muscles 800 to 2,600 triangles. Articular surfaces are faceted at the scale of cartilage thickness. Decimation kept detail at bone ends (45 % of humerus vertices are in the proximal 17 %), which helps landmark fitting but leaves shafts very sparse.
4. **Decimation debris.** Almost every extra piece is a speck: a back-to-back pair of triangles or a 4 to 8 triangle sliver with zero volume, lying on or just outside the surface. Extensor carpi ulnaris (humeral head) has 59 of them, pronator quadratus 30, spinal deltoid 19, pectoralis minor 17. They are harmless to look at and fatal to a tetrahedral mesher; delete every piece under 0.01 cm³.
5. **Internal voids.** The sternocostal part of pectoralis major contains an inside-out shell of 804 triangles enclosing 4.0 cm³ (about 97 × 57 × 27 mm). Smaller voids sit in flexor digitorum profundus (0.011 cm³) and the ascending trapezius (0.047 cm³). The enclosed-volume column is net of these.
6. **Several muscles in one file.** Lumbricals (4 bodies), dorsal interossei (4) and palmar interossei (3) are each one element and must be split.
7. **Non-manifold edges** in the descending trapezius (release 4.0) and in latissimus dorsi, rhomboid minor and pectoralis minor (release 3.0). Latissimus dorsi is the worst single file: three bodies (the largest holds 61 % of the triangles; the others enclose 128 cm³ and 13 cm³) with 32 non-manifold edges.
8. **Near-zero edges.** A quarter of the release-4.0 files and a third of the release-3.0 files contain an edge shorter than 0.01 mm, which will produce degenerate elements unless collapsed.

Enclosed volume and surface area are in `quality.csv`. For muscles the computed volume equals the volume printed in the file header to four figures; for bones it differs by up to a few per cent, which suggests the header volume was taken before polygon reduction.

### Does a muscle surface include its tendon?

**This column is a judgement from shape, not an atlas label.** The atlas does not mark tendon. Rule: cut the closed surface perpendicular to its longest principal axis at 80 stations and measure true cross-sectional area; a "thin run" is the longest contiguous stretch, in the origin half or the insertion half, where the area is below 10 % of the peak. "Yes" means a thin run of at least 20 mm, "short" 8 to 20 mm, "no" under 8 mm. For forearm muscles, reaching more than 20 mm past the radial styloid tip also counts as "yes", because those bellies end above the wrist. The rule says little about sheet-shaped muscles (pectoralis major, trapezius, subscapularis, serratus anterior), whose attachments are aponeurotic, and nothing reliable about the three hand files that hold several muscles each.

Findings for release 4.0:

- **Every forearm muscle whose tendon crosses the wrist includes that tendon** in the same closed surface, down to its insertion: flexor digitorum profundus reaches 140 mm past the radial styloid, extensor indicis 137 mm, flexor digitorum superficialis 130 mm, extensor digitorum 128 mm, extensor digiti minimi 81 mm, palmaris longus and extensor pollicis longus 73 mm, flexor pollicis longus 71 mm.
- **Both biceps heads include their tendons**: the long head is 352 mm long with thin runs of 84 mm (origin side) and 75 mm (insertion side); the short head 272 mm with 75 mm and 20 mm.
- **Brachioradialis** includes a 96 mm distal tendon; **the wrist flexors and extensors** include 30 to 120 mm.
- **Triceps, brachialis, deltoid, the rotator cuff, coracobrachialis and anconeus** taper only 6 to 20 mm at their ends ("short"): the surface runs as muscle-shaped tissue to the bone, with the tendon neither separated nor clearly drawn. Lateral triceps is the exception with a 36 mm run.
- **Intrinsic hand muscles** show no tendon region.

| Muscle (release 4.0) | File | Triangles | Volume cm³ | Long-axis length mm | Peak section mm² | Thin run origin / insertion mm | Past wrist mm | Includes tendon? |
|---|---|---|---|---|---|---|---|---|
| biceps brachii, long head | FJ1478 | 1,426 | 95.5 | 352 | 788 | 84 / 75 | | yes |
| biceps brachii, short head | FJ1512 | 1,856 | 74.0 | 272 | 647 | 75 / 20 | | yes |
| brachialis | FJ1486 | 1,746 | 76.7 | 226 | 702 | 20 / 14 | | short |
| triceps, long head | FJ1479 | 1,588 | 133.2 | 271 | 966 | 14 / 14 | | short |
| triceps, lateral head | FJ1477 | 2,606 | 129.9 | 258 | 992 | 13 / 36 | | yes |
| triceps, medial head | FJ1480 | 832 | 64.1 | 229 | 480 | 17 / 6 | | short |
| anconeus | FJ1485 | 1,278 | 7.5 | 103 | 144 | 6 / 10 | | short |
| brachioradialis | FJ1487 | 4,874 | 79.1 | 350 | 627 | 26 / 96 | 0 | yes |
| pronator teres, humeral head | FJ1474 | 1,846 | 12.1 | 163 | 147 | 4 / 25 | 0 | yes |
| pronator teres, ulnar head | FJ1516 | 1,040 | 4.9 | 107 | 79 | 1 / 7 | 0 | no |
| pronator quadratus | FJ1503 | 1,838 | 6.6 | 66 | 177 | 8 / 3 | 0 | no |
| supinator | FJ1505 | 3,110 | 11.3 | 126 | 213 | 6 / 21 | 0 | yes |
| flexor carpi radialis | FJ1496 | 1,148 | 22.0 | 295 | 156 | 7 / 59 | 25 | yes |
| flexor carpi ulnaris, humeral head | FJ1473 | 2,656 | 26.1 | 279 | 204 | 7 / 42 | 24 | yes |
| flexor carpi ulnaris, ulnar head | FJ1518 | 1,538 | 20.3 | 223 | 211 | 3 / 39 | 0 | yes |
| palmaris longus | FJ1502 | 4,968 | 15.7 | 340 | 109 | 4 / 89 | 73 | yes |
| flexor digitorum superficialis, humero-ulnar head | FJ1475 | 8,698 | 47.7 | 402 | 369 | 10 / 171 | 130 | yes |
| flexor digitorum superficialis, radial head | FJ1499 | 866 | 16.8 | 187 | 173 | 7 / 21 | 0 | yes |
| flexor digitorum profundus | FJ1497 | 4,838 | 54.0 | 375 | 488 | 19 / 188 | 140 | yes |
| flexor pollicis longus | FJ1498 | 1,442 | 5.4 | 253 | 66 | 6 / 127 | 71 | yes |
| extensor carpi radialis longus | FJ1490 | 2,474 | 25.3 | 333 | 223 | 13 / 121 | 27 | yes |
| extensor carpi radialis brevis | FJ1489 | 2,098 | 19.8 | 310 | 183 | 12 / 105 | 30 | yes |
| extensor carpi ulnaris, humeral head | FJ1472 | 2,186 | 10.3 | 297 | 106 | 7 / 67 | 35 | yes |
| extensor carpi ulnaris, ulnar head | FJ1517 | 1,208 | 6.3 | 191 | 63 | 2 / 31 | 29 | yes |
| extensor digitorum | FJ1492 | 4,294 | 29.1 | 399 | 183 | 5 / 10 | 128 | yes (past wrist) |
| extensor digiti minimi | FJ1491 | 1,434 | 6.7 | 336 | 43 | 0 / 0 | 81 | yes (past wrist) |
| extensor indicis | FJ1493 | 720 | 3.0 | 227 | 72 | 37 / 114 | 137 | yes |
| extensor pollicis longus | FJ1495 | 1,326 | 5.0 | 238 | 91 | 15 / 119 | 73 | yes |
| extensor pollicis brevis | FJ1494 | 998 | 3.7 | 163 | 80 | 6 / 75 | 47 | yes |
| abductor pollicis longus | FJ1484 | 1,874 | 15.9 | 200 | 223 | 13 / 73 | 17 | yes |
| deltoid, clavicular / acromial / spinal | FJ1468 / FJ1467 / FJ1513 | 2,206 / 1,300 / 1,900 | 55.0 / 93.2 / 170.3 | 172 / 152 / 176 | 494 / 1,012 / 1,747 | 2–11 / 9–19 | | short |
| supraspinatus | FJ1506 | 878 | 33.6 | 144 | 440 | 9 / 2 | | short |
| infraspinatus | FJ1500 | 866 | 106.3 | 175 | 1,212 | 7 / 15 | | short |
| teres minor | FJ1508 | 506 | 32.8 | 141 | 449 | 9 / 14 | | short |
| teres major | FJ1507 | 1,042 | 37.4 | 137 | 460 | 2 / 7 | | no |
| subscapularis | FJ1504 | 2,092 | 46.5 | 167 | 522 | 6 / 10 | | short (sheet) |
| coracobrachialis | FJ1488 | 444 | 21.1 | 169 | 224 | 6 / 9 | | short |
| pectoralis major, clavicular / sternocostal / abdominal | FJ1447 / FJ1464 / FJ1446 | 1,846 / 7,114 / 1,536 | 47.2 / 397.1 / 25.1 | 199 / 222 / 242 | 483 / 3,553 / 234 | 3–5 / 3–42 | | sheet: not judged |
| pectoralis minor | FJ1456 | 9,468 | 37.2 | 170 | 534 | 9 / 23 | | yes |

The remaining rows (intrinsic hand and scapular muscles, and every release-3.0 file) are in `quality.csv`.

## Interpenetration

Tables: `bodyparts3d/interpenetration_release4.0_isa_obj99.csv` (437 rows, one per interpenetrating pair) and `bodyparts3d/joint_gaps.json`. Method: `scripts/analyze_overlap.py`.

For every pair of the 138 release-4.0 elements whose bounding boxes overlap (1,611 pairs), sample points on each surface (its merged vertices and its triangle centroids) were tested against the other surface with the generalised winding number, in both directions. A point counts as inside when the winding number exceeds 0.5 and it lies more than 0.05 mm below the other surface; its depth is its exact distance to that surface. For the 60 deepest pairs the shared volume was estimated from 20,000 random points in the overlap of the two bounding boxes. Sampling only at vertices and centroids can miss a thin crossing between coarse triangles, so the counts are a floor.

**437 of the 1,611 neighbouring pairs interpenetrate.**

| Pair kind | Interpenetrating pairs | Deeper than 1 mm | Deeper than 5 mm |
|---|---|---|---|
| muscle–muscle | 146 | 56 (24 deeper than 2 mm, 11 deeper than 3 mm) | 2 |
| bone–muscle | 204 | 76 | 6 |
| bone–bone | 40 | 6 | 0 |
| muscle with membrane, retinaculum or costal cartilage | 26 | 14 | 4 |
| bone with membrane, retinaculum or costal cartilage | 20 | 4 | 0 |
| costal cartilage with costal cartilage | 1 | 0 | 0 |

Counting only pairs in which both elements are in the required set: 260 pairs, 83 deeper than 1 mm, 46 deeper than 2 mm, 5 deeper than 5 mm.

### Worst muscle–muscle overlaps

| Pair | Max depth | Share of each surface's samples inside the other | Shared volume |
|---|---|---|---|
| spinal deltoid (FJ1513) – lateral head of triceps (FJ1477) | 7.3 mm | 3.1 % / 3.3 % | 3.7 cm³ |
| subscapularis (FJ1504) – serratus anterior (FJ1459) | 5.7 mm | 26.0 % / 9.0 % | **15.8 cm³, 34 % of subscapularis** |
| ascending trapezius (FJ1520) – rhomboid major (FJ1536) | 4.9 mm | 1.1 % / 8.6 % | 2.9 cm³ |
| transverse trapezius (FJ1554) – ascending trapezius (FJ1520) | 4.9 mm | 15.5 % / 3.7 % | 7.1 cm³ |
| long head of triceps (FJ1479) – lateral head of triceps (FJ1477) | 4.7 mm | 10.5 % / 8.5 % | 2.2 cm³ |
| sternocostal pectoralis major (FJ1464) – long head of biceps (FJ1478) | 4.1 mm | 0.7 % / 2.2 % | 0.5 cm³ |
| clavicular deltoid (FJ1468) – coracobrachialis (FJ1488) | 3.9 mm | 0.0 % / 16.2 % | 0.02 cm³ |
| clavicular pectoralis major (FJ1447) – long head of biceps (FJ1478) | 3.7 mm | 2.2 % / 0.9 % | 0.2 cm³ |
| clavicular deltoid (FJ1468) – short head of biceps (FJ1512) | 3.7 mm | 0.2 % / 6.2 % | 0.2 cm³ |
| abdominal pectoralis major (FJ1446) – short head of biceps (FJ1512) | 3.3 mm | 2.7 % / 0.8 % | 0.5 cm³ |
| spinal deltoid (FJ1513) – ascending trapezius (FJ1520) | 3.2 mm | 0.0 % / 0.3 % | 0.07 cm³ |
| brachialis (FJ1486) – ulnar head of pronator teres (FJ1516) | 2.7 mm | 0.8 % / 4.2 % | 0.2 cm³ |
| medial head of triceps (FJ1480) – ulnar head of flexor carpi ulnaris (FJ1518) | 2.7 mm | 5.7 % / 6.0 % | 0.2 cm³ |
| brachialis (FJ1486) – humeral head of pronator teres (FJ1474) | 2.6 mm | 1.9 % / 1.8 % | 0.1 cm³ |
| descending trapezius (FJ1521) – transverse trapezius (FJ1554) | 2.5 mm | 6.3 % / 4.6 % | not estimated |
| anconeus (FJ1485) – ulnar head of flexor carpi ulnaris (FJ1518) | 2.4 mm | 15.6 % / 0.0 % | not estimated |
| two heads of flexor digitorum superficialis (FJ1475, FJ1499) | 2.3 mm | 1.5 % / 10.2 % | not estimated |
| sternocostal pectoralis major (FJ1464) – pectoralis minor (FJ1456) | 2.2 mm | 0.8 % / 9.2 % | not estimated |
| brachialis (FJ1486) – flexor digitorum profundus (FJ1497) | 2.2 mm | 1.7 % / 0.7 % | not estimated |
| teres major (FJ1507) – long head of triceps (FJ1479) | 2.2 mm | 2.6 % / 1.8 % | not estimated |
| lateral head of triceps (FJ1477) – brachioradialis (FJ1487) | 2.2 mm | 1.6 % / 2.0 % | not estimated |
| sternocostal pectoralis major (FJ1464) – abdominal pectoralis major (FJ1446) | 2.1 mm | 1.7 % / 4.8 % | not estimated |

These are the 22 deepest. Among the arm and forearm muscles alone, 72 pairs interpenetrate: 19 deeper than 1 mm and 9 deeper than 2 mm, the deepest being the long and lateral triceps heads (4.7 mm). Brachialis cuts into both pronator teres heads and flexor digitorum profundus. Within the forearm 53 pairs overlap, 8 of them by more than 1 mm and none by more than 2.3 mm. The intrinsic hand muscles add 30 pairs, none deeper than 1.5 mm. None of this is one bad file; it is how the atlas was drawn.

### Worst bone–muscle overlaps

Most of these are attachments drawn sunk into the bone instead of ending on its surface. They still have to be cut back, because a muscle volume inside a bone is not a valid starting state.

| Pair | Max depth | Share of the muscle's samples inside the bone | Shared volume |
|---|---|---|---|
| body of sternum (FJ3178) – sternocostal pectoralis major (FJ1464) | 7.3 mm | 6.9 % (and 15.1 % of the sternum's inside the muscle) | 2.9 cm³ |
| ulna (FJ3391) – medial head of triceps (FJ1480) | 7.0 mm | 14.9 % | 1.4 cm³ |
| clavicle (FJ3362) – clavicular pectoralis major (FJ1447) | 6.3 mm | 19.1 % | 1.5 cm³ |
| humerus (FJ3368) – sternocostal pectoralis major (FJ1464) | 5.7 mm | 2.4 % | 0.4 cm³ |
| clavicle (FJ3362) – descending trapezius (FJ1521) | 5.4 mm | 11.9 % | 1.5 cm³ |
| scapula (FJ3384) – transverse trapezius (FJ1554) | 5.1 mm | 8.8 % | 0.3 cm³ |
| ulna (FJ3391) – ulnar head of flexor carpi ulnaris (FJ1518) | 4.9 mm | 18.9 % | 1.6 cm³ |
| ulna (FJ3391) – long head of triceps (FJ1479) | 4.1 mm | 7.5 % | 0.2 cm³ |
| scapula (FJ3384) – teres minor (FJ1508) | 4.0 mm | 34.2 % | 1.4 cm³ |
| scapula (FJ3384) – infraspinatus (FJ1500) | 3.7 mm | 30.5 % | **10.4 cm³, 14 % of the scapula** |
| scapula (FJ3384) – teres major (FJ1507) | 3.6 mm | 22.9 % | 1.8 cm³ |

The costal cartilages are largely swallowed by the sternocostal part of pectoralis major: 75 % of the volume of cartilage 4, 54 % of cartilage 3 and 45 % of cartilage 5 lie inside the muscle surface, to depths of 5 to 7 mm. Flexor digitorum profundus overlaps the interosseous membrane by 3.5 mm (0.8 cm³, a fifth of the membrane), and the pisiform sits 3.0 mm inside the flexor retinaculum.

### Bone against bone, and joint space

Only one pair of the arm's own bones interpenetrates meaningfully: the clavicle and manubrium at the sternoclavicular joint, by 2.6 mm. Trapezium and first metacarpal overlap by 1.1 mm, carpals and finger joints by under 1 mm, and ribs with their vertebrae by up to 1.9 mm.

The atlas has no cartilage, so the gap between bone surfaces is the room left for a constructed cartilage layer:

| Joint | Smallest bone-to-bone distance | Note |
|---|---|---|
| Sternoclavicular | 0 (bones interpenetrate 2.6 mm) | no room for disc or cartilage |
| Acromioclavicular | 1.1 mm | |
| Glenohumeral | 0.6 mm | |
| Humero-ulnar | **0.3 mm** | effectively bone on bone |
| Humero-radial | 4.4 mm | |
| Radio-ulnar (closest point, proximal or distal) | 1.4 mm | |
| Radius–scaphoid | 0.5 mm | |
| Radius–lunate | 4.8 mm | |
| Ulna–triquetral | 5.8 mm | the space of the missing articular disc |
| Carpal and finger joints sampled | 0.0 mm | surfaces touch |

### Release 3.0 set, reduced sampling

The same test was run on the denser release-3.0 set as a cross-check, with two economies: the ribs, costal cartilages and vertebrae were left out (101 elements), and at most 400 sample points were tested per directed pair, so the counts are scaled estimates and small overlaps can be missed. Table: `bodyparts3d/interpenetration_release3.0_obj95.csv`.

The picture is the same: 347 of 1,251 neighbouring pairs interpenetrate; 153 are muscle–muscle, of which 57 are deeper than 1 mm, 29 deeper than 2 mm and 4 deeper than 5 mm. The pairs that lead the release-4.0 list lead here too (spinal deltoid with lateral triceps 6.6 mm, subscapularis with serratus anterior 15.5 cm³ shared, the triceps heads 4.1 mm, ulna with medial triceps 7.0 mm). Release 4.0's re-posing did not remove the overlaps.

Latissimus dorsi, which exists only in this set, is the deepest offender: it overlaps teres major by 8.6 mm (8.1 cm³, a fifth of teres major), coracobrachialis by 5.9 mm, the humerus by 4.4 mm and the long head of triceps by 3.4 mm.

**Consequence for stage 4 (issue I1):** a cartilage layer cannot be added as an outward offset at the humero-ulnar, glenohumeral or radiocarpal joints, because there is no space for it. Either the cartilage is carved into the bone surface, or the bones are moved apart and the reference pose redefined.

## Coordinates, landmarks and size

### Coordinate system as documented

From the archive's coordinate diagram (`sources/coordinate_system.png`) and the bounding-box line in every release-4.0 file header:

- unit of length: **millimetre**;
- the body's centre line runs approximately along **z**, with z increasing towards the head;
- **x > 0 is the subject's left**, x < 0 the right, so the right limb has negative x;
- **y > 0 is posterior**, y < 0 anterior;
- the frame is right-handed.

The diagram also says every z value is positive. That is no longer true in release 4.0: 184 elements reach below z = 0 and the sole of the foot is at z = −78 mm. The origin is near the ankles, not on the floor.

Pose, measured from the landmarks below: standing, arm hanging at the side.

- **Shoulder abducted about 10°.** The humerus long axis is 10.2° from vertical (unit vector (0.173, −0.043, 0.984) pointing proximally).
- **Elbow flexed about 12°, not straight.** The line from the humeral head centre to the elbow axis makes 12.2° with the line from the elbow axis to the styloids; the humerus and ulna long axes make 15.5°.
- **Forearm fully supinated.** The line through the two styloid tips is within 8° of the x axis and 16° from the line through the epicondyles; radius and ulna are not crossed (their long axes are 2.3° apart).

Any model that takes this pose as its reference configuration must record these joint angles rather than assume zero.

### Landmarks

Release-4.0 atlas coordinates, in metres. Each landmark was computed independently on the release-4.0 mesh and on the denser release-3.0 mesh and the second carried into release-4.0 coordinates with that bone's rigid registration; the last column is the distance between the two results and is the practical uncertainty. Values and fit details: `bodyparts3d/landmarks.json`; method: `scripts/landmarks.py`.

| Landmark | x | y | z | Spread mm | How computed |
|---|---|---|---|---|---|
| Humeral head centre | −0.16442 | −0.07550 | 1.31472 | 0.8 | Least-squares sphere on the proximal 17 % of the humerus, refitted while discarding points further than 6, 4, 3, 2, 1.5 then 1.0 mm from the sphere. Radius 22.9 mm, 358 points, RMS 0.57 mm; centre moves 0.2 mm if the last tolerance is changed. |
| Medial epicondyle | −0.17772 | −0.06845 | 1.04850 | 0.5 | Extreme point towards the midline along the transverse principal direction of the distal 12 % of the humerus. |
| Lateral epicondyle | −0.24070 | −0.06055 | 1.05519 | 0.6 | Opposite extreme. |
| Capitellum centre | −0.23057 | −0.06753 | 1.04796 | 2.6 | Trimmed sphere on distal articular points 8–40 % of the epicondylar width from the lateral side, anterior-distal half. Radius 10.8 mm (11.3 mm on the dense mesh), 57 points, RMS 0.35 mm. The capitellum is not a clean sphere and this is the least certain landmark. |
| Trochlea centre | −0.20300 | −0.07116 | 1.04208 | 0.7 | Trimmed cylinder with free axis on distal points 48–80 % of the width from the lateral side; centre taken on the axis at mid-band. Radius 12.0 mm, 127 points, RMS 0.46 mm. |
| Olecranon tip | −0.20654 | −0.05702 | 1.05245 | 1.9 | Most proximal ulna vertex along the ulna's long principal axis. |
| Radial head centre | −0.23055 | −0.07134 | 1.02936 | 0.3 | Trimmed circle on the proximal 9 mm of the radius in the plane normal to that band's thinnest direction, placed at mid-height of the band. Radius 10.4 mm, 60 points, RMS 0.45 mm. |
| Radial styloid tip | −0.27744 | −0.11874 | 0.80605 | 0.2 | Most distal radius vertex along its long axis. |
| Ulnar styloid tip | −0.23660 | −0.11322 | 0.80528 | 0.2 | Most distal ulna vertex along its long axis. |
| Humerus, most proximal point | −0.15743 | −0.07784 | 1.33598 | 2.5 | Extreme along the long axis (top of the head). |
| Humerus, most distal point | −0.20045 | −0.06961 | 1.02936 | 1.1 | Extreme along the long axis (trochlea). |

The extreme-point landmarks (olecranon tip, top of the humeral head) move by about 2 mm between the two meshes because the nearest vertex differs; the fitted centres are steadier.

A line through the capitellum and trochlea centres is the usual first estimate of the elbow flexion axis. Here it has unit direction (0.970, −0.128, −0.207) from capitellum to trochlea, the centres are 28.4 mm apart, the line makes 88.2° with the humerus long axis and 5.9° with the line joining the epicondyles. Its direction changes by 2.5° between the two meshes, which follows from the capitellum uncertainty.

Not computed because not asked for: glenoid centre, acromion, coracoid tip, coronoid tip, the wrist and finger joint centres.

### Segment lengths

| Measure | Release 4.0 mesh | Release 3.0 mesh |
|---|---|---|
| Humerus, greatest length along its long axis | 0.3095 m | 0.3098 m |
| Humeral head centre to midpoint of the epicondyles | 0.2669 m | 0.2671 m |
| Humeral head centre to midpoint of the capitellum–trochlea line | 0.2748 m | 0.2745 m |
| Epicondylar width | 0.0638 m | 0.0639 m |
| Humeral head diameter (fitted sphere) | 0.0459 m | 0.0458 m |
| Radius, greatest length along its long axis | 0.2376 m | 0.2383 m |
| Radial head centre to radial styloid tip | 0.2331 m | 0.2332 m |
| Radial head diameter (fitted circle) | 0.0209 m | 0.0212 m |
| Ulna, greatest length along its long axis (olecranon tip to styloid tip) | 0.2552 m | 0.2557 m |
| Midpoint of the capitellum–trochlea line to midpoint of the two styloid tips | 0.2471 m | 0.2473 m |

For scale: the whole-body skin surface spans z = −0.0781 m (sole) to 1.6414 m (top of the head), so **stature is 1.7195 m** (header of element FJ2810, read without downloading the mesh; `audit/release4_reference_headers.json`). The foot is flat, so this is a standing height.

Ratios to stature: humerus length 0.180, radius 0.138, ulna 0.148, head-centre-to-elbow-axis 0.160, elbow-axis-to-styloids 0.144.

Two comparisons with published tables, **quoted from memory and to be checked against the sources by task R1 before use**:

- Segment proportions attributed to Drillis and Contini (as reproduced in Winter's *Biomechanics and Motor Control of Human Movement*) give upper arm 0.186 and forearm 0.146 of stature. The atlas forearm (0.144) agrees; the atlas upper arm (0.160) is 14 % shorter.
- The Trotter and Gleser (1952) stature equations for white males would predict about 1.66 m from this humerus and about 1.69 m from the radius or the ulna, against the actual 1.72 m.

Both point the same way: **the forearm is in proportion and the humerus is short for the stature.** The humerus is unchanged between releases 3.0 and 4.0, so this is a property of the specimen, not of the re-posing.

## What failed or was not done

| Item | State | What is needed |
|---|---|---|
| Meshes from the original web site's newer model versions | Not obtained. The route is a session-based web application; an automated attempt was stopped by the permission system and was not pursued. | A person checks in a browser whether its OBJ download gives less-reduced files, and under which licence. |
| Licence of release 3.0 | Treated as CC BY-SA 2.1 Japan (the release's README); the archive page says CC BY 4.0. | Decided 2026-11-16 (I48): not used, kept only locally, removed from the history; the model uses release 4.0 (CC BY 4.0). |
| Whole-archive hash of release 3.0 | Not computed; the 547 MB archive was not downloaded. Identity rests on URL, length, ETag and central-directory hash. | Download once if a whole-file pin is wanted. |
| Interpenetration of release 3.0 | Done with reduced sampling only (400 points per directed pair; thorax and vertebrae left out). A full run was estimated at several hours on this machine. | Rerun `analyze_overlap.py --release 3` without `--max-samples` if release 3.0 becomes the working set. |
| Self-intersection within one surface | Not tested. | Run a triangle–triangle test during repair. |
| Tendon column | A shape-based judgement, uninformative for sheet muscles. | Tendon boundaries must come from the anatomical literature (task R1), not from the atlas. |
| Capitellum centre | Uncertain to about 2.6 mm. | Refit on a repaired, denser distal humerus, or take the flexion axis from published data. |
| Anthropometric reference values | Quoted from memory. | Verify in R1. |
| First complete download of the IS-A archive | The server closed the connection at 52.8 MB; the transfer was resumed and the finished file verified (all members pass CRC). | Nothing. |

No downloaded file failed its size or CRC check, and no selected element was missing from either archive.

Two notes on reproducibility. The release-4.0 interpenetration table was produced by an earlier revision of `analyze_overlap.py` that split the work per element instead of per pair; the test itself did not change, and the final script reproduces six spot-checked pairs of that table exactly. And the staging directory now holds 239 MB of untracked files, 211 MB of them the licence-unresolved release-3.0 set: decide what to keep before anything is committed.

## Files and how to reproduce

```
models/_staging/atlas/
  bodyparts3d/
    original/release4.0_isa_obj99/   138 OBJ files, unmodified
    original/release3.0_obj95/       140 OBJ files, unmodified
    manifest.json                    per-file provenance, counts and bounds
    selection.json                   the element list and the absence list
    quality.csv                      per-file mesh quality (SI units)
    interpenetration_release4.0_isa_obj99.csv
    interpenetration_release3.0_obj95.csv      (reduced sampling; see above)
    joint_gaps.json
    landmarks.json
    release3_to_release4_registration.json
    LICENSE-AND-ATTRIBUTION.md
    sources/                         index tables, READMEs, release notes, licence pages
    audit/                           ZIP directories, request receipts, download pins, details
  scripts/                           everything needed to repeat the work
```

Run from `models/_staging/atlas/`, in this order. Steps marked (np) need numpy and scipy in a throw-away environment (`uv venv .venv && uv pip install --python .venv/bin/python numpy scipy`); the rest use only the standard library. The environment used here (numpy 2.5.4, scipy 1.18.1) was deleted after the run.

1. `python3 -I -B scripts/fetch_indexes.py` — index tables, documents, ZIP directories of release 4.0
2. `python3 -I -B scripts/fetch_release3_indexes.py` and `scripts/fetch_license_documents.py`
3. `python3 -I -B scripts/selection.py` — writes `selection.json`
4. `python3 -I -B scripts/fetch_elements.py --release 4`, then `--release 3`
5. `python3 -I -B scripts/fetch_reference_headers.py` — stature evidence
6. `python3 -I -B scripts/verify_full_archive.py <directory holding the two complete 4.0 archives>` — optional
7. `python3 -I -B scripts/build_manifest.py`
8. (np) `scripts/analyze_quality.py`, `scripts/compare_releases.py`, `scripts/landmarks.py`
9. (np) `scripts/analyze_overlap.py --release 4 --jobs 12` (about 40 minutes here), `scripts/analyze_overlap.py --release 3 --jobs 11 --max-samples 400 --skip-subgroup "axial origins" --volume-pairs 40 --volume-samples 8000`, and `scripts/joint_gaps.py`
10. `python3 -I -B scripts/make_report_tables.py` — prints the tables used in this report

The scripts write only inside `models/_staging/atlas/bodyparts3d/`. Re-running a fetch skips files already present with the recorded hash.

## For the plan owner

- Issue I1 stands and is wider than recorded: besides ligaments and articular cartilage, the atlas has no labrum, disc, capsule, separate tendon, aponeurosis or extensor retinaculum. All of these must be constructed.
- Latissimus dorsi needs a decision: take it from release 3.0 (licence to be cleared, three-piece non-manifold mesh, and a pose that differs from release 4.0 by 14 to 20 mm around the shoulder) or construct it.
- The free-limb bones can be upgraded to the dense release-3.0 versions by a pure translation, subject to the same licence question.
- Before any meshing: merge duplicate vertices, drop debris pieces, remove the three internal voids, split the three multi-muscle files, cut tendon from muscle, and resolve interpenetration.
