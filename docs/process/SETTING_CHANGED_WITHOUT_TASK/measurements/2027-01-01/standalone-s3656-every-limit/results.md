# What four reviewer notes still asked of limits and structural choices (S3656, 2027-01-01)

<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at -->
<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
Load this file when: you make the next look at standing things, or judge the marks of RN-027, RN-197, RN-241 or RN-255.

| note | part left | its end | where the rule or the reason stands |
|---|---|---|---|
| RN-027 | is the choice held against the usual practice | adopted: done for where a tree starts, and asked of every structural decision at the look | "Where a tree starts" below; `WORK_COMPARED_WITH_DEVELOP`; `standing_things_looked_at` |
| RN-197 | who proposes the next step of the builder count | adopted: the look names the next value to try; named once below | `standing_things_looked_at`; "The next builder count" below |
| RN-241 | limits beyond the four settings; was throughput read when each was set | adopted for the 16 settings that say how much runs at once or when work starts; declined for the other figures in the decisions | `standing_things_looked_at`; "Every limit" below |
| RN-255 | a limit lowered and raised again; work paused | adopted: each is read again at every look; the sampler's own steps declined | `standing_things_looked_at`; "Each tightening" below |

## Where a tree starts, against the usual practice

Three common ways of working, read 2027-01-01:

- Gitflow: a feature branch "may branch off from" `develop` and "must merge back into" it (nvie.com, "A successful Git branching model").
- Trunk-based development: a short-lived branch is made "directly off main", the one shared branch, and brought up to date with it before it merges
  (trunkbaseddevelopment.com, "Short-Lived Feature Branches").
- GitHub's merge queue: the queue tests a change on "the latest version of the `base_branch`" with the changes ahead of it, and "does not require a pull request author to
  update their pull request branch" (docs.github.com, "Managing a merge queue"). It does not say where a branch starts.

All three start work from the branch that finished work is merged into, and none from changes still waiting for their checks. Ours is the same: `develop` is that branch and `staging` is the
queue. So `starts_at_develop` follows the usual practice. `staging_start` departs from it on purpose, for a task that needs, or will meet, work only
`staging` holds; S3640 and S3664 priced it.

## Every limit

`python3 limits.py [<ISO UTC>]`, its output whole in `limits.txt`. It reads the settings file's history and not the subjects of commits, so it finds a set filed inside another commit, which
`lowered.py` of S3622 missed. A limit is tighter where less runs: a higher `start-room-mib` is tighter. Of 16 limits 11 were never moved. The value of `research-trees` is the last in this
repository's file: the setting has since left its list.

What each was set on, read by hand from its line in `.settings/knobs.json`, its sheet and its audit:

| limit | set on | tasks landed read | tightened on a proxy and never loosened |
|---|---|---|---|
| `builders`, `compiler-places` | trials by their sheets | yes | no: see below |
| `builders-light` | 25 to 15 on a load of 114 and the GM's word | yes, at 15 afterwards: more landed in all than at 9 | no: judged since |
| `research-trees` | nothing measured | no | never tightened |
| `start-room-mib`, `start-stall-pct` | memory and its stall, seen twice: GUESSES | no | no. The bar of 6.5 GiB in use that RN-241 tells of was replaced the same day by 2,560 MiB free, which is 7.5 of 10 GiB again |
| `other-cpu-cores` | build times, 64 s against 77 s | no | no: loosened, 2 to 4 |
| `short-places`, `build-wide` | minutes waited in a replay; cores filled | no, builds alone | never moved |
| `critical-places`, `record-places`, `tree-spare`, `step-up-builders` | reasoned, a GUESS | no | never moved |
| `embed-places` | memory of one model | no | never moved |
| `other-quiet-s`, `step-gap-s` | the GM's words: halved | no | no: loosened |

**No limit stands that was tightened on a proxy and never loosened.** The one to doubt was the bar on starts, as it rests on memory alone. It refused 9 starts on 2027-01-01 beside 374 trees
taken, and 5 beside 493 on 2026-12-28 (`run-no-room` in the lane's log, `take` in the pool's), so a trial of it has little to win. Declined now; the look reads it again.

**Declined: the other counts, caps and bars of the decisions**, 322 figures in the `values` of `docs/process/*/ident.json`, 77 of them naming a measurement. Most bound the length of a
text, a wait or a file, which tasks landed do not judge. The GM's own words in RN-241 are of slots dropped on stalls alone; "every process decision" is the session's. A GUESS among
those figures is listed by the look already.

## Each tightening

38 since 2026-11-28, 35 undone later. The three not undone are S3622's: `builders` 12 to 6, `builders-light` 25 to 15, `compiler-places` 13 to 10, none for strain with a bug behind it that anyone has named.

13 came after the GM's word of 2026-12-24, 15:33Z, that load which exposes a bug is kept on. 12 were for tokens, for a trial, a set tried and put back, or on the GM's word or question. **One followed a kill**, and S3622
passed it over: `compiler-places` 8 to 5 at 15:48Z, "memguard ended the lane's runner at 10:29 AM; back up when the memory fixes are in the kept tools".

- Was a cause sought first: yes, its reason names the fixes under way. Was it found: yes, the runner kept whole copies of its logs; mended by 2f7e6156204 and 02c379e5a2a an hour later.
- Was it followed only by less work: no, the limit was put back after 22 seconds.

**Work paused**: 34 holds of the lane since 2026-11-28, none since 2026-12-22 and none for strain: landings by hand, rulings of the round arbiter, known refusals and the GM's word. A pause of the pool
(`make pool-pause`) leaves no line once ended, so none is counted; its reasons are the GM's stop or the usage cap.

**Declined: the sampler's own steps.** They are taken by a rule, each with its reading in the lane's log, and come back by themselves once it clears (`MEASURED_MAX_BUILDERS.stepped_by_sampler`).
Nobody chose them, so nobody can be asked whether a bug was sought. `steps.py` of S2151 counts them by reading.

## The next builder count

By the rule's new words, once now: **as it is, 8.** The trial of 6 to 8, set 2027-01-01T08:31Z, landed 17.7 tasks an hour against 19.8 and was not judged, as the power cap moved between its sides (`make trials SET=builders`).
The next step is to read 6 against 8 at one power cap. 12 is not proposed: it did 20 to 25% more for more tokens (S2505), and tokens come before time.

## Figures

Read 2027-01-01, 19Z: `limits.py`, `make trials SET=builders`, `grep -c` on the lane's and the pool's logs, `git log` for the fixes. Nobody else has checked them.

## Judged by another

`note-mark-check` ruled all four marks `CAPTURED` on 2027-01-01, one run, 133,191 tokens (`make note-marks NOTE=<id>` prints each ruling).
