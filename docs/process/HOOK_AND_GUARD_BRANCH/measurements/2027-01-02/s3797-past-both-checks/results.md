# What the refusal would have stopped (S3797, 2027-01-02)

The rule: `guard_from_develop`.

The guard's own code (`own_cargo::found`) was asked of each `.sh` under `docs/` and `specs/`, each `.py` in their measurement folders, and each `.sh` and `.py`
directly in `/tmp`, as if a session ran it by its path: 4,668 scripts.

| stopped | what it does | right work? |
|---|---|---|
| S2124's `trial.sh`, in `docs/` and in `/tmp` | `RUSTC_WRAPPER=... ~/.cargo/bin/cargo build --release` of 16 toy crates, under a place it takes | yes: it would need the escape |
| `/tmp/main-r839-g.sh`, `/tmp/main-r839-k.sh`, `/tmp/535-t42-nc.sh` | renamed copies of a launcher, which build the tools | no |
| S2244's `load.sh` | toy crates, under a place it takes by `build-slot.sh` | yes: it would need the escape |

The first form refused a plain `test` too, and so stopped `by-turns.sh`, which tests one crate under a place it holds. The two checks pass a plain test, so
the refusal now leaves it alone.

Time for one script, unoptimized, at a load of 40 on 22 cores: 5.6 ms in the middle, 31 ms at the slowest tenth, 2.1 s at most. Two patterns, for the names
of scripts and for a name given a word, took most of it at first (20 ms in the middle) and were made plain splits.

`past.py` counts, from the samples of memory, the cargos seen building the tools into a target not the project's own. An optimized one counts, under a place or not: 1 from
2027-01-01T07:30Z to 2027-01-02T07:50Z, S2868's launcher in a copy, which S3793 has since made build unoptimized. An unoptimized one under a place is what
S3793 lets a launcher do in a copy: 0 in that day, printed apart. The sampler names such cargos only in
a sample that holds more compilers than the places allow, so a short build on a quiet machine is not in it.
