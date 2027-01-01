# The settings files that the tests of `pace`, `trials` and `process_review` read (S3369, 2027-01-01)

Method: each crate's built test program run where only the named files of `.settings/` were to be seen: `alone.py` (a scratch copy of the tree) for
`pace` and `process_review`, `alone.sh` (`unshare -rm bash alone.sh`, a view of the folder private to the process) for `trials`.

| crate | `.settings/` held | passed | failed |
|---|---|---|---|
| pace | `pace.json` | 88 | 0 |
| pace | nothing | 86 | 2 |
| trials | `results.json`, `sheets/` | 129, three times of three | 0 |
| process_review | nothing | 34 | 0 |

In the scratch copy the trials tests that read a settings file failed by name: one without `results.json`, two without `sheets/`. Nine others
failed there with every settings file in place too: they want the checkout at `/karo`, which the private view keeps.

`.settings/project/names.toml` is read by `karo_project` as a process starts, in every crate built on it. It is compiled in there
(`include_str!` in `rust/guard/shared/project/src/text.rs`), and so stands in the test key of each such crate undeclared.

With `.settings/status-line.jinja` alone edited, `make rust-test` of the three crates ran none: "test unchanged", three of three.

`settings_reads.py <since>` prints the three figures of the look. On 2027-01-01, since 2026-12-31T08:00Z: 0 crates that declare the whole folder
(3 before this work), 0 reds of the five tests that read a settings file, 54 commits of settings that neither crate reads.
