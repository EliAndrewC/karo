# Where a README is asked of (S3446, 2026-12-31)

Question: what the guard on every call cost and caught, and what one check at the commit costs and would have caught.

| what | figure | how |
|---|---|---|
| minutes of `readme-hooks`, 2026-12-31 (UTC) | 36.0, in 2,539 rows | `stop-timing.tsv`, column 4 summed by day for the guard |
| the same, 2026-12-28 to 12-31 | 288.8 | S3427's `results.md` |
| its refusals, 2026-12-28 to 12-31 | 4 | `make guard-log GUARD=readme SINCE=2026-12-28 FULL=1`, each read |
| of those, a README that would have been committed | 1 | the sample project's, in `tests/sample-project`; two were in scratch clones, one only searched for the escape's name |
| commits that changed a README since 2026-08-24 | 15 in 129 days | `git log --no-merges --since=2026-08-24 --format=%h -- ':(icase,glob)**/README' ':(icase,glob)**/README.*'` |
| of those, known to be the GM's own or made on their word | 2 | ef3de86f832 and d65b1f99607, by their subjects; the other 13 were not each asked about |
| the new hook, a commit in a session | 0.026 processor seconds | 20 runs in a row over this tree's index of 20,715 files: 0.156 s user and 0.354 s system |
| the same, a commit that is no session's | 0.016 processor seconds | 20 runs: 0.096 s and 0.221 s |
| the hand-in's ask | no program, no file read | `hand_in/gm_readme.rs` reads the list of names the commit step already holds |
| minutes one README that got through costs | 0.48, a GUESS | one hand-in more to take it out: 479.5 minutes over 993 hand-ins a day (`builder-steps.json`, the row `builder-done: end`) |

Should take: one bash started 0.003 s and one git over the index 0.02 s, 0.023 s in all (a GUESS); the hook stands 1.1 times above it. Its clock
time was not weighed: the load was 52 on 22 cores.

`count.sh` prints the three figures of the `looks` trigger. On this day: 0 READMEs with no word of the GM's, 0 uses of the line, and the old
guard's minutes, which end once the work lands.
