# How many of the batches' runs name what they ran on (534 T11, 2026-12-31)

`make look-script SCRIPT=docs/process/REPORT_TO_GM_READS_ALONE/measurements/2026-12-31/f534-t11-ran-on/ran-on.py ARGS=<ISO UTC>`, before the change landed,
over every `run` line of a batch in `karo-lane/lane.jsonl` since that time:

| since | name none | name it | wrongly counted toward the bar |
|---|---|---|---|
| the log's start | 1028 | 24 | 0 |
| 2026-12-19T12:00Z | 69 | 24 | 0 |

The 24 are red runs, from lane-628's last on: red runs were given the field `content` to stop a batch that would repeat itself, and the report did not read it.
No batch has run since lane-648 on 2026-12-22, validation being off.
