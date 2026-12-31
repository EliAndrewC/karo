# A caller's own makefile in a container shell (534 T07, 2026-12-31)

`flow::tests::cut_call` (two tests) and `flow::tests::last_check` (one) of `rust/gate/crates/lane_flow`, by `make rust-test`, with `BASH_ENV`
naming two start files:

| start file | passed | failed |
|---|---|---|
| the container's, its line written before this task | 0 | 3, each `No rule to make target` |
| a copy of it that `setup-dev-env.sh --make-anywhere` of this task went over | 3 | 0 |

**The looks' script**, `start-file.sh`, prints `REPLACED 1`, `UNNAMED 0`, `LINES 0` for the first file and `REPLACED 0`, `UNNAMED 0`, `LINES 1`
for the second.
