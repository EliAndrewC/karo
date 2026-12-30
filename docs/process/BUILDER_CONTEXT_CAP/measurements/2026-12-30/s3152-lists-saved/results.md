# S3152: why a `make plan-section LISTS=1` print is saved to a file

PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred

Measured 2026-12-30 by `python3 -I saved.py 2026-12-29T22:19 2026-12-30T22:30` (beside this file), over S3143's builders. The size of the
print is told apart from what other commands of the same call printed; a call copied into a resumed session's transcript counts once. S3143
counted 82 prints and 14 saved by another reading of the calls: this one also takes calls whose print stands behind other output.

| what | value |
|---|---|
| calls with a `LISTS=1` print | 91 |
| their result saved to a file | 21 |
| of the 21, the print alone over 30,000 characters | 4 (30,367 to 32,307) |
| of the 21, the print within 30,000 and other commands beside it | 17 |
| prints over 28,000, which now come in two parts | 10 |
| calls with nothing beside the print | 7 |

So parts alone would mend 4 of the 21: most were pushed over by a `cat` or a `grep` in the same call. The sizes S3143 gives (31,285 to
67,202) are those of whole results.
