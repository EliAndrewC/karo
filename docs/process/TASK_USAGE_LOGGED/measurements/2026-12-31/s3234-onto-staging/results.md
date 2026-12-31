# What `make ttt` told wrongly of work brought onto `staging` and of compiles that failed (S3234, 2026-12-31)

`python3 -I count.py 2026-12-30T00:00:00Z 2026-12-31T06:00:00Z`, over every builder's transcript and the event logs of those 30 hours:

| counted | number |
|---|---|
| commands that ask `make builder-done` | 328 |
| of them, those with `ONTO_STAGING=1` alone, told as `handing in` before | 51, of 19 tasks |
| runs of a builder's session that compiled | 861 |
| of them, runs with a compile that failed | 70 |
| of those, runs in which no compile was counted before | 60 |

- A failed build's log line holds no `compiled`, and `steps.rs` read that as none. Cargo is asked again at once, for the words of its errors, so one failure writes
  two lines or more: they are counted as one, unless the later one made a crate.
- S3154's step, 1 min 4 s told as `handing in`, reads now, by `make ttt TEXT=2026-12-30T224000Z-to-2026-12-30T232000Z STEP=S3154`: 8.2 s bringing the work onto `staging`
  (a conflict), then 55.7 s: 5.9 s mending it, 49.8 s bringing it on again and compiling, `1c 1f`, the tests not compiled. 2.0 s of the first are `git status, git log, git diff`.
- Three others with `ONTO_STAGING=1` read by hand: S3186, S3197 and S3189 have 1, 2 and 3 such commands, and that many steps of the page say so, S3186's 3 failed
  compiles too. One line read wrong, `running 227 tests (the tests did not compile)`, where one crate's tests ran and another's did not compile: worded again.
- Not counted: a command whose `make` stands in a script's file, which `count.py` does not open.
