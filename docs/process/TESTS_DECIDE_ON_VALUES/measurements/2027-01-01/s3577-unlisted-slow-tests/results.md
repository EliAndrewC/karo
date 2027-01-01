# The slow tests that no list named, in the modules S3577 names (measured 2027-01-01)

**The finding.** The 17 tests of `land_filing`, `lane_tier`'s `develop_held` and `task_add` that `../s3350-slow-tests/over.tsv` lists, and three of its rows
in `land_carry` and `checks`, are no longer over 0.1 s: 20 tests, 3.9 s one after another before. In `land_filing` no test outside an `e2e` module
is over the bar.

**Method**: `make test-times` of each of the five crates, once, on the new code: each test near the bar alone, the best of up to three, the machine's load
taken out. The seconds before are those of `over.tsv`, read the same way the same day; they were not read again. The tool prints no time for a test
well under the bar, so "after" is a time only where it, or `make builder-checks`, printed one.

| test | before, s | after, s | what was done |
|---|---|---|---|
| the five of `develop_held` | 0.131 to 0.340 | under 0.07 | the git in memory in place of the real one |
| the three of `withdrawn` | 0.176 to 0.334 | 0.036 and less | the same |
| the clone's HEAD filed beside; a stale index | 0.122, 0.119 | 0.014, 0.016 | the same |
| a draft held back | 0.131 | under 0.10; its new half 0.088 | two tests; a later filing beside the draft is asked by the count's test |
| a held filing's count | 0.120 | under 0.10 | two filings, not four |
| a file rolled over | 0.107 | 0.037; its new half 0.056 | two tests |
| another's draft left alone | 0.102 | 0.044; its new half 0.045 | two tests |
| a new file's mode | 0.106 | under 0.10 | asked of `with_files`, which lays the files, on the real git |
| `designated` | 0.198 | 0.050 | `marked` asked of each line; the command twice |
| `compiler` | 0.183 | 0.030 | `compiler::asked` asked of each answer; the command twice |
| an untracked file read to its end | 0.550 | 0.060 | the same 2,000,000 bytes in 2,001 lines, one file |
| an ejection that meets a lock | 0.185 | under 0.10 | the pause between tries is 1 ms in a test, 100 ms in a program |
| `gitattributes` | 0.155 | 0.052 | git asked only of files that a line for the driver could match |

`benefit` of `task_add`, in no list, read 0.122 s and was mended after that reading, its refusals asked of the function.

**The fault each was written for is still caught**: with a filing's two adds put back (S1879's fault), `a_deleted_path_files_names_is_filed_once` goes red on the
git in memory, in git's own words, "did not match any files". The other tests' faults were not planted.

**Found**: the git in memory answered `reset <rev> -- <paths>` as if `<rev>` were HEAD. It is mended, and held to the real git in `tests/e2e.rs`.

**Left**: `left.tsv`, 41 tests in 17 crates, 6.8 s: 39 rows of `over.tsv`, and two that this reading found (S3590).
