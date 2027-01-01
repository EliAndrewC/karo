# S3300: the launcher's suite asked by name, its shards side by side (2027-01-01, 22 CPUs)

- Before: `make hooks-test SUITE=karo-gate` took 8.3 min, 11:51:33Z to 11:59:53Z (S3292's run, from the task's record).
- After: 19:17:00Z to 19:19:19Z, 139 s, 23 shards, 8 side by side, green (`date -u` around one call).
- The seconds the run says (`green (923.3 s)`) are the shards' sum, higher side by side than one after another.
