//! Reading the order of convergence of a discretisation from its answers
//! on three meshes, and Richardson extrapolation.
//!
//! When the error of an answer computed with cells of size `h` behaves as
//! `C hᵖ`, three answers on cells of sizes `h`, `h/r` and `h/r²` fix both
//! `p` and the answer on cells of size zero. The algebra is proved in
//! `proofs/Kenoma/Convergence.lean`.

/// The order `p` that the answers `coarse`, `medium` and `fine`, computed on
/// cells each `ratio` times smaller than the last, imply if their error is
/// `C hᵖ`: `ln((coarse − medium) / (medium − fine)) / ln ratio`.
///
/// `None` when `ratio` is not above 1 or the two differences do not have the
/// same sign and are not both non-zero (the answers do not approach a limit
/// from one side, so no order can be read from them).
pub fn observed_order(coarse: f64, medium: f64, fine: f64, ratio: f64) -> Option<f64> {
    let (first, second) = (coarse - medium, medium - fine);
    let quotient = first / second;
    (ratio > 1.0 && quotient.is_finite() && quotient > 0.0).then(|| quotient.ln() / ratio.ln())
}

/// The answer on cells of size zero implied by `medium` and `fine`, computed
/// on cells `ratio` times apart, if the error is `C hᵖ` with the given
/// `order`: `fine + (fine − medium) / (ratioᵖ − 1)`.
///
/// `None` when `ratio` is not above 1 or `order` is not positive.
pub fn richardson(medium: f64, fine: f64, ratio: f64, order: f64) -> Option<f64> {
    let factor = ratio.powf(order) - 1.0;
    (ratio > 1.0 && order > 0.0 && factor > 0.0).then(|| fine + (fine - medium) / factor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_of_c_h_to_the_p_gives_back_p_and_the_limit() {
        let (limit, c, p) = (3.6, -0.8, 2.0);
        let at = |h: f64| limit + c * h.powf(p);
        let order = observed_order(at(1.0), at(0.5), at(0.25), 2.0);
        assert!(order.is_some_and(|q| (q - p).abs() < 1e-12), "{order:?}");
        let extrapolated = richardson(at(0.5), at(0.25), 2.0, p);
        assert!(extrapolated.is_some_and(|u| (u - limit).abs() < 1e-12));
    }

    #[test]
    fn answers_that_do_not_settle_from_one_side_give_no_order() {
        assert_eq!(observed_order(1.0, 2.0, 1.5, 2.0), None);
        assert_eq!(observed_order(1.0, 1.0, 1.0, 2.0), None);
        assert_eq!(observed_order(1.0, 2.0, 3.0, 1.0), None);
        assert_eq!(richardson(1.0, 2.0, 2.0, 0.0), None);
    }
}
