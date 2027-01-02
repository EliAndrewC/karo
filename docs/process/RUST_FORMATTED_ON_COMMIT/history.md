## 2026-12-29: a builder's checks format nothing (S2904)

- **Weighed**: `make builder-checks` rewrote each changed Rust file before anything else (462 T586), against the GM's word of 2026-12-29:
  "formatting should not be run every time we make a change. It should be run once at the end". A first attempt at that trouble.
- **Taken**: `once_at_commit`. What the step also caught is asked with no file written, beside the test run's reading: 68 of 953 runs were red
  at it on 2026-12-28 (S2501).
  A repair's commit, made by `git commit-tree`, runs the hook itself now: the old step was all that formatted its code.
- **Rejected**: leaving that to the compile: each such red would wait for a build slot first. And mending an assert's message at the hand-in: it
  would change code after its tests were green. The builder runs the one command the red prints.
- **Measurements**: measured 2026-12-29 (the format's own lines in the last day's transcripts, each telling counted): 469 of 1,306 runs rewrote
  a file. 29 distinct mends of an assert's message were told, and each such is now a red before any compile.
- **Reopens**: a coverage red at promotion for an assert's message that a builder's green passed, once.

## 2026-12-16: a pre-commit hook formats, and the gate's check stays

- **Weighed**: how Rust comes to be formatted with no one remembering to, which the GM asked for (477 T658, his words in
  `specs/477-lane-builder-followups/request.md`). Until then `make static` and the lane gate checked the format and `make lint-fix`
  applied it. 477 T658 measured before anything was built: 0 of the lane's reds or fix-up rounds were formatting's alone in 7
  days, and the one format red of 160 gate runs came from a commit made by hand past `make builder-done`.
- **Taken**: 477 T665's git pre-commit hook, as `staged_formatted`, `staged_text_only`, `never_refuses` and `set_in_every_tree` state
  it; `why.md` gives each rule's reason.
- **Rejected**: a hook that refuses a commit it cannot format. It would stop the lane's commits and the replays of `make file-staged`
  (477 T665's plan, `specs/477-lane-builder-followups/archive/plan-done/462-T665-T665.md`).
- **Rejected**: dropping the gate's `rust format --check` once the hook stands (477 T665 and
  `docs/process/audits/format-check-kept.md`; `gate_check_kept`). The one escape measured was a commit made by hand, the kind a
  skipped hook lets through again. The check costs 19.2 s a gate run, the mean of 160 runs
  (`docs/process/RUST_FORMATTED_ON_COMMIT/measurements/2026-12-16/477-t658-format-reds/record.md`).
- **Reopens**: for the gate's check, 0 of the last 50 landed tasks with a format red, the hook in force in every tree over that
  window (a GUESS), and no commit made with the hook skipped in it (the audit entry is `docs/process/audits/format-check-kept.md`).
- **Measurements**: `docs/process/RUST_FORMATTED_ON_COMMIT/measurements/2026-12-16/477-t658-format-reds/record.md`.

## 2026-12-20: the hook formats nothing where rustfmt is not on the PATH

- **Weighed**: what the first run of this decision's measure says of it (495 T62). Since the hook landed, 1 of 71 gate runs was red
  on the format, on a commit that 495 T35 handed in from a tree with the setting. Replayed through the hook, that text is skipped with
  "no rustfmt on the PATH", and is formatted once `~/.cargo/bin` is on it. Either the rules are wrong, or the hook misses its tool.
- **Taken**: the rules stand, and the hook, for `staged_formatted`, is to find rustfmt where the toolchain is installed, as `make format FILE=` does; 495 T65
  is filed for it. `gate_check_kept` caught the one unformatted commit, which is the case it was kept for.
- **Rejected**: counting the 50 landed tasks that would reopen `gate_check_kept` from the day the hook landed. A hook that finds no
  rustfmt is not in force, so the count starts when 495 T65 lands.
- **Reopens**: a commit of more than 0 of the last 50 landed tasks red on the gate's format step (a GUESS), counted from 495 T65.
- **Measurements**:
  - `measurements/results/2026-12-20T01-43-29Z/`: 71 gate runs, 70 green; 1 task of the 259 landed turned the step red; the hook's
    5 replies found in transcripts all say it skipped, and none says it formatted a commit.

## 2026-12-20: the hook takes the installed rustfmt before the PATH's

- **Weighed**: where the hook is to look for rustfmt (495 T65), given that the PATH of the shells and processes that commit does not
  hold it.
- **Taken**: the account's `~/.cargo/bin` first, then the PATH, for the reason `why.md` gives at `staged_formatted`. Replayed through
  the new hook with the same PATH, the commit that turned the gate red (c7913e5075) is formatted. The hook now costs what it was
  built to cost: 70 files took 9.3 s to commit, about 0.13 s a file (one timed commit, 2026-12-20); a commit holds 6 Rust
  files at the median and 35 at the 95th percentile (519 commits since 2026-12-13).
- **Rejected**: putting `~/.cargo/bin` on the PATH of the shells and the lane. Each process that commits would have to be started
  with it, and one that is not would skip the format again, unnoticed.
- **Reopens**: the entry above's trigger, whose count starts with this change; or a commit held up by the hook for more than 60 s
  in more than 0 of the last 50 landed tasks (both numbers a GUESS).

## 2026-12-25: a text already found formatted is given to no rustfmt

- **Weighed**: the hook formatted each staged file again just after `make builder-checks` had found the same text formatted (S1795).
  7,283 Rust files went through commits in a day, and each took about 0.13 s of processor time, of which rustfmt was about 0.05 s and the
  hook's own small programs the rest.
- **Taken**: `known_text_skipped`, and a hook that starts no program for what bash can do itself. A commit of seven files, the median,
  takes 0.12 s of processor time in place of 0.71 to 0.82 s. `staged_formatted` stands for every other text.
- **Rejected**: asking a word of the gate program, which may first have to be built; and keeping what the hook itself finds formatted, since
  only 281 of the 7,283 files had been in an earlier commit of that day.
- **Reopens**: the gate's `rust format --check` red on a text the hook passed as known, once.
- **Measurements**: `docs/process/audits/format-known-texts-at-commit.md`.

## 2026-12-30: nothing of the format is asked before the hand-in (S3103)

- **Weighed**: a further attempt after S2904, whose step wrote nothing and still stood in every run. The GM, 2026-12-30: "It seems to have run ~10
  times for a single task instead of only 1 time when the task is handed in." 20 of the day's 376 runs were red at it, 16 of those 20 over messages of a
  kind the tool mends. The choices: the question red only for what no mend reaches; a check of its own for those; nothing before the hand-in.
- **Taken**: the last (`once_at_commit`). The hand-in runs `make format FILE=`'s program over its commit's files, mends the messages, refuses what
  is left, and commits without the hook.
- **Rejected**: the first is still a format in every run. The second would start in some 400 runs a day to spare about 4 builders a second
  check. The mend made in the commit hook: a commit made by hand would wait for a gate program or have its code changed unsaid.
- **Measurements**: `docs/process/RUST_FORMATTED_ON_COMMIT/measurements/2026-12-30/s3103-one-format/results.md`.
- **Reopens**: a mend at the hand-in breaks a build or a test, once; or more than 10 hand-ins a day are refused by the format (a GUESS).

## 2027-01-01: a format asked by hand, or of unchanged files, formats nothing (S3731)

- **Weighed**: a further attempt after S2904, S3103, not enough because both took out formats that the tooling asked for, and left a builder's own `make format` (`once_at_commit` advised it) and a
  repeated hand-in's logged step. 39 of 250 tasks ran the step more than once since 2027-01-01T05:00Z, one 13 times.
- **Taken**: `make format` in a tree a builder holds runs nothing and exits 0. A file the format wrote is asked again and kept (`known_text_skipped`), and a run that
  starts no rustfmt over a text logs no step.
- **Rejected**: refusing the command: builders chain it before a test run, and the whole call would be lost. Skipping the second ask of a written file: rustfmt does not promise that its output stands.
- **Reopens**: `make format-repeats` at 0.05 or more a task (a GUESS; 0.19 on 2027-01-01 before this change).

## 2027-01-01: a builder's `make static` asks nothing of the format (S3755, `once_at_commit`)

- **Weighed**: a further attempt after S3731, not enough because a case was left: `scripts/gates/static-run.sh` ran `rust format --check`, which
  `make format-repeats` counted in a builder's tree (3 runs in S3731's count). **The cause**: S3731 made only a writing `make format` do nothing there.
- **Taken**: the step passes `--by-hand`, so in a tree a builder holds it answers green and starts no rustfmt; the lane's tree checks as ever (`gate_check_kept`).
- **Rejected**: leaving `asked` runs out of `make format-repeats`: S3103 took questions out of `make builder-checks` because they were seen as formats, question 2.
- **Reopens**: the gate's `rust format --check` red on a landed task, as the event trigger in `ident.json` counts it.
