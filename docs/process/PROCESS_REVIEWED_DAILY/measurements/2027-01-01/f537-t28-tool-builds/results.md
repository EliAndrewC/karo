# The crates of a tool build, a format and a lint-fix (537 T28, 2027-01-01)

**Decides**: that a build of our tools is of as many crates as cargo gave a reason of their own, and that five more commands' steps count for their command.

**Counted**: the 14 days of logs to 2026-12-31 read twice from nothing by this task's own build on two scratch repositories. The first has the settings as they were: no `built` that finds anything, `steps` of `worked` three long, no
`a family of crates`. Slow runs are those of 2026-12-28 to 31 whose load could be taken out.

| | without the count | with it |
|---|---|---|
| slow runs of `rust:tool-build`, of 1,486, 793 of them judged | 194 | 165 |
| seconds they lost | 12,644 | 9,767 |
| slow runs of `guard-messages:tool-build`, of 188; seconds | 2; 503 | 2; 443 |
| slow runs of `rust-test:tool-build`, of 34 | 1 | 1 |
| slow runs of the other seven steps | 0 | 0 |
| slow runs of all steps | 2,684 | 2,655 |
| flags above, below, slower, tail | 73, 6, 13, 130 | the same steps |
| `FLIPPED` of `make step-times TEXT=1` | 4 | 4 |
| slow runs named within their estimate, by `look.py 2026-12-27 <the kept days>` | 1, of 13 | 0, of 12 |

**How many of the builds had several changed crates**: of the 920 builds of these five commands since 2026-12-28 that took over 10 s, the load not taken out, 157 name no crate with a reason of its own, 402 name one, 131 two and the rest 3 to over 40. So most slow ones
remain slow rightly: one changed crate low in the tree has up to 87 made again, which is what the review should show. The run that was slow for being large is that of 2026-12-30 05:04, 240 s, 84 crates made for reasons of their own.

**Which steps have a count now**: the five tool builds, and `make:format`, whose calls had none at first even with its steps named: the formatter writes no line of a whole command, so its lines are now found by the call's own time (`worked.rs`).

**What this cannot say**: `rust-compiles:check` and its calls name their crates only from this task's landing on, and no run of `make:lint-fix` or `lint-fix:lint-joined` had a load that could be taken out, so for these four the count is shown by tests alone. A build that names no reason (before 2026-12-28, or whose reasons were lost) is held to one crate. A large run is let take its estimate times its crates, though they go side by side: F537.T30.

**Took**: 275 s of processor time for the 14 days by this task's own unoptimized build, the crates of every build read; 248 s with the settings as they were, a build of the tool in it. A day adds one day's lines.

**Again**: in a scratch repository whose `.git/karo-events` is a link to the logs, with a copy of `karo-lane/lane.jsonl` and of both settings files: `KARO_GATE_OWN_BUILD=1 <tree>/scripts/gates/karo-gate.sh measure step-times TEXT=1`. Without that variable
an older kept build answers, and both readings are the same. Then `compare.py` of `2026-12-31/f537-t18-real-work/`, and `look.py`.
