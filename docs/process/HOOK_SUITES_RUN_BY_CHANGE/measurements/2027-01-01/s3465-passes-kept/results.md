# Passed suites run again after a promotion was cut short (S3465)

Method: `look.py <UTC>` reads the lane's log for a snapshot with no end of its run, followed by one that differs under `specs/` alone, and counts the
suite jobs green in both, from the hooks' Phase lines of the check tree.

- 2027-01-01, since 00:00Z: check-5138 passed 24 jobs (20 shards of `karo-gate.sh`, two of `parts.sh`, `karo-guard.sh`, `land-tooling.sh`), and
  check-5139 ran all 24 again. check-5133 was cut short too, with nothing passed.
- The keys of those suites and all their shards, by `karo-guard deps --keys` in a clone at each snapshot, are the same in both (30 of 30).
- Since 2026-12-25: 3 promotions cut short and followed by one over the same code; only check-5138 had passed any suite.
- Not counted: a run ended by SIGKILL writes no Phase line, so its passes are missed here; they are kept all the same.
