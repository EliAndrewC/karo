# The lines of a crate's lint and of its coverage report's reading, before they said processor seconds (S3670, 2027-01-01)

`told.py 2026-12-30T00:00:00Z`: 241 green lines of the steps `lint` and `cover-read` in every event log, none with its processor seconds (WITHOUT 100).

| lines | count | median |
|---|---|---|
| `t21-lint-trial:lint` | 166 | 31.94 s |
| `rust-recheck:cover-read` | 40 | 0.53 s |
| `static:lint` | 35 | 1.36 s |

**A lint's span is not its work.** Where the passes of many crates take turns (`lint/wide.rs`), a crate's span goes from its first pass to its last. In the
trial's run 2991932 (width 3, 24 crates in 295 to 590 s) the crate `author` stood from 15:18:43 to 15:23:52, 308 s for its two passes. Its processor seconds over that
span would tell it as waiting, so the line also says the seconds of its passes, `worked`.

**After**: none read from a real validation yet, since none has run with the change; the trigger's look reads it.
