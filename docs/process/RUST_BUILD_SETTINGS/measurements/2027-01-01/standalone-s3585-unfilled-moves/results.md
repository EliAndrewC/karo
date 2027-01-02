# What the moves of `develop` with no fill cost builders' trees (S3585, 2027-01-01)

Method: `node cost.js <git common dir>`, events since 2026-12-31T03Z. For each move of a `make promotion-fix` (a `moved` line with `repair`), the libraries
the fixing tree compiled for it (unit and content), and each compile of one of them in another builder's tree or the second tree before promotion's next
fill. An upper bound: a compile that a task's own change below it would have forced anyway is counted.

- 50 repair moves, 38 followed by such compiles: 2,609 libraries, 24,474 s, some 12,900 s a day, of 203,119 s of library compiles in builders' trees.
- Promotion's fills: 143, 38 short of the commit's libraries; none after 2027-01-01T18:30Z in the 27 counted (the last, 67 of 89, was at 18:30).
