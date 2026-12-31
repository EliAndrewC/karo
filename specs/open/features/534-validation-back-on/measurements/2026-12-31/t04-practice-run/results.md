# 534 T04: the practice run of validation, 2026-12-31

What validation's scripted steps cost and what they waste, for the talk with the GM. Nothing here is mended and nothing is decided. `main` did not move, nothing was
pushed, and no model review started.

## In short

1. **The lint fixer is not cheap.** One call over the 52 crates that changed since `main` took 28 minutes before it looked at a single crate by itself. It was stopped at 45
   minutes with 10 of the 52 judged, every one still red. The whole would take about 1 hour 45 minutes (GUESS: the other 42 at the 85 seconds the ten averaged).
2. **Without the fixer, the checks took about 33 minutes** with nothing kept from before: 6 of preflight, then 27 of the static checks, with the hook suites beside them.
3. **Again with nothing changed they took about 18 minutes, where the green ones alone need about one.** A red answer is never kept, so everything red is worked out again.
4. **`make done` cannot pass on `develop` today.** Its first step, preflight, is red, so it stops there after 17 seconds. Four other checks behind it are red too.

## How it was run

- **Commit**: `develop` 86e4a8612b, 421 commits ahead of `main` (9a5a8ca1fa). It does not hold 534 T02, still on `staging`. T02 takes out a model review that this run does not call.
- **Two places.** The fixer, preflight, the hook suites and the push's checks ran in a private clone. `make static` refuses a clone, so it ran in the pool tree b3 on the
  same code. In validation they are one tree and share the machine, so the legs' totals below are put together from the two, not timed as one.
- **Load**: 9 to 45 on 22 processors, other builders at work. A quiet machine would be faster; that was not measured.
- **Legs**: 1, as it stands; 2, again with nothing changed; 3, after a new six-line function in one crate, `land_filing`.
- **Leg 1 was started again** after its preflight, as `make static` and `make hooks-test` refused at once in the clone and their scripts were then called by themselves. Its fixer
  and preflight figures are from before that, the rest from after.
- The fixer ran over all 52 crates in leg 1 (stopped), the first 5 in leg 2, and the edited one in leg 3.
- **The runner's own code was not run**: forming a batch, answering a red, pushing. The first real batch is its first test (FR-013).

## Each step, in seconds

"Waits" says whether validation stands still for the step, or whether it runs beside a longer one.

| step | leg 1 | leg 2 | leg 3 | outcome | waits |
|---|---|---|---|---|---|
| lint fixer, one call | 2,699, stopped (52 crates) | 633 (5 crates) | 181 (1 crate) | red | yes |
| preflight | 361 | 26 | 9 | red | yes |
| static checks, whole | 1,619 | 1,048 | 738 | red | yes |
| - lint | 1,618 | 1,046 | 738 | red | yes, the longest |
| - coverage, with every crate's tests | 530 | 289 | 233 | red | beside lint |
| - format | 81 | 22 | 18 | green | beside |
| - guard deps | 55 | 24 | 17 | green | beside |
| - dead code | 29 | 25 | 32 | green (3: red, the edit's own function) | beside |
| - tree scans | 20 | 24 | 23 | red | beside |
| - the other 13 | 4 to 14 each | 6 to 14 | 6 to 14 | file-scale red | beside |
| hook suites | 604 | 470 | 791 | red | beside static |
| counters-inert | 4 | 5 | 14 | green | after the suites |
| the push's checks, five | 7 | 18 | 7 | red: push-checks, `gated-check` (no `make done` was green), and the clone's plan gate | yes |

Five crates were also fixed one call each, as the lane does: 189, 23, 62, 186 and 94 seconds, 554 in all.

## What was wasted, biggest first

1. **The fixer does most of its work twice.** One call first fixes and lints all the crates together (19 minutes for the gate's, 9.5 for the guard's). Then each crate that is
   still red is linted again by itself, with up to four more rounds to look for unused imports. 49 of the 52 are red for faults no machine mends, so nearly all pay for both.
   Run again over 5 crates with nothing changed it took 633 seconds and changed no file.
2. **Lint looks at the crates one after another**: 52 in a row, a middle of 22 seconds and at most 116. This was chosen on 2026-12-06, when coverage was the longer step in 14 of 15
   runs. Lint is now 3.1 to 3.6 times coverage in legs 1 and 2, so the reason no longer holds. The trial of that day also found three at once no faster, so it needs a new trial.
   That trial had 2 to 7 crates a run and this one 52, as `main` is far behind, which may be why lint is the longer step here: a new trial says which size of batch it is for.
3. **A red answer is not kept.** In leg 2, 49 red crates were linted again (1,029 of the 1,046 seconds) and 74 red crates ran their coverage tests again (239 seconds). For
   coverage the cause is the 2,737 lines no test reaches, known since 2026-12-30: until they are worked down or listed as known, each attempt pays for those crates again.
4. **No hook suite is ever kept, so all 93 run each time.** All 93 ran in each leg and none was kept. One suite's own test setup does it. `test-karo-gate.6.sh` makes a
   small repository of its own, and the gate run in it marks the whole run as "run on other code", at `scripts/gates/karo-gate.sh:420`, within about 5 seconds. From then on
   `tests/hooks/hookrun.sh` keeps nothing. The fixer's edits are not the cause: with them in place, seven other suites run singly were each kept. The independent reader
   traced this, in `read-by-another.md`. Keeping the variable `KARO_SUITE_OTHER` from that setup should mend it (GUESS). A whole run with that mended was not tried, nor one in
   a tree with no edits, and another long suite could make the same mark later in its run.
5. **The fixer's edits make the gate's tools build again**: preflight took 361 seconds in leg 1 and 26 in leg 2. Of the 361, 195 were the build of `karo-gate-measure` and
   146 a wait for a compiler place, which the fixer's edits alone do not explain. The rebuild has a reason, since the code did change. It would come once if the fixer ran,
   then the tools were built, then the checks began.
6. **`counters-inert` does nothing**: it says of each of the 88 crates that it has no counters, in 4 to 14 seconds.

In leg 3 one crate had changed, and lint, coverage and the hook suites did nearly all of leg 2's work again. That is causes 3 and 4 once more: the reds and the unkept suites
hide what the edit alone would cost, so this run cannot say it.

## What no longer works

- **The fixer can fix nothing in a crate and not say so.** In `checks`, one fix of clippy's (`needless_raw_string_hashes`) leaves code that does not compile, in
  `documents/escape_records/tests.rs`. cargo then takes back every fix in that crate and still ends well, and the fixer does not pass its warning on. Seen by asking clippy
  directly. How many other crates it happens in was not counted.
- **Preflight is red**, by 6 lines: `lane-events` (its target and its file) is missing from the page on measuring, and `cited-rules`, `labels`, `look-script` and `question-reword`
  are not ruled in or out.
- **Red behind it**:
  - lint: 49 of 52 crates.
  - coverage: 2,737 lines in 74 crates.
  - tree scans: 3 of 20 (escapes with no record, names of `main`, and preflight's same 6 lines).
  - file-scale: 2 files over 1,000 lines, `.claude/workflows/close-out.js` (1,176) and `ttt/story.rs` (1,039).
  - one guard message, `measure-hooks`, 1,810 characters where 1,800 are allowed.
- **Two tests that do not always answer the same**, in the coverage run: `a_heartbeat_due_is_answered_with_its_fields` (`lane_watch`), red in leg 1 and green in 2 and 3; and
  `the_finds_of_a_tree_cleaned_before_its_release_are_filed_first` (`task_tree`), green in leg 1 and red in 2 and 3. The second, red twice running, may be no matter of load. Why
  was not looked into.

The fixer itself changed 29 files, with no crate's build broken in the ten it judged. 534 T01 left it to this run to show that over every crate (SC-001); that is not shown.

## Reds that came from the clone, not from `develop`

- `guard-file-hooks` and `make-only-hooks`: 57 failures in the clone, green in the pool tree. They ask whether an edit is refused, and one in a scratch folder is allowed.
- The plan gate: red in the clone, which has no review records, and green in the pool tree.
- The first build of the gate's tool, 219 seconds. A clone is not handed the shared build; a tree of the real repository is.

## What was not learned

- The fixer's whole time over 52 crates (stopped at 45 minutes), and any time on a quiet machine.
- Whether the runner's own code still works.
- What one attempt costs once the reds are gone, which is the figure for SC-005, "under an hour".

## Counted how

`steps.tsv` holds each step of the clone: leg, step, start (UTC), seconds, exit code, load before and after. The fixer's 2,699-second
call was not timed by the step script: its row is from the event log, 06:40:46 to its stop at 07:25:45. The static steps' seconds are `make static`'s own lines. Lint by crate is from the
`lint` lines of the event log. One run a leg, so no figure has a spread; the one repeat is leg 2 of leg 1. Again: `make lint-fix CRATE="<crates>"`, `make preflight`, `LINT_OWN=origin/main make static`,
`make hooks-test`, `make counters-inert`.
