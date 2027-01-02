## Landed is live within minutes (2027-01-01, S3657, `guard_from_develop`)

- **Weighed**: a first attempt at a part of RN-239: whether "landed" was reported where "live" was meant. **The cause** on 2026-12-22: a fix stood on staging while the running tools stayed the old build for hours.
- **Taken**: no change: nine in ten promotions of three days had the tools built from them within 4.9 minutes. Answers RN-239 with `guard_from_develop`.
- **Measurements**: `docs/process/REVIEWER_NOTE_NEVER_LOST/measurements/2027-01-01/s3657-four-notes/results.md`.
- **Reopens**: a fix called landed while the running tools lacked it for over 30 minutes (GUESS).

## No speed-up compiles a copy of the tools to time it (2027-01-02, S3694, `guard_from_develop`)

- **Weighed**: whether `make optimized-build` (S3682, taken out by r831) may compile the tools from a builder's tree, for timing only.
- **Taken**: no: the changed part is timed or counted in its crate's own tests, and after landing `develop`'s two kept builds give old and new. S3694's
  own record: 2.2 minutes did not hold in use (148.6 s a task, and one of 53 minutes).
- **Rejected**: the compile, by the GM on 2027-01-02: "allowing tool compiles anywhere but the one place or two places where they are needed has
  backfired so horribly in the past that it has genuinely set us back by weeks. So, I guess my question is whether it is absolutely necessary".
- **Reopens**: not to be asked again.

## A project's own guard suites run beside the tools' (2026-12-30, S2839)

- **Weighed**: a further attempt after S2834, not enough because it left `make hooks-test` starting `tests/hooks/hookrun.sh` from the tree's top, which a
  project without tools does not hold, and a kept build held no `tests/` either. **The cause**: the suites were written when one tree held all.
- **Taken**: `running_build_named`, unchanged: a kept build holds `tests/hooks`, and in such a project the suites run in a scratch world, its own files
  linked with the tools' beside them. The tools are told the project's tree: untold, the kept guard answered for ours, and refused nothing.
  In a copy of the map project 16 of 17 suites are green; `test-page-session.sh` is that project's S2849.
- **Rejected**: links to the tools laid in the project's own tree: a run cut short leaves them, and they stand in its status.
- **Rejected**: every suite and `hookrun.sh` taught two roots: the paths are in each suite, the project's own among them.
- **Reopens**: a suite green in the tools' tree and red in a project for a file the world lacks.

## One suite's guard messages are judged in a project without tools (2026-12-30, S3181, `running_build_named`)

- **Weighed**: a further attempt after S2839, not enough because it left `make guard-messages SUITE=` starting `tests/hooks/hookrun.sh` from the
  tree's top. **The cause**: the recipes were written when one tree held all.
- **Taken**: `running_build_named`, unchanged: in such a project the recipe runs `hookrun.sh` in the world `project-suites.sh --hookrun` lays out;
  part 4 of `test-project-suites.sh` renders and judges a wording there.
- **Rejected**: a second runner written in `project-suites.sh`: `hookrun.sh` holds the keys, stamps and stored renderings already.
- **Reopens**: a `guard-messages` run in another project that finds no runner, or judges another tree's wording.

## A project without tools runs its suites by the tools' runner and judges their messages (2026-12-30, S3198, `running_build_named`)

- **Weighed**: a further attempt after S2839 and S3181, not enough because `make hooks-test` there still ran each suite by `bash`, keeping no
  rendering and asking no messages check. **The cause**: the recipes were written when one tree held all.
- **Taken**: `running_build_named`, unchanged: `project-suites.sh` runs `hookrun.sh --suite` for each guard, then `karo-guard messages check`
  on the tree's store. Under `HOOKS_OWN` a red check withholds the stamp alone, as in the tools' tree.
- **Rejected**: keeping `bash` and setting `KARO_MESSAGE_CORPUS` there: a second runner, without the bound, the shards or the kept logs.
- **Reopens**: a project's guard wording past its budget that its `make hooks-test` passes.

## A copy that does not see the coordinator's tree does not take the shared tools from it (2026-12-30, S3042, `running_build_named`)

- **Weighed**: a further attempt after S2946, not enough because the move into use asked the `develop` of whichever tree `on` names. **The cause**: any copy of the repository
  could rewrite `on` once it did not see the holder: on 2026-12-29 S2868's trial hid `/karo` from old copies and shared the tools, and four good builds were refused as not on `develop`.
- **Taken**: `running_build_named`, unchanged: a pool coordinator's tree that is not seen gives way to a registry's switch home alone, and a refresh names the tree it built for.
- **Rejected**: a list of scratch places that may not take the tools: a copy can stand anywhere, and what it lacks is a registry.
- **Rejected**: no take-over at all: a coordinator's tree made anew at another path would leave the tools frozen, as on 2026-12-02 (463 T147).
- **Rejected**: old copies held off too: one of a commit from before this runs its own launcher, and can take `on` until `develop`'s next refresh, whose build comes into use all the same.
- **Reopens**: a good build refused as not on `develop` that `develop` holds, or `on` naming a tree that is not the coordinator's.

## A copy that the tools are not kept for lays none of the listed programs (2026-12-30, S2967, `running_build_named`)

- **Weighed**: a further attempt after S2844 and S2841, not enough because they mended which launcher is asked, and the fault was in what it found. **The cause**: a call
  started the build of the programs under `side/` before it asked whether `on` names its repository. Builders' scratch copies laid them under their own
  names, the coordinator's tree laid them back, and in between each hook found none kept: 19 calls of 2026-12-29, 18:03Z to 18:24Z, by `side/build.log`.
- **Taken**: `running_build_named`, unchanged: `tools_side_any`, which each such build passes, owes nothing to a repository that `on` does not name.
- **Rejected**: the check at the one call in `tools_which`: a build asked for by `side`, or waited for, would pass it by.
- **Rejected**: a place for each copy: a scratch copy would compile every program, for calls that its own tree's build answers.
- **Rejected**: the other 14 calls, 19:10Z to 19:12Z, mended too: they were the map project's before its first build, at the move, which comes once.
- **Reopens**: `side/build.log` with one commit's program laid twice within minutes, or a program there stamped for another tree than `on` names.

## A project's guards are built first, and the running build's source holds every file its crates read (2026-12-30, S2948, `running_build_named`)

- **Weighed**: a further attempt after S2841 and F532.T39, not enough because the one settled which launcher is asked and not whether the program was built, and the other's
  source left out what the crates compile in from outside `rust/`. **The cause**: of 33 calls that went unjudged on 2026-12-29, 19 met a program that a copy of the
  repository had built in its own name (S2967 mends it) and 14 the map project's first build, its guards the sixth program made.
- **Taken**: `running_build_named`, unchanged: what `guards.toml` names is built before all else, and `source/` holds `.settings/project` and `scripts/container`.
- **Rejected**: a call held until the guards are built: every tree of a project would stand still for a build that may fail.
- **Rejected**: the whole tree in `source/`: it is kept with each running build, and `tools_outside` names the few files that are read.
- **Reopens**: a listed guard unanswered past a project's first build, or a build there that cannot read a file of the running build's source.

## A build's scripts are written by git, not `tar`, and an older build's never run the next refresh first (2026-12-30, S3212, `shell_from_develop`)

- **Weighed**: a first attempt at this trouble; S2839 brought it, adding `tests/hooks` and its 49 symbolic links to what is kept. **The cause**: GNU `tar` sets the mode
  of a link it made, which this container refuses under umask 022, so it ended 2 with every file written: all 9 of develop's builds from e681f39a71 to e42bbdb486
  ran older scripts, by `~/.cache/l7r-tools/build.log`. The older scripts then ran each refresh too, so no fix of the copying could have reached it.
- **Taken**: `shell_from_develop`, unchanged: `tools_files` writes a commit's files through an index of its own, for the scripts and the running build's source alike;
  and where a build keeps an older one's scripts, `tools_lib` takes the switch home's copy first, if it parses.
- **Rejected**: `tar` under umask 000: every script a hook runs would be writable by all.
- **Rejected**: `tar`'s exit passed over: a copy cut short would read as whole.
- **Rejected**: `tests/hooks` kept without its links: `scripts/gates/project-suites.sh` lays them beside another project's suites.
- **Reopens**: a line of `build.log` that says a build's hooks' shell could not be copied, or a refresh that a broken copy in the switch home stops.

## The command that names the running build says which programs of another project do not build on it (2026-12-30, S3095, `running_build_named`)

- **Weighed**: a further attempt after S2833 and S2948, not enough because S2833 builds a project's programs and tells a failure in a log alone, and S2948 mended the one cause
  that log named, a missing file. **The cause**: another project's code is compiled on our crates and in none of our checks, so a change of ours breaks it unseen. In the
  day after the move three did: `state_now` deleted as called by nobody (S3163), `follow_ups::file` changed, and a field of `policy::Work` gone (S3177).
- **Taken**: `running_build_named`, unchanged: `make running-build` counts and names them for each project; `state_now` is back, with its caller named, so /diagram's guards compile.
- **Rejected**: every crate of ours held to what another project calls: our code would carry its old forms for a project that nobody works.
- **Rejected**: another project compiled at each promotion: minutes of each, for a project that is worked seldom.
- **Rejected**: a program built on an older running build read as a fault, as S2833's figure did: while no other project is worked, the running build moves every few minutes and builds none there (S2946).
- **Reopens**: a project taken up again whose programs do not build, with nobody told by `make running-build`.

## A shell of the container keeps the makefile its caller named (2026-12-31, F534.T07, `running_build_named`)

- **Weighed**: a first attempt at this trouble, which F532.T57 brought: its line in the file every bash reads named our makefile over a caller's
  own, and three tests of the hand-in flow found no target. **The cause**: the line was unconditional, where `kept_build::under_make` keeps a caller's.
- **Taken**: `running_build_named`, unchanged: the line names ours only where none is named, and `setup-dev-env.sh` takes the old line out of a file that holds it.
- **Rejected**: the tests take `BASH_ENV` out of what they start: that mends one caller at a time, and the next to name a makefile meets it again.
- **Measurements**: `measurements/2026-12-31/f534-t07-own-makefile/results.md`.
- **Reopens**: a make told of a makefile that reads ours in its place, or a project with no Makefile whose shell finds no target.

## `make static` runs in a project without tools by the running build, and asks it nothing about ours (2027-01-01, S3635, `running_build_named`)

- **Weighed**: a further attempt after S2834, not enough because a case was left: its variable reached the recipe, while `static-run.sh` named both launchers
  from the tree's top. **The cause**: the steps were written when one tree held all, so each takes the tree it is asked of for ours.
- **Taken**: `running_build_named`, unchanged: the tree's own launcher where it has one, else the one beside the script. `guard deps --check` stands down where
  the derivation's source is not, `md-links` reads no page that is a link out of the tree, and a link whose file our tools lost is dropped.
- **Rejected**: the three steps listed by each project, as `question-size` is: a project would have to know of checks that say nothing of it.
- **Rejected**: the dead links left for a step back of the running build, as S3421 did: a step back is a move, and each move lays what is lacked.
- **Measurements**: `measurements/2027-01-01/s3635-static-elsewhere/results.md`.
- **Reopens**: a step of `make static` red in a listed project over a file, a suite or a link of ours.

## A cargo that compiles a copy of the tools is refused, and a speed-up is counted on develop's two kept builds (2027-01-02, S3793, `guard_from_develop`, `kept_builds_counted`)

- **Weighed**: a further attempt after S3694 and S3602, not enough because nothing enforced the rule: the GM's no stood in a suite's head, and S3602 counted such a build
  toward 10 minutes. S3677 took 26 minutes and 5,135 processor seconds for 3 code lines. **The cause**: an optimized gain could be shown in no way but by building one.
- **Taken**: `scripts/hooks/lib/tool-compile.sh`, asked by the placed cargo and by the compiler wrapper of a cargo called by its full path. Tests and
  checks of a part pass, and a toy crate. A launcher in a scratch copy builds unoptimized.
- **Taken**: `scripts/hooks/lib/tool-counts.sh`, started as the refresh swaps its builds: later, the one before may be pruned (13 tips in 72 minutes once).
- **Rejected**: an optimized build kept for a choice between two variants before either lands: one lands, is counted, and is taken out if it gains nothing.
- **Rejected**: the unoptimized build of a program let pass in a scratch copy: a builder's tree has that by its launcher.
- **Rejected**: a `RUSTC_WRAPPER` of the caller's own looked for: nothing of ours stands between such a cargo and the compiler.
- **Measurements**: `measurements/2027-01-02/s3793-tool-compiles/look.sh`.
- **Reopens**: an optimized compile of the tools outside the refresh, or right work refused.

## A script whose cargo would meet neither check is refused before it runs (2027-01-02, S3797, `guard_from_develop`)

- **Weighed**: a further attempt after S3793, not enough because a case was left: a cargo by its full path with a compiler wrapper set, and one under a
  `KARO_BUILD_SLOT_HELD` set by hand, met neither of its two checks. No tool was seen built so; S2124's trial built toy crates by the same line. **The cause**: a script chooses whether it meets a check.
- **Taken**: `builder_confine_hooks/own_cargo.rs` reads the scripts a call runs, any session's, and refuses the form. Plain `cargo` then judges what is compiled.
- **Rejected**: builders alone held to it: two of the three launcher copies found were a coordinator's, and the two checks are everybody's.
- **Rejected**: what is compiled judged by the guard as well: a second reading of cargo's words, to be kept the same as `tool-compile.sh`.
- **Rejected**: every compile in such a form refused: it stopped `by-turns.sh`, which tests one crate under a place it holds.
- **Measurements**: `measurements/2027-01-02/s3797-past-both-checks/results.md`.
- **Reopens**: a tool built by a script past both checks, or right work refused more than twice.

## A validation batch whose own commits edit the tools is judged by a build `develop`'s refresh makes of its commit (2027-01-02, 534 T36, `guard_from_develop`)

- **Weighed**: a first attempt at this trouble, left aside and said so by 534 T28. **The cause**: kept builds were made of `develop`'s tips alone, and a
  fix-up's or the lint fixer's edit of the tools is on no such tip until the batch has ended. So no build was of the code judged, `make hooks-test`
  wrote no stamp (`stamp_for`), and the push was refused after a green gate. Read in the code, and shown in a fixture (`test-karo-gate.26.sh`); no validation has run since 2026-12-24.
- **Taken**: the one place that compiles the tools makes that build too, from the batch's commit, under the same lock and in the same folders, asked
  by `gate-tools.sh` in validation's tree alone, once for each edit of the tools. It is kept marked `batch`: it judges its own gate, and no hook or other call is moved to it.
- **Taken**: it gives way to no newer `develop`, so `develop`'s own refresh can wait behind it for one build. Promotion waits for neither.
- **Rejected**: a stamp written though other tools ran the suites, as an exception: the push would then rest on suites that never saw the change,
  which S2882 found red later at promotion.
- **Rejected**: the fix-up landed on `develop` first and the batch formed again: a whole further gate for each such fix-up.
- **Rejected**: validation's tree compiling its own: a second place, which the GM ruled out on 2026-12-24 and 2027-01-02.
- **Reopens**: a batch whose push is refused for its hooks stamp after such a build, or a hook answered by a build marked `batch`.

## A full `make hooks-test` run by itself takes the kept build of its tree's own code (2027-01-02, F534.T37, `guard_from_develop`)

- **Weighed**: a further attempt after F534.T28, not enough because a case was left: `gate-tools.sh` was asked by `make done` alone, and a
  landing's `make hooks-test` for a hooks delta still ran the newest kept build. **The cause**: each ask of a launcher picks a build for itself.
- **Taken**: the recipe takes `gate-tools.sh <tree> <file> kept` before its first ask, where no gate has named the tools.
- **Rejected**: a tier run (`HOOKS_OWN`) taking them too: it may wait on `develop`'s refresh, and promotion waits on no tool build.
- **Rejected**: `SUITE=`: it runs the one suite for its edit loop, and no landing runs it.
- **Measurements**: `measurements/2027-01-02/f534-t37-alone/look.sh`.
- **Reopens**: a landing's `make hooks-test` that stamps nothing though a kept build of its tree's code stood.

## The lane's runner files a task for each landed speed-up whose count shows no gain, or gives no number (2027-01-02, S3796, `kept_builds_counted`)

- **Weighed**: a first attempt at this trouble, left aside and said so by S3793, which filed it. **The cause**: the count ended in a file that only
  `make kept-counts` reads, so the change was taken out again only if somebody asked.
- **Taken**: `snapshot/kept_counts.rs`, beside a batch's run as a busy day is filed: one result a batch, the id of its task kept beside it as `filed`.
- **Taken**: a result is filed by the runner of the repository it was counted for, since the tools' folder is every project's.
- **Rejected**: the counting script filing it: it runs detached under the refresh, where no lane commits what it writes.
- **Rejected**: the change reverted by the runner itself: a count of instructions may miss what it saves, and a revert may take more than the speed-up.
- **Measurements**: `measurements/2027-01-02/s3796-counts-filed/look.sh`.
- **Reopens**: a result with no gain or no number a day old and not filed, or a change taken out for such a count that had its gain elsewhere.
