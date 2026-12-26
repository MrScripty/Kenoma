"""The nails of the fingers, for `finger_skin.py`: each a curved plate on its finger's back, as long, broad, round and thick as measured.

The sizes, and who measured them, are in `[nail]` of models/arm/volume/finger-spec.toml.
"""
import numpy as np

ROWS, COLUMNS = 28, 24
CLEAR = 0.1  # between the nail and the skin under it, mm, so that the two do not flicker through each other
FOLD = 2.0  # how far beside the nail its folds of skin slope up from it, mm


class Nail:
    """One finger's nail, in terms of the last stretch of the finger's middle line."""

    def __init__(self, finger, spec):
        size = spec["nail"][finger.name]
        self.name = finger.name
        self.long, self.broad, self.radius, self.thick = (size[k] for k in ("length", "breadth", "radius", "thickness"))
        self.bed = size["bed"]
        self.from_, to = finger.line[-2], finger.line[-1]
        self.tip = np.linalg.norm(to - self.from_)
        self.way, self.side, self.back = (to - self.from_) / self.tip, finger.side, finger.backs[-1]
        self.gone, self.rows = finger.gone[-2], finger.rows
        self.half_finger = finger.rows[-1, 1]
        self.fold_depth = spec["nail"]["fold_depth"] * self.broad
        # The finger's back at the fold: the nail comes out level with it.
        self.fold_height = np.interp(finger.gone[-2] + self.tip - self.long, finger.rows[:, 0], finger.rows[:, 2])
        self.top = self.fold_height

    def local(self, points):
        """Along the finger from its end joint, across it, and over its middle line."""
        off = points - self.from_
        return off @ self.way, off @ self.side, off @ self.back

    def middle(self):
        """About the middle of the plate."""
        return self.from_ + (self.tip - 0.5 * self.long) * self.way + self.top * self.back

    def drop(self, across, radius):
        """How far the curved plate lies below its own crown."""
        return radius - np.sqrt(np.clip(radius ** 2 - np.clip(np.abs(across), None, 0.5 * self.broad) ** 2, 0.0, None))

    def edges(self, across):
        """Where the nail comes out of its fold, and where it ends: with the finger's own outline, seen from its back."""
        share = np.clip(np.abs(across) / (0.5 * self.broad), 0.0, 1.0)
        fold = self.tip - self.long + self.fold_depth * (1.0 - np.sqrt(1.0 - share ** 2))
        round_ = np.clip(np.abs(across) / self.half_finger, 0.0, 1.0)
        return fold, self.tip - 0.95 * self.half_finger * (1.0 - np.sqrt(1.0 - round_ ** 2))

    def under(self, across):
        """The height of the skin under the nail."""
        return self.top - self.thick - CLEAR - self.drop(across, self.radius - self.thick)

    def rest_on(self, bone):
        """Raises the nail until its measured bed has room between it and the bone."""
        along, across, over = self.local(bone)
        fold, edge = self.edges(across)
        here = (np.abs(across) < 0.5 * self.broad) & (along > fold) & (along < edge) & (over > 0)
        needed = (over + self.bed + self.drop(across, self.radius - self.thick))[here].max(initial=0.0) + self.thick
        self.top = max(self.fold_height, needed)
        print(f"   {self.name:6s} nail: its crown {self.top:.1f} over the finger's line; the finger's back at the fold is {self.fold_height:.1f}, the bone and the nail's bed need {needed:.1f}")

    def beside(self, points):
        """How far off the nail's outline a place is, seen from the finger's back; nothing under the nail."""
        along, across, over = self.local(points)
        fold, edge = self.edges(across)
        return np.max([np.abs(across) - 0.5 * self.broad, fold - along, along - edge, -over, np.zeros(len(points))], axis=0)

    def seat(self, points, surface):
        """The skin's surface (mm outside it) with the nail's bed in it."""
        along, across, over = self.local(points)
        near = (np.abs(across) < self.broad) & (along > 0) & (along < self.tip + 15.0) & (over > 0) & (over < 25.0)
        along, across, over = along[near], across[near], over[near]
        fold, edge = self.edges(across)
        high = over - self.under(across)
        within = 0.5 * self.broad - np.abs(across)
        was = surface[near]
        # Nothing over the bed, and beside it the skin rises from the groove at a slope; then the bed itself is filled up to it.
        beside = np.hypot(np.clip(-within, 0.0, None), np.clip(fold - along, 0.0, None))
        cut = np.maximum(was, np.where(beside < FOLD, high - beside, -np.inf))
        bed = np.max([high, -within, fold - along, along - edge], axis=0)
        # On this side the finger keeps its section as far as the nail goes, and is rounded only as seen from its back.
        half, back, palm = (np.interp(self.gone + along, self.rows[:, 0], self.rows[:, c]) for c in (1, 2, 3))
        tall = 0.5 * (back + palm)
        level = over - 0.5 * (back - palm)
        far = np.hypot(across / half, level / tall)
        section = np.hypot(across, level) * (1.0 - 1.0 / np.maximum(far, 1e-6))
        kept = np.max([high, section, fold - along, along - edge], axis=0)
        bed = np.minimum(bed, kept)
        surface = surface.copy()
        surface[near] = np.minimum(cut, bed)
        return surface

    def body(self):
        """The plate's points and triangles."""
        turn = np.linspace(-1.0, 1.0, COLUMNS + 1)
        across = 0.5 * self.broad * np.sin(0.5 * np.pi * turn)  # closer together towards the grooves, where it is steepest
        fold, edge = self.edges(across)
        share = np.linspace(0.0, 1.0, ROWS + 1)[:, None]
        along = fold + share * (edge - fold)
        sheets = []
        for deep in (0.0, self.thick):
            shrink = 1.0 - deep / self.radius  # square to the plate
            high = self.top - deep - self.drop(across, self.radius) * shrink
            sheets.append(self.from_ + along[..., None] * self.way + (across * shrink)[None, :, None] * self.side + np.broadcast_to(high, along.shape)[..., None] * self.back)
        points = np.concatenate([s.reshape(-1, 3) for s in sheets])
        n = (ROWS + 1) * (COLUMNS + 1)
        at = lambda i, j: i * (COLUMNS + 1) + j
        faces = []
        for i in range(ROWS):
            for j in range(COLUMNS):
                p, q, r, s = at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)
                faces += [[p, q, r], [p, r, s], [n + p, n + r, n + q], [n + p, n + s, n + r]]
        rim = [at(i, 0) for i in range(ROWS + 1)] + [at(ROWS, j) for j in range(1, COLUMNS + 1)] + [at(i, COLUMNS) for i in range(ROWS - 1, -1, -1)] + [at(0, j) for j in range(COLUMNS - 1, 0, -1)]
        for p, q in zip(rim, rim[1:] + rim[:1]):
            faces += [[p, n + q, q], [p, n + p, n + q]]
        faces = np.array(faces)
        a, b, c = (points[faces[:, k]] for k in range(3))
        if np.einsum("ij,ij->i", a - points.mean(axis=0), np.cross(b - a, c - a)).sum() < 0:
            faces = faces[:, ::-1]
        return points, faces


def said(name, spec):
    """What is known of a nail, and from where."""
    whole, size = spec["nail"], spec["nail"][name]
    sizes = ", ".join(f"{size[k]} mm {word}" for k, word in (("length", "long from the fold to the finger's tip"), ("breadth", "broad"), ("radius", "in radius across")))
    women = "{} long, {} broad and {} in radius".format(*size["women"])
    told = [{"of": "size", "kind": "measured", "source": whole["source"], "note": f"{sizes}: {whole['note']}. The women's means: {women}."},
            {"of": "thickness", "kind": "measured", "source": whole["thickness_source"], "note": f"{size['thickness']} mm. {whole['thickness_note']}."}]
    told += [{"of": other["of"], "kind": "measured", "source": other["source"], "note": other["note"] + "."} for other in whole["other"]]
    return [*told, {"of": "shape", "kind": "judged", "source": "", "note": whole["chosen"]}]
