# S3327: the guard crates' lint findings (2026-12-31)

Method: `make lint-fix` over the crates of `rust/guard`, in groups; `look.sh` beside this counts the figures of the look.

- First runs: findings in 19 of the 24 crates, about 100 distinct places (the runs stop a crate at its first failing target, so more
  can stand behind one).
- Exceptions without a reason under `rust/guard`: 6 before (4 `#[allow]`, 2 `#[expect]`), 0 after, by `look.sh`.
- No finding showed wrong behavior of a guard; one test dropped a write's `Result`.
