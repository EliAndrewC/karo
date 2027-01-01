# 538 T26: how far the numbers of a day-old list of unrun lines had moved

Method: `moved.py <the list's commit> <a later commit> <owed.txt> [<crate> ...]`, 2027-01-01, on
`specs/open/features/538-coverage-overhaul/measurements/2026-12-31/still-owed/owed.txt`, read at `90b6e0fea4c`. It matches each file's two texts line by line.

| lines | later commit | same number | moved | changed or gone |
|---|---|---|---|---|
| piece 2's four crates, 211 | `a7e9c2bc17d~1`, as F538.T02 landed | 187 | 20 | 4 |
| all, 2,924 | develop, `63bab54a506` | 1,828 | 986 | 110 |

Every number names a line that stands in the list's own commit, so its text can be read there with no coverage run. F538.T02's report calls the numbers
"far out of date"; for its own four crates 24 of 211 no longer held. Lines that other tasks added since stand on no list, and only a run tells them.
