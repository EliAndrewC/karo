## The running build holds what another project's commands read (2026-12-29, F532.T39)

- **Weighed**: a further attempt after F532.T33, not enough because its tests stood in for a project without `scripts/`, and none existed. On a
  copy of the map project, `builder-done` found no `last-run.sh` in the kept build, and nothing there held the tools' crates, agents or guides.
- **Taken**: `running_build_named`, unchanged: a kept build holds all of `scripts/gates/`, and the one that is named also its commit's source.
- **Rejected**: the source beside every kept build: it is about 100 MB, and only the named one is read by another project.
- **Reopens**: a command of another project that finds a file missing in the running build.

## Another project's own programs are built on the running build (2026-12-29, S2833)

- **Weighed**: a further attempt after F532.T33 and F532.T39, not enough because no other project had programs to build then: the refresh read the tools' own `develop` alone, so
  in the map project's copy `make switches` and `make canon` were refused, and a listed line named a launcher that project has not.
- **Taken**: `running_build_named`: a place for each project under the shared tools, built from its own `develop` on the running build's source.
- **Rejected**: one place for all projects: two would take turns at one checkout and one target.
- **Rejected**: built on `develop`'s newest tools: the running build starts them, and its source is the only one kept.
- **Reopens**: a project's program that answers by older code than its `develop`, or than the running build, an hour after the move.

## The map project's own code asks the running build (2026-12-29, S2841)

- **Weighed**: a further attempt after F532.T39, S2834 and S2833, not enough because they mended the recipes, the lists and the builds, and left 16 places in the map project's code
  that started the tree's own launcher. Read in the code; no such project stands yet.
- **Taken**: `running_build_named`, unchanged: those places ask `l7r_os::kept_build`, and a kept launcher is told the tree it is asked about, not the main checkout that a hook names.
- **Taken**: a tree is known for the map project's by `rust/phases`, no longer by the launcher, so its freeze under review holds there too.
- **Rejected**: a launcher of its own in the map project that hands on to the running build: a copy to keep in step in each project.
- **Reopens**: a guard or program of the map project that passes a call by for want of a launcher, or answers for another tree than it was asked about.

## A builder's edit of another project's program is what runs there (2026-12-29, S2842)

- **Weighed**: a further attempt after S2833, which left it: the running build's launcher built in no tree but its own, so a builder who edited
  a listed program was answered by `develop`'s. Seen in a fixture: `tests/hooks/test-project-tools.sh`, part 4, on the scripts before this.
- **Taken**: `running_build_named`: the launcher builds for the builder's tree by the rule of the tools' own project (`tools_side_mine`), on the
  running build's source, in the tree's own target.
- **Rejected**: an edit of a crate that the program only builds on builds it too: the tools' own project does not, and its tests try the change.
- **Reopens**: a builder's edit of a listed program answered by other code than the tree's.

## The recipes find the tools by one variable (2026-12-29, S2834)

- **Weighed**: a further attempt after F532.T33 and F532.T39, not enough because they put the scripts into the running build and left the recipes calling
  the tree's own: in the copy of the map project each of 423 recipe lines named a `scripts/` that was not there.
- **Taken**: `running_build_named`, unchanged: `TOOLS_AT` is this tree, or what a project's own Makefile names before it includes the tools' one.
- **Taken**: a project's own targets stand in the files its `scripts/make/project.mk` names, and their `.PHONY` names with them: left in the
  tools' Makefile, `make pool-index` in a project without that target ended 0, having run nothing.
- **Rejected**: the four files included with a dash, so that a missing one is passed over: a target gone in silence is the fault the reader of the
  Makefile was built against.
- **Rejected**: the hand-in always by `TOOLS_AT`: in this repository that is the builder's own tree, whose launcher its work may have changed.
- **Reopens**: a recipe that starts a script of the tree's own which a project without tools lacks.

## Another project's drawing engines are built in its own tree by the running build (2026-12-29, S2843)

- **Weighed**: a further attempt after S2833, S2834, S2841 and S2842, not enough because S2833 left the two engines to the project's Makefile while its recipes, and the program that
  draws the maps, asked the running build for them: each was sent to the other, and no map was drawn.
- **Taken**: `running_build_named`, unchanged: asked for an engine, the running build's launcher is that of the project's tree, and builds it there as a tree of ours does.
- **Rejected**: the engines kept in the project's place under the shared tools, as its other programs are: a tree that edits an engine is to draw by its own code.
- **Rejected**: a recipe of its own in that project's Makefile: the generation cache asks the launcher, not `make`, and would need a second answer.
- **Reopens**: a map of the map project drawn by an engine of other code than its tree's, or not drawn for want of an engine.

## The factory's own code asks the running build (2026-12-29, S2844)

- **Weighed**: a further attempt after S2841, not enough because it mended the map project's code and filed the factory's: the lane, the hand-in, the filings and
  nine guards started the launcher of the tree they work on. Read in the code; no such project stands yet.
- **Taken**: `running_build_named`, unchanged: they ask `l7r_os::kept_build`, and the guards' askers take a tree and no script. A lane runner is told the coordinator's tree,
  not that of the builder whose hand-in starts it.
- **Rejected**: leaving out the call to tell the tree, since `make` and the hooks name one: theirs is the tree the command runs in, which is often not the one asked about.
- **Reopens**: a command of the lane, a hand-in or a guard in another project that does not start for want of a launcher, or answers for another tree.

## A kept build holds all of the tools' scripts, and they find each other there (2026-12-29, S2838)

- **Weighed**: a further attempt after F532.T33, F532.T39, S2834 and S2841, not enough because a kept build listed `scripts/`'s folders one by one and none of
  their tests ran a top-level script from one: in a project with no tools, `make land`, `backup`, `land-tooling`, `state-push` and `state-restore` would have
  ended with No such file.
- **Taken**: `running_build_named`, unchanged: a kept build holds all of `scripts/` (1.3 MB, `du -sh scripts`, 2026-12-29), and a tree with no
  `scripts/gates` is served the scripts kept beside the program or script that asks.
- **Rejected**: the four scripts added to the list: the next top-level script would be left out the same way.
- **Rejected**: the tools' scripts always, over the tree's own: in this repository a builder's tree tries its changes to them.
- **Reopens**: a command of another project that looks for a tools' script in its own tree.

## The factory's code asks the running build for its other scripts (2026-12-29, S2856)

- **Weighed**: a further attempt after S2844, not enough because it mended the launcher alone and filed the other scripts: a tree's last check, git's askpass helper, the
  guard on a review's round and a builder's stand-in `make` were each started from the tree worked on. Read in the code; no such project stands yet.
- **Taken**: `running_build_named`, unchanged: they ask `l7r_os::kept_build::script`; `last-run.sh` finds its own helpers beside it; the kept `l7r-guard.sh` answers for the
  project it is told, as the hooks' dispatcher does.
- **Rejected**: the callers of `sync-with-main.sh` and `take-tip.sh` with them: those scripts name the tree's launcher inside, and are S2861's.
- **Reopens**: a script of ours that another project's lane, hand-in or builder does not start, or that answers for another tree.

## The sync and the take serve a project without our scripts (2026-12-29, S2861)

- **Weighed**: a further attempt after S2838, not enough because its test stopped at the push's first question of a stand-in gate: `take-tip.sh` named the tree's launcher, a kept
  launcher was not told the tree, GitHub main was asked of our repository, and the lane's two callers started the tree's own script.
- **Taken**: `running_build_named`, unchanged: each is mended, and `case_51` of `tests/hooks/test-sync-with-main.sh` runs sync-in, take and push with the real gate.
- **Taken**: such a project's GitHub is its origin's, read over HTTPS, since the origin may be the GM's own by SSH.
- **Rejected**: a setting that names the project's GitHub: the origin says it already.
- **Reopens**: a sync, take or push of another project that finds no script, answers for another tree, or reaches our GitHub.

## The running build follows while Karo alone is worked (2026-12-29, S2946)

- **Weighed**: a further attempt after F532.T33, not enough because its command waited for a person: its own `Reopens` foresaw a mended fault that
  stood because nobody moved the build. S2916 reached `develop` at 3:09 PM ET and was unused until the move by hand at 3:33 PM ET.
- **Taken**: `running_build_named`, changed: `develop`'s refresh moves the build while no other project is worked, and a step back is held.
- **Taken**: `make lane` names the hand-ins on `develop` that are not in use, since the GM was told of one as in effect.
- **Rejected**: the link taken away while Karo alone is worked: the other project's settings and Makefile start the tools through it.
- **Rejected**: a step back that the next good build undoes: that build may hold the same fault, and builds come minutes apart.
- **Reopens**: a good build unused for an hour with no hold and no other project worked, or a hold that nobody remembered.

## Each project names where its tooling state is backed up (2026-12-30, S2867, `running_build_named`)

- **Weighed**: a further attempt after S2861, not enough because it left the state backup aside and filed it. **The cause**: our own origin and
  repository stood in `scripts/state-sync.sh`, which the running build runs for every project. Seen in a fixture, `tests/hooks/test-state-sync.sh`, part 11b, on the script before this.
- **Taken**: `running_build_named`, unchanged: `[state-backup]` of a project's `names.toml` gives the origin, the repository and the branch.
- **Taken**: one private repository, a branch each: `coordinator` stays ours, the map project's is to be `diagram`. A push merges what its branch holds, so one branch would mix the two.
- **Rejected**: a branch guessed from the project's name or its coordinator's tree: that tree is `coordinator` in both, which is our branch.
- **Rejected**: a repository for each project: the GM alone can make one, and a branch parts them as well.
- **Reopens**: a project's state on another's branch, or a project worked for a day whose pushes say `skipped`.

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
