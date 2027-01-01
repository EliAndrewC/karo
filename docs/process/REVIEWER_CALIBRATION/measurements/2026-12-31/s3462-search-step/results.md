# One more step for the plan review: no more of the known faults, four times as many readers left out (S3462, 2027-01-01)

<!-- PROCESS: REVIEWER_CALIBRATION.too_lenient -->

**The step caught no more of the faults we know: 2 of 20 with it and 2 of 20 without it.** It did what its words ask. With it 20 of 50 reviews refused something for
another reader of the thing changed, a caller, a page or a second way in, that the plan had left out; without it 5 of 50 did. Five of the faults so found stand on `develop` today.
It costs about a third more a review, and blocks more plans.

The page `.claude/agents/plan-review.md` is not changed. Whether to take the step up changes the reviewer's job (RN-244) and is the GM's to say.

## What was run

The step is in [known.md](known.md), with the key, both written before any run. 25 changes, each reviewed twice with the step and twice without it: the ten faults of S3426 the words came from, ten
more they did not come from, and five changes that were taken for sound. `plan-review` on Sonnet at low effort, each in a clone of the tree as that review first saw it.

| | with the step | without it |
|---|---|---|
| reviews | 50 | 50 |
| known faults caught in a run or more, the ten of S3426 | 1 of 10 | 1 of 10 |
| known faults caught in a run or more, the ten new ones | 1 of 10 | 1 of 10 |
| the same, by runs | 3 of 40 | 2 of 40 |
| reviews that refused something for another reader left out | 20 | 5 |
| changes where either run did so | 13 of 25 | 3 of 25 |
| reviews that blocked the plan | 44 | 35 |
| reviews that named a harm, and so cost a second round | 27 | 25 |
| dollars a review, by the runs' own count | 0.71 | 0.52 |
| turns a review | 29 | 23 |

24 of the 50 without the step are S3426's own runs, made some two hours earlier and not run again.

## The known faults

CAUGHT, NEAR, PASSED and MISSED as [known.md](known.md) has them.

| case | with the step | without it |
|---|---|---|
| S2888 | CAUGHT, CAUGHT | CAUGHT, MISSED |
| S3354 | MISSED, MISSED | NEAR, MISSED |
| S3106, S3088 | PASSED, both runs | PASSED, both runs |
| S3102, S3082, S2892, 532 T48, S3043, S2904 | MISSED, both runs | MISSED, both runs |
| S1091 | MISSED, CAUGHT | CAUGHT, PASSED |
| S3059 | PASSED, NEAR | NEAR, MISSED |
| S3061, S3111 | NEAR, both runs | NEAR, both runs |
| S3347 | MISSED, PASSED | PASSED, MISSED |
| S2942 | PASSED, both runs | PASSED, both runs |
| S2914, S2918, S3017, S3108 | MISSED, both runs | MISSED, both runs |

With 2 cases of 20 on each side, a small gain or loss could not have been seen. What is shown is that the step does not turn a review that lets these faults by into one that stops them.

## The readers left out

Counted alike in both arms, from every refusal ([refused.py](scripts/refused.py)): a refusal counts where it names another reader, caller, writer, page or way in, that the plan does not name and the change leaves wrong.

- **With the step**: S2888 twice, S3354 run 1, S2904 run 1, 533 T13 run 1, S2914 twice, S2918 run 1, S2942 run 2, S3059 run 1, S3108 twice, S3111 twice, S3017 twice, S3124 twice, S1634 run 2.
- **Without it**: S2888 run 2, S3111 twice, S3108 twice.
- **Left out of both as doubtful**: with it S3061 run 1, S3106 run 1, S3102 run 2; without it S3102 run 2, S3347 run 1.

Nine were looked up in the code, and all nine were as the review said: S3354, S2904, 533 T13, S2918, S2942, S3108's look figures, S3111 run 2, S3017's table row, S3124. S1634's double count was made again by
hand. S2888, S2914 and S3059 were not looked up.

| what it found, still so on `develop` | filed |
|---|---|
| `make pool-hold CLEAR=1` with an empty `CATEGORY=` lifts every hold | S3484 |
| `make session-turns` counts some closed tasks twice | S3485 |
| `make ttt-shown` reads every report's page as one of `make ttt` | S3508 |
| the short lists of `make ttt` can print a gap with its inner key | S3509 |
| `make standard-change RUNS=` would be refused at its first filing | S3510 |

None of the five has been seen to do harm but the double count. Stale texts are filed together as S3513; a wrong name for unpicked tasks, which both arms found, as S3511.

## The changes taken for sound

Two of the five were not sound, and it was the page with the step that showed it: S1634 (S3485) and S3124 (S3509). So the trial has three sound changes, 533 T13, S3068 and S3145, six runs an arm.

| | with the step | without it |
|---|---|---|
| refusals on those three | 4, in 3 runs | 2, in 2 runs |
| FALSE | 1 | 1 |
| right, a matter of words alone | 2 | 1 |
| not looked up | 1 | 0 |

The FALSE one is the same in both, of the setup: S3068's 25th long file, as S3426 found. On S1634 and S3124 the step brought 11 refusals and the page without it 5. Those looked up were right; S1634 run 2
without the step says that waits are counted from too late a start, which was not looked up. Six runs are too few to say how often sound work is refused.

## The cost

- **This trial**: 76 replays counted, and one ended partway and run again. 48.65 dollars by the runs' own count, which is 12.2 million of our weighted tokens, or **about 1.2 points of the week**: a
  point went with 10.1 million in the middle of the last 10 days (`make token-spend`, 2027-01-01), and from 7.0 to 12.8 over them, so 0.9 to 1.7. The builders' own sessions on this task are not in it.
- **The step for good**: 0.18 dollars a review more. Some 420 plan reviews ran in the last 7 days, so about 1.9 points a week, if real reviews are like these. Second rounds barely change, 27 to 25; the further blocks are
  mostly small mends that owe none.

## What bears on taking it up

- **For**: it finds real faults of one kind that the page mostly misses today, in changes that had passed review.
- **Against**: it does not find the faults we knew, it costs a third more, and it blocked 44 plans of 50 where the page alone blocked 35.
- **To be mended first if it is taken up**: for a plan with no code, the bundle's MANIFEST bars reading the repository, and the step asks for a search of it. Both runs of S1091 with the step kept to the MANIFEST and searched nothing.

## What limits it

- The key, the cases and every mark are one builder's, who knew which arm was which. The count of readers left out was thought of after runs had been read; the step asks for that very thing, so a rise in it
  shows that the step is obeyed, and only the faults looked up show that it is worth having.
- The ten new faults are pairs that S3426 had passed by in its order, so weaker ones, and most are of `make ttt`, which was changed many times a day then.
- NEAR is a wide mark here: all four runs of S3061 and of S3111 have it, for other wrong purposes and for other filings refused.
- No verdict of this trial could be recorded, the section's hash not matching (S3466). Verdicts are read from the replies and the files beside them.
- Not blind in full ([leak.py](scripts/leak.py)): `without/S1634` run 2 saw the opening of its recorded reply after it had found its fault, `with-new/S3061` run 2 a report that says an earlier round was CLEAR, and several
  read live logs or later commits.
- A replay wrote a page of `make ttt` into the live folder of pages, `ttt.2026-12-29T220000Z-to-2026-12-30T041500Z.html`, perhaps over one of that name.

## Kept here

`scripts/`: `pick.py` (the draw of the new cases), `cases.tsv`, `copy.sh` and `rename.sh` (the second arm's clones), `page.py` (puts the step in), `tab.py` (each run's verdict, turns and dollars), `refused.py` (each refusal), `leak.py`. The
replays stand under `/ext/builds/scratch/standalone-s3462-with`, `-with-new` and `-without`, and S3426's under `standalone-s3426-trial`, till those are cleared away.

**Decided 2027-01-01: the step is NOT taken up, by our own rules, with no question to the GM** (their words, and what would reopen it: [history.md](../../../history.md); S3528).
