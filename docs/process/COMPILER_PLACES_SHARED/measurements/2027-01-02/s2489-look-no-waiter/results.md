# What holds the wait to `develop` past its limits, and the test that stood 600 s (S2489, 2027-01-02)

**One test that hung cost check-5347 ten of its 15.6 minutes; the rest is few compiler places and four repairs.**

| hours (UTC) | no problem, limit 5 | a problem, limit 10 |
|---|---|---|
| 02:24 to 06:24 | 1.4 | none |
| 06:24 to 10:26 | 11.7 | 24.1 |

By `make pace SINCE= UNTIL= JUDGE=review-promotion`, each the median of its kind. With the 600 s taken off the changes that check-5347 carried, and
up to 10 min off those that waited behind it, the first figure of the second row is 9.2 at the most, by 75 changes' landings; the other does not move.

- The test failed on `!long.critical_wanted()` at a load of 54 on 22 cores, and then waited for its own thread for the whole of `poll::HUNG`.
  It passed alone in 0.08 s. With the same assertion made to fail on the mended test the run ends in 0.10 s.
- That two looks met is read from the code, not seen: no log says which lock stood. The test `another_call_s_look_at_a_mark_is_no_waiter_...`
  and a case of test-karo-gate.25.sh hold such a lock and ask.
- Promotion's 34 builds of 60 s and more from 06:24Z to 10:22Z compiled 1.9 crates at once at the middle, 1.0 to 5.6 (`Phase` lines), noted in S2505.

`look.py <since>` counts what would show the mend failing. Since 2027-01-01T10:30Z, before it: 1 such test, 0 red suites, 34 promotions that tested the crate.
