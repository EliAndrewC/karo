# The longest wait for `develop` before the GM's three messages (S2464)

Measured on 2027-01-01 by `make promotion-wait`, run from the tree that built it on the lane's log and `staging` as they stood that evening.

| hours before | 3 | 6 | 9 |
|---|---|---|---|
| 2026-12-28T14:46:32Z | `NUMBER 201.6 WORK 58` | `NUMBER 201.6 WORK 153` | `NUMBER 201.6 WORK 222` |
| 2026-12-21T18:12:20Z | `NUMBER 253.6 WORK 35` | `NUMBER 542.0 WORK 63` | `NUMBER 542.0 WORK 84` |
| 2026-12-21T23:11:31Z | `NUMBER 552.8 WORK 15` | `NUMBER 552.8 WORK 37` | `NUMBER 552.8 WORK 71` |

Four hours each in which the GM did not complain, the first two with no long wait:

| from | figure |
|---|---|
| 2026-12-29T06:00Z | `NUMBER 55.2 WORK 63` |
| 2027-01-01T12:00Z | `NUMBER 42.9 WORK 123` |
| 2026-12-31T14:00Z | `NUMBER 92.8 WORK 38` |
| 2026-12-30T12:00Z | `NUMBER 0.0 WORK 0` |

- **Beside the count made by hand** from the reflogs for 2026-12-28: `develop` took no code from 08:46Z to 12:05Z, 199 minutes. The report says 199.2 minutes, 08:46:19Z to 12:05:30Z.
- **That hand count's second stop was shorter**: it had none from 12:43Z to the message. The report has 68.2 minutes, from 13:38:20Z, when the lane moved a part of the red
  snapshot check-4460 onto `develop` with one change in it, `f52575928a` (S2261), of documents alone, which the hand count left out. The number is not touched by that.
- **Read by hand, three waits**: `a7d6c79c08`, landed 08:45:37Z, arrived by the move of 12:05:30Z on 2026-12-28; `1f6627549f`, landed 2026-12-21T13:58:46Z and still waiting at 23:11Z; `77d5ceda06`,
  landed 2026-12-30T12:06:04Z and laid onto `develop` two seconds later.
- **A first count was wrong, and the plan's reviewer found it**: it ended a wait only at a `moved` line, so the four hours from 2026-12-30T12:00Z read 480.8 minutes. All 35 landings then were paperwork, which the lane lays onto
  `develop` at once and past promotion. They are now told apart, and `WORK` is 0 there.
- **A second was too low**: it took each change that the lane blamed as taken out. Four of 2026-12-29 could not be reverted and stayed on `staging`; the longest, `29ba251a5a`, reached `develop` after 60.5
  minutes by the move of check-4881. Only a `revert` line of the log is a taking out now.
- **What held them**: on 2026-12-28 mostly red runs (125.8 of 201.6 minutes), on 2026-12-21 too.
- **What counts as a change**: what touches anything but `specs/`, as in `make pace`. So the lane's own landings, such as a `refs.json` made anew, count too: 2 of the 10 longest before 2026-12-28T14:46Z.
- **Its time**: 2.8 to 13.5 s a stretch of up to 9 hours, by the clock, with a load of some 40 on the machine's 22 cores.
