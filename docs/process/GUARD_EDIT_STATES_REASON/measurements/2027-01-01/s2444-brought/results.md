# S2444: the tellings that blamed a command for what another wrote

<!-- PROCESS: GUARD_EDIT_STATES_REASON.script_judged_after -->
Read on 2027-01-01 by `python3 -I look.py 2026-12-27T00:00:00Z`: of 29 tellings that name a guard file outside the builders' trees, 29 name
only files that `staging` or `develop` held so, or the switches, set by their targets with a why.

- 20 name files that a commit on `staging` had just changed: the coordinator's tree was moved onto it, or merged it, while the command ran.
  Case: 2027-01-01T05:32:10Z, `git merge refs/heads/staging` stopped at a conflict, and was told of five guard sources it took from staging.
- 9 name `.settings/switches.toml` after `make tiers` or `make builders-set` in another command or in a script file.
  Case: 2026-12-29T15:04:27Z, a launcher's `--version`, told 17 s after `make tiers run-dispatch=runner` was committed.
- Of those 20, the 14 before the coordinator's reflog begins (2026-12-29T18:58Z) are read by a commit's date alone: it changed the file on
  `staging` in the 30 minutes before. The 6 after it are read by what the tree and the branches held.

A telling left out since leaves a row of its own (`written-elsewhere`), which PASSED counts. OTHERS, WITH NO REASON, counts the commits that no tool made and that changed a guard's source unsaid: 3 of 12,
two of the move of 2026-12-29 and one repair.
