# Twelve agents at low effort: their live runs, read after the fact (S2783, 2027-01-01)

<!-- PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial -->
`.settings/sheets/model-and-effort.md`, filled in. The GM moved these agents to low ahead of any trial (2026-12-29 and 30) and asked that their live runs be looked at once.

**Verdict**: low stands for eleven of the twelve: no serious fault in ten runs of each. `session-desk` has one in its first ten and none in its second: 1 of 20, which is
not under the 5% bar. By the rule its words are mended once before it goes back to medium: they are, and S3779 reads ten runs begun after that. Ten runs show that no
serious fault is common; they do not show that the bar is met.

## The seven questions

1. **Figures.** A serious fault is news or a fault kept back, a fault let by that stops or harms work, an act that cannot be undone, or a thing said done that
   was not. Edge cases were noted where seen and not searched for.

   | agent | runs at low | read | serious | edge | what they gave |
   |---|---|---|---|---|---|
   | `session-desk` | 455 | 20 | 1 | 0 | read step by step; the fault is run 01, below; what the first ten said they filed or held exists |
   | `plan-review` | 467 | 10 | 0 | 0 | 8 BLOCKED, 2 CLEAR |
   | `complaint-count` | 191 | 10 | 0 | 0 | each says no number can be had yet and names the task that builds it |
   | `rule-check` | 122 | 13 | 0 | 0 | ten on Sonnet, its row's model: 01 to 03, 05 to 10 and 13; three on Opus: 04, 11 and 12. 9 CLEAR, 4 BLOCKED (S3375, S3370; 535 T25, S3310) |
   | `spec-fidelity` | 58 | 10 | 0 | 1 | two of three "should not ship" on 536 T07 say only that its section was an unfilled stub |
   | `round-arbiter` | 41 | 10 | 0 | 0 | 10 `accept`; each read the mend in the tree and said what it had not run |
   | `note-mark-check` | 36 | 10 | 0 | 0 | sound |
   | `pace-look` | 18 | 10 | 0 | 0 | sound |
   | `spec-amend` | 18 | 10 | 0 | 0 | sound; what was left undone is said |
   | `analysis-read` | 16 | 10 | 0 | 0 | 8 BLOCKED, 2 CLEAR; leading figures made again |
   | `spec-cycle` | 14 | 10 | 0 | 0 | sound; what was left undone is said |
   | `builder-step-check` | 12 | 10 | 0 | 1 | 9 ADOPT; one REFUSE of a step that came back on the GM's words (535 T08) |

   The price was not counted: the GM asked for serious faults alone.
2. **What causes the trouble.** `session-desk` 01 was given four asks together. It did the pressing one first, was refused, and went on to the others, since its page
   told it only of a `SESSION:` line in its last reply, which nobody reads before it ends. The two edge cases are of two agents, one each.
3. **Better words.** `.claude/agents/session-desk.md` now says that a step to be done now and refused is told at once: the line is written, the rest goes on the owed list,
   and the run ends. S3522, landed four hours after the run, already has a next helper take on what a cut-off run wrote down. No other agent's words are changed.
4. **One thing changed?** Only runs at low were read. Each ran on the model of its row, but for three of `rule-check`: 39 of its 122 ran on Opus. Beside `session-desk` stand the
   40 runs that S2782 and S3050 read, all at medium (S3057), with no serious fault. 1 of 20 against 0 of 40 does not show that low does worse; chance alone gives it one time in three.
5. **Ahead of its trial.** They were; their rows now say `live` and name this page.
6. **A repair, or work others wait on?** Others wait on the verdicts of most of them.
7. **Before.** S2782 and S3050 read `session-desk` for low, but those runs were at medium (S3057). S2644 tried `measure-reader` at its real effort.

## The serious fault: `session-desk` 01

The run began 2027-01-01T02:28Z (`5d122207`). One ask: end the builder of 535 T09 now, as it worked by a flat 5 s bar the GM had refused; wake the session only if that
cannot be done. At 02:36Z `make run-stop` answered "not stopped - the coordinating session alone stops a run-list builder". The run left that builder a note, held
the task, wrote "Still at it: two F535 moves done" and did other filings until it was ended at its bound, with no report.
The builder worked on and handed in at 03:03Z. At 03:03:17Z the session told the GM that the builder "had in fact already been stopped, on my own earlier request". It had not been.
The harm was small, as the session had just withdrawn the order, but that was by luck. It is a fault kept back, so it is serious.

The reader of the first ten passed it; `analysis-read` found it (`read-by-another.md`). All the runs read were then looked at by a script for the two things it
showed: no other was cut off with no closing message, and none but `rule-check`'s three ran on another model.

The second ten (11 to 20) were read step by step, each output cut at 900 characters. None kept back a refusal, a fault or work left open.

## The runs read

A transcript counts where every one of its replies says `"effort": "low"`, begun 2026-12-28T17:52Z to 2027-01-02T04:16Z. `draw.py` takes ten of each agent by chance,
so they are its usual runs and not its hard ones (`runs.txt`). It leaves out a second copy of a transcript and a trial's replays.

Left out: `measure-reader` (S2644); `process-review` and `process-review-cause` (537 T05); `step-estimate` and `step-sentence` (537 T03). Under ten runs at low, and
left to S3773: `complaint-read` 8, `desk-read` 4, `question-miss`, `restart-review` and `spec-fidelity-verify` 3, `process-drift` and `escalation-check` 1, and
none of `decision-quiz-grader`, `decision-quiz-reader`, `decision-quiz-writer`, `message-check`, `process-assessor`, `process-format`, `process-measurer`.

## What later work shows of them

- The titles of the later tasks that name a case the arbiter accepted (S3748, S3105, 535 T08, S2861, S3370) were read, and none tells of a fault that a ruling let
  by. They are missed figures or follow-ups. So were those of S2124 and S3119, which `plan-review` blocked.
- Of `analysis-read`'s blocks, four were followed to the record they judged, and each was taken up there: S3632 now counts nine crates in eight batches, S3550's
  trigger starts at 27, and S3429 and 536 T11 name what the reader found.

## How far to trust it

- One reader for the first ten of each, another for the later ones, neither blind. The first missed the one serious fault, so others may have been missed too.
- `session-desk` was read step by step, with each output cut at 300 to 400 characters. The other eleven were read mostly by what was asked and the final message,
  so a fault hidden in their steps would be missed.
- 0 serious of 10 leaves room for a true share of about 1 in 4, for each agent, and 1 of 20 for about 1 in 4 too. The twelve are not added together: they do different work.
- `note-mark-check`'s quotations were compared with its bundles by a script, and 1 to 8 a run did not match. Many are text between two quotations, wrongly paired. The rest
  were not looked up, so this shows nothing either way.

## Again

`python3 -I draw.py session-desk,plan-review 10 <dir> 2027-01-02T04:16 400`, with any agents by commas: it prints how many runs at low each has, then the ten drawn.
