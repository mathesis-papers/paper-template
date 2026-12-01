import Mathlib.Tactic

-- Synthetic engineering smoke only; this is not a research contribution.
def wishpool_target_prop : Prop :=
  ∀ a b : ℤ, (a + b) ^ 2 = a ^ 2 + 2 * a * b + b ^ 2
