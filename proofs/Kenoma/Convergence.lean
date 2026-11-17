/-
Reading the order of convergence from three answers, and Richardson
extrapolation.

Rust source: `crates/biomech/src/convergence.rs` (`observed_order`,
`richardson`). Book: `book/src/accuracy/convergence.md`.

If the answer on cells of size `h` is exactly `u + C hᵖ`, then three answers on
cells of sizes `h`, `h/r` and `h/r²` give back `p` and `u`. Whether a real
discretisation's error behaves like `C hᵖ` is not proved here; it is measured.
-/
import Mathlib

namespace Kenoma.Convergence

open Real

noncomputable section

/-- The answer on cells of size `h` when its error is exactly `C hᵖ`. -/
def answer (u C p h : ℝ) : ℝ := u + C * h ^ p

lemma answer_div (u C p h r : ℝ) (hh : 0 ≤ h) (hr : 0 < r) :
    answer u C p (h / r) = u + C * h ^ p / r ^ p := by
  unfold answer
  rw [div_rpow hh hr.le]
  ring

lemma answer_div_sq (u C p h r : ℝ) (hh : 0 ≤ h) (hr : 0 < r) :
    answer u C p (h / (r * r)) = u + C * h ^ p / (r ^ p * r ^ p) := by
  unfold answer
  rw [div_rpow hh (by positivity), mul_rpow hr.le hr.le]
  ring

/-- **The order read from three sizes is the order of the error.** With
`u_h = u + C hᵖ` exactly (`C ≠ 0`, `h > 0`, `p > 0`) and sizes `h`, `h/r`,
`h/r²` for a ratio `r > 1`,
`ln((u_h − u_{h/r}) / (u_{h/r} − u_{h/r²})) / ln r = p`: the formula
`observed_order` computes. Rust item: `convergence::observed_order`. -/
theorem observed_order_exact (u C p h r : ℝ) (hC : C ≠ 0) (hh : 0 < h) (hp : 0 < p)
    (hr : 1 < r) :
    Real.log ((answer u C p h - answer u C p (h / r)) /
        (answer u C p (h / r) - answer u C p (h / (r * r)))) / Real.log r = p := by
  have r0 : 0 < r := by linarith
  have s1 : 1 < r ^ p := one_lt_rpow hr hp
  have s0 : 0 < r ^ p := by linarith
  have H : 0 < h ^ p := rpow_pos_of_pos hh p
  rw [answer_div u C p h r hh.le r0, answer_div_sq u C p h r hh.le r0]
  unfold answer
  have hq : (u + C * h ^ p - (u + C * h ^ p / r ^ p)) /
      (u + C * h ^ p / r ^ p - (u + C * h ^ p / (r ^ p * r ^ p))) = r ^ p := by
    have hs : r ^ p - 1 ≠ 0 := by linarith
    have hCH : C * h ^ p ≠ 0 := mul_ne_zero hC H.ne'
    have hden : u + C * h ^ p / r ^ p - (u + C * h ^ p / (r ^ p * r ^ p)) =
        C * h ^ p * (r ^ p - 1) / (r ^ p * r ^ p) := by
      field_simp
      ring
    have hden0 : C * h ^ p * (r ^ p - 1) / (r ^ p * r ^ p) ≠ 0 :=
      div_ne_zero (mul_ne_zero hCH hs) (by positivity)
    rw [hden, div_eq_iff hden0]
    field_simp
    ring
  rw [hq, log_rpow r0]
  have hl : Real.log r ≠ 0 := (log_pos hr).ne'
  field_simp

/-- **Richardson extrapolation removes an error of known order.** With
`u_h = u + C hᵖ` exactly and the answers on `h/r` and `h/r²`,
`u_{h/r²} + (u_{h/r²} − u_{h/r}) / (rᵖ − 1) = u`: the formula `richardson`
computes. Rust item: `convergence::richardson`. -/
theorem richardson_exact (u C p h r : ℝ) (hh : 0 < h) (hp : 0 < p) (hr : 1 < r) :
    answer u C p (h / (r * r)) +
        (answer u C p (h / (r * r)) - answer u C p (h / r)) / (r ^ p - 1) = u := by
  have r0 : 0 < r := by linarith
  have s1 : 1 < r ^ p := one_lt_rpow hr hp
  rw [answer_div u C p h r hh.le r0, answer_div_sq u C p h r hh.le r0]
  have hs : r ^ p - 1 ≠ 0 := by linarith
  have s0 : r ^ p ≠ 0 := by linarith
  field_simp
  ring

end

end Kenoma.Convergence
