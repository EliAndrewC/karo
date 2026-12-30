Promotion does not move `develop` onto a `staging` where an eject has reverted work that `develop` holds

- `standing_revert_holds_snapshot`: before promotion moves `develop`, it reads each lane eject (`eject: revert ...`) among the commits it
  would take. One that reverted a hand-in `develop` already holds, and still leaves a file outside `specs/` without that work, holds the
  whole snapshot red: `develop` stays, and the snapshot goes to a red promotion's one builder
  (`RED_BATCH_SEARCH.red_promotion_given_whole`). `make promotion-fix` asks the same of that builder's tree before it moves `develop`.
- `edited_file_read_by_lines`: a reverted file that a later commit edited still counts as reverted while a line the hand-in added is
  missing from it, or a run of lines the hand-in removed stands in it again. A file the same as `develop`'s never counts.
- `later_repair_cancels`: an eject holds nothing where a later hand-in on the same snapshot repairs one of its tasks (its subject opens
  with the task and says `repair r<n>`) and is not itself ejected. What still differs from `develop` is written to the attempt's log.

**What to do instead**: the builder, in that tree, puts each named file back as `develop` has it (`git checkout develop -- <files>`), drops any second
plan stub the eject left, and runs `make promotion-fix`. **No escape.** A repair that mends the work rather than restoring it passes by its subject.
