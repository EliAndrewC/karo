# The compile-time libraries at opt-level 0 against 2 in test builds (S2715, 2026-12-29)

`serde_derive`, `syn`, `quote` and `proc-macro2`: a procedural macro and the three it alone stands on (`cargo tree --workspace -i proc-macro2`).
`trial.sh`, by turns, in a `git clone --shared` of `fbd47dd202` with a build directory of its own on `/ext`, no shared cache, toolchain 1.87.0, load 25
to 38 on 22 cores. Every other setting is alike. Raw lines: `trial.txt`.

| mean | at 2 | at 0 | runs a side |
|---|---|---|---|
| `serde` and what it stands on, from nothing: processor s (user) | 170.3 (167.1 to 175.3) | 40.0 (36.7 to 42.6) | 4 |
| the same, by the clock | 44.8 (41.2 to 49.4) | 22.2 (19.0 to 24.9) | 4 |
| `karo_queue` and all below it type-checked from nothing: processor s (user) | 295.3 | 155.9 | 1 |
| the same, by the clock | 111.6 | 87.8 | 1 |
| `karo_queue` alone type-checked again after an edit: processor s (user) | 1.95 (1.70 to 2.18) | 1.97 (1.78 to 2.22) | 6 |

`karo_queue` derives the most of any crate here, 19 places, so a slower macro would show in it first. `make how-sure` (a difference of 10% would matter) says CANNOT TELL of the six
pairs; of the first two rows by the clock it says BETTER, 12 to 34 s less. It was checked and not
compiled, so that the macro's work is not lost in the compiler's own.

Why the shared cache did not serve it: sccache keeps no crate that is linked, a procedural macro among them, by its own documentation. The
three libraries under the macro it does keep; they are compiled where it holds none.

What it should take: 0 s optimized, since no test runs these four. What is left at 0 is the macro compiled once for each new build directory.

Not covered: the tools' profile, which inherits cargo's release and has always built these four at 0; and a tree whose cache is filled, where only
`serde_derive` itself is compiled (31 s at the median of 55 compiles in the event logs, the task's own figure of 2026-12-28).
