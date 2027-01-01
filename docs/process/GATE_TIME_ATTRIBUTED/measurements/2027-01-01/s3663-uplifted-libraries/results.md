# Libraries a build line gives no unit and no time (S3663, 2027-01-01)

**Counted**: each library that a `build` or `tool-build` line of `.git/karo-events/*.jsonl` says was made since the start given, and of those the
ones with no `unit`. Such a one has no `secs` either, so `recompiled` of the `pace` crate passes it by. One left unbuilt by a red compile is not counted.

**Again**: `make look-script SCRIPT=docs/process/GATE_TIME_ATTRIBUTED/measurements/2027-01-01/s3663-uplifted-libraries/units.py ARGS=<start>` (7 s).

| from, to 18:20Z of 2027-01-01 | libraries | with no unit | check tree's lines | of them with every unit |
|---|---|---|---|---|
| 00:00Z | 22,512 | 2,068 (9.2%) | 237 | 132 |
| 11:59Z | 8,086 | 1,078 (13.3%) | 96 | 45 |

Every one of them is a library of ours, in the check tree's builds (`opt 0`) or the tools' (`opt 3`). No line gave one unit to two crates.

**The cause, seen**: cargo 1.87 over a toy workspace of two crates, `make scratch-build CARGO="build --message-format=json"`. A library the call asks for
by name is put out for use, and its message lists `target/debug/libb.rlib`, then `target/debug/deps/libb-4ff39d236b3c0bfd.rmeta`. The reader took the
first name alone, found no hash, and looked for the fingerprint of a program.

**Not measured**: how many seconds the needed and needless figures were short by. The lines written hold no time for these, and their builds are gone.
