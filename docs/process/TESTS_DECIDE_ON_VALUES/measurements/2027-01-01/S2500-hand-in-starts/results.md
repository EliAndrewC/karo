# The real git that the hand-in's tests start, by test (S2500, measured 2027-01-01)

`by-test.sh` on `land_hand_in`'s own test program in the builder's tree, at develop 8e1a5a2775 and with the change; two runs of each new program gave the same
count to within one. `git` started past `karo_os`, by a script or a `make`, is not in it.

| | before | the eight tests moved | the reader's places found first |
|---|---|---|---|
| starts of a run | 1,354 | 719 | 438 |
| of them on a thread of the hand-in's own, which no test is named for | 276 | 288 | 6 |
| tests of whole hand-ins on the real git | 9 | 1 | 1 |

**Why the count had grown.** The gate's log, the crate's own line at promotion: 1,362 on 2026-12-28, when S2313 had landed; 1,934 at most on 2026-12-29; 1,638 on
2026-12-31; 1,353 on 2027-01-01. Two things multiply. Each whole hand-in on the real git takes every git question that a later change adds. And since S2927
(2026-12-29) each hand-in reads for its ledger rows on a second thread, where the git in memory, which answers the test's own thread, does not answer: 259 of
264 starts of the tests that hold their repository in memory were that thread's `git rev-parse --git-common-dir`, by a stand-in `git` that wrote its words down.

**What the tests still catch.** Five faults put in at once, a reset left out after a refused commit and one after a refused ref of a fix-up, the put-back of a
withdrawal left out, an index that is gone taken for kept, and a refused merge taken for a clean one: five of the eight
moved tests were red, at least one for each but the second, whose test stops at the first. 109 of 360 in all, since the fault in the kept index stops most
hand-ins.

**Other crates with threads**, by their programs as last built: `-` is 29 of 94 starts in `core`, 22 of 164 in `lane_dispatch`, 15 of 955 in `lane_tier`, 7 of 27
in `lane_batch`, 6 of 1,276 in `land_filing`, 4 of 1,341 in `task_tree`, 198 of 32,745 in `lane_flow`, and none in `checks`, `cohort`, `measure_usage`, `plan`,
`process_checks`, `process_claims` and `tree`. None grows with its tests as this one did.

**What is left**, 438: 110 and 33 in the live scripts' four tests, 166 in the staging's five, whose subject is what `git add -A` stages, 63 in the one that shows
git running the formatting hook, and some 60 in small tests of one question each.
