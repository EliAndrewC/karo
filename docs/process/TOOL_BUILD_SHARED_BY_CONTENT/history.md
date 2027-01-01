## A builder's own guard is made from its tests' build too (2026-12-25, S160)

- **Weighed**: the guard's cheap build as it was, which compiled its whole family again without the tests' `test-env` feature: 20 crates in most
  such builds, median 262 s (observed 2026-12-25, method: the `tool-build` rows of the builders' trees in the event log); or the way S134 took.
- **Rejected**: `test-env` off in the tests: a test's variables would be the process's, and tests running side by side would race on them.
- **Taken**: `builder_build_cheap` for the guard as for the gate's programs. The guard's `main` says it is a program, `rust/guard/shared/base/src/env.rs`.
- **Reopens**: a builder's own guard that judged otherwise than the shared build of the same code.

## A tool the task has not changed is not built (2026-12-25, S1591)

- **Weighed**: the setting that builds the tree's own tool given to any call, as it was, or only to a task that changed the tool. In eight hours
  of 2026-12-25 builders built a tool their task had not changed 52 times, 37 minutes, and the launcher's own line named the setting to them.
- **Rejected**: a refusal in the hook alone: a script that exports the setting shows no command to it. The setting taken away: a builder who
  changes a tool must be able to run it.
- **Taken**: `unchanged_tool_not_built` in both launchers, with the typed setting refused by `EVERYTHING_RUNS_THROUGH_MAKE.own_build_refused`.
- **Reopens**: a build so counted, or a kept build that misled a builder whose change lay in a library.

## A build with a reason is not said (2026-12-25, S1771)

- **Weighed**: the watchdog saying every build of an unchanged tool, as it did, or only one its builder gave no reason for. On 2026-12-25 it
  woke the session for a guard S1736 had built to time a changed library, `OWN_BUILD_OK=` naming that.
- **Rejected**: such builds left out of the count too: nobody would see a reason given out of habit.
- **Taken**: `unchanged_tool_not_built`: the build's row holds the reason, and `make tool-builds` gives those builds a table by day, task and
  reason. The row is written by the kept gate, since the old one a builder's tree still held filed it under no task.
- **Reopens**: many such builds in a day, or a reason that names no need of the tree's own tool.

## A build's stillness is counted in looks (2026-12-25, S1799)

- **Weighed**: the time since the last file written, read from the clock, as it was; a longer limit in the test that went red; or the looks
  that saw nothing written. At load 130 a watcher that looks every 0.1 s went 2.2 s between two looks, and a build that writes every 0.2 s
  went 2.8 s between two writes (observed 2026-12-25, method: 252 runs of the suite's slow build, the times of its files and of the looks).
- **Rejected**: the longer limit: a paused machine outlasts any.
- **Taken**: `hung_build_cut` counts looks; the watch of `build_ends_with_run` does too. Both limits are unchanged.
- **Reopens**: a build cut while it worked, or a hung one kept long past its limit because each look was slow.

## A needless build is filed and wakes nobody (2026-12-26, S1828)

- **Weighed**: the session woken to find the cause and file it, as it was 5 times in the week to 2026-12-26, or the task filed at once.
- **Taken**: `unchanged_tool_not_built`: the task is filed with the builds named, since to find the cause is the task's own work.
- **Reopens**: such builds going on for days while their task stands open.

## A make command gives way to the own build asked (2026-12-28, S1921)

- **Weighed**: the setting that names develop's tools left out by the make commands where the caller asks for the tree's own build, or the
  launcher taking the own build of the two. On 2026-12-26 503 T80, which had changed the program behind `make agent-sync`, got develop's
  copy with the setting and without.
- **Rejected**: the launcher: a lane runner's calls and the hand-in carry the same setting and are to compile nothing whatever is exported.
- **Taken**: `unchanged_tool_not_built`, unchanged: the command names no copy, and the launcher rules on the own build as on any call.
- **Reopens**: an own build so made for a task that changed no tool.

## A move that changes no tool runs no build (2026-12-29, S2854)

- **Weighed**: a further attempt after 516 T51 and 526 T12, not enough because both left sources that did not move at
  all to the build, trusting the store to serve it. The store did not: `git_tests.rs`, a program's module, bears a test file's name, so the key left it
  out and l7r-gate was `unkept` in 646 of the refresh's 735 asks in the day to 2026-12-29 15:43Z.
- **Taken**: `rebuilt_on_program_change` takes such a move over too, and `kept_build_linked`. The key (`one_build_serves_all`) holds a file with a
  test's name where a program's module names it with no `#[cfg(test)]`.
- **Rejected**: the file renamed: the next one so named would do the same. Every `*_tests.rs` in the key: each edit of a test would build the tools.
- **Rejected**: incremental compiling off, which writes most: a rebuild took 77 s of processor against 9 (S2067). Its folder moved to the
  external drive instead (`BUILD_CACHE_OUTLIVES_CONTAINER.tool_targets_outside`).
- **Reopens**: `unkept` on more than 5% of a day's refresh asks (a GUESS), or a kept program that changed under its name.

## A gate program is judged by its own crates (2026-12-29, S2889)

- **Weighed**: a further attempt after S1591, not enough because an edit of any gate crate but the core passed for one of all seven programs.
  Of 164 builds of an area's program in builders' trees from 2026-12-28 20:00Z to 2026-12-29 13:00Z, 54 (25 minutes) were of a program whose own
  crates the task's commit left alone, 100 were owed, and 10 had no commit to judge by (method: the `tool-build` rows of the event log against each task's
  commit). Most were `make designate` building the task's and the lane's program for a change of a shared library. The guard's were owed, a suite over a guard the task changed.
- **Taken**: `unchanged_tool_not_built`: `tools_area_own` holds a program's code to the crates of its area's name, those its command is named
  for, and those no other program is built from. The launcher's table of a command's crates named five that left in F532.T40, so no kept build
  matched any command; they are gone from it.
- **Rejected**: only the crates of the area's name: `make split-count` is tried by building `split`, which one program alone holds.
- **Reopens**: a task that needed `OWN_BUILD_OK` to try a crate that is its program's alone, or a program built for a crate it shares.

## A build's green stamp is written once its binary is in place (2026-12-31, S3233, `unchanged_tool_not_built`)

- **Weighed**: a first attempt at this trouble. **The cause**: `scripts/gates/karo-gate.sh` ran `build_slot_ended` before the cheap
  build's copy to `<target>/cheap/`. b1's build of `karo-gate-measure` was ended by a 60 s timeout mid-copy (a 30 MB
  `karo-gate-measure.new.3867715` left beside it, 2026-12-31): the new stamp said no listed source was newer, so `stale` touched
  the old binary and ran it as current.
- **Taken**: the stamp is moved into place after the binary is, and the binary's time is set before the move; a failed build ends
  its stamp where it did. `test-karo-gate.6.sh` fails the copy and asks that the next call build again.
- **Rejected**: `stale` comparing the binary with cargo's own output: one more look on every call, for a fault of one build's end.
- **Reopens**: a tree's own build run as current with code older than the tree's.

## A guard's build is kept for every run that asked for it (2027-01-01, main r828, `build_ends_with_run`)

- **Weighed**: the cause: `guard.run` held the newest run alone. In promotion-fix r828 `test-project-suites.sh` waited for a compiler place, its build
  was gone after about 130 s, and it read "did not finish inside the 600 s limit". The same words stood in a red run at 07:47Z that day.
  A first attempt at this trouble. A test of two runs, the later one ended, was red on the old launcher.
- **Taken**: `guard.run` lists each run that asked and is not gone; the build ends once all are.
- **Rejected**: a run of the suite again until it is green, since any two suites that want the guard at once can meet it.
- **Reopens**: a build of the guard ended while a run waits for it, or one that stands on with no run there.

## A command from the tree's base waits for develop's build (2027-01-01, S2470, `unchanged_tool_not_built`)

- **Weighed**: a further attempt after S1591 and S2889, not enough because a case was left: a command the nearest kept build lacks was
  built for in any tree. **The cause**: that command was taken for the task's own though it had come with the tree's base. Of the
  six such builds of 2026-12-31 and 2027-01-01 (452 s), three (327 s) were of a command `develop` already held, its shared build still to
  come, and three (125 s) of one that `staging` alone held (method: each `tool-build` row against `develop`'s reflog and the refresh's rows).
  `l7r-maps-guards` of 2026-12-29 07:53Z (92 s) was the same in a kept program: `develop`'s build of it began 56 s later.
- **Taken**: `tools_kept_later`: for a task that left the tool alone, `develop`'s last build where it has the command, else a wait for the one
  owed. A command `develop` lacks is still compiled, with that as its reason.
- **Rejected**: a refusal or a skip where `develop` lacks the command: a recipe's new flag would turn every builder's checks red until the next
  promotion, for builds of 5 to 104 s. A build of `staging`'s tip ahead of an ask: `none_built_ahead`.
- **Reopens**: a needless build whose `kept_why` is `the kept build has no ...` with no reason, where `develop`'s build had not failed.
