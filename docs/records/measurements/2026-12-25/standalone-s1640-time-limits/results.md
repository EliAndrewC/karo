# Every time limit in the tooling, and what each one stopped (standalone S1640, 2026-12-25)

The GM asked on 2026-12-22 (RN-235) whether our timeouts were considered or arbitrary, and whether they save us anything. This lists the
limits, says where each value came from, and counts what they stopped.

## The answer

**Most values are guesses.** Of the 335 times written into the Rust tools, 235 are marked as a guess where they stand, 2 give a measurement
alone, 50 cite a process decision and 48 say nothing. A guess often stands beside a measurement it was set against.

**Where a limit fired often, it mostly stopped work that was still going.** The three that stopped the most of it:

| Limit | Stopped | What it stopped | Today |
|---|---|---|---|
| A guard build, 600 s | 123 builds in 30 days | Working or waiting in line: 111 were followed by a finished build in the same tree, 12 by none within 6 hours | Mended on 2026-12-25 (527 T73): only a build that writes nothing for 600 s is cut |
| `make task-add`'s wait for another filing, 120 s | 11 filings in 14 days | Filings that would have gone through later; the filing in front was not seen to hang | The lock is held to the end of the checks on what was filed (S1142, S1485) |
| The early conflict check, 10 s | 34 calls showed one on 2026-12-25, some of them quoting another's | A check that was slow, not stuck | Mended the same day (S8): 0 of 12 trials passed the limit after |

**One limit fired mostly on what was finished.** The lane's runner ended 8 builders for a silent transcript. Seven had written their final message 12 to
19 minutes before and only their process was left. The eighth, 491 T43, was waiting on purpose for another task to land.

**The commonest limit loses little.** Builders ask for a long check in slices of 170 s, and the check runs on between them. Of 1,531 calls
cut by a limit in 14 days, 1,241 ran a check that carries on. 86 ran another make target and lost its work, 20 of them `make guard-messages` (S1071).

**The shared fault is counting time spent waiting in line.** The guard build and the hook suites both did, and both are mended. The lock
on a build directory still does (S1725).

## What was counted

- **A limit**: a time after which a tool ends, refuses or gives up on something. How often a tool looks, how long a record is kept and when
  an alarm is raised are times too, but stop nothing. They are in `every-time-value.tsv` and not in the tables below.
- **The list**: `every-time-value.tsv`, 395 rows: 335 from the Rust tools, 36 shell defaults, 14 hook entries and 10 settings. `list.sh` makes it, by the name
  of each constant. A time written straight into a call has no name and is missed; the ones met by hand are in the tables.
- **Stops**: three sources. The event log from 2026-11-25 and the lane's log from 2026-11-28, both to 12-25. The transcripts, which reach back only to 2026-12-12, so a
  count from them covers 14 days and not 30.
- **Stuck or working**: read from what came after the stop: a finished run of the same thing, or the last lines of the transcript.
- **Not seen** means the limit's own words were searched for and only source text or a test's output held them. **Not counted** means no log
  records it, or its words were not searched for.
- The counts can still grow: the logs were read at about 21:50Z on 2026-12-25.

## Limits that stopped something

| Limit | Value | Set from | Stopped | Stuck | Working or waiting |
|---|---|---|---|---|---|
| Builder's own slice, `timeout 170` (`common.md`) | 170 s | the 180 s at which Claude Code moves a call | most of the 1,509 calls that carried their own limit | 0 known | 1,236 carry on, 84 other make targets, 80 waits, 109 other commands |
| Claude Code's default for a command | 120 s | Claude Code | 3,104 moved to the background, 22 cut | not told apart | they run on; a builder's is stopped 10 minutes later |
| Claude Code's longest, given to a builder's checks (`TIMEOUT_MS`) | 600 s | Claude Code's own maximum | 695 moved to the background | not told apart | they run on |
| Guard build (`L7R_GUARD_DETACHED_SECS`, and a suite's `L7R_GUARD_BUILD_SECS`) | 600 s | GUESS | 123 | 0 known; 12 unsettled | 111 |
| Hook suite (`HOOKS_SUITE_TIMEOUT_S`) | 1,200 s | 2.8 times the slowest green run of 28,508 | 3 in the event log; `source-block-hooks`, `clone-sync-hooks` and `set-down-hooks` in kept outputs besides | not settled: 2 are `sync-with-main` on 2026-12-01, the suite whose hang the limit was made for | 1 waiting in line, `source-block-hooks` on 2026-12-24; the rest not settled |
| Silent builder (`SILENT_S`) | 600 s, 600 more under a make, 1,800 under a hand-in | GUESS | 8 | 7, finished | 1, waiting on purpose |
| Finished builder's process (`REAP_S`) | 900 s | GUESS | 31 | 31, its run ended, its report, hand-in or final message in, or its task withdrawn | 0 seen |
| `make task-add`'s lock (`LOCK_WAIT_S`) | 120 s | GUESS, against 15 s of checks | 11 | 0 known | 11, the wait behind a filing at work: a filing takes 18 s at the median and 182 s at the 99th of 100 |
| Early conflict check (`meets-staging.sh`) | 10 s | GUESS; the GM: not to be raised | up to 34 | 0 | all |
| Lock on a build directory (`runlock.rs`) | 1,800 s | GUESS | 1 | 0 | 1: the run in front stood 39.5 minutes in line for a compiler place |
| Build slot (`slot.rs`) | 900 s, longer while the holders compile | a 589 s build | 1, after 1,703 s; it ran on without a slot | 0 | 1 |
| The landing's wait for the claims round (`CLAIMS_WAIT_S`) | 1,200 s | cites a decision, no measurement | 1 (lane-348) | neither: uncommitted changes stood in the way | |
| A tree's commit lock (`clone_lock.rs`) | 300 s | cites a decision | 1, 2026-12-23 | not settled | not settled |
| Edit hook's fetch of GitHub (`SYNC_FETCH_SECS`) | 10 s | GUESS, over 290 fetches with a median of 0.26 s | 2, counted by 494 T45 | 2 | 0 |
| Hook entries (`.claude/settings.json`) | 60 s; 600 before a tool; 900 at setup; 2,760 idle; 86,400 watchdog | not stated there | 0 of ours; 2 of another hook at its own 5 s | | |

## Who set each, what it costs in waiting, and what it stops (added 2027-01-01 for RN-235 and RN-237)

For the limits that stopped something. "Set by" is the task whose commit brought the limit in, read with `git log -S` on its name or words;
no person is named, every commit being a session's. "Waiting" is the value times the count, or a measured sum: time spent before a
stop, whether anyone sat idle for it was not measured. A stuck thing is held for the whole value before its limit ends it. "Stops" is read
from the code or the words of the limit as they stood in this tree on 2027-01-01, not as they stood when the stops were counted.

| Limit | Set by | Waiting before its stops | Stops: the one part, or more |
|---|---|---|---|
| Builder's slice, 170 s | 464 T86 | none lost where the check carries on: a turn a slice | the one call; the check runs on |
| Claude Code's default and longest, 120 and 600 s | Claude Code; the 600 s for a builder's checks, 468 T263 | 22 calls cut at 120 s, 44 minutes at most | the one call |
| Guard build, 600 s | 449 T004, detached by 451 T452 | 25.3 hours of building over the 123 (`guard-builds-cut.tsv`) | that one build |
| Hook suite, 1,200 s | 469 T09 | 1 hour over the 3 in the event log | that suite and its processes |
| Silent builder, 600 s | 477 T515 | 7 finished builders' processes left 12 to 19 minutes | the whole builder, its work briefed again |
| Finished builder's process, 900 s | 477 T05 | 7.75 hours over 31, of processes with nothing left to do | the whole process, its work done |
| `make task-add`'s lock, 120 s | 451 T84 | 22 minutes over 11, then the filing begun again | the waiting filing, not the one in front |
| Early conflict check, 10 s | added 2026-12-23; the GM on 12-24: not to be raised | under 6 minutes over 34 | more than the part that is slow: the whole `builder-checks` run is refused, though only one question went unanswered |
| Lock on a build directory, 1,800 s | 451 T23 | 30 minutes, 1 | the waiting run |
| Build slot, 900 s | 451 T284 | 28 minutes, 1 | nothing: the waiter goes on without a slot |
| Claims round, 1,200 s | 405 T50 | 20 minutes, 1 | the landing, so every task in it |
| Tree's commit lock, 300 s | 477 T211 | 5 minutes, 1 | the waiting writer |
| Edit hook's fetch, 10 s | 494 T45 | 20 seconds, 2 | the fetch |
| Hook entries | 60 s: 449 T005; 600 s: 449 T040; 2,760 s: 451 T201 T202; 86,400 s: 477 T488; 900 s: a commit with no task id (`93b3d9fed83`) | none of ours | that hook's process |

Who set the other limits, and whether each stops one part or more, is in the next section.

## Who set the other limits, and what each stops (added 2027-01-02, S3774)

`set-by.tsv` has one row for each row of `every-time-value.tsv` (395): whether it is a limit, the task that set it, the commit, and for a
limit whether it stops one part or more. The rows: 122 limits that are not among the 14 above, 14 rows of the 14, and 259 that stop
nothing (how often a tool looks, how long something is kept or counts, when something is said, a default that is no time).

**Of the 122 limits, 114 stop the one call, wait or process that ran out. Eight stop more:**

| Limit | Value | Set by | What it stops beside the part that ran out |
|---|---|---|---|
| A test program (`alive.rs`, `CEILING`) | 900 s | 461 T107 | every process under it; the whole gate run is red |
| Reading a plan's history (`plan/history.rs`) | 300 s | 477 T530 | the whole gate run is red |
| A filing a pass was left for (`FILING_WAIT_DAYS`) | 1 day | 502 T71 | the session's whole filing is refused |
| The runner asking git for a tree's git dir (`GIT_DIR_WAIT_S`) | 30 s | 462 T637 | the runner's batch step |
| The edit hook's sync-in (`SYNC_BOUND_S`) | 25 s | 500 T70 | the edit is refused, not only the sync |
| A disk sweep's run (`SECS`) | 900 s | "A disk sweep that a busy machine can run" (`b1534d8382d`) | everything the sweep had not begun |
| A batch's bar of minutes (`repeat.rs`, `MINUTES`) | 90 min | 499 T36 | the whole runner stops, its batch left open |
| A process a test left (`left.rs`, `GRACE`) | 1 s | 451 T470 | the process is ended and the crate's run is red |

**One of the eight has stopped something, and the tables above miss it:** the 90-minute bar stopped the runner 5 times on batch `lane-634` on
2026-12-21 (`grep "past its bar" lane.jsonl`, the `owed` lines). The other seven were not searched for past what the tables above say.

**How each was found.** The setter is the first commit whose diff adds a declaration of the name, a move between files followed (one pass
of `git log -p` over `rust/`). A second reader found setters that were only a move's commit; those named were mended, and others may stand.
Where that commit is a port of 449, the task is the one whose script held the name first. A shell default,
a hook entry and a setting: the commit that first wrote the name or number. A commit with no task id is named by its subject. "Stops" was
read from the code's use of the value and the comment beside it, by hand, one line a limit, and not by running it; a hook entry's is Claude
Code's own handling of a hook that runs out, not read.

**Limits of this reading.** The rows marked as stopping nothing were sorted by their comments, not by every use of each, and the second
reader's finds among them were moved; more may be misplaced. A limit ported or renamed under another name is credited to the commit that renamed it. The map project's code
left this repository on 2026-12-29 (`d96f2db62bb`), so its limits (browser, search server, archive, pages, sources) are traced but no longer
stand here; their use was read at the commit before, or from their comment. The guard wrapper's defaults are now in `karo-guard.sh` under
`KARO_` names. A time written straight into a call has no name and is in neither list.

## Limits not seen to stop anything

| Limit | Value | Set from |
|---|---|---|
| A test program (`alive.rs`) | 900 s | 1.2 times the slowest honest crate, 12.6 minutes; GUESS |
| Reading a plan's history (`plan/history.rs`) | 300 s | 60 times the usual 5 s; GUESS |
| A browser's answer; its crop of a glyph (`cdp.rs`, `depiction.rs`) | 90 s; 180 s | none stated |
| A search of the history for a word, and its wait for another (`word_origin.rs`) | 60 s; 50 s | GUESS, to end inside 120 s |
| `make verify`'s wait (`verify_wait.sh`) | 5,400 s | GUESS |
| A wait for a file or a condition (`WAIT_CEILING_S`, `CEILING_S`) | 5,400 s | cites a decision; GUESS |
| A restart's reviewer (`REVIEW_S`) | 1,800 s | GUESS; 13 reviews ran |
| A builder's own check that holds its end (`CHECKING_S`) | 5,400 s | 1,638 runs, the median 58 s, the longest 5,692 s; GUESS |

## Limits whose stops no log counts

| Limit | Value | Set from |
|---|---|---|
| One fetch for the source archive; its lock | 1,800 s; 600 s | six times one fetch of 291 s; none stated |
| A page fetched to check a quotation (`verbatim/fetch.rs`) | 20 s | none stated |
| A page's body, a map's raster (`serve.rs`, `lit.rs`) | 30 s; 60 s | Playwright's default; reasoned, not measured |
| The meaning search's server: a caller, a start (`embed`) | 10 s; 60 s | GUESS |
| Backup push to GitHub (`SYNC_BACKUP_SECS`) | 120 s | not stated there |
| Sync-in's lock; the edit hook's; its whole run (`SYNC_LOCK_WAIT`, `SYNC_HOOK_LOCK_WAIT`, `SYNC_BOUND_S`) | 30 s; 5 s; 25 s | 17 to 28 s a hold; GUESS; GUESS |
| A swap of a git ref (`REF_LOCK_WAIT_MS`) | 10 s | GUESS |
| A build of the shared tools (`L7R_TOOLS_WAIT_SECS`), a tool's trial (`L7R_TOOLS_SHELL_SECS`) | 1,800 s; 30 s | not read |
| A filing or hand-in in one tree (`in_flight.rs`); a filing of the clone (`FILING_S`); one after a landing (`again.rs`) | 900 s; 1,800 s; 600 s | GUESS; the slowest seen 279 s; GUESS |
| A follow-up's lock; a tier review's | 120 s; 30 s | as `make task-add`'s; none stated |
| A cargo lock while a link is healed (`stale.rs`); the run lock's record; a run under load | 120 s; 10 s; 3,600 s | a build of 82.7 s; GUESS; GUESS |
| Runner and lane: start, stop, kill, git asked again, a briefing, a dispatch | 5; 10; 10; 30; 5; 120 s | GUESS |
| End of an agent, TERM to KILL; of a stopped builder | 60 s; 10 s | GUESS |
| The host's diagnostics; `claude respawn`; the watchdog's restart | 5 s; 60 s; 90 s | 0.56 s a call; 1.2 s a respawn; GUESS |
| Small locks: repairs, reviews, rulings, turns, backup, research, usage, read mark | 30; 30; 30; 30; 1; 10; 60 and 1; 5 s | GUESS, or not stated |
| Hooks asking a program: the builder's stop, a shell parse, git, a lapse read, the ledger | 40; 10; 5 to 30; 60; 1 s | GUESS; the ledger's listing took 6 to 21 s under load |
| A research session's stall (`STALL_AFTER`); a plan review's hold (`HOLD_MAX_S`) | 900 s; 1,800 s | cites a decision; reviews of 1 to 4 minutes |
| The disk sweep: a run; its sizing | 900 s; 120 s | GUESS |
| All Stop hooks together (`STOP_BUDGET_SECS`); a test holds it, nothing is cut | 1 s | set |

## What it means

1. **No limit should be raised on this.** The guard build and the hook suites were mended by not counting time in line, with the same number kept. The
   conflict check was mended by doing less.
2. **Three faults are left, each a task**: the build directory's lock (S1725), the silent-builder limit on a builder that waits on purpose (S1726), and `make task-add`'s lock, held while the checks run, so the next filing is turned away (S1142, S1485: the cause as their task lines give it).
3. **The times that say nothing of their source have a task** (S1727). None of them was seen to stop working things often.

## How far to trust it

- The 123 guard builds were checked one by one by the log: each cut, then the next build in that tree that was not cut. A long chain of cuts
  counts each cut, so 111 is cuts and not separate jobs. `guard-builds-cut.tsv` lists them. The first is of 2026-12-01, and 101 fell on 2026-12-23 to 25.
- The label of a Rust value is read by pattern from the comment above it, so a few may be sorted wrongly.
- The `make task-add` refusals were first counted as 88, with results that only quote the refusal. `refusals.sh` counts refusals alone, by the feature's name: 11 (2 on 2026-12-22, 8 on 12-23, 1 on 12-25). An earlier count (`docs/process/TASK_ID_FROM_ONE_WRITER/measurements.jsonl`) found 12 since 12-21. Some older transcripts are gone, so both may be low.
- The same words quoted in a later command count again. For the conflict check this could not be told apart, so its figure is a ceiling. For the
  suites, the event log's 3 is the firm figure.
- What a stop cost in turns or tokens was not measured. Every guard build and every slice here was one that someone waited on or asked for
  again; how long they waited was not measured either.
