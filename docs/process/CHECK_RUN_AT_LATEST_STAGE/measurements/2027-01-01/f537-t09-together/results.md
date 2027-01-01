# Promotion's two long checks: what side by side can save (F537.T09, 2027-01-01)

**Question.** How many minutes of promotion's runs does the shorter of the two long checks take, and how often does a suite or a test fail
for lack of room?

**Method.** `python3 looks.py <start> [<end>]` over the lane's log and its attempts' logs, each `run` line that names both checks, a repair's own
runs of them among them.

| span | runs | whole, min | tests | suites | longer of each pair | mean run | suites out of time | crate tests passed alone |
|---|---|---|---|---|---|---|---|---|
| 2026-12-24T00:00Z to 12-30T21:12Z | 36 | 142.0 | 48.6 | 92.4 | 103.1 | 3.94 | 0 | 1 |
| 2026-12-30T21:12Z to 2027-01-01T00:50Z | 108 | 855.8 | 302.8 | 547.2 | 621.3 | 7.92 | 3 | 5 |

**Answer.** At most 229 of 856 minutes, 27%, in 28 hours: 7.9 minutes a run to about 5.8. What is saved in truth is that less what each check slows
beside the other. **Not measured here**: nothing but promotion's own runner runs the two in its tree, so the slowing shows only once this stands on
`develop`. Of the spans' three suites out of time, two are `karo-gate.sh.23` and one is `sync-with-main.sh`, all with the checks still in turn.

So 7.4 in 100 runs failed for lack of room in the later span: a suite out of time, or a crate test that failed and passed when run again alone.

**What it cannot tell.** A suite that a full machine fails in any other way is not run again alone, so no count tells it from a fault.
The mean run doubled between the two spans with the checks in turn, the tests from 1.35 to 2.80 min and the suites from 2.57 to 5.07, by what was
changed and by the load. A later mean is
read beside the sums of the two checks, and where they moved as well, by the setting `check-tier-together` on and off in turn for some hours each.
