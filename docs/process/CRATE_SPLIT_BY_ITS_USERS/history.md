## The tests' git in memory under no library (2026-12-28, S2363)

- **Weighed**: a further attempt after 451 T58 and T66, which cut the guard's dependents and hold that cut by a check, not enough because they
  cover the guard's crates alone; 501 T90, which moved three names out of `l7r_gate_rustc` and looked at large crates only; 519 T23, which ranked
  its cuts the day before this crate came in; and S164, which cut `l7r_base` in three so that an edit low down compiles less, not enough because it cut what the
  programs use and left what the tests use under every library: `l7r_os` named `l7r_held_git` in each test build, and four landings changed
  that crate in one morning.
- **Taken**: `l7r_git_seam`, by `users_not_lines`: the questions alone, which `l7r_os` and the libraries of fixtures name. `l7r_held_git` is
  named by test programs only (`use l7r_held_git as _;`), and gives itself to the seam as the program starts. By `saving_outweighs_cut` it spares
  132 of 8,066 builders' compile minutes, 1.64%. It gives up one thing: a crate whose tests are the first to ask the git in memory names it in two
  lines, and a test there stops with those lines until it does.
- **Rejected**: each fixture library handed the git as an argument: some 170 files of tests would pass it on. A symbol left to the linker: every
  test program without the crate would then fail to link, those that ask no git too.
- **Taken**: `answers_named_by_tests`, a check beside the guard's own, as 451 T66 chose: one new line in a manifest would bring the cost back and
  nothing else would fail. Of the manifests before the cut it catches 5 of the 5 libraries and stops 0 of the 4 crates that named it for their tests.
- **Rejected**: the look alone, which would count such a line's cost only while its three looks last.
- **Measurements**: `measurements/2026-12-28/standalone-s2363-held-git/results.md`.
- **Reopens**: a library that has to name `l7r_held_git`, or an edit of `l7r_git_seam` more than once in a week (a GUESS), which compiles
  what this spares.

## The look at the declined cut of karo_guard_run_state ends (2026-12-31, S2756, `saving_outweighs_cut`)

- **Weighed**: S2264's look asks what the declined cut would spare. Four of the five guards it would take out left the crate with F532.T77, so three of
  its four cuts hold no line. Read once more from the landing to 2026-12-31T03:00Z: 0.06% against its line of 0.45%, and 9.1 minutes of the
  crate's test program in 68 hours against 60 in 41.
- **Taken**: the trigger is taken out: its figures can only hold.
- **Rejected**: a new cut to replay: nobody has proposed one, and the crate's 22 compiles in 68 hours leave little to spare.
- **Reopens**: a cut of that crate proposed again.

## Nobody is set to keep the advice on splitting crates current (2027-01-01, S3539, `users_not_lines`)

- **Weighed**: a first attempt at this trouble; RN-207 calls the advice found then "a knob set for the reviewer to keep current", and nothing does that. A look at a fixed
  interval, or one when somebody needs it.
- **Taken**: when somebody needs it. The look was made on 2026-12-17, in two sources: matklad's "Fast Rust Builds" (2021) and the Rust Performance Book. It found
  no standard size, and advice on shape: a small common crate, independent crates over it, no generic code where two crates meet, and the crates that
  hold up a build broken up. We are fairly sure of it: both are written by people who do this work, and we measured none of it. Whoever weighs the question again reads this first
  (`DECISION_RECORDED_WHERE_MADE.outside_practice_dated`). Answers RN-207 with `users_not_lines`.
- **Rejected**: a look at a fixed interval: no cut rests on the advice. Who uses which part, and a replay of our own commits, decide each one.
- **Reopens**: a cut made or declined on that advice alone, or cargo changing what it compiles again after an edit.

## Long chains of crates, and dyn Trait where crates meet (2027-01-01, S1642, `saving_outweighs_cut`)

- **Weighed**: a first attempt at this trouble: cutting a dependency so that two crates compile side by side, and dyn Trait at the boundaries; nobody had measured either (RN-202).
- **Rejected**: cuts for the sake of a big build: from nothing, on 8 places, chains take 7 s of 528.
- **Rejected**: dyn Trait against code made again from another crate's generics: 0.59% of our libraries' machine code.
- **Taken**: the three dependencies that rest on least, at most 1.99% of a week's build minutes together: `karo_gate_lane_batch` on `karo_gate_lane_tier`, one function to move (S3789), and a trial of
  dyn Trait to part `karo_gate_land_run` from `karo_gate_land_filing` and `karo_gate_checks` from `karo_gate_process_checks` (S3791). Eight others stand over 0.45%, at 0.75% or less, not worked out. Answers RN-202 with `saving_outweighs_cut`.
- **Measurements**: `measurements/2027-01-01/standalone-s1642-chains/results.md`.
- **Reopens**: 15 compiler places or more; one of those eight, or a new one over 0.45% in its `real.js`, found to rest on a function or two; or more than 5% (a GUESS) in its `generic.js`.

## `lane_batch` no longer waits for `lane_tier` (2027-01-02, S3789, `saving_outweighs_cut`)

- **Weighed**: a further attempt after S1642, not enough because left by plan (a step of a job cut into steps): it measured the cut and filed it. **The cause**: the library `karo_gate_lane_batch` named all of
  `karo_gate_lane_tier` for one function, `completed`.
- **Taken**: the function moved to `karo_gate_lane_base`, which both crates name already, so no crate is added. Replayed on the moved tree it spares 82 of a week's 8,216 build minutes (1.00%).
- **Rejected**: beside `karo_gate_land_hand_in::completed`, as the task proposed: that was `karo_queue`'s `completes::ticked` under another name, with no caller left but a test, and is taken out.
- **Rejected**: into `karo_queue`: many more crates stand on it, and the lane alone asks this.
- **Measurements**: `measurements/2027-01-02/standalone-s3789-moved/results.md`.
- **Reopens**: the library of `karo_gate_lane_batch` needing `karo_gate_lane_tier` again.

## `land_run` and `checks` are handed what they used of the crate beside them (2027-01-02, S3791, `saving_outweighs_cut`)

- **Weighed**: a further attempt after S1642, not enough because left by plan (a step of a job cut into steps): it priced the two cuts and filed the trial. **The cause**: the libraries `karo_gate_land_run` and
  `karo_gate_checks` each named a whole crate, `karo_gate_land_filing` and `karo_gate_process_checks`, for one function and for four checks asked by name.
- **Taken**: both take a plain function from the crate above, `FileRows` and `HandedIn`; no crate is added. Replayed on the moved tree the two spare 116 of a week's 8,266 build minutes (1.40%), and each alone is over the line.
- **Rejected**: a trait object: each boundary is one function that holds nothing, so it would spare the same and add a type.
- **Rejected**: `checks`' tests left on the real process checks: 0.41%, under the line. They ask a stand-in, and the real names are tested in `karo_gate_process_checks` and `karo-gate-checks`.
- **Rejected**: a stand-in for the filing in `land_run`'s tests: 0.04% more, for the loss of what they show of a stop and of a moved `staging`.
- **Measurements**: `measurements/2027-01-02/standalone-s3791-handed-in/results.md`.
- **Reopens**: either library naming the other crate again, or a function handed in growing to several.

## A tool says when a crate's split is to be weighed (2027-01-02, S2155, `costly_crate_named`)

- **Weighed**: a further attempt after 499 T91, 501 T90, 519 T34, S157, S2237 and 530 T16, not enough because in each somebody had to think of looking: the first two by a line count, the next
  three by a search made once, and the last put the questions on a list that is read only once a split is proposed. A check on lines; on how many crates stand on one; on what its edits cost.
- **Taken**: what its edits cost in a week of the build logs, own compiles and those above, as `make crate-costs`, with a task filed past the bar. The bar is 0.45% of the minutes our crates compiled, what the least cut built
  spared. A line in `weighed` keeps a crate from being named again.
- **Rejected**: a bar of 1%, first taken from the 39% to 43% of its crate's cost that a good cut spared: that cost was every compile of a test program, and this counts only those traced to an edit. S2363's cut
  spared 1.64% where its crate read 1.29%. Found by the plan review.
- **Rejected**: a line count: `users_not_lines`. The count of crates above alone: it says nothing of how often a crate is edited, and the two together are what an edit costs.
- **Rejected**: a refusal, or a step of a builder's check: nothing is broken by a costly crate, and nobody should wait for it.
- **Rejected**: an agent of the daily review to judge the lines: the program has decided all there is before the weighing itself.
- **Measurements**: `measurements/2027-01-02/standalone-s2155-edit-costs/results.md`. Answers RN-233 with `costly_crate_named`.
- **Reopens**: three tasks in a row that weigh a crate and find no cut worth a replay (a GUESS), or a cut that pays in a crate this never named.
