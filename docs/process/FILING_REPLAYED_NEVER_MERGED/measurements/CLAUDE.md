- `bash docs/process/FILING_REPLAYED_NEVER_MERGED/measurements/filing-merges.sh <since> <until>` counts, by UTC day, the filings `staging`
  took as a merge (their commit's subject says so) and those whose two parents have more than one merge base, the shape the rule is
  there to end.
- The bound: a merge is `own_merge_taken`'s work, no fault. A replayed commit keeps its own message, so replays are not counted.
- `bash docs/process/FILING_REPLAYED_NEVER_MERGED/measurements/filing-stops.sh <since>` counts the coordinator's filings that stopped on a replay and the
  held ones that left its tree on `staging`, both from the lane's job outputs, and on `staging` the ended tasks that stand open and the filings that
  kept its side (S3494).
- `bash docs/process/FILING_REPLAYED_NEVER_MERGED/measurements/held-laid-again.sh <since>` counts the handout filings that stopped on a file added by both sides, from
  the lane's log, and the filings that put commits onto `staging` (S3540).
