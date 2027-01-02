When the thing being fixed is what stops everything, each hour the fix waits is lost to all the other work as well. Finished work reaches
the others through `develop`, so that is where such a fix is needed first; `main` waits on nothing here while validation is off.

- **`mends_what_stops_it`: a fault in a gate never mends itself from behind that gate.** Each batch meets the same red or the same hang, and
  the line behind it grows. It makes no difference whether the fault is a chance test or a plain bug: the fix waits the same.
  - The log is asked, and not the session alone, because "urgent" fits any change. A hang leaves no red run, so a standstill shows it.
- **`develop_tests_first`: only the wait is skipped.** Promotion asks no more of a change than these checks. The named tests are run
  afresh because a kept green says nothing of a test that fails by chance.
- **`broken_check_alone_skipped`: a broken check cannot pass its own fix.** Promotion runs the tools `develop` already has, so the mend of
  such a tool takes effect only once it is on `develop`. The other checks still say something true, so they are asked.
- **`skipped_check_run_after`: a check put off and left to memory is a check dropped.** The debt is written before `develop` moves, so not
  even a command cut short loses it. Promotion goes on meanwhile: held, a failed build of the tools could never be mended.
- **`gm_told_each_time`: he gave a standing leave, and this is how he sees it used.**
- **`gate_excused`: those two conditions are the full gate seen from the push.** The others ask different things: whether the feature is
  done, and whether the merge can be made at all.
  - The push sends the tree's whole HEAD, and `develop` runs thousands of commits ahead of `main`. A fix sent from a tree built on
    `develop` would take every one of them past the gate, so the command asks for the fix alone.
  - The stamp check in the sync script is a separate one with an escape of its own, `GATE_STAMP_OK`; `make expedite` gives both.
  - The gate is written down as owed before the push, so a command cut short cannot leave `main` unchecked and unsaid. It is due at once,
    so a turn's end is held over it.
