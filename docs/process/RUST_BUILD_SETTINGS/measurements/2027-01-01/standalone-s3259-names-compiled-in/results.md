# What parted the trees' libraries on 2026-12-31, and is it mended? (S3259)

2027-01-01. **Answer**: no tree's path this time. `karo_project`, the lowest shared package, compiled in the whole of `.settings/project/names.toml` and `push.toml`, which
feature 532 was editing. Each edit compiled every library again in every tree that took it. They are no longer compiled in there. The effect is not yet measured: `look.sh` reads
it after the landing.

| from 2026-12-30T12:00Z to 2027-01-01T08:30Z, builders' trees | count |
|---|---|
| builds in which cargo named one of the two files as why `karo_project` was compiled | 67 |
| libraries those builds compiled, none served | 1,249 (6,942 s, added up over units that run beside each other) |
| commits on `develop` that edited either file | 19 |
| of what tasks' runs asked the cache for, served | 4,473 of 5,892, 75% |

Of 20 commits to the two files since 2026-12-29T22:00Z, 6 added or changed a name that tools fall back on, and would still compile everything again.

## The alarm

The first finding, 2 of 148: 134 of those crates were asked by two runs of `make promotion-fix`, which hold a batch promotion has not yet put in the cache, and 14 by tasks.
`alarm-replay.sh` asks the finding at each line's end over the logs kept: with the runs that name no task left out, five of the six findings since 2026-12-31 go (one of 4 of 130 stays),
and all 11 on the fault of 2026-12-29 stay.

## Not settled

Trees begin at `staging`, so a low package changed there is compiled by each tree until promotion has filled the cache. How much of the other 25% that is was not counted.

## How it was got

`bash look.sh <from>` and `bash alarm-replay.sh`, both here, over the event logs (`units` with their `why`, and the `shared-build` lines). The seconds and the libraries were added up by a
one-off script over the same `units`.
