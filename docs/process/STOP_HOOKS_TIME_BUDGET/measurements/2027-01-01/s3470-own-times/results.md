Which hooks the watchdog would file by 3 s for every hook, and which by each hook's own expected time (S3470), read on 2027-01-01.

**Decides**: `slow_hook_said` of `STOP_HOOKS_TIME_BUDGET`: 3 times a hook's own expected time and at least a second more, and 10 times for one prompt.

- **How read**: `look.py <tree> <stop-timing.tsv> <events> <memory samples>` replays the guard log's rows through both rules, with the watchdog's own stall
  marks (disk 30%, memory 10%) and its filing rule (3 slow runs, and 5% of the hook's runs or 200 s in the day). Days are counted back from the last row.
- **Left out**: the hooks that the transcript alone holds, which have no estimate and keep the 3 s; and a stall with no memory sample, which is not told.
- **Filed**: 6 in three days by 3 s, 8 by their own time. The further ones are `static-runs-hooks` before a Bash call, 138 slow runs of 303 s, and one prompt of 8.3 s, filed at its
  first run, which the lists below leave out. Slow runs outside a
  stall: 1,122 by 3 s and 1,844 by their own time, so most of the further ones are counted in `make watchdog-report` and not filed.
- **Another hook beside**: in 65 runs in time as a whole, the guard past its bar was not the slowest one, so each guard is asked.
- **Prompts**: 1 of 4,372 took 7 s or more, none 10 s.
- **No estimate**: 33 live guards have no row in `.settings/step-estimates.json` and are judged by 3 s still, till S3550. `readme-hooks`, which lost the most, had none either;
  S3446 has since removed it.

The output, as printed:

```
16884 runs of a hook with a row, 2026-12-29T02:58:00Z to 2027-01-01T09:09:19Z; whole days read: 3
3 s: 0 day(s) back: 727 slow runs, 30 more in a stall, 25 causes, 4 filed, 3 hooks
     PostToolUse of Bash readme-hooks (245, 26551, 1396, 43.5) no estimate
     PostToolUse of Bash guard-file-hooks (147, 26551, 892, 41.4) 
     PreToolUse of Bash readme-hooks (149, 28405, 803, 23.9) no estimate
     PreToolUse of Bash builder-confine-hooks (58, 28405, 304, 11.9) 
3 s: 1 day(s) back: 51 slow runs, 0 more in a stall, 8 causes, 0 filed, 0 hooks
3 s: 2 day(s) back: 344 slow runs, 0 more in a stall, 23 causes, 2 filed, 1 hooks
     PostToolUse of Bash readme-hooks (197, 17395, 1637, 58.2) no estimate
     PreToolUse of Bash readme-hooks (48, 18420, 457, 50.7) no estimate
own: 0 day(s) back: 1192 slow runs, 36 more in a stall, 29 causes, 4 filed, 3 hooks
     PostToolUse of Bash readme-hooks (245, 26551, 1396, 43.5) no estimate
     PostToolUse of Bash guard-file-hooks (380, 26551, 1210, 41.4) 
     PreToolUse of Bash readme-hooks (149, 28405, 803, 23.9) no estimate
     PreToolUse of Bash builder-confine-hooks (155, 28405, 462, 11.9) 
own: 1 day(s) back: 107 slow runs, 0 more in a stall, 16 causes, 0 filed, 0 hooks
own: 2 day(s) back: 545 slow runs, 0 more in a stall, 29 causes, 3 filed, 2 hooks
     PostToolUse of Bash readme-hooks (197, 17395, 1637, 58.2) no estimate
     PreToolUse of Bash readme-hooks (48, 18420, 457, 50.7) no estimate
     PreToolUse of Bash static-runs-hooks (138, 18420, 303, 15.1) 
prompts past 2.1 s: 12 of 4372, outside a stall 12
prompts past 3 s: 6 of 4372, outside a stall 6
prompts past 5 s: 2 of 4372, outside a stall 2
prompts past 7 s: 1 of 4372, outside a stall 1
prompts past 10 s: 0 of 4372, outside a stall 0
prompts past 2.1 s: [8.3, 6.2, 4.6, 3.5, 3.5, 3.2, 3.0, 2.4, 2.3, 2.3, 2.2, 2.2]
runs in time as a whole where a guard other than the slowest is past its bar: 65
```
