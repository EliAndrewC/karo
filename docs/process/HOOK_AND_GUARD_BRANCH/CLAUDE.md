The guards and gate tools every call runs, and the scripts that start them, are the one copy built from `develop`

- `guard_from_develop`: `develop`'s refresh compiles `karo-guard`, `karo-gate` and `karo-rust`, and after them, where their own sources
  moved, the search program and the browser program (`l7r-embed`, `l7r-browser`); every tree, hook, runner and target runs
  that kept copy. A builder's tree builds its own, unoptimized, only to try its change of the tool's own code. No copy
  is compiled to time it: a cargo met outside the launchers, by its name, its full path or `make scratch-build`, is refused a program of the tools
  or of a whole workspace that holds them, any compile by `--profile tool`, and an optimized one of a part. Instead: time or count the changed part in its
  crate's tests, old beside new. `cargo test -p <part>` and a toy crate pass. A script whose cargo would meet no such check, whoever runs it, by its full path with a
  compiler wrapper set, or under a `KARO_BUILD_SLOT_HELD` set by hand, is refused any program it builds and any optimized compile: it calls plain `cargo`. What this gives up: a choice between two variants by optimized
  figures before either lands; one lands, is counted after, and is taken out if it gains nothing. Promotion's check tree builds none: a
  command the kept copy does not know is not run there, is no red, and is counted on the check's `left` as left to validation. Where
  a validation batch's own commits edit the tools, the refresh builds them from the batch's commit too, for that batch's gate alone: no hook or other call is moved to it.
- `kept_builds_counted`: what a speed-up of a tool saved is counted by `develop`'s refresh, on the build before the change and the one that holds it,
  kept until read. The change lands a file `kept-count` in a `measurements/` folder, a word and its value a line: `task S12`, `program karo-gate`
  (or `karo-guard`, `karo-rust`), `command <its words, which write nothing>`, `function <name>` for that one's inclusive instructions, which sets
  the change apart from others between the two builds, `least <percent to save>`, and `input <a file beside it>` for stdin. `make kept-counts` says
  SAVED, NO GAIN or UNREAD. It counts instructions alone: a change that saves waits, disk, locks or work side by side lands no such file, and a command
  over logs that grow names a closed span of time. At NO GAIN the change is taken out again: the lane's runner files a task for it, and for each UNREAD one to
  count it by hand.
- `left_tests_run_next`: where the command left so is `rust test` itself, `develop` still moves, one owed line tells the session the batch
  and the command, and each later promotion tests from the commit before that move until `develop` moves over a run that did test.
- `shell_from_develop`: the scripts a hook runs, and the files its guard reads, are the copy kept with that build once it has parsed
  and passed a call of every event. Where the copy is missing or breaks, the main checkout's
  answers (`develop`'s last promotion, under the staged tiers), then the tree's own. The launcher alone,
  `scripts/hooks/karo-hook`, is the session's own tree's.
- `crash_falls_back`: where `develop`'s guard ends with any exit but 0, a pass, and 2, a block, the newest kept `develop` build with another guard
  answers the same input. Where none is kept, or it gives no answer either, the main checkout's copy does, by any kept guard, else the last
  one the tree has. None is compiled for it.
  The crash goes to the guard log as `develop-crashed` and is said on stderr.
- `over_bound_passes`: a hook's call whose guard would hold more than 500 MB (a GUESS, `MOST` in `rust/guard/shared/os/src/bounded.rs`) ends by itself
  with exit 97. No other copy is asked: the call goes through unguarded, its reader is told, and the guard log has it as `past-bound`.
- `failed_build_falls_back`: while `develop`'s last build of the tools stands failed, the last build that passed goes on running.
- `running_build_named`: once `make running-build TO=<commit>|newest|back` has named a build, that one runs for every project's hooks and
  commands, in place of `develop`'s newest. It is a kept build that `develop` holds and that starts. While the tools' own project alone is
  worked (`other` empty in `.settings/project/projects.toml`), each refresh moves it to the newest good build; while another is, the command
  alone does. A build named by commit or by `back` is held until `TO=newest`. With no `TO=` the command says which build runs, and whether
  it is held; `make lane` names the hand-ins on `develop` that it lacks. Until one is named, `develop`'s newest good build runs. A builder's tree may still run the
  kept build nearest its own code, or its own. Another project's own programs are built from that project's `develop` on the running
  build's source, and again when either moves; a builder's tree there that changed such a program builds and runs its own.
- `failed_build_opens_repair`: a tip of `develop` whose tools do not build for its code opens one repair, handed out before other work; a
  later failing tip joins it, and a good build closes it unless a builder holds it. A build stopped by a signal, or short of disk or
  memory, opens none and is started again after 10 minutes (a GUESS).

**Not caught**: a `develop` guard that blocks wrongly, or one that hangs. Instead: revert the change on `develop`.

**Escape**: `KARO_GATE_OWN_BUILD=1` or, for the guard, `KARO_GUARD_OWN_BUILD=1` opens `guard_from_develop` where the kept copy is older than
the code or data it must read: the tree builds and runs its own, said and logged. In a builder's tree, only where its task changed that tool. A light, paperwork or check tree has no such way. Where no
kept copy stands, the call is refused with the build log's path: mend the build on `develop`. The other rules refuse nothing.
