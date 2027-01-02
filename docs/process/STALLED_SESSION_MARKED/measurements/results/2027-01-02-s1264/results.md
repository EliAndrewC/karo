# S1264: what processes with nobody above them cost

- The case, 2026-12-23: 42 `tail -f /dev/null` of one form, 3.3 cores for up to an hour, found by the Host (the task's line and commit `539975622dc`).
- A look a minute on 2027-01-02, 08:52 to 08:56Z, load high (`looks.txt`, by the reader the task names): 26 to 42 groups stood alone and took 5.0 to 10.6 cores in all. Past half a
  core and not by design was one: a builder's own Python script (0.50 to 0.76 cores, 6 minutes old, its builder at work). The rest past it were the lane's own: a hand-in,
  the process index's refresh, `process-looks`, the sampler and a sweep.
- The same to 09:13Z, 22 looks: 23 to 57 groups. One more passed half a core, a builder's trial script (`list.sh`, 105 minutes old, its builder at work): at most 5 looks running, so
  it would not have been told. The process index's refresh took 5 to 7 cores for 4 minutes: it is on the list by design.
- The look's rule asked of the case is the test `many_small_waits_of_a_session_that_is_gone_are_told_as_one_and_ended`: told and ended at 10 minutes.
- `count.py`: LONGEST 0, TOLD 0, ENDED 0, LOOKED 0 before the landing.
