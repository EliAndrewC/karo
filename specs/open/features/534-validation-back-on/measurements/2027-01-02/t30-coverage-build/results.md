# 534 T30: where coverage's build time goes (2027-01-02)

Read from the `Phase` lines of `karo-events/*.jsonl`: `builds.py <since> cover-build`, `units.py <tree> <since> <until>`. "Compiling" below is the sum of each crate's own seconds,
so several at once add up. Builds of 534 T25's practice run unless another is named.

## The two slow builds

| | first batch, 19:56Z | one changed crate, 21:27Z |
|---|---|---|
| by the clock | 2,033 s | 226 s |
| compiled | 112 libraries, 89 test programs, 6 build scripts | 11 libraries, 13 test programs |
| compiling: libraries | 2,420 s (40%) | 61 s (15%) |
| compiling: test programs | 3,551 s | 357 s |
| served from the shared cache | 0 | 0 |
| compilers at once, on average | 2.9 | 1.9 |
| processor seconds | 3,863 | 182 |

1. **No library came from the shared cache.** Coverage compiled its libraries with flags of its own until 538 T41, which was committed 35 minutes after the practice run's page.
   Since then, in a task's tree: 61 crates in 179 s, 62 of 65 libraries served, 1,311 s of compiling, 7.3 at once (b2, 2027-01-02T04:06Z).
2. **Validation's own tree would still have had none.** `shared.rs` gave the cache to a task's tree and promotion's two, and its test held the lane's tree, where validation
   runs, to have none. This is what 534 T30 mends. What validation checks has been through promotion, and each of promotion's fills on 2027-01-02 that were looked at ended with 89 of 89
   libraries standing in the cache (`shared-fill`, 09:10Z and 09:22Z).
3. **One edit reaches 11 more crates and 13 test programs.** The edit was in `land_filing`; each crate built on it has to be compiled and tested again. None of this is waste.
4. **Few compilers ran at once.** Every build on the machine shares 10 places for compilers, and the practice run stood in the ordinary line (`"line":"ordinary"` on its `slot-wait`
   lines). The lane marks validation's checks critical, which gives them places kept for it. That was not run here, so what it gains is not known.

## What to expect now

GUESSES, worked out from the table:

- **First batch**: 89 test programs at b2's 21.5 s each and 7.3 at once: about 4 and a half minutes. At the practice run's 40 s each and 2.9 at once, about 20. The load decides which.
- **One changed crate**: the 61 s of libraries go, and they wait on one another, so they hold back the test programs. 357 s of compiling is left: 1 minute at 7.3 at once, 3 at 1.9.
- The third practice run (534 T34) is where both are seen. It must run as the lane does, in its tree and marked critical, or it will again show an ordinary build.

## Can lint and coverage share?

**Hardly, so nothing is built for it.** In the first batch lint compiled 258 kinds of unit and coverage 207, and 11 were the same: build scripts and macros, which both already build in moments.
Lint's libraries are checked and not compiled to code, and coverage cannot link against those.

Lint could share with itself: its three places compiled 114 libraries 438 times, 2,683 s of its 4,467. Not taken up:

- It is paid once in a tree, as each place keeps what it checked. With one crate changed it was 129 s of 489, most of it the changed crates.
- The cache would have to be told a dependency's check from the crate's own lint, and cargo does not tell them apart. In a toy workspace a crate linted after one built on it
  was passed over as done already, with a fault in it. That happens today without the cache, in code left out of tests, and is filed as F534.T45.

## A trial that showed nothing

A cold coverage build of the same 13 crates, in b1 from 09:16Z, was stopped unfinished after 19 minutes. Looked at while it ran, it had one compiler at a time. 20 of the 56 libraries it had
asked for were served: its base was newer than what promotion had filled by then (that fill ended at 09:22Z). It is not a figure for validation.
