# Three figures that look 2 left unread, read by hand (S3127, 2026-12-31 03:22Z to 03:40Z)

| change | figure | the line | read | stands |
|---|---|---|---|---|
| S2936 | `works` | above 0 is a miss | 0 | good |
| S2789 | `unbroken` | above 0 is a miss | 0 | good |
| S850 | `works` | above 60 s in 100 s is a miss | 83.6 s | a miss, held by S2998, open already |

## S2936: FAIL lines of the two suites that name a thing no file here has

Read from the event log, no suite run: `make hooks-test` is refused in a light tree. Each run of a suite leaves a `Phase` line in
`<git common dir>/karo-events/*.jsonl` (`"src":"hooks","step":"suite"`) with its name, its exit code and, where it was red, the kept log.

- The latest runs: `sync-with-main.sh` 03:13:04Z to 03:20:04Z and `make-only-hooks.sh` 03:13:04Z to 03:15:22Z of 2026-12-31, both exit 0, in
  promotion's tree. Its reflog has that tree at `d3bb9b604e` then. That commit is the first parent of `develop`'s tip `92a0bc95fb`, which
  differs from it in six files under `specs/open` and one under `.tooling/logs`. So 0 on `develop`.
- `make-only-hooks.sh` was green in every run on record since S2936 landed (2026-12-29T20:39:24Z).
- `sync-with-main.sh` was red in eight runs, seven from 05:56Z to 06:17Z and one at 22:12Z of 2026-12-30, and green after each group. Two logs
  are still kept: 06:17Z has 2 FAIL lines (a side's row lost in a pull; an exit code of 0 where 3 was wanted), 22:14Z has 1 (`PLAN GATE` missing
  from an output that says an older build ran). None names an absent check, script or target. The other six logs are gone, past the bound of
  kept logs, so what those runs failed on is not known.

## S2789: a stored verdict that the next `make decide` of the same text did not see

- `python3 -I verdicts.py 2026-12-29T21:33:14` joins the transcripts: 105 reviews ended, 51 with no later `make decide` of their task, 36 whose
  next one sent no review, 18 whose next one sent one. In all 18 the task's file was edited between the two or in the same command.
- A second way, by the record alone: the 55 verdicts of 2026-12-30 and 31 in `karo-plan-reviews/*.json` that hold a reviewer and a
  `text_sha256` have 55 different digests, so no text was judged twice.
- The bounds: an edit is seen by the file's name in a command, not by what it changed; a `T` number is one task whatever its feature; a `make
  decide` whose output was cut by `tail` or `grep` may count as `none sent`. The second way has none of the three.

## S850: processor time of the runner that starts the builders

- `utime` and `stime` of `/proc/868348/stat` (the whole process, threads that ended too; 100 ticks a second), builders at work throughout:

| from | to | seconds | processor s | in 100 s | builders | load |
|---|---|---|---|---|---|---|
| 03:22:44.7Z | 03:24:29.9Z | 105.2 | 94.7 | 90.0 | 16 to 13 | 48 to 65 |
| 03:24:29.9Z | 03:26:04.3Z | 94.4 | 72.2 | 76.5 | 13 | 61 to 67 |
| 03:22:44.7Z | 03:26:04.3Z | 199.6 | 166.9 | 83.6 | 16 to 13 | 48 to 67 |

- The runner's build is `5ee376db8f`, which holds S850's landing `da34b1a694`. It was 101.8 s in 100 s before S850 (2026-12-29).
- The bounds: one stretch of three minutes on a busy machine, whose load may stretch the processor time as well. Which thread takes it was not read.
