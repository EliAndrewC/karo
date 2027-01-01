# Feature 535 - request

The GM's words this feature comes from. Both messages are of 2026-12-31 and ask for features 535 and 536 together.

## The GM, 2026-12-31, about 10:23 AM ET (verbatim, the part on slow tests)

> Speaking of things taking so long, I think you just told me that there is one test that takes nine minutes. I could have sworn that we had some rules about this. Do we not? Is that not some kind of huge red flag that demands a fix? I thought that there was a mechanical check that didn't allow tests to take that long. In fact, we had a whole feature a while back that was about finding all of our slow tests and then making them fast, and then I could have sworn that we had standards now about tests that take even 10 milliseconds, kind of require some sort of justification. But here you're telling me that we wrote a unit test that takes 20 minutes. And you fixed it so that it only takes nine seconds, but that means we have a single test that takes nine seconds. What am I missing?

## The GM, 2026-12-31, about 10:35 AM ET (verbatim)

> Yes, please open a feature to speed up the shell strips, starting with those six. And that feature should include making it so that our mechanical checks kind of detect when these kinds of things get really long and stop that from happening and whatnot.  And we should make sure that these kinds of tests only run when they have to, like when the things that they are testing have changed, because it sounds like they will probably be at least a little bit slow relative to our rest unit tests, even once we fix the things that are broken about them that make them this slow.
>
> And it's great that you already filed tasks for the slow unit tests, but it sounds like this is a thing where over time, more and more of our unit tests are getting this property of being slow, and therefore we need something that will address that, like flagging it earlier or whatever, if there isn't a tagged explanation for why it's so slow. And even then 100 milliseconds almost certainly implies that just something is broken or wrong that we are perhaps executing a shell command when we could instead mock something out, or I forget what the Rust equivalent is. You know? I mean, frankly, that's true for 10 milliseconds as well most of the time.  So do you think that this needs its own separate feature maybe? Because it sounds like there is something systemically wrong, and we need to figure out at what stage it is that we are going to catch and require that these tests not be slow. Like, maybe that's just something that is mechanically enforced at the builder level. Because although certain things feel like they are okay to fix later like a file being too large or a function being too long, then other things, like writing a new test and then having it be slow, we probably need to just prevent from happening in the first place. Like, we should probably just treat that as if the test is failing.  
>
>
> And then we probably need some kind of checklist. Maybe even if it turns out that the checklist isn't good enough, but I, I wouldn't do this at first because it's pretty heavy and token-intensive, but maybe even like an adversarial sub-agent review if it turns out that our other procedures continue to fail, kind of requiring that a new test that is above a certain threshold receive an adversarial sub-agent review to make sure that it is actually necessary for the test to take that long. But for now, we could instead just have a checklist that basically kind of forces us to sign off on the idea that no, we can't do mocking here. No, there's no way to refactor the test to just make it fast. I don't know. I mean, I'm not sure exactly what would go on that checklist other than the normal suggestions for things that usually when a test is slow, it's because we are doing a sleep or we are executing an external script instead of just mocking something, or we are hitting some timeout, or we are using a much larger number than what we need in order to exercise the code, et cetera.
>
>
>   It seems like the rule that we have is not good enough and needs to be more enforced. So, that feels like it's probably its own feature, but I'm curious what you think. If you agree with me, then you can go ahead and file that feature as well, and then possibly move those tasks you mentioned into it. But otherwise, we can talk more if you think that what I'm saying is probably not the way forward.
>
> And then I am curious about when you say that we could drop the linting rules that do not prevent bugs. Then can you explain to me what rules those are? Because I agree that I don't care about linting failures which don't prevent bugs, but I want to make sure that the checks that you're talking about dropping really don't prevent bugs. And so, can you elaborate on why those expensive linting checks even exist for us to disable if they are not catching bugs?

## What the session had found (no words of the GM's)

Told to the GM on 2026-12-31, from the event log's suite lines of the day before (4,997 runs, a loaded machine): there are 93 shell suites; half usually take over
13 seconds; six take over a minute by their middle run: sync-with-main (148 s), karo-gate.5 (142), karo-gate.6 (120), parts.3 (87), land-tooling (79), karo-guard (74).
The rule on slow tests (TESTS_DECIDE_ON_VALUES.slow_test_rewritten) is of unit tests and leaves the shell suites out.

Found after, and not yet told in this form: each of the night's 20 promotions that ran suites ran 57 of them on the average, for changes that mostly touched a few guards. So "only when what they test has
changed" is a rule already (HOOK_SUITES_RUN_BY_CHANGE) that lets most of them run. In validation all 93 ran each time, as the setup of karo-gate.6 marks the run as one on other code
(F534.T04, results.md, "What was wasted", 4).

Near it: S3299 (a suite bounded by its own last green times, so that a hang is told in a minute or two), S3316 (the names in each scratch repository). A suite tests a real guard on real make,
git and shell on purpose (TESTS_DECIDE_ON_VALUES.shell_suite_real); what it decides could be tested on values in Rust, and one real run kept for the wiring.

## The GM, 2026-12-31, about 8:30 PM ET (verbatim), on the bar of 20 s for a guard suite

> Why is it a 20-second limit?!  That's soooo many seconds!

## What the session made of it (no words of the GM's), 2026-12-31

FR-007's bar becomes 5 s, for a suite run alone on a calm machine, still a GUESS. Its sum: a suite keeps a few real runs, say 20 starts of the gate program at 0.15 s (3 s) and 20 copies of a
small scratch repository at 0.05 s (1 s), so 4 s. A suite past it stands in `tests/hooks/slow-suites.txt` with its own time and its reason, as now. Every open task that names 20 s names 5 s
(T06, T09, T11, T13, T15, T18, and S3437 outside the feature). Of 96 suites 75 took over 5 s at their last run, 44 over 20 s, on a loaded machine: they are to be counted calm, and those that
need new tasks named. The feature's price was told as 4 to 6 points: no new task that takes it past 6 starts before the GM is told the new price.

## The GM, 2026-12-31, about 8:40 PM ET (verbatim)

> Sounds good, but consider yourself pre-authorized to go as high as 9 points of usage on the suite speedup.

They replace the last sentence of the session's account above (no new task past 6 points before the GM is told).

## The GM, 2026-12-31, about 9:35 PM ET (verbatim), on the bar of 5 s

> TO BE CLEAR: I did not suggest a 5 second limit, I only suggested that 5 seconds was a lot more reasonable than 20 seconds.  That kind of target should come from a first-principles "what is being tested" estimate on a per-test basis.  Do our checklists not cover that?

## The GM, 2027-01-01, about 9:45 AM ET (verbatim), on whether builders keep running the suites of a guard they change

> I mean... I don't know that we would ever want a scenario under which a builder is changing code and then not testing whether or not that code that it changed worked, right?  I mean, it's one thing to defer certain types of tests, like coverage tests or linting, until a later phase, because those are more about completeness than correctness. But, like... I don't know. Not testing at all? That seems... like it's never what we would want. Unless I misunderstood your question.

## The GM, 2027-01-01, minutes later (verbatim), on a file that many guard tests share

> I would count changing a file that many guard tests share and then testing it on our stuff that seems fine for the builder to do, because testing it on everything that's affected really does seem more like completeness, and that is okay to run at promotion.

## The GM, 2027-01-01, about 9:55 AM ET (verbatim): what is to be closed on their return

> I would hope that by the time I get back, we would have closed out 535, 536, 537, and 538.

## The GM, 2027-01-01, about 11:04 AM ET (verbatim), raising the ceiling from 9 points to 10

> Okay, that all sounds pretty good. And it sounds like for 535, we are not that concerned about exceeding a limit of nine points if it's only four tests remaining, right?  Because I do want that one done badly enough to be willing to raise that limit, so maybe we should set the limit to 10 or something just to be safe, even though it sounds like that won't be necessary.

The ceiling for the whole feature, counted from its start, is 10 points of the week. It replaces the 9 of 2026-12-31.
