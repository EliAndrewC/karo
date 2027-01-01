# Large runs whose own line counts no crates (537 T27, 2027-01-01)

**Decides**: that a whole command, a call or a stage is of as many crates as the `test`, `lint` and `cover-run` lines of its command name.

**Counted**: the 14 days of logs to 2026-12-31 read twice from nothing by this task's build on two scratch repositories, which differ by the lists `steps` and `stages` of `worked` in `.settings/step-times.json`, empty in
the first. Slow runs are those of 2026-12-28 to 31 whose load could be taken out.

| | without the count | with it |
|---|---|---|
| slow runs of `promotion:rust-changed`, of 864 | 22 | 2 |
| seconds they lost | 3,745 | 28 |
| slow runs of `check-tier:run`, of 338 | 27 | 27 |
| slow runs of `static:run`, `promotion-fix:run`, `make:promotion-fix` | 0 | 0 |
| slow runs of all steps | 2,704 | 2,684 |
| flags above, below, slower, tail | 73, 6, 13, 131 | 73, 6, 13, 130: the tail of `promotion:rust-changed` is gone |
| `FLIPPED` of `make step-times TEXT=1` | 4 | 4 |
| slow runs named within their estimate, by `look.py 2026-12-27 <the kept days>` | 5, of 6 | 0, of 2 |

On the days kept before this change, `look.py` finds 13 slow runs of the four steps named, all of more than two crates (10 to 88), and 12 of them within their estimate. Three of `static:run` and eight of `promotion-fix:run` among the slow runs of those
days are not slow in either reading here: F537.T26 told of 43, and S3420 has since made the lines of one command's programs one run.

**What this cannot say**: a run that only compiled, or ran hook suites, is of no crate by these lines and is held to one amount. All of `check-tier:run` are so, the four longest read being of 3 to 92 suites: F537.T29. Ten steps estimated by the crate still
have no count: F537.T28. Two trees that run one command in the same minutes are told apart only where a line names its tree; for a stage the larger is taken. A large run is let take its
estimate times its crates, though they go side by side: F537.T30.

**Took**: 155 s of processor time without the count; 248 s with it at first, each call looking through every command, and 186 s, a build of the tool in it, once it looked through its own alone, with the same rows. That first count put
a run's lines together by its number alone, which comes again within days: it gave run 3732544 of `check-tier` of 2026-12-30 the 24 crates of a run of the day before. Held to each run's own time it took 193 s, a build in it; the table is of that reading.

**Again**: `karo-gate.sh measure step-times TEXT=1` in a scratch repository whose `.git/karo-events` is a link to the logs and that has a copy of `karo-lane/lane.jsonl`; then `compare.py` of `2026-12-31/f537-t18-real-work/`, and `look.py`.
