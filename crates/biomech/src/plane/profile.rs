//! A symmetric matrix stored by its profile (each row of the lower triangle
//! from its first non-zero column to the diagonal) and its Cholesky
//! factorisation in place. The plane meshes number their nodes so that
//! neighbours are close, which keeps the profile narrow.

pub(super) struct Profile {
    /// First stored column of each row.
    first: Vec<usize>,
    /// Where each row starts in `values`.
    start: Vec<usize>,
    values: Vec<f64>,
}

impl Profile {
    /// A zero matrix whose row `i` may hold entries from column `first[i]`
    /// (at most `i`) to the diagonal.
    pub(super) fn new(first: Vec<usize>) -> Self {
        let mut start = Vec::with_capacity(first.len() + 1);
        let mut total = 0;
        for (i, &f) in first.iter().enumerate() {
            start.push(total);
            total += i + 1 - f.min(i);
        }
        start.push(total);
        let first = first.iter().enumerate().map(|(i, &f)| f.min(i)).collect();
        Self {
            first,
            start,
            values: vec![0.0; total],
        }
    }

    /// Adds `value` to entry `(row, column)` of the symmetric matrix; entries
    /// above the diagonal are the same as those below and are added there.
    /// An entry outside the profile is a programming error and is ignored.
    pub(super) fn add(&mut self, row: usize, column: usize, value: f64) {
        let (i, j) = if row >= column {
            (row, column)
        } else {
            (column, row)
        };
        if let (Some(&f), Some(&s)) = (self.first.get(i), self.start.get(i)) {
            if j >= f {
                if let Some(slot) = self.values.get_mut(s + j - f) {
                    *slot += value;
                }
            }
        }
    }

    fn at(&self, i: usize, j: usize) -> f64 {
        let f = self.first[i];
        if j < f {
            0.0
        } else {
            self.values[self.start[i] + j - f]
        }
    }

    /// Factorises the matrix as `L Lᵀ` in place, or returns the first row
    /// whose pivot is not positive.
    pub(super) fn factorise(&mut self) -> Result<(), usize> {
        let n = self.first.len();
        for i in 0..n {
            let fi = self.first[i];
            for j in fi..=i {
                let fj = self.first[j];
                let from = fi.max(fj);
                let mut sum = self.at(i, j);
                for k in from..j {
                    sum -= self.at(i, k) * self.at(j, k);
                }
                let slot = self.start[i] + j - fi;
                if j == i {
                    if sum <= 0.0 || !sum.is_finite() {
                        return Err(i);
                    }
                    self.values[slot] = sum.sqrt();
                } else {
                    self.values[slot] = sum / self.at(j, j);
                }
            }
        }
        Ok(())
    }

    /// Solves `L Lᵀ x = b` with the factor made by [`Profile::factorise`].
    pub(super) fn solve(&self, b: &[f64]) -> Vec<f64> {
        let n = self.first.len();
        let mut y = b.to_vec();
        y.resize(n, 0.0);
        for i in 0..n {
            let f = self.first[i];
            let row = &self.values[self.start[i]..self.start[i] + i - f];
            let sum: f64 = row.iter().zip(&y[f..i]).map(|(l, v)| l * v).sum();
            y[i] = (y[i] - sum) / self.at(i, i);
        }
        for i in (0..n).rev() {
            y[i] /= self.at(i, i);
            let yi = y[i];
            let f = self.first[i];
            let row = &self.values[self.start[i]..self.start[i] + i - f];
            for (v, l) in y[f..i].iter_mut().zip(row) {
                *v -= l * yi;
            }
        }
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_banded_system_is_solved() -> Result<(), usize> {
        // The second-difference matrix with 3 on the diagonal.
        let n = 6;
        let mut first = vec![0; n];
        for (i, f) in first.iter_mut().enumerate() {
            *f = i.saturating_sub(1);
        }
        let mut m = Profile::new(first);
        for i in 0..n {
            m.add(i, i, 3.0);
            if i > 0 {
                m.add(i, i - 1, -1.0);
            }
        }
        let x: Vec<f64> = (0..n).map(|i| i as f64 - 2.0).collect();
        let b: Vec<f64> = (0..n)
            .map(|i| {
                3.0 * x[i]
                    - if i > 0 { x[i - 1] } else { 0.0 }
                    - if i + 1 < n { x[i + 1] } else { 0.0 }
            })
            .collect();
        m.factorise()?;
        let solved = m.solve(&b);
        for (a, b) in solved.iter().zip(&x) {
            assert!((a - b).abs() < 1e-12);
        }
        Ok(())
    }
}
