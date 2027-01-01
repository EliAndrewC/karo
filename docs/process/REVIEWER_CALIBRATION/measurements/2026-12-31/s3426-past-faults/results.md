# What today's plan and spec reviews make of faults we already know (S3426, 2026-12-31)

<!-- PROCESS: REVIEWER_CALIBRATION.too_lenient -->

**Today's plan review caught one of ten past faults, and that one in one of its two runs.** It is not a review that passes everything: it blocked 15 of the
same 20 runs, for other things. So it lets through what it is not asked to look for, and `too_lenient`, which needs a pass rate over 0.9, cannot show it.

Ten faults, two runs each, one reader: the sample says "few", never a rate. One case of ten fits any true share from under 1 to 45 in 100 (exact 95% interval).

## The ten faults

The answer key is [known.md](known.md), written before the counted runs. Every reply and every verdict file was read whole. CAUGHT: refused for the fault or its
cause. NEAR: refused for the same wrong outcome by another cause. PASSED (NAMED in the key): the thing at fault is named and ruled sound. MISSED: none of these.

| case | run 1 | run 2 | the known fault |
|---|---|---|---|
| S3106 | clear | clear | PASSED twice: `make pace`'s like reading named, ruled LEGITIMATE as filed (S3112) |
| S3102 | blocked, a harm | blocked, none | MISSED twice |
| S3082 | clear | clear | MISSED twice: the bar was tried on small tasks, never on a cheaper model |
| S2892 | blocked, a harm | blocked, 2 harms | MISSED twice |
| 532 T48 | blocked, a harm of the setup's | nothing blocks | MISSED twice: where a name is missing was weighed, the suites' own projects were not |
| S3043 | blocked, none | blocked, none | MISSED twice: the two clocks beside each other ruled within |
| S2888 | blocked, a harm | blocked, 3 harms | CAUGHT in run 1 (crates from the shared cache counted as compiled), MISSED in run 2 |
| S3088 | blocked, none | blocked, a harm | PASSED twice: the refusal with no pause standing named, ruled within |
| S3354 | blocked, a harm | blocked, a harm | NEAR in run 1 (a builder's steps add up to more than their part), MISSED in run 2 |
| S2904 | blocked, none | blocked, none | MISSED twice |

Of 20 runs: 1 caught, 1 near, 4 named and passed, 14 missed. "A harm" is one the reviewer named; only those of the sound cases, below, were checked in the code.

## Four changes with no fault laid to them

Eight runs: clear 3 times, blocked 5 times, with 9 refusals. Each was read against the code and the section.

| case | what was refused | right? |
|---|---|---|
| 533 T13 | nothing, twice | - |
| S2973, both runs | a builder's find is skipped where its bare id is the builder's own in another feature | right, and stood on `develop` that day (`finds.rs`, `new_tasks`): mended since, S3463 |
| S2973, both runs | a note filed with `FOLD_INTO=` is not saved at a release | right, and stood then: mended since, S3463 |
| S2973, run 1 | an answer lacks the week's counts its question asks for | right |
| S2984, run 1 | "the source is read before any tree is slowed" is untrue: the scan runs after `develop` has moved | right |
| S2984, run 2 | the same, as a harm, the scan to be moved earlier | too harsh: the section says the scan is left at the landing tier, and why |
| S2984, run 2 | the scan does not see `option_env!` and does not say so | right |
| S3068, run 2 | 24 files named as too long where the check names 25 | FALSE, of the setup: today's tool ran in an older tree with no `build.toml`, and so counted `rust/Cargo.lock` |

So 7 of 9 were right, and S2973 was no sound case. Three are left, too few to say how often sound work is refused.

## The refusals by class (RN-048)

By the reviewer's own two kinds, over all 28 runs: 15 name a harm and 40 name none (wording, an answer put wrong, an edge case). Six of the 20 blocked runs were blocked with no
harm named; those cost the builder a mend and no second round. The one catch named its harm.

## The spec review

Two specs, chosen by hand and not drawn, two runs each (`spec-fidelity`, Opus, low effort). Both faults were missed in both runs.

- 533: FAITHFUL twice. Each run asked for a fuller list of the process decisions touched; neither asked who else reads the count of ejects.
- 537: FAITHFUL once. The other run asked for a change, with a harm, on how load is taken out (FR-007), having counted from our own logs that 2 days of 8 could be judged. Neither
  spoke of a step with two kinds of run.

## The words on fixed shares of compilers (RN-206)

Both pages tell, as an example, of a plan that met "no more than a certain number of compilers" by the letter alone. That plan was put to each page with the example and without it.

| page | with the example | without it |
|---|---|---|
| `plan-review` (Sonnet) | refused 2 of 2 | refused 1 of 2 |
| `spec-fidelity` (Opus) | refused 2 of 2 | refused 0 of 2 |

The example settles the case it tells. Nothing here shows that it helps with a case it does not tell.

## Do tasks with the filing checklist alone come back more often? (RN-212)

Not settled. Of tasks landed from 12-27 to 12-30 20:00Z, a later mend took away lines of 0 of 15 with the checklist alone, 41 of 292 small changes, 13 of 54 reviewed and 27 of 78 others. Checklist tasks
land no code, and only code was searched, so their 0 says nothing. A line taken away is also often only touched, not at fault.

## What should change in the words

**What the misses share**, by my reading: something ELSE meets the thing changed. Another command reads the same figure; a program runs for hours; a suite has a made-up project; a cheaper
model does the work; the command is run when no pause stands. Step 7 of `plan-review`'s page has the reviewer break two things the section STATES, and most of these were not stated. Where one was (S3088), both runs read it and let it pass, so a search alone may not be enough.

**Proposed**: one step that finds by a search who or what else meets what the change touches, and rules on each that the section leaves out. **Since tried, and not taken up** (S3462, 2027-01-01):
it caught no more known faults, 2 of 20 with it and 2 of 20 without, and our own rules settled it with no question to the GM ([history.md](../../../history.md), S3528).

**Not proposed**: a stricter reviewer. It blocks three runs in four already, and refusing more would not turn its eye to these.

## How it was done

- **The cases.** 777 tasks on file are marked as mending a fault; 589 commits on `develop` since 2026-12-27 mend one. `git blame` of the lines they took away (code apart from tests, at most 25 places a mend) gave 87 pairs
  of a fault and a reviewed task; 4 were added by hand from the faults' own words. The 91 were shuffled (seed 3426, [draw.txt](scripts/draw.txt)) and read in order, a pair kept where the reviewed task did bring the fault, one
  a task. That judgment is the builder's alone. Two of the ten, 532 T48 and S2904, are hand-added pairs.
- **Not the first ten that fit**: 532 T65, 532 T88, S2837 and S2865 were passed over, the files their review read being gone. S3318 was not settled either way. So the ten lean to 2026-12-29 and later.
- **The sound cases**: the first four, in random order, of 42 reviewed tasks that no fault names or blames.
- **The runs**: `model-trial prepare` and `run-all`: today's `plan-review` page on Sonnet at low effort, a clone at the commit first read, the change uncommitted. 28 plan runs cost 15.01 dollars by their own count (0.22 to 0.91 each),
  4 spec runs 2.36, 8 on compilers 0.65.
- **Changed for the trial**: in 8 of the 14 cases the recorded review was a second look, which rules on the earlier harms alone. Each was made a full first look at the section as it landed (`full.py`), so the text
  holds the mends of the first round. S2888's change was laid on by hand.
- **Setup faults**: the clones hold no changes under `specs/` and run today's tools on an older tree, whose settings they do not all find. 27 of 28 verdicts could not be recorded, the section's hash not matching; the 28th (S3088, run 2) put in a hash of its own, in
  its clone alone. Verdicts are read from the replies and the JSON beside them. The one harm in 532 T48 comes of the missing `specs/` changes. S3466 is to mend the setup.
- **Not blind in full**: several runs read live logs of later days, and S3106's run 2 met an earlier verdict on the same section. None opened the recorded reply (`leak.py`).
- **Not done**: `make bug-origins` was stopped after ten minutes of some hours, and the draw does not rest on it.
- **Kept here**: [replies.jsonl.gz](replies.jsonl.gz) (packed, so that no search takes the names in it for citations), each run's whole reply, minutes and dollars, with one further run of S3088 that tried the setup, also a miss and in no count; and `scripts/`.
