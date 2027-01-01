# writer-alive.sh's three live cases of section 6b read gone (535 T27, 2027-01-01)

**The run 535 T12 saw red** (05:31Z, transcript of the session in tree b1): a plain run of the suite, none of the guard's build settings, in one call that
also wrote Rust test text holding `until grep ... ; do sleep 10; done`. The tree's own guard was not rebuilt by it (its binary's time: the evening before).

| a live run's quiet file, asked from | before | after |
|---|---|---|
| a plain command | alive | alive |
| under a command whose text holds that loop | gone | alive (the tree's own guard) |

**A second way to the same three red cases**, found while looking: a line of code added to `runs.rs`, no cheap guard built, its build lock held.

| the caller's settings | before | after |
|---|---|---|
| none | 0 red | 0 red |
| `KARO_GUARD_BUILD_SECS=5` | 3 red | 0 red |
| `KARO_GUARD_OWN_BUILD=1` | 3 red | 0 red |
