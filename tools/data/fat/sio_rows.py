"""Turn sio_thickness.csv into long-format rows (all-sector medians by arm, segment and level)."""
import csv, sys

src = list(csv.DictReader(open(sys.argv[1])))
out = csv.writer(open(sys.argv[2], "w", newline=""))
COND = ("Visible Human Male, frozen cadaver, arms at the sides; SIO 1 mm isotropic labels (cryosections aligned to the frozen CT, "
        "colour-classifier segmentation): skin of the arm, muscles of the arm (all lumped), unclassified tissue of the arm (fat, fascia, vessels, nerves, tendons); "
        "3D distance from each outer arm-skin voxel (6-adjacent to air, not within 2 voxels of trunk labels) to the nearest arm-muscle voxel, minus the local skin distance")
LOC = "zenodo.org/records/15882019, labels1280-1899.tif; computed here"
for r in src:
    if r["sector"] != "all" or r["layer"] != "subcutaneous" or not r["median"]:
        continue
    seg = r["segment"]
    note = (f"Median of {r['n_vox']} skin voxels (value), IQR {r['p25']}-{r['p75']} mm, mean {r['mean']} mm. "
            "Levels are thirds of the centreline arc length between the first slice of the humerus label and the first and last slices of the radius label "
            "(the arm's bone labels are incomplete, so the landmarks are approximate). The layer is whatever lies between the skin and muscle labels, "
            "so it includes superficial vessels and, distally in the forearm, tendons; at 1 mm voxels a 2 mm layer is resolved to about +/- 1 mm. "
            "Computed here; one cadaver.")
    out.writerow([
        "skin-to-muscle-label distance less skin (subcutaneous layer as segmented)",
        f"{seg}, {r['level']}, all sides; Visible Human Male cadaver, {r['arm']} arm",
        r["median"], "mm", f"{r['p25']}-{r['p75']}", "IQR", 1, COND, LOC, "full", note, "hohne2025sio"])
