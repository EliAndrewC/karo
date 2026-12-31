# Which guard suites start their guard in a repository with no names (2026-12-31, S3316)

**The run.** `make hooks-test HOOKS_ALL=1` on develop 1db159ca5a: no suite was red. The run itself ended red on one message past its length, of
`measure-hooks`, which has nothing to do with names.

**The names looked for in vain.** A guard built in a scratch copy, its reader of names (`Names::text`, `Names::list`) made to write a line for each
name it did not find, with the folder it was started in; then every `test-*-hooks.sh`, `test-guard-log.sh` and `test-layout-world.sh` once.
Two suites were red in that copy, run without `hookrun.sh`, and green in the run above: `foreground` and `review-round`. The cause was not looked for;
`foreground`'s guard may have asked for other names in the cases that failed, so its line here is not complete.

Suites whose guard was started in a scratch repository with no names file, all green: conflict-marker, context-cap, feature-approval, gate-write
(three of its repositories), guard-log (two), layout-world, review-round (three), set-down (two), spec-commit. Nine.

The suites of the gates and tools, `test-karo-gate.*.sh` and the like, were run the same way. One more had no names: `test-plan-gate.sh`, whose gate
asks for the packages. Ten in all. Two were left: `test-karo-gate.12.sh`, where the only asker is the Makefile's own log line, which no case
judges (so too in one repository of `test-escalation-hooks.sh`), and `test-project-suites.sh`, whose made-up project has none on purpose.

**After the change**, the same guard and the suites mended: all green, `review-round` too, and no guard or gate under test was started without names.

`names.sh <start>` counts the repairs that gave a suite its names: 5 from 2026-12-30 (r795, r796, r797, r798, r800).
