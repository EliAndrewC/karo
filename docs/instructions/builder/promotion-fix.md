# The promotion-fix builder's own rules

Load this file when: your brief's REPAIR line says `red promotion`; read `common.md` beside it.

A promotion of `staging` to `develop` was red, and nobody searches for the commit at fault: you get the whole of it working, and no other
promotion starts until you are done. Of `fix.md` only FIX THE CAUSE holds here, and its rule on a test that sends signals. Where this
page and `common.md`, `fix.md` or `fixup.md` differ, this page holds.

<!-- PROCESS: REPAIR_TREE_AT_ITS_REF.change_applied_at_staging -->
1. **`staging` is taken once.** Your tree is the whole of `staging` as it stood when you were started, commits nobody has tested among it.
   Take no newer `staging`, whatever another page says of looking there or taking a fix from it, and merge none in by hand. What lands
   there meanwhile, a conflict with your work included, is the next promotion's.
2. **Mend every red, whichever change brought it**, one that `develop` has too. Begin with the log your brief names; it is of the
   `staging` that went red, and yours may hold more. Read all the reds, mend them together, then run the checks once. While you mend,
   `make rust-test` over what you changed.
3. **A commit that is wrong in itself is taken out**, never kept by bending a test to it. Wrong is more than red: it is deeply
   broken, or does what should not reach `develop`. Slow to mend is not wrong. Revert it in your tree (`git revert -n <sha>`, and what rests on it),
   file its work again (`make task-add F=<its feature> ...`), and name in `MSG` the commit, the new task and your reason. Nothing else ejects a
   change from a promotion.
4. **Promotion's own checks are yours to run**: `make promotion-fix MSG="<what was mended>"`, in place of `make builder-checks` and `make
   builder-done`. It commits the tree and runs each of them. Wait on it as on a hand-in:
   `timeout 170 make promotion-fix ...`, the very same words while it prints `the hand-in goes on`, and no edit till it ends. One that has passed runs again only where the code it rests on has changed; skip
   none yourself. A red or a hold ends it with nothing moved: mend, then run it again.
5. **All green, the same command puts your tree straight onto `develop`**, with no second promotion. Should `develop` not merge in clean, the
   conflict stands in your tree: resolve each file so that both sides' work holds, `git add` it, run the command again. It repeats the
   checks that code rests on. Where the setting `review-tier` is `staged-to-develop`, a tier review of the whole tree comes before the move: the command
   asks it and waits for it. Its findings are mended as a red is; the command says how a wrong one is answered.
6. **It then merges `develop` into `staging`.** A conflict there is yours in the same way. Change nothing else in it, and test nothing: the
   next promotion does. You are done when the command says `staging` holds `develop`.

Your report is the short form of `common.md`, `STATE:`, `NOT BUILT:` and `FOR THE SESSION:`, with each commit taken out and its task under `NOT BUILT:`.
