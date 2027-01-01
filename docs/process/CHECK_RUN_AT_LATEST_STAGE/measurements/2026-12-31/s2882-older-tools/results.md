# Hook suites that passed on tools older than their guard's change (S2882, 2026-12-31)

Read from `karo-lane/lane.jsonl` and its attempts' logs, 2026-12-30T06:27Z (the suites back in promotion) to 2026-12-31T14:40Z, 97 promotions.
Again: `make look-script SCRIPT=docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-31/s2882-older-tools/late.py ARGS=2026-12-30T06:27:00Z`.

- **Red late: 12 suites.** Each had passed at an earlier promotion that changed its guard's Rust, on `develop`'s tools of before it.
  - 9 are traced to that change: `foreground-hooks` (S3099, check-5029, red in check-5045, repair r782), and the eight of 532 T49 (check-5100, red in
    check-5104, 5105 and 5111, repairs r795, r796 and r801).
  - 3 are not traced: `ttt-page-hooks`, `discard-hooks`, `builder-confine-hooks`.
- **What a second run costs**, by a replay with each suite's last seconds: 382 more suite runs in 29 of the promotions, 156 minutes of suites, some 23
  minutes of waiting (the longest suite of each promotion, summed; up to 8 run at once, so where dozens run it is more). Running again every suite that ran
  on older tools: 750 runs, 499 minutes.
- **Not this cause**: r777, r779 and part of r782 are left from the days the suites did not run. `sync-with-main`, `karo-gate`,
  `guard-log` and `karo-hook` were red for changes outside their own sources.
- **Sound promotions stopped: 0 of 29**, inferred and not run: of the suites the replay runs again, none but the 12 above was red when it next ran.

## The script made quicker (S3721, 2027-01-01)

Look 2 stopped the script at 600 s with no number. Timed on a machine of 22 threads at a load of 44 to 73:

| start | promotions | before | after |
|---|---|---|---|
| 2026-12-31T16:56:13Z | 115 | over 600 s (look 2, 99 promotions) | 27 s, 52 processor seconds |
| 2026-12-30T06:27:00Z | 214 | not timed whole | 73 s, 154 processor seconds |

- **The same answer**: the old logic, its queries asked side by side beforehand, printed the same suites for both starts, 8 and 36 (for the second,
  asked of the 29 suites that were ever red).
- **The 12 above are 24 when counted today**, up to check-5113, by the old logic as by the new: karo-guard as it is now picks more suites for a change
  (S3317 is the likely reason, not traced). A later count is laid beside 24, not 12.
