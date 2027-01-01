# Testing `land_carry` and `land_run` with every change below them (S3314)

<!-- PROCESS: CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion -->
2027-01-01. Question: should promotion test these two whenever code of a crate they build on changed, a private function's too? Their tests
drive a whole hand-in or landing, so they break through functions that did not change, and `callers_at_promotion` does not pick them.

**Answer: no.** It would cost promotion about 44 to 81 minutes a week. The two breaks it would have moved cost about 10 minutes each, and a red
met at a change's own promotion holds promotion and takes a repair builder too.

## What it would cost

- **How often**: `python3 -I added.py 2026-12-30T21:00:00Z land_carry land_run` (run at about 16:45Z). Of 165 promotions, 111 would test at least
  one of the two more: `land_run` 102 times, `land_carry` 89, 1.16 crates more a promotion. Those whose log shows the crate tested whole already
  are left out, and so are changes of comments or tests alone. S2357 had counted 33 and 32 of 65.
- **How long**: `python3 -I cost.py 2026-12-30T21:00:00Z land_carry land_run lane_flow`. Over 210 runs a crate more goes with 0.11 minutes more of
  Rust tests, by a least-squares line beside a term for `lane_flow`. So 0.13 minutes a promotion. At about 90 promotions a day (165 in 43.75
  hours) that is 81 minutes a week; the Rust tests were the longest check in 115 of the 210 runs, which leaves 44 that anybody waits for.
- **A check by hand**: a line added to a private function of `task_tree`, its own tests run first, then the two crates: 39 s to build and test
  both, one reading at a load of about 45. In a promotion they share their build with the others, so this is the upper end.
- **A narrower list**, the crates of the hand-in and the landing with `shared/lane` and `shared/records`: still 55 and 51 of the 165. It was
  picked by hand, to hold the crates the two breaks came through.

## What the breaks cost

Method: `cost.py`'s lines of `repairs.jsonl`, the events of check-4259 to check-4263 and check-4439 to check-4443 in `lane.jsonl`, and
`git merge-base --is-ancestor` of each change and its repair against each `promoted` develop.

| repair | the change reached `develop` | met | the mend |
|---|---|---|---|
| r744 (S1772) | 2026-12-27T16:06Z | 16:10Z | develop moved to it at 16:19Z |
| r751 (S1926) | 2026-12-28T06:29Z | 06:42Z | handed in 06:50Z; on `develop` 07:37Z, held since by another red, in `rust/gate` |

The other changes of check-4440 were promoted at 06:44Z, since the red was `develop`'s own. From 2026-12-28T08:00Z to 2027-01-01T16:45Z no repair
of `develop`'s own red names either crate.

The seven reds met in their own promotion from r786 to r798 in `land_carry` or `lane_flow` held the next promotion for 9 to 29 minutes, each
with a repair builder. So meeting such a break earlier saves neither the hold nor the builder.

## What this does not show

The line through the runs is no experiment: larger changes bring more crates and more building. Time lost by a builder whose own checks met
the broken crate in between was not looked for. That `develop` stood broken for 13 and 68 minutes bounds it.
