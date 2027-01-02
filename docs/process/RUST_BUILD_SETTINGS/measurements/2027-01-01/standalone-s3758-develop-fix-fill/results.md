# What a `make develop-fix` move with no fill costs builders' trees (S3758, 2027-01-01)

Method: `node count.js <git common dir>`, the lane log since 2026-11-28 and events since 2026-12-30. For each move of a `make develop-fix`, the libraries its
scratch tree compiled, and each compile of one of them in a builder's tree or the second tree before promotion's next fill (S3585's method).

- 2 moves in the log (2026-12-30T20:47Z, 21:11Z). Each was followed by 0 such compiles.
- Promotion's next fill ended 1.9 and 1.8 minutes after the move, with 88 of 88 libraries standing.
- Promotion's fills: 229 since 2026-12-30, median 148 s, slowest tenth 547 s. A fill before the move would keep promotion's runner stopped, and the fix
  off `develop`, for that long.
