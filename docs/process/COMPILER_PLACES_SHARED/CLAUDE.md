Compiles share one machine-wide pool of compiler places, and the builds most work waits on go first

A place is one compiler running at once (a `token` in the code). A build starts on one, its first, and grows by others while they are free.

- `one_pool`: the bound is on compilers at once over the whole machine, never on a build: no cargo has a fixed `-j`. The count is the
  setting `compiler-places`, 8 by default (a GUESS). To change it: `make tiers SET=compiler-places=<n> REASON="<why>"`.
- `every_cargo_joins`: every real cargo that compiles joins the pool, tool builds and measurements too, and one that a script or a
  scratch copy calls by its name in a session the project starts. By hand: `make scratch-build DIR= CARGO=`. Stopped, such a build ends its compilers.
  One that compiles the tools is refused (`HOOK_AND_GUARD_BRANCH.guard_from_develop`).
  One called by its full path there, or by a crate's test, compiles a crate at a time, each on a place; one given a `RUSTC_WRAPPER` does not.
- `slots_hold_nothing_back`: a build waits for its first place alone, with no ceiling, never for one of the older build
  slots: each build still holds a slot, and it holds nothing back.
- `awaited_is_critical`: critical are the checks of promotion and of the landing gate, develop's tool refresh, a repair that promotion or
  validation waits for, main's conflict while validation stands for it, and a batch's fix-up. No other builder's build is.
- `critical_first`: places 0 and 1 (the setting `critical-places`, 2, a GUESS) are the critical builds' own. While one waits for its
  first, the next place freed is its; while one is short of a further place, no other build grows. A first place does not give way to
  one that is only growing. The two only start builds: no build grows by them, a critical one's own neither.
- `idle_critical_place_lent`: the long build first in line may start on place 1 once it has stood idle 10 s (a GUESS) with place 0 free.
  It moves to the next common place that comes free: after the builds that wait or are short of one, but before them all once a critical
  build stands on place 0, save a critical build's first.
- `short_builds_apart`: a build told beforehand to compile one crate alone has a lane two wide and places 2 and 3 (the setting
  `short-places`, 2) for its first, and goes before a long build.
- `extra_short_place`: one place past the count, a short build's first or a critical one's, where every other is held and memory has
  room.
- `gate_build_first`: a builder's `karo-gate` build goes before every build but a critical or a short one.
- `longest_waiter_first`: among builds that may start on the same places, the longest waiter goes first. A waiter reads the settings at
  each look, so a changed count holds for it too, and it keeps its place in line.
- `one_wait_a_run`: a run keeps its place from one build it owes to the next, before any test, and a critical run over its lints too; an
  ordinary run gives it up where a critical build waits.
- `grown_place_given_back`: while a build waits for its first place, each build that has grown, a critical one too, gives back a common place
  between two crates, one a second at most (a GUESS). The compile that gave it waits, and has the next place its build gets. A build's
  first place is never given.
- `further_wait_logged`: a build that has started writes at its end how long it had no further place to take, and when, from a second up; `make
  sampler-report` sums it, and `make build-lengths` counts the builds short of one at once. It is at most what the build waited, since one with nothing ready to compile asks for no place. The shell's own
  tool builds write none.
- `builds_joined_by_family`: the builds a run owes, and each fix pass of a lint fix, are made by one cargo call a family - the gate's
  crates, or the guard's. Up to 8 crates (a GUESS), each told to compile alone, are built in turn in the short lane instead. A crate
  built on a library that did not compile is neither built, linted nor lint-fixed: it is red, and told as waiting on it.
- `large_lint_side_by_side`: validation's lint of 24 crates or more goes three passes at once under one wide slot, each in a target
  directory of its own; fewer crates go a pass at a time. A lint fix lints side by side from 3 crates on (a GUESS): first those whose lint
  is not known, of which it fixes only the red, then the red ones after their fixes. The setting `KARO_LINT_WIDE` names another width for any count.
- `no_place_held_idle`: a build keeps a place only with its target directory's turn; where another holds that directory it waits with
  none.
- `abandoned_place_taken_back`: a waiter ends a process that holds a place with its working directory deleted and no compiler under it. A
  holder with a live directory is never touched.
- `limit_lowers_places`: a memory limit lowered to 8 GiB leaves 4 places, and one counted slot of the two (the setting `build-wide`), and holds for
  builds under way: while any place past the count is held, each gives back what it grew by, a crate at a time, and keeps its first. A count
  set by hand for a run (`KARO_BUILD_TOKENS`) stands.
- `builders_yield_cpu`: a run in a builder's tree lowers its CPU priority (`KARO_BUILDER_NICE`, 15, on trial); a critical one keeps its own.
- `coordinator_waits_ahead`: a tool build in the coordinator's tree that waits for a counted slot has the next one freed.

**Back-outs**, no escape: a word in a file under `~/.cache/karo-build-slots/`, each with its case in `why.md`.

Owners: a prioritized task's build, `BUILDER_SCHEDULING_POLICY.first_at_every_wait`'s; the builder count, `MEASURED_MAX_BUILDERS`'s.
