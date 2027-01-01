# Feature 536 - request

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

## The GM, 2026-12-31 evening ET (2027-01-01T02:21:39Z, verbatim)

> TO BE CLEAR: I did not suggest a 5 second limit, I only suggested that 5 seconds was a lot more reasonable than 20 seconds.  That kind of target should come from a first-principles "what is being tested" estimate on a per-test basis.  Do our checklists not cover that?

## The GM, 2026-12-21, about 13:45-14:00Z (verbatim, from `F491/request.md`; what T10 rests on)

> I think any test over 100ms probably needs to be rewritten and TBH any test above 10ms probably does too, don't you think? Why woulda Rust unit test needto be more than 1ms in most cases, without extremely special circumstances?

> Does our porject not already have project guidelines around this? I thought we'd discussed these exact 1ms / 10ms / 100ms thresaholds before.

## What the session had found (no words of the GM's)

Told to the GM on 2026-12-31: the rule stands (a unit test of 100 ms or more is rewritten, one of 10 ms or more needs a stated reason: TESTS_DECIDE_ON_VALUES.slow_test_rewritten)
and its own page says that no check holds it. Of the 467 tests of lane_tier outside e2e, 245 take 100 ms or more alone (S3073, 2026-12-30). `make test-times` times each test of a crate alone and
reports; it refuses nothing. Feature 491 made the tests fast once.

Near it: S1638 (a slow new test is named, not refused), S3073 (lane_tier's slow tests), S972 (the slow tests moved to a later stage, which the rule forbids). The machine is often loaded, and a test
timed beside others can read several times too long (parallel to serial 8.0 times at the 90th percentile at loads of 50 to 100, F491), so what is refused must be timed fairly.
A step added to every builder is weighed first (BUILDER_STEP_WEIGHED).

## The GM, 2027-01-01, about 9:55 AM ET (verbatim): what is to be closed on their return

> I would hope that by the time I get back, we would have closed out 535, 536, 537, and 538.
