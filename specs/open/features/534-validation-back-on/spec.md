# 534: validation is on again, does no work it need not, and mends a failed batch whole

**Approved**: the GM, 2026-12-30, "what you said sounds good"

**Status**: Draft

**Created**: 2026-12-30

**Affects**: tooling

**Shape**: Changeover (a failed batch is mended whole, in place of the old search, which is deleted last)

**Input**: `request.md`, every section, which rules; `agreed.md`, the process and the order as agreed

## Why

Validation, the full check that moves `develop` to `main`, was switched off on 2026-12-22: "it was basically horrifically broken". The GM wants it "both turned
back on and made to be reasonably efficient" (2026-12-30). Its last batch, 118 changes, had run about 13.5 hours without finishing (`agreed.md`).

## Scope

In: validation from the moment it takes a batch until `main` has moved and `develop` holds the fixes; the lint fixer it runs; one practice run.

Out:

- Promotion (`staging` to `develop`), but for the setting FR-008 names.
- The audit of rule citations, S3160.
- The lines no test reaches, some 2,700 on 2026-12-30: the first batch goes through with them listed as known, and they are worked down apart (`agreed.md`).
- The builders' own reviews, asked before a task is ticked.

## Point 1: one batch, cheap fixes first

The GM: "if there was some kind of automated fix then wouldn't we run it **before** the failure?"; and of fixers cheap enough to always run, "we should do that".

- **FR-001**: Validation takes everything on `develop` once, as one batch. What lands later waits for the next.
- **FR-002**: The cheap automatic fixes run first and always, before any check, as scripts, with no model and no builder.
- **FR-003**: An expensive fixer runs only where a check shows it is needed. A script decides that where it can, a builder only where it takes judgment.
- **FR-004**: Then every tool is built and every crate's tests run, with lint, coverage and the other full checks.

## Point 2: the lint fixer takes nothing out that is needed

The GM: a good solution "so that we don't constantly remove things and then have to put them back in in an automated way". Today a build the fixer breaks has all
its fixes rolled back (`rust/gate/crates/rustc/src/rustc/lint/fix.rs`), so one needed import costs that crate the rest.

- **FR-005**: The fixer takes an import out only where every build setup that compiles the file says it is unused. Any other is left as it stands.
- **FR-006**: No fix of clippy's known to change what code does, or to bring new findings, is applied: `cmp_owned` and
  `double_ended_iterator_last`, held back already (S3163, S3167), and those the plan's D2 names. A fix nobody has read is still applied; a test it
  turns red adds it to the list. One on a line no test reaches would not be seen.
- **FR-007**: The fixer runs to its end before the checks begin, and the checks begin once, on what it left (S1108). Whether it counts as cheap
  is settled by its time in the practice run, over the crates a batch changed. If it is not cheap, FR-003 governs it: it runs only on the crates a check
  shows need it, and the checks begin after it.

## Point 3: no review by a model

The GM: "no model-based checks in validation" is "the correct approach"; the whole-batch review "is something we already moved to the builders and should simply
eliminate".

- **FR-008**: The whole-batch review is taken out with its code, and with the setting that chooses it (`review-tier`). Every reader of
  the setting then acts as it does at `builder`, so the builders' own plan reviews are still owed.
- **FR-009**: Validation neither runs the rule checks (`process-drift`) or the guard message review (`message-check`) nor stops for them. Whatever is owed
  when this lands is written off as the starting point (about 5,900 places, and 154 to 194 messages; observed
  2026-12-30, method: `make claims-owed KIND=process` and the counts in `agreed.md`). The list of places as it stood is
  kept in a file S3160 can draw from, or the write-off waits until S3160 has drawn.
- **FR-010**: `make hooks-test` can be green with guard messages nobody has reviewed. The script that holds a message to its length stays, and is still red.
  This changes `GUARD_MESSAGE_TERSE.review_owed`.

## Point 4: a practice run, and a stop

The GM: "our first real validation needs to be deliberate", and 534 "won't happen automatically since I want to talk more about it".

- **FR-011**: Validation's scripted checks are run on a copy of `develop`, every step timed. `main` does not move, no model review starts, and
  validation stays off: what holds it is the hold of 2026-12-22 (`make lane-hold`), while the setting `validation` itself reads `on`.
- **FR-012**: The run looks for: tools rebuilt with nothing in them changed; slow steps a proper cache would make fast, and caches that miss where they should
  hit; checks repeated with nothing changed, or run whole where a part would do; steps that wait on each other for no reason; and what stopped working since
  the split, the drive's move or feature 533.
- **FR-013**: What it found is shown to the GM and talked over. No later step of this feature starts before that talk, and they decide what does.
  They are told that the run did not exercise the runner's own code, so FR-019's batch is its first test.
  On 2027-01-02 the GM let the speed-ups go ahead of that talk.

## Point 5: a failure is mended whole

The GM: checks that must run again "are run only on the parts where they need to be run (at least, in cases where that comes with significant savings)".

- **FR-014**: Nobody and nothing searches for the change that caused a failure, and none is ejected for it.
- **FR-015**: Mechanical leftovers, such as splitting a long file, go to a low-effort Sonnet builder with a checklist. The rest go to one regular builder.
- **FR-016**: After a fix only the checks it could have affected run again, and only on the parts it affected where that saves much.
- **FR-017**: Once everything passes the batch goes straight to `main`, and its fixes are merged back into `develop`.

## Point 6: on again, when the GM says so

- **FR-018**: What the run found is mended, biggest first, and the run repeated until it is clean.
- **FR-019**: Validation is turned on for one real batch, watched, once the GM says so. It stays off, by the hold FR-011 names,
  until then. On 2027-01-02 they gave that word ahead for one case: the practice run passes and meets the times of
  `measurements/2027-01-02/expected-times.md`.
- **FR-020**: After that batch the old search and the old fix-up's leftovers are removed, and the documents say what is so.

## Success Criteria

- **SC-001** (FR-005, FR-006, FR-007): The lint fixer, run over every crate, takes out no import that any build setup needs, rolls back no crate for one, and a second run changes nothing.
- **SC-002** (FR-009, FR-010): A full `make hooks-test` over unreviewed messages within their length is green, and one over a message past its length is red.
- **SC-003** (FR-011, FR-012, FR-013): The practice run's record gives each step's time, and each rebuild, cache miss, repeat and wait with its reason. The GM has it before any later step but the speed-ups of 2027-01-02 and the one case FR-019 allows.
- **SC-004** (FR-003, FR-016, FR-018): When the run is repeated clean, no tool is rebuilt and no check repeated without a reason.
- **SC-005** (FR-001, FR-002, FR-004, FR-019): A clean batch takes under an hour (GUESS, until the practice run gives a better figure).
- **SC-006** (FR-014, FR-015, FR-017): Failed batches are mended no slower than before: 24 minutes in the middle case (observed 2026-12-30, method: the older
  whole-batch fixes, `research.md` R1).
- **SC-007** (FR-008, FR-020): `review-tier` and `make tier-review` are gone, no batch starts a review of the whole of itself, and after the watched
  batch the old search and fix-up are gone too.

## The open tasks that touch this

Each was read once, 2026-12-30. None is withdrawn here; one called moot is closed when the code it speaks of is gone.

| task | what becomes of it | why |
|---|---|---|
| S1108 | taken in | it is FR-005 and FR-007: the fixer took out imports tests need, and the checks began again. Its naming of a file two runs rewrite the same way is dropped: by SC-001 a second run changes nothing |
| S1663 | moot once FR-008 is built | it mends how the whole-batch review carries a finding |
| S2253 | taken in, at FR-020 | its `LANE_RETRY` belongs to the old search, its `LANE_FIXUP_STALL_S` to the old fix-up |
| S1033 | moot once FR-014 and FR-020 are built | the lint head start of a red batch goes, since the fixer runs first; so does its folded S1034's search |
| S1075 | moot once FR-020 is built | it mends a fix-up landing on a set with a change ejected or halved off, and there is no such set |
| S1664 | left, looked at again at FR-020 | it is about parking an ended batch's fix-up; whether a batch can still end so is settled by FR-014's design |
| S1820 | left | it reads the first 20 real landings, which come after FR-019; the practice run may name its slow check sooner |
| S1149 | held until validation is back, then likely moot | it is a tally of ejections, and FR-014 ejects nothing |
| S1150 | held until validation is back, then left | a batch can still be resumed after a stop, whatever mends it |
| S1155 | held until validation is back, then left | two notices of one stalled taking of `main` have nothing to do with the search |

## Choices

Neither the GM's words nor a point they agreed; the simpler route each time.

- The setting `review-tier` goes whole, its value for promotion too: that value runs the same batch review by the same code, and the setting stands at `builder`.
- Checks that a review's record exists (`review-gate.sh`, `plan-gate.sh`) stay. They are scripts and start no model. `plan-gate.sh`
  asks for the builders' plan reviews, `review-gate.sh` for a spec's verdict and for any map or sheet review owed; all are done before validation.
- `process-drift` leaves validation alone; a process rule's close-out still asks for it, and S3160 uses it. `message-check` stays to be called by hand, and
  nothing asks for it.
- The GM asked that the performance checklists look at caching. They do: question 3 of `docs/process/question-lists/speed-ups.md`. So nothing is added.

## Review history

- 2026-12-30, round 1: CHANGES REQUIRED, 11 items (S3160's list, close-out check, fixer's cost, unread fixes, records and names), applied.
- 2026-12-30, round 2: FAITHFUL, 5 mended (S3160's path, fixer's cost row, counts' method, message-check's places, a line break).
- 2026-12-30, round 1 of the shape line: FAITHFUL on 97ffceedc8d.
- 2027-01-02, round 1 of the plan's speed-ups: CHANGES REQUIRED, 4 items (a passing run asked for, further speed-ups may be filed, FR-013 and FR-019 updated, what is turned on), applied.
- 2027-01-02, round 2 of the plan's speed-ups: FAITHFUL, 2 mended (kept greens count as green, SC-003's second exception).
