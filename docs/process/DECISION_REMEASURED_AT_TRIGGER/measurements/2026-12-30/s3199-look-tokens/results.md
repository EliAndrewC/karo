# What the looks at process changes cost and found (2026-12-30, S3199)

`tokens.py FROM [TO]` adds up the transcripts of the looks' agents by UTC day, a message once by its id, cache reads included, and counts the
missed figures in the looks' records on `staging`. Its last line gives both a day over the whole span. Run from 2026-12-28 to 2026-12-31:

| day | figures' agents | their tokens | hand fixes | the day's question | misses |
|---|---|---|---|---|---|
| 2026-12-28 | 52 | 80.8 M | 138.4 M | 2.4 M | 93 |
| 2026-12-29 | 64 | 100.4 M | 7.1 M | 1.7 M | 89 |
| 2026-12-30 | 84 | 64.5 M | 2.5 M | 1.1 M | 50 |

`A DAY 81.9 M tokens of the figures' agents, MISSES 77.3`. The other two askings are under other rules and are shown beside it, not in it.

Each figure once, from the 1,654 records on `staging` that day: 163 were judged by a command and 30 of them missed at some look (18%); 1,182 were
judged by an agent and 176 missed (15%). At its last look 45 figures stood as `unread`, 96 as `early` and 178 as `nothing`. Of the 869 triggers
standing, 713 had no command, 132 had one or two and 24 had three. 706 changes have a use count nobody has read: each is read once after the
landing, some 88 agents, so the first day's figure is no measure of the change.

`past.py` counts the readings that found no miss as cases of the fault: `caught 1086 of 1847 (first look 611, a script or target named 475), stopped 4
of 206`. The 475 are spared only where the script is named as the figure's command. The 4 were read as missed at the first look and good at the second.
