# 535-fast-guard-suites - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-31 -->
### D1. The reach is narrowed in promotion's pick, by a rule of the derivation (T01, T02; FR-014 to FR-016)

Promotion picks suites in `make hooks-changed`: by `karo-guard deps --own` (`rust/guard/src/suite_tools/deps/own.rs`), and by the list of suites that passed on
older tools (`hookrun.sh --owed`, S2882). T01 says which of the two woke each suite before it changes either. A file leaves the pick by a rule read from code, never by a list of names
(`HOOK_SUITES_RUN_BY_CHANGE.derived_from_code`). The key that validation goes by stays as it is, so what promotion leaves out still runs there once validation is on.

- Followed: a shared module wakes its direct readers alone (467 T38), and `doubt_runs_it`. S2882's second run stays for a suite whose guard's Rust did change.
- Each narrowing is held to a replay: the 20 promotions of that night, and the reds S3317 names (r785 to r801). A suite truly red there that the old pick ran is still picked.
- Turned down: picking by what a suite read when it was last green. That record is what counts a file read in passing.

