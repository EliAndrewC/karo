# Promotions red by a scan that compiles nothing (S3498)

Method: `look.py <UTC>` reads the last verdict lines of `make hooks-test` in the promotions' logs (`.git/karo-lane/attempts/check-<n>.log`), and the
Phase lines of `check:pipe-race` under `make builder-checks` in the event log.

- 2027-01-01, since 02:24Z: 3 promotions red by these two scans and nothing else, check-5140 and check-5141 (`pipe-race`), check-5146 (a suite on
  no roster).
- Since 2026-12-25: 8. check-5136 had a `pipe-race` red beside a suite's; check-5012 to check-5015 were red in some twenty places at once.
- The two scans builders do not run, `check tool-signals` and `check rust-tooling`: 6 since 2026-12-25, of which check-5083 and check-5131 were
  theirs and the other four the same broad reds.
- Time, 2 runs each by hand on 2027-01-01: `pipe-race` 0.57 and 0.57 s, `tool-signals` 4.63 and 1.41 s, `rust-tooling` 3.15 and 1.71 s. In
  `make builder-checks` the middle of 3 runs of `pipe-race` was 0.59 s.
- Not seen by the script: the time of `make hooks-orphans` (no Phase line of its own), and a refusal that was wrong.
