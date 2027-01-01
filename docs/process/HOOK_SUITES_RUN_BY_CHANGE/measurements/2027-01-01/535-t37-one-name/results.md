# Two names in SUITE= run as one suite (535 T37, 2027-01-01)

`tests/hooks/hookrun.sh --suite` asked for `escalation-hooks make-only-hooks`, each runner with a git directory of its own, one run each:

| runner | what it said | records kept |
|---|---|---|
| before | `test-escalation-hooks make-only-hooks.sh green (0.5 s)` | `.green`, `.s` and a rendering under both names |
| after | `SUITE= takes one guard`, refused | none |

The cause: `--jobs` prints `<suite> <job>` with a space between, so the second name was read as the job. `tests/hooks/make-only-hooks.sh` is the
guard's own link, green on an empty stdin.

`look.py` counts what the looks ask. Before the two records of 06:29 were deleted from the common git directory: 2 records under two names. After: 0.
Of 96 single names 0 are refused, and of their 95 pairs 0 are let by.
