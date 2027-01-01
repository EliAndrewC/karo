# What held the time of the tests of `lane_snapshot` (F538.T17, measured 2027-01-01)

**The finding.** One test held 45% of the time of the eleven slowest, and every run waited for it: it crossed seven roads of a batch one after
another on the real git. It now crosses one, and the other six are tests of their own on the git in memory. The slowest test of the crate went
from 3.2 to 0.9 s. **The coverage run's own clock was not read**: a builder runs no coverage, so F538.T17's look reads it against the bar of 15 s.

**Method**: `make test-times CRATE=rust/gate/crates/lane_snapshot`, once on the old code and once on the new: each test alone, the best of three, the
machine's load divided out. No coverage. The load average was 41 to 53 over the first reading and about 23 at the end of the second.

| test | before, s | after, s |
|---|---|---|
| `placed`: a red placed on its change, and before also the six roads below | 3.246 | 0.498 |
| `batches`: the six roads, each its own test | - | the longest 0.052 |
| `stream` | 0.828 | 0.869 |
| `fixup` | 0.728 | 0.723 |
| the other eight over 0.1 s, summed | 2.478 | 1.958 |
| the eleven over 0.1 s, summed | 7.280 | 4.048 |

The eight other tests were not changed: their 0.5 s is the difference of two readings, not a gain. What the change took is `placed`'s 2.7 s, less
the six new tests, under 0.3 s together.

**What is left**: `stream` and `fixup` stay on the real git, as do the eight. The longest of them now sets how soon a run can end.
