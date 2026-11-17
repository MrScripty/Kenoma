//! Loops over the rows of a level, on several threads with the crate's
//! `parallel` feature and on one without, giving the same numbers bit for
//! bit either way.
//!
//! Each row of a product is formed by one thread in a fixed order, so a
//! product does not depend on the threads. A sum over many rows (a dot
//! product) is split into chunks of a fixed length whatever the number of
//! threads, each chunk is summed in order, and the chunks' sums are added in
//! order: the rounding is then that of one fixed order, with or without
//! threads.

/// Rows (or entries) a chunk holds: enough that handing a chunk to a thread
/// costs little beside its work.
pub(super) const CHUNK: usize = 2048;

/// The dot product of `a` and `b`, summed by chunks (see the module).
pub(super) fn dot(a: &[f64], b: &[f64]) -> f64 {
    let chunk_sum = |(x, y): (&[f64], &[f64])| -> f64 { x.iter().zip(y).map(|(p, q)| p * q).sum() };
    #[cfg(feature = "parallel")]
    let partial: Vec<f64> = {
        use rayon::prelude::*;
        a.par_chunks(CHUNK)
            .zip(b.par_chunks(CHUNK))
            .map(chunk_sum)
            .collect()
    };
    #[cfg(not(feature = "parallel"))]
    let partial: Vec<f64> = a
        .chunks(CHUNK)
        .zip(b.chunks(CHUNK))
        .map(chunk_sum)
        .collect();
    partial.iter().sum()
}

/// Calls `fill(first, rows)` for consecutive pieces of `out`, `first` being
/// the index of the piece's first entry; the pieces are filled side by side
/// with the `parallel` feature.
pub(super) fn fill_chunks(out: &mut [f64], fill: impl Fn(usize, &mut [f64]) + Sync) {
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        out.par_chunks_mut(CHUNK)
            .enumerate()
            .for_each(|(index, piece)| fill(index * CHUNK, piece));
    }
    #[cfg(not(feature = "parallel"))]
    for (index, piece) in out.chunks_mut(CHUNK).enumerate() {
        fill(index * CHUNK, piece);
    }
}

/// `f(i)` for every `i` in `0..count`, in order, formed side by side with
/// the `parallel` feature.
pub(super) fn map<T: Send>(count: usize, f: impl Fn(usize) -> T + Sync + Send) -> Vec<T> {
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        (0..count).into_par_iter().with_min_len(64).map(f).collect()
    }
    #[cfg(not(feature = "parallel"))]
    {
        (0..count).map(f).collect()
    }
}

/// `y ← y + alpha x`.
pub(super) fn axpy(alpha: f64, x: &[f64], y: &mut [f64]) {
    fill_chunks(y, |first, piece| {
        for (offset, value) in piece.iter_mut().enumerate() {
            *value += alpha * x[first + offset];
        }
    });
}
