# Why one catch-up of make bug-origins took over an hour (2027-01-01)

**Two commits that swept the whole tree held over half of all the files to blame, and each file is a blame of its own.** Blamed by 60 files spread over
them, they take 96 and 162 s.

## What there is to blame

`scan.py`, over the 3,291 commits that changed a file outside `specs/` from `dc4ba6c729` (2026-12-28) to `7d56e38908` (2027-01-01), all kinds of file:

| commits | files they took lines from |
|---|---|
| `d96f2db62b`, the move F532.T40 | 21,359 |
| `ea2d51348d`, the same move | 5,042 |
| the 34 others of more than 60 | 4,120 |
| the 3,255 of 60 or fewer | 14,960 |
| all | 45,481 |

At most 60 of each leaves 17,101. Where a mend holds code its code files alone are blamed: by their names, without tests, about 2,235 files of `ea2d51348d` and 593 of `d96f2db62b`.

## What one blame takes

`one-file.py <commit> <first> <how many>` times files of a commit with `-w`, `-w -M` and `-w -M -C`. With `-C` most took 0.1 to 3 processor seconds and the
slowest 15.7; without it most took 0.3 or less. Without it some lines go to another commit: 2 of 4 in most of the `refs.json` files of `4548a62c11`, 7 of 14 in one file of `6a82b332be`.

## All files against 60

The function that the command calls, `written`, run by a test kept nowhere else, over code files, at a load of 40 to 50, so the seconds are rough:

| commit | all: seconds | 60: seconds | files left | of the 6 writers with the most lines, found again among the 6 |
|---|---|---|---|---|
| `ea2d51348d` | not run | 96 | 4,909 | - |
| `d96f2db62b` | not run | 162 | 21,294 | - |
| `7ab6723978` | 143 | 117 | 21 | 4 |
| `8a8c7c645e` | 175 | 153 | 0 | 6 |
| `2cb5efc7b5` | 45 | 31 | 122 | 3 |
| `a59aad11ae` | 44 | 39 | 0 | 6 |

So the reader of a change over more than 60 files may be shown other commits than before, most where no writer stands out: `2cb5efc7b5` is lint fixes,
115 writers of 10 lines or fewer; of `7ab6723978` the writer of the most lines, 342, stood in files left unread. The record of such a mend says how many files were left, `files_not_read`.

A whole catch-up was not timed: it asks a model for each mend and writes the shared record. `look.sh` prints how many days the last finished one is behind.
