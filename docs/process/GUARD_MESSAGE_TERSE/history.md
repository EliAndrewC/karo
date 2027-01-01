

## A new wording's review: at validation, by hand, or never (2026-12-30, 534 T03)

- **Weighed**: a further attempt after S2277 and S2462, not enough because of other reasons: they moved the review from the builder to
  validation, which then stopped until a model had read each wording, 191 of them on 2026-12-30 (`karo-guard messages check` over the
  stores of three trees). The GM wants no model there (F534, FR-009, FR-010).
- **Taken**: the check holds length alone, `budget_by_kind`; the review is asked by hand. The 191 need no list: nothing asks for them.
- **Rejected**: the agent and its record taken out: the spec keeps them for a call by hand.
- **Rejected**: each of the 191 recorded `BASELINE`: 191 rows that nothing reads.
- **Reopens**: a refusal whose reader could not act on it for a word it lacked, more than 2 in a month (a GUESS).

## A message no suite renders: a census of `protocol::keep`'s call sites, or a suite case owed (2026-12-01, 470 T09)

- **Weighed**: where a message built in Rust with no suite rendering is caught, as 470 T09's line asked: "a census of
  protocol::keep call sites against the store, or the brief's rule that a new wording gets a suite case".
- **Rejected**: the census: a new check, and a message's text is built from parts no call site shows whole (470 T09's commit
  f346f12aae, its Decisions list).
- **Taken**: the rule that a guard adding or changing a message gives it a suite case that renders it (then
  `scripts/container/builder-brief.md`, now `scripts/container/builder/common.md`), `make guard-messages SUITE=` saying the
  rule when the suite renders nothing (commit f346f12aae); the fix of the limit `budget_by_kind` and `review_owed` share
  (why.md).
- **Reopens**: a message reaching sessions unheld: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) recording a wording first rendered by a suite case added after its guard's
  message changed.

## The one-line repeat of a standing block placed here (2026-12-25, S89)

- **Weighed**: this ident, `SESSION_SET_DOWN_CHECKED` or `LIVE_RUN_NOT_ABANDONED` for the general form in
  `rust/guard/shared/base/src/once.rs` (451 T171), which no card stated.
- **Taken**: this ident, `repeat_shortened`: it bounds what a message costs the session that reads it, whichever guard sends it. No
  behavior changed.
- **Rejected**: `SESSION_SET_DOWN_CHECKED`: its `said_once` is silent on a repeat since 451 T183, one guard's own choice.
- **Rejected**: `LIVE_RUN_NOT_ABANDONED`: it uses the form and does not decide it.
- **Reopens**: a session that acted wrongly on a one-line repeat because it no longer held the full text.

## A wording changed by a name alone: reviewed as any other, or carrying the old verdict (2026-12-25, S1282)

- **Weighed**: `review_owed` for a message whose only change is a renamed file, guard or path, after 500 T39: one stale name took
  15 wordings of two guards through four message-checks, the second failing all 15 on words that stood before, about 32 of the
  task's first 47 minutes (2026-12-24 01:12Z to 01:45Z).
- **Taken**: no review and no trim: `review_owed`'s verdict carried from the old key, by the two `VERDICT` forms the record takes
  already. A trim is owed where the guard's behavior or the message's sense changes.
- **Rejected**: masking a relative path in the key, so that a rename makes no new key: two messages differing by one path would
  share a verdict (why.md's `review_owed`), and a guard's name in the text is no path.
- **Rejected**: every changed wording reviewed, as before: the reviewer reads the text alone and cannot say whether a name is right.
- **Reopens**: the carried row used for more than a name: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) recording a `name alone` row whose text differs from its old key's by another word.

## What the firing-log suite renders: reviewed as any suite's, or kept out of the store (2026-12-26, S1462)

- **Weighed**: a further attempt after S1282, not enough because it carries a verdict to a renamed wording by hand, a row a key, and
  here a second suite rendered standing messages under its own fixture's names: `test-guard-log.sh` (523 T47) drives every guard and
  owed a review for 17 of its 72 wordings, red at the develop-to-main promotion (`make guard-messages SUITE=guard-log`, 2026-12-26).
- **Taken**: `review_owed` leaves that suite out: its renderings go to a corpus of its own run, and its last case
  asserts it. The one message it alone rendered, the guard-file refusal of a marker with no reason, has a case in its own suite now. A later
  message that `test-guard-log.sh` alone renders is held by nothing.
- **Rejected**: the payloads of the guards' own suites copied into it: they match only until either side changes.
- **Rejected**: 17 reviews recorded: each new case or changed payload would owe another, of words already ruled on.
- **Reopens**: a message found that `test-guard-log.sh` alone renders (above 0).

## The wordings left red by moved folders: carried, or their key made blind to a path (2026-12-28, S1988)

- **Weighed**: a further attempt after S1282, not enough because a hand applies its form a key at a time and it swept no wording
  already red: 17 were counted over five guards on 2026-12-26 (S109, S1985).
- **Taken**: `review_owed` as it stands. Three coordinator-hooks wordings carry their old `BASELINE`, each proved by recomputing its old key
  with the old path put back; the 17th, static-runs-hooks' refusal, was a rewording and no name alone, so it was cut and reviewed. 68 rows
  no suite rendered were pruned. No behavior of the rule changed.
- **Rejected**: masking a relative path in the key, for S1282's reason: two messages differing by one path would share a verdict.
- **Reopens**: a third sweep of wordings red by a moved path alone, over 10 of them (a GUESS).

## Who has a new wording reviewed: each builder, or validation once for all (2026-12-28, S2277)

- **Weighed**: `review_owed` asked in each builder's tree since 470 T09, or of the batch at validation. No further attempt at a
  trouble tried before: S1282, S1462 and S1988 cut which wordings owe a review, never where it is asked. The step was refused by its reader (S2256).
- **Taken**: validation. `make guard-messages SUITE=<guard>` in a builder names an unread wording and is no red for it, nor for another
  suite with no rendering at the tree's content, which had made builders run a second suite: 104 of 187 reds in three days (`measurements/2026-12-28/s2277-suite-runs/results.md`). The batch's fix-up sends one `message-check`.
- **Rejected**: the whole step out, as its reader asked. That verdict rested on promotion running a changed guard's suite, which it has not since
  2026-12-21 (`check-tier-checks` is `rust-changed`), and validation has been off since 2026-12-22, so the suite would run
  nowhere, and 25 runs of those two days were red on a suite. S1686 puts it back at promotion, and S2462 then takes the builder's run out.
- **Reopens**: a batch of validation that a wording's review alone stops after its one fix-up; or S1686 landed.

## The fifteen costliest messages: cut to their fix and escape, or left within their budget (2026-12-28, S137)

- **Weighed**: `budget_by_kind` bounds a message's length and asks for no less, so fifteen messages well inside it cost 641k weighted
  tokens a day (494 T15, `ranking.txt`). No further attempt at a trouble tried before: 451 T170 set the budget, and no entry cut these.
- **Taken**: each keeps what was refused, its fix command and its escape with the reason's floor, and names its rule's ident where an
  explanation stood. The changed format strings fell from 8,085 characters to 6,093 (25%, 2026-12-28), about 140k weighted tokens a day by T15's
  counts, an estimate. The budget did not move.
- **Rejected**: T15's texts as they stood, estimated at 200k: they dropped the floor, so a short reason is refused a second time, and commands
  the guards have let through since.
- **Rejected**: a lower budget: the 1,800 characters are needed by other messages.
- **Reopens**: the same call sent again unchanged after more than 3% of these refusals (1.0% over 2026-12-15 to 12-24), a GUESS.

## A message's explanation: left to the reviewer's taste, or said by its rule's ident (2026-12-28, S140)

- **Weighed**: a further attempt after S137, not enough because it cut fifteen messages by hand and left the reviewer that had passed them as it was.
- **Taken**: `why_by_ident`, `message-check`'s to hold, and by it every costly message whose words are this repository's and were not cut since: about
  25 in 21 files, their format strings 20% shorter, about 299k weighted tokens a day of 2,122k
  (`measurements/2026-12-28/s140-message-words/results.md`), an estimate. Validation reviews the new wordings.
- **Rejected**: a review of each costly message as it stood, the wave as first filed: 123 now pass its break-even, about 1.8M tokens of reviews that change no word themselves.
- **Rejected**: the ident in every message: some 40 characters, it costs a notice more than the explanation it replaces.
- **Reopens**: a reworded refusal sent again unchanged after more than 3% of its firings (0.1% over 2026-12-24 to 12-27, archive-first's apart), a GUESS.

## The read bar's file list: five full paths, or two in the tree (2026-12-29, S2981)

- **Weighed**: a further attempt after S140, not enough because of other reasons: it cut the words alone, 354 characters to 286 at the median, while the
  raised bar left refusals of more files, whose list grew from 188 to 274. `list_capped` was never held there: the guard had a cap of five of its own.
  Fewer words again; the list capped; or its paths shortened.
- **Taken**: the last two, for `why_by_ident` and by `list_capped`: `karo_base::listed::capped`, a file of the tree by its path there. The same refusals
  so worded have a median of 459 characters in place of 561 (`measurements/2026-12-29/s2981-file-list/results.md`).
- **Rejected**: fewer words, the way out and the ranged read being what is left; one file, which hides what else fills a call of two; the Read tool's
  path shortened, since it takes a full one.
- **Reopens**: refusals of two files or more past 520 characters at the median, or over 3% of the refusals sent again unchanged, a GUESS.

## A changed guard's suite: run by its builder, or by promotion alone (2026-12-30, S2462)

- **Weighed**: a further attempt after 470 T09, S2277, not enough because of other reasons: the first put the run in the builder for its wordings, the second took the wordings' review from the builder and kept the run, no
  other stage running a suite then. The run took 496 minutes over 354 runs on 2026-12-28 and 238 over 158 on 2026-12-29
  (`make builder-steps-cost DAY=`). Its case came: S1686 landed, and `check-tier-checks` reads `rust-changed hooks-changed` since 2026-12-30.
- **Taken**: promotion alone, by `make hooks-changed`. The brief's CHECKS line names `make guard-messages SUITE=` only for the repair of a red suite. Both
  that step and `make hooks-test`, its other name, are `out` in `builder-steps.json`. Lost: a red suite, 80
  of 684 runs of 2026-12-26 to 28 (`measurements/2026-12-28/s2277-suite-runs/results.md`), is seen later, and its change comes back out.
- **Rejected**: no run for a suite's repair either: its builder could not see the red gone, and each miss costs a promotion.
- **Rejected**: a guard refusing the run in a builder: the fix-up and that repair need it, and nothing shows yet that builders run it unasked.
- **Taken**: weighed again on 2026-12-31 (S3315), when 15 of the night's 31 promotions were red at their first check: the choice stands. The 15 repairs, r787
  to r801, took some 27.6 million tokens, about 0.4 points of the week (GUESS, by the report's points a token), and 221 minutes from red to
  moved, not all of them for a suite. Builders that ran the suites took 496 and 238 minutes on 2026-12-28 and 29.
- **Reopens**: `check-tier-checks` without `hooks-changed`; or the repairs of promotions red on a guard's suite taking over 238 minutes a day from red
  to moved, what the builders' runs took on 2026-12-29 (a GUESS). It counted changes taken back out, over 5 a day; since feature 533 a red
  is repaired and nothing is taken out.

## The card no longer says that `make builder-checks` runs a changed guard's suite (2026-12-31, S3368, `review_owed`)

- **Weighed**: a first attempt at this trouble. **The cause**: the step that ran it was refused by its reader and is taken out.
- **Taken**: the card says promotion runs it. The reasons: `BUILDER_STEP_WEIGHED`, its entry of the same day.
- **Reopens**: what reopens that entry.

## The card says again that `make builder-checks` runs a changed guard's suite (2026-12-31, S3407, `review_owed`)

- **Weighed**: a further attempt after S3368, not enough because other: the step it removed the words for is back on the GM's word.
- **Taken**: the card names it, reversing S2462 for a changed guard's own suite alone. The reasons: `BUILDER_STEP_WEIGHED`, its entry of the same day.
- **Reopens**: what reopens that entry.

## S2462's choice no longer stands for a changed guard's own suite, and a slow one is refused (2027-01-01, 535 T08, `review_owed`)

- **Weighed**: a further attempt after S2462 and S3407, not enough because other: S2462 took the builder's run out for its cost, 496 and 238 minutes a day, and the GM ruled on 2027-01-01 that a builder always tests the code it changed.
- **Taken**: `make builder-checks` runs the changed guard's own suite and refuses one red or past its bar; what a shared file reaches stays promotion's. The guide to writing a guard says so. The reasons: `HOOK_SUITES_RUN_BY_CHANGE`, its entry of the same day.
- **Reopens**: the GM's word alone.
