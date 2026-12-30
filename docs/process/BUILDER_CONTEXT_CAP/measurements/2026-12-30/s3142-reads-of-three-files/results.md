# S3142: calls printing 3 or more files - what of them is used, and what an outline or a bar on files would do (2026-12-30)

<!-- PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred -->
**Command.** `python3 -I docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3142-reads-of-three-files/reads.py <tree root>`
(second argument: files a call, default 3). Run 2026-12-30, about 1 minute; transcripts are removed with time, so a later run differs.

**Cases.** 307 finished Opus builders (ran `make builder-done`) started 12-29 and 12-30 UTC in `b*` and `light*` trees, none sampled. A call:
a Bash read that did not error and wrote nothing, naming 3 or more files (for a search also the files in its `path:line` output).
Left out: the Read tool, Sonnet and unfinished builders, python calls, and calls that write. 27.7 turns and 0.81 M price units a builder
(an Opus input token = 1, a cached read 0.1, output 5).

**What they carry.** 3,211 calls, 10.46 a builder (middle 9, largest 33), 35.3 M characters, 37.5% of all tool output printed.
S3140 had 22.7% of what was *carried* (characters times later turns) in 20 sessions; that is another measure.

## Share of printed lines later used

| counted as used | share |
|---|---:|
| the line itself: a word on it new to the builder is named later, or the line (30+ characters) is quoted | 5.6% of lines, 8.9% of characters |
| also any line of a file the builder later edited | 16.8% of lines |
| the whole function, type or section, where one line of it was used | 51.0% of characters |

Rust calls (1,866) give 5.2%, 15.6% and 50.7%; pages (640) 6.0%, 18.4% and 55.7%. 653 calls (20%) had no block used. A line read only
to understand counts as unused, so each figure is a floor on use. Three calls were read by hand: two were reads as described; the third
was a Python edit script counted as a read, and such calls were then left out.

## Outline first (names with line numbers, then ranged reads of what is used)

Priced per call: the characters outside used blocks, less the outline, at 3.3 characters a token (GUESS), each at 1.25 to write and 0.1 at
each later turn; against ONE extra turn (0.1 of the context at that call plus 750 of output) where any block is used. That is kind to the
outline: it assumes the reader picks exactly the used blocks, in one call.

- Saved 15.25 M, extra turns 28.91 M: **net -13.65 M, -5.5% of builder price**, and 8.3 turns more a builder (on 27.7).
- Only on the calls where it would have paid, known by hindsight: 1,011 calls, +5.47 M (2.2%). No rule picks those before the read.
- Rust alone -9.28 M, pages -2.25 M, other -2.13 M, searches -3.38 M. None pays.

## A bar on files a call

| refused at | calls a builder | characters a call | of them in used blocks | mean context |
|---|---:|---:|---:|---:|
| 3 files | 10.46 | 11,004 | 5,613 | 112,848 |
| 4 files | 8.18 | 11,234 | 5,702 | 112,743 |
| 5 files | 6.50 | 11,498 | 5,981 | 111,882 |
| 6 files | 5.41 | 11,832 | 6,270 | 111,011 |

A refusal is a turn, about 12 k units; all the unused blocks of one refused call are worth about 7 k (at 4 per token), and a bar on
files does not by itself keep them out: the same files are asked for in more calls. It loses at every level.

## Decision

Neither is taken. `builder-read-bar` stays on bytes. No lever is filed: none priced positive.
