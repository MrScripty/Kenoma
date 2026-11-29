//! A regular grid of cubic voxels in the atlas frame (millimetres; x to the
//! subject's left, y to the back, z up), and the voxel distance transforms
//! the labelling uses.

/// A box of `n[0] × n[1] × n[2]` cubes of side `h`, its lowest corner at
/// `origin`. Voxel `(i, j, k)` is stored at `i + n[0] (j + n[1] k)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub origin: [f64; 3],
    pub h: f64,
    pub n: [usize; 3],
}

impl Grid {
    pub fn len(&self) -> usize {
        self.n[0] * self.n[1] * self.n[2]
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn index(&self, i: usize, j: usize, k: usize) -> usize {
        i + self.n[0] * (j + self.n[1] * k)
    }

    #[inline]
    pub fn ijk(&self, index: usize) -> [usize; 3] {
        let i = index % self.n[0];
        let rest = index / self.n[0];
        [i, rest % self.n[1], rest / self.n[1]]
    }

    /// The centre of voxel `(i, j, k)`.
    #[inline]
    pub fn centre(&self, ijk: [usize; 3]) -> [f64; 3] {
        [
            self.origin[0] + (ijk[0] as f64 + 0.5) * self.h,
            self.origin[1] + (ijk[1] as f64 + 0.5) * self.h,
            self.origin[2] + (ijk[2] as f64 + 0.5) * self.h,
        ]
    }

    /// The voxels whose centres lie in `[lo, hi]` along `axis`, as a
    /// half-open index range clipped to the grid.
    pub fn span(&self, axis: usize, lo: f64, hi: f64) -> (usize, usize) {
        let first = ((lo - self.origin[axis]) / self.h - 0.5).ceil().max(0.0) as usize;
        let last = ((hi - self.origin[axis]) / self.h - 0.5).floor();
        if last < 0.0 {
            return (0, 0);
        }
        let last = (last as usize + 1).min(self.n[axis]);
        (first.min(last), last)
    }

    /// The voxel that holds point `p`, if it lies in the box.
    pub fn voxel_of(&self, p: &[f64; 3]) -> Option<usize> {
        let mut ijk = [0usize; 3];
        for axis in 0..3 {
            let t = ((p[axis] - self.origin[axis]) / self.h).floor();
            if !(t >= 0.0 && (t as usize) < self.n[axis]) {
                return None;
            }
            ijk[axis] = t as usize;
        }
        Some(self.index(ijk[0], ijk[1], ijk[2]))
    }

    /// The z index of the voxel layer whose centres lie nearest `z`.
    pub fn layer(&self, z: f64) -> Option<usize> {
        let k = ((z - self.origin[2]) / self.h - 0.5).round();
        (k >= 0.0 && (k as usize) < self.n[2]).then_some(k as usize)
    }

    /// The same box in cubes `factor` times larger (the last partial cube
    /// in each direction dropped).
    pub fn coarsened(&self, factor: usize) -> Self {
        Self {
            origin: self.origin,
            h: self.h * factor as f64,
            n: self.n.map(|n| n / factor),
        }
    }
}

const FAR: f64 = 1e30;

/// The squared distance from each sample of `f` (zero on the features,
/// [`FAR`] elsewhere) to the nearest feature along one line, by the lower
/// envelope of parabolas (Felzenszwalb and Huttenlocher 2012, "Distance
/// transforms of sampled functions", Theory of Computing 8:415).
fn line_transform(f: &[f64], out: &mut [f64], v: &mut [usize], z: &mut [f64]) {
    let n = f.len();
    if n == 0 {
        return;
    }
    let mut k = 0usize;
    v[0] = 0;
    z[0] = -FAR;
    z[1] = FAR;
    for q in 1..n {
        if f[q] >= FAR {
            continue;
        }
        loop {
            let p = v[k];
            if f[p] >= FAR {
                // The first parabola was an empty one: replace it.
                v[k] = q;
                z[k] = -FAR;
                z[k + 1] = FAR;
                break;
            }
            let s = ((f[q] + (q * q) as f64) - (f[p] + (p * p) as f64)) / (2.0 * (q - p) as f64);
            if s <= z[k] && k > 0 {
                k -= 1;
                continue;
            }
            if s <= z[k] {
                v[k] = q;
                z[k] = -FAR;
                z[k + 1] = FAR;
                break;
            }
            k += 1;
            v[k] = q;
            z[k] = s;
            z[k + 1] = FAR;
            break;
        }
    }
    let mut k = 0usize;
    for (q, slot) in out.iter_mut().enumerate().take(n) {
        while z[k + 1] < q as f64 {
            k += 1;
        }
        let p = v[k];
        *slot = if f[p] >= FAR {
            FAR
        } else {
            let d = q as f64 - p as f64;
            d * d + f[p]
        };
    }
}

/// The squared Euclidean distance, in voxels squared, from every voxel of a
/// box of `n` voxels to the nearest voxel for which `feature` is true
/// ([`FAR`]-sized where there is none). Exact on the grid.
pub fn squared_distance(n: [usize; 3], feature: impl Fn(usize) -> bool) -> Vec<f32> {
    let len = n[0] * n[1] * n[2];
    let mut field: Vec<f64> = (0..len)
        .map(|index| if feature(index) { 0.0 } else { FAR })
        .collect();
    let longest = n.iter().copied().max().unwrap_or(0);
    let mut line = vec![0.0; longest];
    let mut out = vec![0.0; longest];
    let mut v = vec![0usize; longest + 1];
    let mut z = vec![0.0; longest + 2];
    let strides = [1, n[0], n[0] * n[1]];
    for axis in 0..3 {
        let (a, b) = match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let m = n[axis];
        for u in 0..n[a] {
            for w in 0..n[b] {
                let start = u * strides[a] + w * strides[b];
                for (t, slot) in line.iter_mut().enumerate().take(m) {
                    *slot = field[start + t * strides[axis]];
                }
                line_transform(&line[..m], &mut out[..m], &mut v[..m + 1], &mut z[..m + 2]);
                for (t, value) in out.iter().enumerate().take(m) {
                    field[start + t * strides[axis]] = *value;
                }
            }
        }
    }
    field.into_iter().map(|d| d.min(1e30) as f32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_distance_transform_is_exact_against_brute_force() {
        let n = [7, 5, 6];
        let features = [[1usize, 1, 1], [5, 3, 4], [0, 4, 0]];
        let grid = Grid {
            origin: [0.0; 3],
            h: 1.0,
            n,
        };
        let is_feature = |index: usize| features.contains(&grid.ijk(index));
        let field = squared_distance(n, is_feature);
        for (index, &found) in field.iter().enumerate() {
            let p = grid.ijk(index);
            let best = features
                .iter()
                .map(|f| {
                    (0..3)
                        .map(|a| (p[a] as f64 - f[a] as f64).powi(2))
                        .sum::<f64>()
                })
                .fold(f64::INFINITY, f64::min);
            assert_eq!(found as f64, best, "at {p:?}");
        }
    }

    #[test]
    fn a_span_takes_the_centres_inside_the_range() {
        let grid = Grid {
            origin: [0.0; 3],
            h: 1.0,
            n: [10, 1, 1],
        };
        assert_eq!(grid.span(0, 1.2, 3.6), (1, 4));
        assert_eq!(grid.span(0, -5.0, 0.4), (0, 0));
        assert_eq!(grid.span(0, 8.6, 20.0), (9, 10));
    }
}
