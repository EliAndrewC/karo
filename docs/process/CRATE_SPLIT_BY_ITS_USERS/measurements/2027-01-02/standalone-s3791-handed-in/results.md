# What handing a function in from above spares, at two dependencies (S3791, 2027-01-02)

`karo_gate_land_run` named all of `karo_gate_land_filing` for one function, `file_rows`, and `karo_gate_checks` all of `karo_gate_process_checks` for four
checks asked by name. Each now takes a plain function that the crate above hands in, so that each pair can compile side by side.

**Both cuts are kept. On the moved tree they spare 116 of 8,266 build minutes (1.40%), over the 0.45% of `CRATE_SPLIT_BY_ITS_USERS`.**

| builds since 2026-12-26 | minutes before | after | spared |
|---|---|---|---|
| all | 8,266 | 8,150 | 115.9 (1.40%) |
| builders' | 6,475 | 6,378 | 96.9 (1.50%) |
| promotion's | 1,791 | 1,772 | 19.0 (1.06%) |

1,355 builds end sooner, the middle one of them by 2.7 s, and 223 end later in the model; the minutes are net of them. By day: `moved.txt`.

## Each cut alone, and where the tests stand

| cut | tests no longer wait | tests still name the lower crate |
|---|---|---|
| `land_run` from `land_filing` | 57.2 (0.69%) | **54.1 (0.65%)** |
| `checks` from `process_checks` | **64.4 (0.78%)** | 34.2 (0.41%) |

What was built is in bold.

- The tests of `land_run` file for real onto a `staging` of their own, and show what a stop or a moved `staging` does. They keep the real function, for 3 minutes a week.
- The tests of `checks` asked three process checks only to see that the name reached them. Kept so, that cut would fall under the line. They ask a stand-in now, and the
  real names are tested in `process_checks` and in the program `karo-gate-checks`.

## A passed function, not a trait object

Each boundary is one function that holds nothing, so a plain `fn` does what `dyn Trait` would and needs no type to carry it. A trait object would part the crates as well, and
save the same.

## Method

- The green builds of the event logs from 2026-12-26 to 2027-01-02T08:06Z, read and laid on 6 places as in `../standalone-s3789-moved/results.md`, by its `moved.js`.
- "Before" is this tree without the change, S3789's cut in it. S1642 had said 96 minutes at most for the two, on the tree before that cut.
- `variant.js` writes the crates' metadata with a dependency dropped, or kept for the tests alone (`:dev`), which priced each form before it was built.

To run again: `node variant.js <metadata> <out> 'karo_gate_land_run>karo_gate_land_filing:dev'`, then `moved.js` on the two. `look.py <from>` prints the three figures of the look.

## Limits

- The minutes are laid out by a model, not timed, and whether someone waited on each build was not read.
- Six places are the most a builder has; with fewer, less is spared.
- Spared and not counted: after an edit of `land_filing` or `process_checks` alone, the library above is not compiled again.
