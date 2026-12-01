"""Elbow round E4: bring back the `ettema1998` Table 2 elbow rows of the supinator's proximal (humeral) segment, S-p, which its staged test reads (E3's script, its set changed).

R14n (2026-11-18) withdrew the rows no committed text or test used to the
git-ignored local copy of the table. E3's tests read the elbow rows of the
forearm muscles Ettema measured, so those rows return, as tissue round 20
brought back ECRB's. The full table is the local copy
(`local/r14n-withdrawn-2026-11-18/reference/measurements/...`) or the
committed file before R14n's commit 12b20455.

Run: python3 -I tools/research/e4/restore_rows.py <worktree root> <full table csv>
"""

import csv
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
FULL = Path(sys.argv[2])
TABLE = ROOT / "reference/measurements/a_ettema1998_table2_elbow_forearm_moment_arms.csv"
WANTED = {"S-p"}

full = list(csv.reader(FULL.open(newline="")))
current = list(csv.reader(TABLE.open(newline="")))
if full[0] != current[0]:
    sys.exit("the two tables' headers differ")
header = full[0]
abbreviation, motion = header.index("abbreviation"), header.index("motion")
have = {tuple(row) for row in current[1:]}
in_full = {tuple(row) for row in full[1:]}
strays = [row for row in current[1:] if tuple(row) not in in_full]
if strays:
    sys.exit(f"{len(strays)} committed rows are not in the full table")
keep = [
    row
    for row in full[1:]
    if tuple(row) in have
    or (row[abbreviation] in WANTED and row[motion] == "elbow flexion-extension")
]
print(f"{len(current) - 1} rows before, {len(keep)} after ({len(keep) - len(current) + 1} restored)")
with TABLE.open("w", newline="") as out:
    writer = csv.writer(out, lineterminator="\r\n")
    writer.writerow(header)
    writer.writerows(keep)
