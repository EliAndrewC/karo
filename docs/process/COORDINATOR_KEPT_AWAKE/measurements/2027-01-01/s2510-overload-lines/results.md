# The lines past which the machine is overloaded (S2510, 2027-01-01)

`alarms.py` over the memory sampler's lines (`karo-events/samples`), 56,091 of 2026-12-24T11:16Z to 2027-01-01T05:36Z, one each 10 s. Of each the
kernel's average of five minutes, the host's or this container's own, whichever is higher. Its output: `alarms.txt`.

| share of the time | median | 75th | 90th | 95th | 98th |
|---|---|---|---|---|---|
| some work waits for a processor | 17.2 | 31.6 | 43.7 | 50.0 | 56.8 |
| all work waits for the disk | 2.6 | 9.0 | 15.2 | 19.8 | 25.9 |
| all work waits for memory | 0.6 | 1.9 | 3.1 | 4.1 | 5.8 |

- **Taken**: 50, 20 and 5, as the mean of ten minutes; an overload is over after an hour under all three. 22 alarms, 2.8 a day.
- **Known cases, each under an alarm**: 2026-12-28T15:44Z (the GM), 12-31T16:40Z (a look), 2027-01-01T04:00Z (the GM); raised 66, 50 and 150 minutes before.
- **Of 89 spells past a line**: 37 lasted ten minutes or more, 36 of them inside an alarm; 52 were shorter, 10 of them beside one.
- **Turned down**: 30 minutes of quiet (32 alarms), memory at 4 (27), the disk at 15 (26); 60, 20 and 10 (13) leaves out 2026-12-31T16:40Z, when work waited 50 to 57%.
