# Promotions red by a suite that says what it tests (S3704)

Method: `look.py <UTC>` reads the promotions' logs (`.git/karo-lane/attempts/`) and the work landed on `develop`, and asks of each which suites
its changed files owe by the suites' own opening comments. Run on 2027-01-01 from 2026-12-29T00:00Z, with the two `# Reads every file of:` lines in place:

- 666 promotion runs, 44 promotions red by any suite. 12 were red by a suite that so names a changed file, 5 by such suites alone: check-5109, check-5110,
  check-5158, check-5198 and check-5222.
- 316 works owed such a suite, every one of them `one-build` (0.6 s) and 43 `makefile-layout` (24 s with the load taken out; 5 minutes by the clock at a load of 50).
  The longest suite of each work adds up to 10.3 minutes a day on a calm machine, as they run side by side; builders wait longer on a loaded one. The
  builders' step took 130.2 minutes a day by the clock before this (`535-t07-bar/step.py`, from 2026-12-31T22:00Z).
- With `makefile-layout` owed by every makefile: 222 works and 25.3 minutes a day, for 4 more promotions, check-5012 to check-5015, each red in some twenty places.
- `one-build` was never red in a promotion's log: r831 met it by running the checks itself.
- Not shown: that each red suite was red in its builder's tree too. Two works that meet only at promotion are counted as well, and so are suites a
  change owed already by its script's name (`land-tooling`).
