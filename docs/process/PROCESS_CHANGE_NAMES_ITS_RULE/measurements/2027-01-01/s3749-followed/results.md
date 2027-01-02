# S3749: the earlier attempts that an entry at a rule says it follows

PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed

Measured 2027-01-01: `make look-script SCRIPT=<this folder>/count.py ARGS=<day>`, over every rule on a card (1,677) and every history entry (3,977).

| what is read first | entries, all rules together |
|---|---|
| by the rule's name and the headings' notes and tasks, as before | 8,630 |
| more, by what an entry whose heading names the rule follows (taken) | 389, at 127 rules |
| more, by what any entry that names the rule follows | 1,847 |

`LEFT_OUT`, the command as it was, asked of the 20 rules last written of that have such an attempt: 53 entries not printed.

With the new code, run over the same 20 rules by a trial test since taken out: 0 not printed, and every entry printed before still is, since entries are
only added. On the histories as they stood before S3661 (`f3f6baaeb51^`) it prints S2462's entry of 2026-12-30 for
`HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused`, `followed by one that names the rule: S2462`.

Not counted: a bare task after `and` or `to` (`503 T28 and T44`), which no reader of task ids here takes, and an attempt followed in other words.
`USED` counts the entries dated from the day given whose heading names one of the 127 rules, 2 on 2027-01-02: a sign that the list was there to read, not that it was read.
