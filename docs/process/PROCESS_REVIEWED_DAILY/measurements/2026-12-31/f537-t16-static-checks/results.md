# The checks of `make static`, each a step of its own (F537.T16, read on 2027-01-01)

**Asked**: whether the lines that `make static` writes for its checks, all with the step `static`, can be told as a step a check, with no run lost or counted twice.

`make step-times TEXT=1 AGAIN=2026-12-29` over a copy of the kept days, once by develop's tool and once by this task's, each with `look.py` on the days 2026-12-29 to 31:

| | before | after |
|---|---|---|
| days with all checks as one step | 3 | 0 |
| checks that are a step of their own | 0 of 22 | 22 of 22 |
| their lines and seconds | 154, 7,451 s | 154, 7,451 s |
| `FLIPPED` | 3 | 3 |

- On 2026-12-31 the one step had a usual time of 2.8 s and a longest of 1,618 s, and was flagged for its slow tail. Told apart, `static:rust-lint-own` holds 3,401 s in 3 runs, `static:rust-cover` 1,299 s in 4, `static:check-tree-scans` 77 s in 4.
- The flag on `static:static` is gone. No check is flagged in its place: none had the five judged runs a day that a flag asks for.
- `static:rust-cover`, `static:rust-lint` and `static:rust-lint-own` are now named as lacking an estimate. The short checks are not, as they hold too little of the time.

**Other steps with a `name`**, from the event logs since 2026-12-25, by command, step and name: `suite` (a hook suite), `tool-build` and `tool-start` (a program), `guard-cases`, `page-session:check` (a session). Each is one kind of work on
another object. Only `static` holds different work.

**Again**: `make look-script SCRIPT=<this folder>/look.py ARGS=<since>`.
