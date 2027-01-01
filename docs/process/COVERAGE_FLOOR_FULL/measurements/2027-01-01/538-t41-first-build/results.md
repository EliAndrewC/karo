# F538.T41: why a piece's first coverage build compiled its dependencies, and what it takes now

Read 2027-01-01 from the Phase lines of `karo-events/*.jsonl`.

- **Trial 5's first build** (tree b2, 20:15:25Z, `land_hand_in`): 24 crates, 381 processor seconds, 562 s. 17 had no earlier build. None was
  swept: each came under a number that the tree had never built. `32217a63491` had given `karo_lane_facts` a new dependency, and cargo
  numbers a library by all it is built on. The other 7 stood on a crate that had been edited.
- **No cache served any of it**: of the 1,070 crates in the day's 87 coverage builds, 0 were served; of the 23,880 in ordinary builds, 6,178.
  Every library was compiled with coverage's flags, by a wrapper whose path cargo puts in the library's number, so none was the one promotion had stored.

The same crate, in tree b5, whose coverage folder held nothing for it, the old tool and the new within 15 minutes:

| | crates compiled or served | served | processor seconds | build, seconds of clock | lines no test reached |
|---|---|---|---|---|---|
| old, 21:49Z | 43 | 0 | 564 | 329 | none |
| new, 21:58Z | 67, the outside crates too | 65 | 145 | 123 | none |
| `lane_runner` next, new, 22:01Z | 10 | 9 | 42 | 66 | none |

Trial 5's first build of `lane_runner` took 294 s and 182 processor seconds for 9 crates. What is left of the new builds is the crate's own test
program (35 s of `lane_runner`'s 66). The load differed from run to run, so the processor seconds say more than the clock.

The first form of the change put the shared wrapper before the test program too. It was 45 s, and listed 60 or so lines of the crate's own
`tests/` files: that wrapper shortens paths, and `cargo llvm-cov` leaves tests out by their whole path. The old tool, run on the same code, showed it.

`python3 served.py <since> [<until>]` counts the libraries that coverage builds had no build of, and those served.
