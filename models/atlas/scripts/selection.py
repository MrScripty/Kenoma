#!/usr/bin/env python3
"""Step 2. The curated right-upper-limb element list and the absence list.

This file is the single declared source of *which* atlas elements are fetched.
It was built by reading both official index trees (isa_element_parts.txt and
partof_element_parts.txt) and then checked two ways:

  * by name against every element header in both release-4.0 archives, and
  * spatially: every release-4.0 element whose bounding box lies in the right
    upper-limb region was listed and accounted for (see the report).

Row format (pipe separated):
  release-4.0 file id | release-3.0 file id | structure | group | requirement | subgroup
"-" means the release does not contain that element.

group        bone | muscle | other
requirement  required | optional
Release-4.0 ids are element file ids (FJ...). Release-3.0 files are named by
concept id (FMA... or the atlas's own BP...).

The release-3.0 ids are checked against that release's parts list and
archive directory, which are never committed (issue I48) and are read from the
git-ignored local copy (bp3d_common.RELEASE3_*). Without it those checks are
skipped with a message and release3_index_name is left out of selection.json.

Run:  python3 -I -B scripts/selection.py     (writes bodyparts3d/selection.json)
"""
import json
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402

ROWS = """
# ---- bones: shoulder girdle, arm, forearm ----
FJ3362|FMA13322|clavicle|bone|required|girdle and long bones
FJ3384|FMA13395|scapula|bone|required|girdle and long bones
FJ3368|FMA23130|humerus|bone|required|girdle and long bones
FJ3349|FMA23464|radius|bone|required|girdle and long bones
FJ3391|FMA23467|ulna|bone|required|girdle and long bones
# ---- bones: carpals ----
FJ3383|FMA24435|scaphoid|bone|required|carpals
FJ3374|FMA24437|lunate|bone|required|carpals
FJ3390|FMA24439|triquetral|bone|required|carpals
FJ3382|FMA24441|pisiform|bone|required|carpals
FJ3388|FMA24443|trapezium|bone|required|carpals
FJ3389|FMA23725|trapezoid|bone|required|carpals
FJ3361|FMA24446|capitate|bone|required|carpals
FJ3367|FMA24448|hamate|bone|required|carpals
# ---- bones: metacarpals ----
FJ3350|FMA24464|first metacarpal|bone|required|metacarpals
FJ3352|FMA24466|second metacarpal|bone|required|metacarpals
FJ3354|FMA24468|third metacarpal|bone|required|metacarpals
FJ3356|FMA24470|fourth metacarpal|bone|required|metacarpals
FJ3358|FMA24472|fifth metacarpal|bone|required|metacarpals
# ---- bones: phalanges ----
FJ3327|FMA24450|proximal phalanx of thumb|bone|required|phalanges
FJ3322|FMA24451|proximal phalanx of index finger|bone|required|phalanges
FJ3325|FMA24452|proximal phalanx of middle finger|bone|required|phalanges
FJ3326|FMA24453|proximal phalanx of ring finger|bone|required|phalanges
FJ3323|FMA24454|proximal phalanx of little finger|bone|required|phalanges
FJ3303|FMA24455|middle phalanx of index finger|bone|required|phalanges
FJ3306|FMA24456|middle phalanx of middle finger|bone|required|phalanges
FJ3292|FMA24457|middle phalanx of ring finger|bone|required|phalanges
FJ3304|FMA24458|middle phalanx of little finger|bone|required|phalanges
FJ3198|FMA24459|distal phalanx of thumb|bone|required|phalanges
FJ3193|FMA24460|distal phalanx of index finger|bone|required|phalanges
FJ3196|FMA24461|distal phalanx of middle finger|bone|required|phalanges
FJ3197|FMA24462|distal phalanx of ring finger|bone|required|phalanges
FJ3194|FMA24463|distal phalanx of little finger|bone|required|phalanges
# ---- bones: sternum (origin of pectoralis major) ----
FJ3290|FMA7486|sternum: manubrium|bone|required|sternum
FJ3178|FMA7487|sternum: body|bone|required|sternum
FJ3153|FMA7488|sternum: xiphoid process|bone|required|sternum
# ---- optional axial skeleton: right ribs, costal cartilages, vertebrae ----
FJ3334|FMA7857|right rib 1|bone|optional|axial origins
FJ3336|FMA7882|right rib 2|bone|optional|axial origins
FJ3338|FMA7909|right rib 3|bone|optional|axial origins
FJ3340|FMA7957|right rib 4|bone|optional|axial origins
FJ3342|FMA8066|right rib 5|bone|optional|axial origins
FJ3344|FMA8175|right rib 6|bone|optional|axial origins
FJ3346|FMA8229|right rib 7|bone|optional|axial origins
FJ3347|FMA8283|right rib 8|bone|optional|axial origins
FJ3348|FMA8364|right rib 9|bone|optional|axial origins
FJ3330|FMA8445|right rib 10|bone|optional|axial origins
FJ3331|FMA8531|right rib 11|bone|optional|axial origins
FJ3332|FMA8533|right rib 12|bone|optional|axial origins
FJ3333|FMA7875|right costal cartilage 1|other|optional|axial origins
FJ3335|FMA7886|right costal cartilage 2|other|optional|axial origins
FJ3337|FMA7913|right costal cartilage 3|other|optional|axial origins
FJ3339|FMA7976|right costal cartilage 4|other|optional|axial origins
FJ3341|FMA8070|right costal cartilage 5|other|optional|axial origins
FJ3343|FMA8194|right costal cartilage 6|other|optional|axial origins
FJ3345|FMA8248|right costal cartilage 7|other|optional|axial origins
-|BP28|right costal cartilage (fused 8-10, release 3.0 only)|other|optional|axial origins
FJ3176|FMA12519|cervical vertebra 1 (atlas)|bone|optional|axial origins
FJ3177|FMA12520|cervical vertebra 2 (axis)|bone|optional|axial origins
FJ3161|FMA12521|cervical vertebra 3|bone|optional|axial origins
FJ3164|FMA12522|cervical vertebra 4|bone|optional|axial origins
FJ3167|FMA12523|cervical vertebra 5|bone|optional|axial origins
FJ3170|FMA12524|cervical vertebra 6|bone|optional|axial origins
FJ3172|FMA12525|cervical vertebra 7|bone|optional|axial origins
FJ3158|FMA9165|thoracic vertebra 1|bone|optional|axial origins
FJ3160|FMA9187|thoracic vertebra 2|bone|optional|axial origins
FJ3163|FMA9209|thoracic vertebra 3|bone|optional|axial origins
FJ3166|FMA9248|thoracic vertebra 4|bone|optional|axial origins
FJ3169|FMA9922|thoracic vertebra 5|bone|optional|axial origins
FJ3171|FMA9945|thoracic vertebra 6|bone|optional|axial origins
FJ3173|FMA9968|thoracic vertebra 7|bone|optional|axial origins
FJ3174|FMA9991|thoracic vertebra 8|bone|optional|axial origins
FJ3175|FMA10014|thoracic vertebra 9|bone|optional|axial origins
FJ3154|FMA10037|thoracic vertebra 10|bone|optional|axial origins
FJ3155|FMA10059|thoracic vertebra 11|bone|optional|axial origins
FJ3156|FMA10081|thoracic vertebra 12|bone|optional|axial origins
# ---- muscles crossing the shoulder ----
FJ1468|FMA34680|deltoid: clavicular part|muscle|required|shoulder
FJ1467|FMA34682|deltoid: acromial part|muscle|required|shoulder
FJ1513|FMA34684|deltoid: spinal part|muscle|required|shoulder
FJ1506|FMA32544|supraspinatus|muscle|required|shoulder
FJ1500|FMA32547|infraspinatus|muscle|required|shoulder
FJ1508|FMA32553|teres minor|muscle|required|shoulder
FJ1507|FMA32551|teres major|muscle|required|shoulder
FJ1504|FMA13414|subscapularis|muscle|required|shoulder
FJ1447|FMA34690|pectoralis major: clavicular part|muscle|required|shoulder
FJ1464|FMA79979|pectoralis major: sternocostal part|muscle|required|shoulder
FJ1446|FMA45874|pectoralis major: abdominal part|muscle|required|shoulder
FJ1456|FMA13375|pectoralis minor|muscle|required|shoulder
-|FMA13358|latissimus dorsi|muscle|required|shoulder
FJ1488|FMA37665|coracobrachialis|muscle|required|shoulder
# ---- muscles of the arm ----
FJ1478|FMA37686|biceps brachii: long head|muscle|required|arm
FJ1512|FMA37684|biceps brachii: short head|muscle|required|arm
FJ1486|FMA37668|brachialis|muscle|required|arm
FJ1479|FMA37699|triceps brachii: long head|muscle|required|arm
FJ1477|FMA37697|triceps brachii: lateral head|muscle|required|arm
FJ1480|FMA37695|triceps brachii: medial head|muscle|required|arm
FJ1485|FMA37705|anconeus|muscle|required|arm
# ---- muscles of the forearm ----
FJ1487|FMA38486|brachioradialis|muscle|required|forearm
FJ1474|FMA38560|pronator teres: humeral head|muscle|required|forearm
FJ1516|FMA38562|pronator teres: ulnar head|muscle|required|forearm
FJ1503|FMA38454|pronator quadratus|muscle|required|forearm
FJ1505|FMA38513|supinator|muscle|required|forearm
FJ1496|FMA38460|flexor carpi radialis|muscle|required|forearm
FJ1473|FMA38617|flexor carpi ulnaris: humeral head|muscle|required|forearm
FJ1518|FMA38619|flexor carpi ulnaris: ulnar head|muscle|required|forearm
FJ1502|FMA38463|palmaris longus|muscle|required|forearm
FJ1475|FMA38638|flexor digitorum superficialis: humero-ulnar head|muscle|required|forearm
FJ1499|FMA38640|flexor digitorum superficialis: radial head|muscle|required|forearm
FJ1497|FMA38479|flexor digitorum profundus|muscle|required|forearm
FJ1498|FMA38482|flexor pollicis longus|muscle|required|forearm
FJ1490|FMA38495|extensor carpi radialis longus|muscle|required|forearm
FJ1489|FMA38498|extensor carpi radialis brevis|muscle|required|forearm
FJ1472|BP45|extensor carpi ulnaris: humeral head|muscle|required|forearm
FJ1517|BP47|extensor carpi ulnaris: ulnar head|muscle|required|forearm
FJ1492|FMA38501|extensor digitorum|muscle|required|forearm
FJ1491|FMA38504|extensor digiti minimi|muscle|required|forearm
FJ1493|FMA38525|extensor indicis|muscle|required|forearm
FJ1495|FMA38522|extensor pollicis longus|muscle|required|forearm
FJ1494|FMA38519|extensor pollicis brevis|muscle|required|forearm
FJ1484|FMA38516|abductor pollicis longus|muscle|required|forearm
# ---- optional: intrinsic hand muscles ----
FJ1483|FMA37386|abductor pollicis brevis|muscle|optional|intrinsic hand
FJ1514|FMA65198|flexor pollicis brevis: superficial head|muscle|optional|intrinsic hand
FJ1469|FMA46110|flexor pollicis brevis: deep head|muscle|optional|intrinsic hand
FJ1501|FMA37390|opponens pollicis|muscle|optional|intrinsic hand
FJ1481|FMA46121|adductor pollicis: oblique head|muscle|optional|intrinsic hand
FJ1515|FMA46123|adductor pollicis: transverse head|muscle|optional|intrinsic hand
FJ1466|FMA37396|abductor digiti minimi|muscle|optional|intrinsic hand
FJ1470|FMA37398|flexor digiti minimi brevis|muscle|optional|intrinsic hand
FJ1482|FMA37400|opponens digiti minimi|muscle|optional|intrinsic hand
FJ1510|FMA42398|lumbricals (one element for all four)|muscle|optional|intrinsic hand
FJ1509|FMA42404|dorsal interossei (one element for all four)|muscle|optional|intrinsic hand
FJ1511|FMA42402|palmar interossei (one element for all)|muscle|optional|intrinsic hand
# ---- optional: scapular and girdle muscles ----
FJ1521|FMA33586|trapezius: descending part|muscle|optional|scapular
FJ1554|FMA33584|trapezius: transverse part|muscle|optional|scapular
FJ1520|FMA33581|trapezius: ascending part|muscle|optional|scapular
FJ1536|FMA13381|rhomboid major|muscle|optional|scapular
FJ1537|FMA13383|rhomboid minor|muscle|optional|scapular
FJ1532|FMA32540|levator scapulae|muscle|optional|scapular
FJ1459|FMA13398|serratus anterior|muscle|optional|scapular
FJ1460|FMA13412|subclavius|muscle|optional|scapular
# ---- other tissue present in the atlas ----
FJ1476|FMA23707|interosseous membrane of forearm|other|required|membrane and retinaculum
FJ1471|FMA40120|flexor retinaculum of wrist|other|required|membrane and retinaculum
"""

# The header concept id that release 4.0 prints for each element, where it
# differs from the release-3.0 file id used in the second column above.
R4_CONCEPT_OVERRIDES = {
    'FJ1475': 'FMA38470',   # header: "Right flexor digitorum superficialis"
    'FJ1499': 'FMA38470',   # header: "Right flexor digitorum superficialis"
    'FJ1472': 'FMA38507',   # header: "Right extensor carpi ulnaris"
    'FJ1517': 'FMA38507',   # header: "Right extensor carpi ulnaris"
    'FJ1469': 'FMA37389',   # header: "Left flexor pollicis brevis" (mislabelled, see report)
}

# Structures asked for that the atlas does not provide as an element in ANY
# official release. Checked against all element names of releases 3.0 and 4.0.
ABSENT = [
    ('palmaris brevis', 'muscle', 'intrinsic hand'),
    ('sesamoid bones of the hand', 'bone', 'hand'),
    ('tendons as separate elements (every upper-limb tendon: biceps long and short '
     'head tendons, distal biceps tendon, triceps tendon, rotator-cuff tendons, all '
     'wrist and digital flexor and extensor tendons)', 'tendon', 'whole limb'),
    ('bicipital aponeurosis', 'aponeurosis', 'elbow'),
    ('triceps aponeurosis', 'aponeurosis', 'elbow'),
    ('palmar aponeurosis', 'aponeurosis', 'hand'),
    ('extensor (dorsal digital) expansions', 'aponeurosis', 'hand'),
    ('extensor retinaculum of wrist', 'retinaculum', 'wrist'),
    ('sternoclavicular ligaments and interclavicular ligament', 'ligament', 'shoulder girdle'),
    ('costoclavicular ligament', 'ligament', 'shoulder girdle'),
    ('acromioclavicular ligament', 'ligament', 'shoulder girdle'),
    ('coracoclavicular ligament (conoid and trapezoid parts)', 'ligament', 'shoulder girdle'),
    ('coracoacromial ligament', 'ligament', 'shoulder girdle'),
    ('superior transverse scapular ligament', 'ligament', 'shoulder girdle'),
    ('glenohumeral ligaments (superior, middle, inferior)', 'ligament', 'shoulder'),
    ('coracohumeral ligament', 'ligament', 'shoulder'),
    ('transverse humeral ligament', 'ligament', 'shoulder'),
    ('ulnar (medial) collateral ligament of elbow', 'ligament', 'elbow'),
    ('radial (lateral) collateral ligament of elbow, lateral ulnar collateral ligament',
     'ligament', 'elbow'),
    ('annular ligament of radius', 'ligament', 'elbow'),
    ('quadrate ligament', 'ligament', 'elbow'),
    ('oblique cord', 'ligament', 'forearm'),
    ('distal radio-ulnar ligaments', 'ligament', 'wrist'),
    ('radiocarpal and ulnocarpal ligaments (palmar and dorsal)', 'ligament', 'wrist'),
    ('wrist collateral ligaments', 'ligament', 'wrist'),
    ('intercarpal, carpometacarpal and intermetacarpal ligaments', 'ligament', 'hand'),
    ('metacarpophalangeal and interphalangeal collateral ligaments and palmar plates',
     'ligament', 'hand'),
    ('annular and cruciform pulleys of the digital flexor sheaths', 'ligament', 'hand'),
    ('joint capsules (sternoclavicular, acromioclavicular, glenohumeral, elbow, '
     'radio-ulnar, wrist, carpal, finger)', 'capsule', 'whole limb'),
    ('articular cartilage of any upper-limb joint surface', 'cartilage', 'whole limb'),
    ('glenoid labrum', 'labrum', 'shoulder'),
    ('articular disc of sternoclavicular joint', 'disc', 'shoulder girdle'),
    ('articular disc of acromioclavicular joint', 'disc', 'shoulder girdle'),
    ('articular disc of distal radio-ulnar joint (triangular fibrocartilage)', 'disc', 'wrist'),
    ('bursae (subacromial, subdeltoid, olecranon, bicipitoradial)', 'bursa', 'whole limb'),
    ('synovial tendon sheaths', 'sheath', 'whole limb'),
    ('deep fascia and intermuscular septa of arm and forearm', 'fascia', 'whole limb'),
    ('nerves of the upper limb and brachial plexus', 'nerve', 'whole limb'),
    ('skin or fat of the right upper limb as its own element (only one whole-body skin '
     'surface exists, FJ2810)', 'integument', 'whole limb'),
]

# Present only in the older release 3.0, missing from release 4.0.
ONLY_IN_RELEASE_3 = ['latissimus dorsi',
                     'right costal cartilage (fused 8-10, release 3.0 only)']


def parse_rows():
    rows = []
    for line in ROWS.strip().splitlines():
        line = line.strip()
        if not line or line.startswith('#'):
            continue
        r4, r3, structure, group, requirement, subgroup = [x.strip() for x in line.split('|')]
        rows.append({'release4_file_id': None if r4 == '-' else r4,
                     'release3_file_id': None if r3 == '-' else r3,
                     'structure': structure, 'group': group,
                     'requirement': requirement, 'subgroup': subgroup})
    return rows


def main():
    rows = parse_rows()
    # ---- check release 4.0 ids against the official is-a index ----
    _header, table = c.read_table(c.SOURCES / 'isa_element_parts.txt')
    by_file, concept_size = {}, {}
    for concept, name, file_id in table:
        by_file.setdefault(file_id, []).append((concept, name))
        concept_size[concept] = concept_size.get(concept, 0) + 1
    partof_files = {r[2] for r in c.read_table(c.SOURCES / 'partof_element_parts.txt')[1]}
    isa_entries = {e['filename'].rsplit('/', 1)[1][:-4]: e for e in json.loads(
        (c.AUDIT / 'isa_archive_entries.json').read_text())}
    # ---- release 3.0 names (local copy only) ----
    parts_list3 = c.RELEASE3_SOURCES / 'parts_list_e.txt'
    entries3 = c.RELEASE3_AUDIT / 'release3_obj_95_archive_entries.json'
    check3 = c.release3_present('checking the release-3.0 ids', parts_list3, entries3)
    names3, r3_entries = {}, {}
    if check3:
        with parts_list3.open(encoding='utf-8') as handle:
            handle.readline()
            for line in handle:
                parts = line.rstrip('\r\n').split('\t')
                if len(parts) >= 2:
                    names3[parts[0].strip('"')] = parts[1].strip('"')
        r3_entries = {re.split(r'[\\/]', e['filename'])[-1][:-4]: e for e in json.loads(
            entries3.read_text()) if e['filename'].endswith('.obj')}
    problems = []
    for row in rows:
        r4 = row['release4_file_id']
        if r4:
            if r4 not in isa_entries:
                problems.append('release-4.0 file not in archive: ' + r4)
            concepts = by_file.get(r4, [])
            single = [(cid, nm) for cid, nm in concepts if concept_size[cid] == 1]
            row['release4_index_single_concepts'] = single
            row['release4_expected_concept_id'] = R4_CONCEPT_OVERRIDES.get(
                r4, row['release3_file_id'])
            row['release4_in_partof_tree'] = r4 in partof_files
        r3 = row['release3_file_id']
        if r3 and check3:
            if r3 not in r3_entries:
                problems.append('release-3.0 file not in archive: ' + r3)
            row['release3_index_name'] = names3.get(r3)
            if r3 not in names3:
                problems.append('release-3.0 id not in parts list: ' + r3)
    ids4 = [r['release4_file_id'] for r in rows if r['release4_file_id']]
    ids3 = [r['release3_file_id'] for r in rows if r['release3_file_id']]
    if len(set(ids4)) != len(ids4) or len(set(ids3)) != len(ids3):
        problems.append('duplicate file id in selection')
    out = {
        'schema_version': '1.0',
        'description': 'Right upper limb and shoulder girdle elements selected '
                       'from BodyParts3D; see scripts/selection.py',
        'elements': rows,
        'absent_from_every_release': [
            {'structure': s, 'kind': k, 'region': r} for s, k, r in ABSENT],
        'present_only_in_release_3': ONLY_IN_RELEASE_3,
        'counts': {
            'release4_elements': len(ids4),
            'release3_elements': len(ids3),
            'release4_required': sum(1 for r in rows if r['release4_file_id']
                                     and r['requirement'] == 'required'),
            'release4_optional': sum(1 for r in rows if r['release4_file_id']
                                     and r['requirement'] == 'optional'),
        },
        'problems': problems,
    }
    (c.DATA / 'selection.json').write_text(json.dumps(out, indent=1) + '\n')
    print(json.dumps(out['counts'], indent=1))
    for p in problems:
        print('PROBLEM', p)
    return 1 if problems else 0


if __name__ == '__main__':
    raise SystemExit(main())
