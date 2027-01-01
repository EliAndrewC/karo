# S3357: the gate crates' lint findings that S3326 left (2027-01-01)

- Method: `make lint-fix` over every crate of `rust/gate/crates` and `rust/gate/programs` in one call, then by hand, and the red crates linted again until none
  was left: an error in a library hides the findings of its tests.
- Before: 31 crates red, about 200 findings; 35 of them functions over 100 lines, about 65 a missing `#[must_use]`, the rest unused test variables and results,
  float compares, casts, an `allow` with no reason and results that never fail.
- A function told of as too long is split by its steps, each piece at 70 lines or fewer. Two are one table each and keep `// ONE STEP` with an `#[expect]`.
- Found dead on the way: `Asks::staged_after` of the lane crate, asked by its tests alone; it is gone.
- `look.sh` at the hand-in: 0 exceptions without a reason, 65 gate crates on the workspace's lints, 0 reverts.
