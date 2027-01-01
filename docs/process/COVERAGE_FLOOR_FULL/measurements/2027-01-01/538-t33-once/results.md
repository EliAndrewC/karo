# F538.T33: what trial 4 compiled twice, and why its kept folder served so little

Read 2027-01-01 from the Phase lines of `karo-events/*.jsonl`, tree b2, F538.T08.

- **`make rust-test` after coverage**: 6 builds, 63 crates, 622 processor seconds, all in the ordinary folder, of crates a coverage run
  had compiled before. `python3 twice.py 2027-01-01T00:00:00Z` prints the 63; no build stood in the coverage folder.
- **The run of `measure` at 17:03:52Z compiled 27 crates**. Neither of the two guesses holds:
  - Not the number of crates asked: `karo_lane_facts` had the unit `fef5fd0e78104724` in runs of 88, 2, 17, 58, 5, 3 and 4 crates, and
    `8940b51ec3166802` in runs of 1 and 3.
  - Not a sweep: a swept unit comes back under its own number. These came under new ones.
  - The cause: `32217a63491` (S3607), which came into the tree between the two runs, gave `karo_lane_facts` a new dependency, `serde`.
    Cargo numbers a unit by its dependencies, so that crate and all built on it had new numbers: 15 of the 27 say `none: same`, the same settings with
    another dependency. The others were built on an edited crate (`karo_os`, `karo_tree_walk`) or stand above those 15.
  So the folder compiled what had changed since its last use, and nothing is mended there.
