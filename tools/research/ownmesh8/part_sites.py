"""Own-mesh stage 8: writes each part's own measured site into models/arm/spec.toml in place of own-mesh stage 7's
`group` (the parts moved together onto the whole muscle's centroid with the atlas's spacing): the whole muscle's
centroid (the staged site as written by stage 7, R54a) plus the part's offset from out_delft_parts.json
(delft_parts.py, the deposit's own elements; sexes weighted equally).

    python3 -I tools/research/ownmesh8/part_sites.py <worktree root>

Idempotent: a part already rewritten (no `group`) is left as it is.
"""
import json
import re
import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
parts = json.loads((root / "tools/research/ownmesh8/out_delft_parts.json").read_text())["muscles"]
spec_path = root / "models/arm/spec.toml"
lines = spec_path.read_text().split("\n")
KEYS = {"insertion": ("proximal_fraction", "anterior_mm", "lateral_mm"),
        "origin": ("forward_mm", "up_mm", "lateral_fraction")}
done = 0
for muscle, data in parts.items():
    end = data["end"]
    for k, part in enumerate(data["parts"]):
        at = next(i for i, line in enumerate(lines) if line == f'name = "{part}"')
        j = next(i for i in range(at, at + 12) if lines[i].startswith(f"{end} = "))
        line = lines[j]
        if f'group = "{muscle}"' not in line:
            continue
        offset = data["sexes_equal"][k]
        sd = data["sd"][k]
        values = []
        for key, off in zip(KEYS[end], offset):
            m = re.search(rf"{key} = (-?[0-9.]+)", line)
            whole = float(m.group(1))
            new = whole + off
            digits = 4 if "fraction" in key else 2
            line = line[: m.start(1)] + f"{new:.{digits}f}" + line[m.end(1):]
            values.append((key, whole, new))
        line = line.replace(f'group = "{muscle}", ', "")
        n = data["n"]
        described = ", ".join(f"{key} {new:.{4 if 'fraction' in key else 2}f}" for key, _, new in values)
        spread = ", ".join(f"{s:.{3 if 'share' in axis else 1}f}" for s, axis in zip(sd, data["axes"]))
        added = (
            f" Own-mesh stage 8 (reports/ownmesh-stage8.md section 2): the part's own site in place of stage 7's "
            f"group (the parts moved together with the atlas's spacing): the whole muscle's centroid above plus the "
            f"part's offset from it in the deposit itself, its elements ordered by their origins' height and split "
            f"into {'thirds' if len(data['parts']) == 3 else 'halves'} as the model's parts are "
            f"(tools/research/ownmesh8/delft_parts.py; {n['M']} M {n['F']} F, the sexes weighted equally; "
            f"constructed split, derived offsets): {described} (the offsets' SD between specimens {spread})."
        )
        m = re.search(r'note = "((?:[^"\\]|\\.)*)"', line[line.index("staged_site"):])
        start = line.index("staged_site") + m.end(1)
        line = line[:start] + added + line[start:]
        lines[j] = line
        done += 1
        print(part, described)
spec_path.write_text("\n".join(lines))
print(f"{done} parts rewritten")
