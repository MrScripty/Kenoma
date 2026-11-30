"""Copy an arm.json with wraps removed or changed: ablate.py in out muscle:index[:radius_mm] ..."""
import json, sys
src, dst, *edits = sys.argv[1:]
d = json.load(open(src))
for e in edits:
    parts = e.split(':')
    name, idx = parts[0], int(parts[1])
    for m in d['muscles']:
        if m['name'] == name:
            if len(parts) == 2:
                m['wraps'].pop(idx)
            else:
                surf = m['wraps'][idx]['surface']
                kind = next(iter(surf))
                surf[kind]['radius'] = float(parts[2]) * 1e-3
json.dump(d, open(dst, 'w'))
