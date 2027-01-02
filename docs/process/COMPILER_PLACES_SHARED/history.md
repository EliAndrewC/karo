## A lint fix joins its fix passes alone, and each crate is linted strictly once (2027-01-01, 534 T19, `builds_joined_by_family`)

- **Weighed**: a further attempt after 497 T98, not enough because a case was left: it joined the fix, the format and the strict lint to end
  a slow lint fix over many crates, and a red crate is linted again in its own turn, a failed check never being cached. 23 of the 27
  joined calls from 2026-12-25 on ended red. **The cause**: the joined strict lint judges no crate, so each crate's own lint must run too.
- **Taken**: the joined call fixes and formats; each crate's turn runs the one strict lint. The setups are asked about unused imports only
  where that lint names one.
- **Rejected**: each crate judged from the joined lint's messages: a crate built on a red one is not checked there at all, and S1781 found
  one call for a family's strict passes no faster than a crate at a time.
- **Measurements**: `measurements/2027-01-01/T19-joined-strict/looks.py`: 27 joined calls, 23 red, a median 99.7 s a crate.
- **Reopens**: a lint fix over mostly green crates taking longer a crate than with the joined strict lint.

## A crate built on a library that did not compile is not built (2027-01-01, S3275, `builds_joined_by_family`)

- **Weighed**: a further attempt after S3409, not enough because a case was left: it told the error early and built the rest, and each crate
  above the broken one was still asked alone and rebuilt, 22 red builds over 11 crates in 532 T52 (2026-12-31). **The cause**: a run kept
  nothing of which library cargo had failed on, so each crate's ask found it again.
- **Taken**: `waiting.rs` keeps the names of the `(lib)` failures cargo prints, and a crate whose build compiles one is red, told as waiting
  on it, with no build. The broken crate keeps its own build line, by which the lane names it. Crates are asked after those below them.
- **Rejected**: the crates told apart by which of them has no test binary after the build that goes on: it says nothing where nothing was
  joined, and a killed compiler reads the same.
- **Rejected**: a `(lib test)` failure counted too: no crate above is broken by another's tests.
- **Measurements**: `measurements/2027-01-01/standalone-s3275-waiting/waiting.py`: 61 red builds of a crate above a red one from 2026-12-31.
- **Reopens**: a crate told waiting that compiles once the library does not change, or a red build of a crate above a red one in the same run.

## A crate built on a library that does not compile is not linted either (2027-01-01, S3693, `builds_joined_by_family`)

- **Weighed**: a further attempt after S3275, not enough because a case was left: the lint, which asked each crate above the broken library
  and said its error once a crate and a pass. **The cause**: cargo's `could not compile` reads the same of a library clippy only denied a
  lint in, so the names S3275 keeps could not be used there.
- **Taken**: a lint's first pass is read: another crate's library it names is broken, since a dependency is compiled and never linted; the
  crate's own only where every error is the compiler's own (`error[E...]`). The crates above are red, told as waiting, with no pass run,
  whichever of its three ways the lint goes, and are asked after those below them.
- **Taken**: a crate linted beside its broken library (three passes go at once in a large batch) is judged after the last crate, and told as
  waiting where the error was told. The kept red lint names the library, so a rerun waits too.
- **Rejected**: each crate held until the first passes below it ended: places idle on every green batch, for a fault seen in one run.
- **Rejected**: any red library counted: a crate red by a lint alone would hide the faults of every crate above it for a round.
- **Rejected**: the later passes read too: a library broken under every feature alone stops no crate built without them.
- **Rejected**: the lint fix (`lint/fix.rs`) told so too: it writes as it goes, so a library broken at one crate's turn may compile at the next
  (S3698).
- **Measurements**: `measurements/2027-01-01/standalone-s3693-lint-waiting/waiting.py`: from 2026-12-10 5 red lints of a crate above a red one, 101 s, all
  in one `make land` of 2026-12-16; from 2026-12-31 none. The order over 89 crates took 8.2 s with each manifest read a crate at a
  time and 0.12 s with each read once, in a test build, 2027-01-01.
- **Reopens**: a crate told waiting whose lint passes once the library does not change, or a red lint of a crate above a red one in the same run
  that names no lint.

## A crate built on a library that does not compile is not lint-fixed either (2027-01-01, S3698, `builds_joined_by_family`)

- **Weighed**: a further attempt after S3693, not enough because a case was left: the lint fix, which still ran a fix pass over each crate
  above the broken library and said its error again. **The cause**: it writes as it goes, so a library broken at one crate's turn may
  compile at a later one, and the names S3693 keeps stood for a whole run.
- **Taken**: a name is forgotten as its library's own turn begins, which finds it again where it is still so, and where a fix or a rewrite
  that broke the library is put back. The first fix pass is read as a lint's first pass is, and the strict lint marks it already.
- **Taken**: a waiting crate is red, told as waiting, with no pass run, left out of its family's joined pass, and asked after those below
  it. Its verdict line says `waits`, so a count finds it.
- **Rejected**: the red crates of a repair no longer fixed first: a crate red there comes before a library that the gate did not find red, and
  tells its error once more in the rare case that it is broken since.
- **Rejected**: the names kept from one call to the next, for the lane, which asks a crate a call: its 134 logs hold no such case.
- **Measurements**: `measurements/2027-01-01/standalone-s3698-lint-fix-waiting/waiting.py`: 2 lint fixes red by another crate's library from
  2026-12-10, none in the lane's logs; one is real, and one a session's listing of several runs put together.
- **Reopens**: a crate told waiting by a lint fix whose library compiles, or a lint fix in the lane's logs red by another crate's library.

## 2027-01-01: the fixer's lint goes one crate after another, and is left for the GM (534 T25)

- **Weighed**: the strict lint of `lint --fix`, one crate at a time since 534 T19. In validation's second practice run it took at most 48 minutes
  over 66 crates, after a joined pass of 36 over the gate's 58. The guard's joined pass failed (exit 101, its cause not known), so 19 of its crates were each fixed and
  linted alone, 37 minutes. The static lint, three at once (534 T21), did 89 crates in 33 minutes.
- **Taken**: nothing yet. What is mended after the practice run is the GM's to choose (534 FR-013).
- **Measurements**: `specs/open/features/534-validation-back-on/measurements/2027-01-01/t25-practice-run/results.md`, with `steps.tsv` beside it.
- **Reopens**: the talk with the GM.

## A started build's line says when it was short of a place, not only how long (2027-01-01, S2659, `further_wait_logged`)

- **Weighed**: a further attempt after 529 T10, not enough because a case was left: its line gives one sum at the build's end, so how many builds were short at the same moment cannot be worked out.
  The GM, 2026-12-28, asked for the queue of builds that "do end up waiting for one to compile some of our crates". **The cause**: the stretches were added up as they ended and not kept.
- **Taken**: each stretch of a second or more kept and written on that same line, `at`; no further write. `make build-lengths` counts the builds short at once.
- **Rejected**: a line as each shortage begins and ends: a write at each, for what one line at the end holds as well. A build that is killed writes none, as before.
- **Rejected**: how many places one build could have used: cargo does not say, and only an offer it leaves unread shows that it wants none.
- **Measurements**: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2027-01-01/s2659-build-lengths/results.md`.
- **Reopens**: a line past 2,000 bytes, or the line's writing seen to slow a build.

## A lowered memory limit holds for the builds already running (2027-01-02, S2244, `limit_lowers_places`)

- **Weighed**: a further attempt after 489 T76, not enough because a case was left: a lowered count held for a build that starts, and a
  build under way kept all it had grown by to its end. **The cause**: cargo gives no place back while it has a crate ready.
- **Taken**: S2124's way of giving a place back between two crates, asked for while any place past the lowered count is held, and no growth
  meanwhile. The tool builds' broker, which read the count once at its start, reads it once a second.
- **Rejected**: only the places numbered past the count given back: 7 compiles ran for 20 s, since others' first places stood past it.
- **Rejected**: a build's first place given back too: the build would stand still with its work half done.
- **Measurements**: `measurements/2027-01-01/s2244-four-places/results.md`: five builds, 8 compiles for 28 s after the limit fell, and 4 within 2 s now;
  by the Rust broker 5, one a build, from 10 s on.
- **Reopens**: over 5 compilers in more than 5% of the samples taken a minute or more into a lowered limit (`look.py` there), or a build seen to
  stand still under one.

## A look at a waiter's mark is told from the waiter (2027-01-02, S2489, `longest_waiter_first`)

- **Weighed**: a first attempt at this trouble: a look asks for the mark's file alone, and another look at the same instant was read as a
  waiting build. A build then gave way where none waited, and a test of the line failed on it in check-5347 and stood 600 s. **The cause**:
  a refused exclusive lock was taken to mean a waiter, and a look holds one too.
- **Taken**: where the exclusive lock is refused, a shared one is asked for: a look refuses it, a waiter does not. Asked three times, since a
  look may end between the two (a GUESS). The gate's builds and the shell's do the same.
- **Rejected**: looks by a shared lock alone, as at `ahead`: the waiters of these marks hold a shared lock themselves, so none would be seen.
- **Measurements**: `measurements/2027-01-02/s2489-look-no-waiter/results.md`.
- **Reopens**: a test of the line failing and passing again in promotion.
