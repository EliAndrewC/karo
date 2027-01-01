# Feature 538 - request

The GM's words this feature comes from.

## The GM, 2026-12-31, about 6 PM ET (verbatim, dictated): the 13 pieces wait, and why

> I don't want to start the 13 coverage builders yet, not until we figure out how to make them faster.

> Is the idea that when compiling with coverage enabled we need to re-compile everything that was previously compiled without coverage?  And that's why it takes so long?  In that case, would it help to maintain a build environment for validation specifically and then use only that for this work?

## The GM, 2026-12-31, about 6:15 PM ET (verbatim, dictated): an overhaul feature

> This coverage work seems like exactly the use case for an Overhaul feature.  We are making a whole bunch of changes, but it is important to get the process for the changes right. So, we should kind of have these tasks be moved into a new overhaul feature, where first you'll make these changes, and then we'll do another trial to see if the conversions are better in the ways that we expect, which incidentally will probably also help validation, right? Because some of the efficiency improvements that we're talking about are things that we will want to do for the validation fix-up builders when coverage is lacking in the future. So, that should be part of this, is kind of capturing what a good general procedure is like for doing these kinds of validations, and then Some of what we will be doing will be for this one-time work, but then some of it will be captured as being generally useful for validation and I guess will play into our work on feature 534 for getting validation turned back on.

> And this is a case where I don't know whether I am going to need to look at the results of the next trial before we say whether to proceed, because the goal in the long run is for me to not need to look at that. But so far, it seems like our procedures have not yielded good results because you were willing to move forward with the other 13 tasks, even though from my perspective, we had a manifestly and obviously broken process that was taking just so, so much longer, like probably an order of magnitude longer than what it should have actually taken. You know, this seems like it should have been a 10-minute task at most, and it was a 100-minute task. And to be perfectly frank, I am not even convinced that it should be a 10-minute task. That I mean, if, if we're just writing some unit tests to add coverage to a few hundred lines of code, I mean, I feel like that's the kind of thing where we should be able to get it down to under a five-minute task. So I mean, I don't know if that's feasible or not because I understand that coverage builds take longer, but from first principles, this is obviously bad. And so I think that if we do this as an overhaul feature, this will be a good test of whether our kind of overhaul feature processes are up to snuff. So why don't you file this as an overflow feature and then begin working at, do whatever fixes you need to do before the next trial that you think should get us down to a reasonable kind of use case reasonable amount of time for this use case. And then do another trial, and then analyze how the trial went, see whether or not you think we are okay to proceed, or if more fixes are needed, and then you should make those fixes and then do another trial afterwards, et cetera. And then when you believe that we are ready to commence with the next, like just the full rollout, then don't do it, but stop and let me know, and then I will look at the results of whatever the most recent trial was and see whether I agree with you. And then that will be a good test of our overhaul feature system. And I expect that this is a case where we are kind of testing out our different checklists because overhaul features have their own kind of checklist-based procedures, and this kind of performance evaluation has its own checklist-based set of procedures. So we will get to see how well those work, and we can refine them as we go if it turns out that we end up missing things and need to update those checklists and so forth.

## What stood on that day (the session's look, not the GM's words)

- "An overflow feature" is a mis-hearing of "an overhaul feature": they name the overhaul in every other sentence.
- The first trial has been run: S3324, 17 crates, 271 lines, 101 minutes, about 83 of them waiting for commands. Its record is
  `specs/open/standalone-tasks/measurements/2026-12-31/S3324-uncovered/`.
- The pieces that remain are S3381 to S3393, 13 of about 206 lines each, held until the GM says go.
- Causes found and filed before this feature: S3400 (the tests of one crate, lane_flow, take 74 to 254 s under coverage), S3401 (a run cut by its caller's
  time limit was lost; done), S3408 (one folder kept ready for coverage builds), S3409 (one compile error makes every crate build by itself), and the
  report on tasks leaving coverage builds out.
- The session let the 13 pieces go after the first trial, on its own reading, with the causes known and not mended. No checklist stopped it: that is a
  fault of the procedure for overhauls, and one of the things this feature is to mend.
- The checklists under test: `docs/process/question-lists/overhaul.md`, `speed-ups.md`, `slow-run.md`, `expected-times.md`.

## The GM, 2027-01-01, about 9:55 AM ET (verbatim): what is to be closed on their return

> I would hope that by the time I get back, we would have closed out 535, 536, 537, and 538.

## The GM, 2027-01-01, about 10:30 AM ET (verbatim): one or two coverage runs, not twelve

> I don't like the idea of us having this massive procedural inefficiency that is going to bite us when we do validation and have validation fix-up tasks filling in coverage. So are there procedural changes we could make to the builders that we give this kind of task to, and their checklists and their instructions and prompts and tooling and whatever else to make it so that they try to fill in all of the gaps in one go? And then even if they need to run the compiler multiple times, because maybe there's a gap that's unaccounted for, we don't run it 12 times when really we should only need to run it once or twice.

The session's reading, not their words: the trials' measure is the number of coverage runs; the time of this rollout matters little to them.

## The GM, 2027-01-01, 10:29 AM ET (verbatim): the go, and what ends the trials

> I think that instead of setting a threshold of saying that three compiles is good enough, here's what I think I want you to do instead. I think that every time you run a trial, I want you to look at like a, a TTT breakdown or equivalent of the trial, and then kind of look at whether there are specifically any kind of big issues that will not only slow down our tasks during the rollout, but will also slow down fix-up tasks later. And then if there are, then I want you to do what you're doing now and make fixes, and then after those fixes, I want you to proceed with the next trial. And then once the answer seems to be no, where in general, not only has it been reasonably fast... I mean, I don't know that we'll ever get down to 1.7 minutes, because just given how long most of our tasks take, I never really expected it to be quite that fast, to be honest. But though I would love it if it was, of course. But regardless of what the actual time thresholds are, I mostly just wanna see hey, how long do we think this should take? And are there any obvious issues with the number of times that we are compiling, or just something about the tooling that we are using being really slow and needing to take less time or something, you know? And then basically, I just want you to, and you do have my approval for this, do one trial at a time in sequence, where between trials, you fix up anything that seems to be wrong, and then after there's nothing left, you can proceed at that point with rolling out the whole remainder of the coverage tasks. Which, of course, assumes that our one-at-a-time trials and fixes don't use up every remaining coverage task, ha ha. But you know what? Even if that happens, then we will have backfilled all of the coverage and made a lot of fixes. So worst-case scenario, I would still expect this to be done by the time I got back, and it's just kind of a question of whether we are able to get things to a good state where we can do the rollout or not. Or if we end up doing one-at-a-time trials for the entire time.

The session's reading, not their words: this takes the place of the count of coverage runs and of any multiple of the expected time as what ends the trials. The count stays a flag to look at.
