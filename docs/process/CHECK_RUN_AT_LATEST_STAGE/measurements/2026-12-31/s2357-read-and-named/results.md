# A crate that names what changed, tested by its tree readers alone (S2357)

2026-12-31. Question: why did crates broken by a change they do not hold still reach `develop` after `callers_at_promotion` (S1991)?

**Answer.** Two causes. One is a bug, mended here: a crate was not asked whether it names what the change altered where a file its tests read
had moved too. It broke `develop` once (r783) and stood in 22 of 109 promotions. The other let two breaks through and is filed as a task.

## The breaks met after their change was on `develop`

Method: the repairs of `/karo/.git/karo-lane/repairs.jsonl` from 2026-12-26T18:28Z to 2026-12-31T14Z with a red crate, their reports read. For
those from r783 on whose report names a commit at fault, `git merge-base --is-ancestor` was asked of it and the `develop` of the red promotion.

| repair | the change | the crate | why the pick missed it |
|---|---|---|---|
| r744 | S1772 | `land_carry`, `land_run` | they call an unchanged public function whose private helper altered |
| r751 | S1926 | `land_run` | the same |
| r783 | S3111 | `lane_flow` | it names `task_add`'s altered `cli_wrote`, but was already picked for a document its tests read |

r736 was not traced. The faults of r787, r788, r789, r790, r791, r798 and r799 were not on `develop` yet: their own promotion met them, as the
rule means it to. r795, r796 and one red of r797 were hook suites, met after 532 T49 was on `develop`: promotion runs a suite on `develop`'s kept
guard and not the changed one (S3080, open), which fits; that was not tried.

## The bug

check-5042 promoted S3111 at 2026-12-30T19:58Z. Its log counts `lane_flow` among the crates "whose own files changed", then says "only files
its tests read moved - its readers passed on the test program that stands, nothing compiled": 8 tests ran and 241 did not. Two of those were red in
check-5046, 36 minutes later. The callers were asked only of the crates left out of the first pick.

**How often.** Method: `python3 -I count.py 2026-12-30T00:00:00Z <picks>`, `<picks>` being a copy of `measurements/2026-12-27/s2092-further` whose
`callers.py` has `R='/karo/.git'`. It reads the logs' line above and models the pick. Stopped by its time bound at 2026-12-31T09:20Z: 22 of the
109 promotions in that span had such a crate, 33 crates in all. Two of the 22 were S3111's. So the mend builds about 0.3 crates more a promotion.

## What a wider pick would cost, for the task filed

Method: `PICKS=<picks> python3 -I flows.py 2026-12-30T21:00:00Z`. In 65 promotions `land_run` would be tested 33 times more, `land_carry` 32 and
`lane_flow` 36, where a crate they build on changed. This is an upper count, since those the callers already add are in it. Their tests take 6.7, 11.4 and
52.5 s at the median (the logs' `finished in`, from check-4400 on). Their builds were not timed.

## Before the change, for the look

`looks.py` from 2026-12-30T21:00Z: 85 runs, the Rust tests 1.37 minutes at the median, 38 runs with a caller tested.
