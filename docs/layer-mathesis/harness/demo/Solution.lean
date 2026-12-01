import Target

-- Checks precisely the proposition in this demo's immutable Target module.
theorem wishpool_solution : wishpool_target_prop := by
  intro a b
  ring
