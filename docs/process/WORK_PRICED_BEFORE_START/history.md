## A program holds the price (2026-12-29, S2865)

- **Weighed**: a further attempt after S2866, not enough because nothing enforced the rule: the same day's rules were kept by the session's memory, and the trouble was a
  feature's spend passing its price with nobody looking.
- **Taken**: the lane's runner looks every quarter of an hour, tells the session once on course, and at one and a half times the price holds the feature and what
  came of it until a new price stands. The points are the week's rise by the feature's share of the finished tasks' tokens, so the coordinating session's own tokens fall
  to each piece of work by its share. What came of what is now kept at each filing, not only while work is designated.
- **Rejected**: points from a fixed count of tokens a point: that count moves from day to day (`make token-spend`), and the GM reads the week's percentage.
- **Rejected**: a hold that lifts itself once the count falls under the stop: the count is a share, which other work makes smaller.
- **Rejected**: a brief refused for want of a price: trees would stand empty while the GM is away. The session is woken instead.
- **Rejected**: a hold that also stops a builder at work: half a task is worth nothing.
- **Reopens**: a priced feature that passes its price with the session not told before (`make work-price`, its `NUMBER`), or the GM finding the count far from theirs.
- **Measurements**:
  - `measurements/results/2026-12-29T16-50-00Z/`: 532 replayed from its price of 5 points: told after 1 hour at 2.1 points, stopped after 6.5 hours at 7.8; a builder saw it after 12.

## A price told first, and held to (2026-12-29, S2866)

- **Weighed**: a first attempt. Feature 532 was told at 3 to 5 points for what was left before its move and took about 10; 24 tasks were planned
  and 58 worked. A builder's sum showed it on the morning of 2026-12-29, and the session had not seen it in the night (S2865's title;
  `specs/open/features/532-factory-own-project/move-steps.md`, "The price").
- **Weighed**: which decision owns it, by `docs/process/placement-checklist.md`. `FEATURE_RUN_UNATTENDED` says how a feature is worked once started,
  `UNATTENDED_RUN_STOP_RULES` when a run is stopped for not converging, `ESTIMATE_LISTS_WHAT_REMAINS` how an estimate in hours is given,
  `TASK_USAGE_LOGGED` what is logged, `FEATURE_FILED_WITH_GM_APPROVAL` whose word files a feature. None states a price, and none would be weighed
  again if the price's rule changed, but for one line of the first, which now names the stop.
- **Taken**: an ident of its own. The GM's answer to Q16 (2026-12-29, in S2865's and S2866's titles) is the source of the price, the early
  word and `no_daily_cap`. The session's own: the stop at one and a half times (a GUESS), the line in `plan.md`, the division that says
  where the spend is heading, and `new_price_is_told`.
- **Rejected**: a daily cap: the GM turned it down.
- **Rejected**: a stop at the price itself: every estimate a little low would then hold work until the GM was back.
- **Rejected**: a price for every standalone task.
- **Reopens**: a program that holds the price (S2865), which takes over what is kept here by hand; or 2 of the last 5 priced features stopped at
  one and a half times and let go on by the GM unchanged (a GUESS).
- **Measurements**:
  - `measurements/results/2026-12-29T16-13-21Z/`: before the rule, no open feature had a price in its plan; the one price told, 532's, was passed about twice over.

## A replay trial says its price, and gives way (2027-01-01, S3478, `replay_trial_priced`)

- **Weighed**: a first attempt at a trial's price: no earlier entry here prices anything but a feature. S3462 ran 76 replays for 1.2 points and nobody had been told; its
  copies took 3.3 of the 13.4 cores then seen. **The cause**: `run-all` took its count from
  the caller and asked nothing of price or load.
- **Taken**: `run-all` prices a trial by its finished runs, or before any by its recorded runs at 2.6 times their list price; a trial of a point or more wants `--told`.
  Two replays at once and never over three of all trials together, where the default was six. It reads the watchdog's own note of an overload, so that the two go by one line.
- **Rejected**: the recorded run's own price: the 104 replays on disk took 2.6 times it, with the step tried and without it.
- **Rejected**: handing the copies more built tools: of the 26 of S3462, 24 built no tool of ours (the gate is handed since S2614); the two that did had a
  reviewer who asked for a build of the old code or compiled it on purpose.
- **Reopens**: a trial of a point or more that the GM was not told of, or one that waited a day for an overload to end.
- **Measurements**: `measurements/2027-01-01/s3478-replay-trials/results.md`.

## A feature's spend holds what an API key paid for, as the points it would have been (2027-01-02, S3794, `spend_beside_share`)

- **Weighed**: a first attempt at this trouble here; S3763 mended it in `make week-usage` and filed this one. `make work-price` read feature 535 at 6.3 points,
  within its price of 6.7, where its tokens come to 7.5. **The cause**: the share of the tokens held what a key paid for, and the points it was multiplied by did not,
  since a key raises no percentage.
- **Taken**: `make work-price`, the runner's look and `make usage-report` share out the rise and the key's points by S3763's one reading (`report/on_keys.rs`), and say
  how many are the key's. Where a launch left no transcript the points counted are told as the least it can be, with why, and a feature is still stopped by them.
- **Taken**: S2865 turned down points from a fixed count of tokens a point. That stands for the points read; the key's part has no percentage to read, so it is
  priced by the middle of the days before, never a fixed count, and told apart.
- **Rejected**: no figure for a feature where a launch is not found, as `make week-usage` gives none: one lost transcript would then let a feature run past its stop, and blank
  every row of the GM's page.
- **Rejected**: the transcripts read for each feature: 84 s of processor time a look, every quarter of an hour, against 35 s read once.
- **Reopens**: the GM finds a feature's spend far from what it used, or a look that takes the runner a minute.
- **Measurements**: `measurements/2027-01-02/s3794-on-a-key/results.md`.
