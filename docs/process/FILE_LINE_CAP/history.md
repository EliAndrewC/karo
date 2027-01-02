## The working of a derived list comes here (2026-12-26, 503 T66)

- **Weighed**: left on the page about Rust code, against in this decision's reasons.
- **Taken**: here; `repeating_list_derived` is unchanged. The GM's direction of 2026-08-16.
- **Reopens**: a list of code that no length check meets.

## The bar becomes a refusal (2026-08-31, 173)

- **Weighed**: the report of long files `make audit` printed, against a check that fails the gate and the push (the GM, 173
  `request.md`); where the check runs; whether any file may stay long.
- **Taken**: `over_bar_refused`, in the lint step and at the push, `split_into_directory` as the remedy the refusal prints,
  `reason_in_file` and `repeating_list_derived` as its two exceptions, for `why.md`'s reasons. Answers RN-011 with `over_bar_refused`.
- **Rejected**: a unit test as the only home, since the quick run picked tests by what changed and would not have rerun it when a
  file grew; a gate step of its own, for a check of milliseconds; the escape for a map's draw script of 1,592 lines, which was
  a program with functions of its own, and whose argument, that its order of execution is a contract, nearly every module could make
  (173 D4); no escape at all, which would have deleted a clause nobody asked to delete; a new document on splitting, since the
  existing packages showed the shape.
- **Reopens**: the files taking the escape grow past a handful.

## Split, never trimmed (2026-10-21, 405 T53)

- **Weighed**: leaving the way of getting under the bar to the session, against saying it; two tasks (405 T11, T49) had each
  trimmed a file to just under it, a minute or two apiece.
- **Taken**: `split_never_trimmed`, in the refusal's words, with parts of about two thirds of the bar (405 D28); the bar and both
  exceptions unchanged.
- **Reopens**: a split forced by the bar that a reviewer finds made the code harder to read.

## Every source file, not Rust alone (2026-12-19, 496 T28 and 496 T09)

- **Weighed**: a check that read `.rs` files alone, while the `Makefile` stood at 1,892 lines and one shell suite at 1,273, against
  one that reads every language; and two rules that stood only in the constitution, which feature 496 was deleting.
- **Taken**: `every_language_read` (496 T08's ruling); the suite split. The `Makefile` took `reason_in_file`, for the reason in
  the Rejected bullet below. The index of `split_into_directory` and the limit of `reason_in_file` to ordered data were written
  into this decision.
- **Rejected**: splitting the `Makefile` by `include`, since each tool that reads its targets opens the one path and follows no
  `include`, so a target moved to a part would drop out of each unseen; splitting the suite into shards, each a suite of its own,
  since each would build the fixture's template again and the documents that cite the suite by name would point at nothing (496
  T28's plan section, `specs/496-retire-spec-kit/archive/plan-done/006-T28-T28.md`).
- **Reopens**: the tools that read the `Makefile` learn to follow an `include`.

## Where a builder meets it (2026-12-23, 516 T21)

- **Weighed**: asking a builder's own checks for the files it changed, as 462 T586 had them do after two hand-ins (461 T110, T153)
  were refused, about 1.8 minutes each; against leaving the bar to promotion.
- **Taken**: promotion alone, with `make static` refusing it, for `why.md`'s reason under `over_bar_refused`, which keeps its
  places in the gate and at the push.
- **Reopens**: hand-ins or promotions refused for a file's length in more than 5% of the last 200 landed tasks (a GUESS).

## The conversion (2026-12-24, 522 T01)

- **Weighed**: the refusal's worked example and the ceiling of 5,000 files a directory, which the same check holds, each as a rule
  here or as something to mend elsewhere; and a self-assessment left at none against a count.
- **Taken**: the decision as made, no rule changed. The worked example is the code's fault, filed as 522 T38. The ceiling has no rule
  here, since no ruling put it in this decision: 522 T39 settles its owner. The count is of the files at the bar, the ones just
  under it, and the escapes in use.
- **Reopens**: more than 3 files taking the escape at once (a GUESS, the audit entry's figure).
- **Measurements**: the tree as it stands
  - `measurements/results/2026-12-24T06-16-21Z/`: of 4,745 source files counted by extension, 1 past the bar (the `Makefile`,
    2,066 lines, with its reason), 36 at 950 to 1,000 lines and 43 at 900 to 949

## Where the code and the text disagreed at the close-out (522 T01, drift run 3)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `wanted` in `file_scale.rs` (522 T85): line 95 `!name.contains('.') && a_script(..)` reads the `#!` line only where the name has no extension, so a script with an unlisted extension is never read, and why.md itself says this "falls short of the rule".
- **Taken**: the text stands, decided before the conversion ("code in any language the tree holds, by its extension or its `#!` line"), and the code is to follow, filed as 522 T85.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: a script over 1,000 lines named with an unlisted extension clears `make quick`, the gate and the push unread.
- **Reopens**: a file with an unlisted extension and a `#!` first line turns out to be data or a document, not code, and is refused for its length (522 T85).

## The `#!` line is read whatever the extension (2026-12-24, 522 T85)

- **Weighed**: `every_language_read`: the `#!` line read of every file but a document or data, against more
  extensions on the list of languages.
- **Taken**: the `#!` line, for a name with any extension the list lacks. Ten extensions of documents and data are left out by
  name, and `#![`, which opens a Rust file's attribute, is not a `#!` line. No file in the tree is newly refused.
- **Rejected**: `.pl` and `.bash` added to the list alone: the next unlisted language would pass unread again.
- **Reopens**: a file that is data or a document, with an extension not among the ten, is refused for its length.

## The directory ceiling takes its rule here (2026-12-25, S1327)

- **Weighed**: a rule of this decision, against a decision of its own, for the ceiling the check has held since 2026-10-02
  (bdd0135b1f), which no decision stated.
- **Taken**: `crowded_directory_refused`, here: one check asks both limits in one run, and the remedy is the same, a split
  into directories. `MAX_DIR_FILES` stays 5,000, and what is refused does not change.
- **Rejected**: a decision of its own: its card would name this check, its places and its audit entry over again for one rule.
- **Reopens**: a directory is refused whose files carry no key to split it by, or a glob fails on a folder under 5,000 files.

## The Makefile split after all (2026-12-26, S1813)

- **Weighed**: the split refused under 496 T28 above, against the escape kept: its Reopens line is met, since every tool that reads
  the targets now reads the pieces through `l7r_text::makefile`.
- **Taken**: the split the GM asked for (2026-12-22): the targets stand in `scripts/make/`, and the root `Makefile`'s `FILE_SIZE_OK`
  line is gone. `reason_in_file` is unchanged, with one file fewer taking it.
- **Rejected**: the escape kept beside the split: the root file stands far under the bar.
- **Reopens**: a tool is found that reads the root `Makefile` alone and misses a target in a piece.

## A filing is asked the bar (2026-12-26, S1265)

- **Weighed**: a further attempt after 462 T586, not enough because it asked builders' checks alone and 516 T21 took it out again to
  spare them; the bar left to the promotion, against asking it of a filing, which no builder waits on; the whole tree read, against the changed files alone.
- **Taken**: `filing_asked`, by the check's `--delta` form, which now reads no file its delta does not name.
- **Rejected**: the clone's own commit judged, as the markdown bar is: two sides may each add to a file and pass the bar only merged.
  A builder's hand-in asked as well: it leaves lint to the batch's fix-up.
- **Reopens**: a filing refused for a file whose length another's work on `staging` made.

## The usage reports split (2026-12-30, S3068)

- **Weighed**: `over_bar_refused` served, not changed: the two files S3068 names split, against `ttt.rs` too, past the bar in the
  same directory with no open task holding it for its size.
- **Taken**: all three, by what the code is for: the week's table out of `report.rs`, the full report's words out of `ttt.rs`, and
  its tests by what they ask. No test or line of a report is changed.
- **Rejected**: a cut at the bar alone: over ten tasks changed these files in two days, and `tests.rs` more than doubled between the
  filing and the split.
- **Reopens**: one of the three is past 1,000 lines again.

## Five files of the shared guard crates split (2026-12-30, S3148)

- **Weighed**: `over_bar_refused` served, not changed: the five files S3148 names split, against raising the bar or taking the
  `FILE_SIZE_OK` reason for them.
- **Taken**: whole items moved into child modules by line ranges: tests out of `tool.rs`, the answered commands and the tree
  diffs out of `held_git`'s `state.rs`, and three test files by what their tests ask. No test or function is changed.
- **Rejected**: an escape line, which `why.md` keeps for a file that cannot be cut; each of these could.
- **Reopens**: one of the five is past 1,000 lines again.

## Four more files split (2026-12-30, S3150)

- **Weighed**: `over_bar_refused` served, not changed: `make static` was red on develop for files past the bar, the four S3150 names
  among them.
- **Taken**: each cut by what is used together, whole items moved by line ranges: `kept/reach/named.rs` and `said.rs`, `hand_in/placing.rs`,
  `builder_brief/tests/repair_words.rs` and `kind_blocks.rs`, `tool_builds/tests/kept_builds.rs`. No function or test is changed.
- **Rejected**: a cut at the bar alone, which `split_never_trimmed` refuses.
- **Reopens**: one of the four is past 1,000 lines again.

## The plan crate's four files split (2026-12-30, S3145)

- **Weighed**: `over_bar_refused` served, not changed: `plan.rs`, `plan/status.rs`, `plan/tests.rs` and `plan/bundle/tests.rs` of
  the plan crate were past the bar, which left `make static` red on develop.
- **Taken**: all four, by what is used together: `decide.rs`, `verbs.rs` and `tier.rs` out of `plan.rs`; `status/held.rs` (what a
  feature is held for) out of `status.rs`; `tests/decide.rs` and `bundle/tests/carried.rs` out of the two test files. No item changed.
- **Rejected**: a cut at the bar alone, which leaves the next task's lines to refuse.
- **Reopens**: one of the ten files is past 1,000 lines again.

## Five guard and suite files split (2026-12-30, S3146)

- **Weighed**: `over_bar_refused` served, not changed: the files `make static` named on develop on 2026-12-30, against leaving them to
  the next promotion's refusal.
- **Taken**: `guard_writes.rs`, `readme_hooks/tests.rs`, `static_runs_hooks/tests.rs` and `review_round_hooks.rs` cut into child
  modules by what is used together, and the fakes of `test-karo-gate.5.sh` moved to `karo-gate-fakes.sh`. No function or test changed.
- **Rejected**: a new shard for the shell suite, 10 lines over: it would copy the whole set-up to move one section.
- **Reopens**: one of the five is past 1,000 lines again.

## The pace, watchdog, ledger and dispatch files split (2026-12-30, S3149)

- **Weighed**: `over_bar_refused` served, not changed: the four files `make static` was red on, each split into child modules.
- **Taken**: by what is used together: tests by the case they test, the run list's walk and its dispatch out of `run.rs`.
- **Rejected**: cutting the reaper out of `run.rs` too: its citation of `LANE_AGENT_ENDED_BY_RUNNER` would have left the tests
  that owe its rules.
- **Reopens**: one of the four is past 1,000 lines again.

## The record checks' rounds split (2027-01-01, S3271, `over_bar_refused`)

- **Weighed**: a further attempt after S3149, not enough because a case was left: `rounds.rs` of check_rounds reached 1,018 lines on
  2026-12-31, when tasks that moved names into the project's settings added lines to it. **The cause**: a file is left near the bar,
  and the bar is asked at promotion, not of the change that passes it.
- **Taken**: `rounds/wave.rs` (an agent of a `check-wave` run paired with its row) and `rounds/returned.rs` (a check's return and its
  answer) out of `rounds.rs`, by what is used together, which leaves it 300 lines of room. No function or test changed.
- **Rejected**: a cut of 20 lines, which the next task would pass again; moving the `WAVE_` times to `wave.rs`, since the round's own
  reading of a live dispatch uses them and two decisions' `ident.json` name them where they stand.
- **Measurements**: `measurements/2027-01-01/s3271-rounds-split/results.md`.
- **Reopens**: `rounds.rs` or a part of it is past 1,000 lines again.

## Where the bar is asked becomes a setting (2027-01-01, S3615, `place_is_a_setting`)

- **Weighed**: a further attempt after 516 T21, S1265, S3271 and the splits of 2026-12-30, not enough because a case was left: the bar was asked in `make quick` and
  `make file-staged`, at no hand-in and no promotion, so builders passed it unasked and each long file was then filed as a bug, some 20 since
  2026-12-29T14:30Z. Against it, the same check put into the hand-in, as the daily review of 2027-01-01 asked.
- **Taken**: the setting `line-bar-at`, at `validation` on the GM's word of 2027-01-01, read by the check itself from the place its
  caller names; the hand-in and the promotion ask it too, where the setting says so; `make task-origins` counts no split as a bug meanwhile.
- **Rejected**: taking the check out of the early places, which would need code to put back; a bar asked at the one place named
  and not at later ones, which would let two changes pass it together.
- **Reopens**: the figures of `.settings/sheets/line-bar-at.md`: no more conflicts met at `validation` than before, or more files owed a split than
  one task can do before validation.

## A split is known by "the bar of 1,000" too (2027-01-01, S3772, `place_is_a_setting`)

- **Weighed**: a further attempt after S3615, not enough because a case was left: `splits` of `task_origins/read.rs` knew a title by
  "1,000-line bar" alone, so S1849 and S3424, which say "the bar of 1,000", stayed bugs in `make task-origins`. **The cause**: a split is
  known by its title's words, and a title names the bar in two ways.
- **Taken**: both ways are read, each only beside `split` or `past the`, so a fault of the check itself stays a bug.
- **Rejected**: the field `rule` alone, which S3424 and most older splits do not fill with the rule; rewriting the two closed titles.
- **Measurements**: `measurements/2027-01-01/s3772-bar-titles/results.md`.
- **Reopens**: a split of a long file filed as a bug whose title names the bar in a third way.

## Six files past the bar are split at once, shortly before validation is turned on (2027-01-02, 534 T26, `split_into_directory`)

- **Weighed**: a further attempt after S3068, S3145, S3146, S3148, S3149, S3150 and S3271, not enough because a case was left: each split the files past the bar on its day, and seven stood past the
  bar on 2027-01-02 by `check file-scale`. **The cause**: a file is left near the bar and the next tasks add to it; since S3615 the bar is asked at validation alone, on purpose.
- **Taken**: whole items moved by what they are of into child modules, the names callers use kept by the parent's `use`; a guard's or a tool's tests by what they test.
  Each parent is left at 483 to 690 lines, so that the next tasks have room. The parts are indexed in their crate's `CLAUDE.md` or the guard's guide, as the other modules there are.
- **Rejected**: a `CLAUDE.md` in each new folder, a second index beside the crate's own; the files at 930 to 998 lines split too, since they pass and other trees have some open;
  `rustc.rs` now, which 536 T13's tree has open (534 T43 waits on it).
- **Measurements**: `measurements/2027-01-02/534-t26-splits/results.md`.
- **Reopens**: more files past the bar than one task can split before validation.
