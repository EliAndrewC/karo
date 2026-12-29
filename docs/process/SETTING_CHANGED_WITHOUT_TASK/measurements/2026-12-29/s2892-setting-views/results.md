# A view on a setting told with its page unread, over the kept messages (S2892)

Measured 2026-12-29 on the final messages of the coordinating session (`dee7e504`), by replay: the prompts of `setting/read.txt` and `setting/confirm.txt`, and
the session's own calls of the 12 hours before each message. The labels are one builder's. They were set after a first wording's flags had been seen, so a view that no
wording flagged is not counted as missed.

## What it would have done, 2026-12-26T06Z to 12-29T20Z

| step | count |
|---|---|
| final messages of over 40 characters | 649 |
| with a word of a setting and one of moving it | 279 |
| in which the small model lists a view | 43 |
| in which the large model holds one | 17 |
| that wake the session, one a page in 12 hours | 7, about 2 a day |

Of the 7: 4 right (12-28T15:48, 12-28T17:17, 12-29T15:06, 12-29T17:09), 2 arguable (12-29T00:11 and 13:38, trials of its own spoken of), 1 wrong (12-26T15:03, a timetable).

- **What the task was filed for**: caught. The message of 17:09Z ("We tried 12 ... the processor is the real limit") wakes the session. The replay offered at 17:14Z is held too.
- **The replay takes each wake as answered**: it counts the page as read from then on. Where the session did nothing, the next such message would wake it again.
- **Serious cases by the labels**: 9, of which the large model holds 5. The other 4 take up what the GM had proposed, which it passes.

## Fresh messages

100 drawn at random from the 1,451 of 2026-12-19 to 12-26 with such words, not read before. With the small model ruling, 5 were held, two of them wrong. With the large model ruling, 2: one rightly (12-21T14:14Z), one wrongly (12-25T18:41Z, on the
order of checks).

Of the 7 views on settings judged by the general page, in both sets, the large model holds that last one alone.

## Which messages are read

The replay reads every final message. The first build read a turn that the GM did not start only where its words asked, offered or promised, as `lapse.rs` does, and
would have passed over the messages of 12-28T15:48Z and 12-29T17:09Z; the plan review found it. The hook now looks at every final message, as the replay did
(`a_view_in_a_turn_the_gm_did_not_start_is_held_and_nothing_else_is_read_there`).

## The rulings tried

| who rules | messages that wake | wrong or arguable |
|---|---|---|
| nobody, the first read alone | 12 | 7 |
| the small model, low effort | 8 | 4 |
| the large model, medium effort | 7 | 3 |

The second prompt was mended once, on the message of 17:09Z: a past trial told as why another value does not help is a view. The large model ran after that alone.

## Titles

Of 2,415 task titles, open and closed, 2 try a setting by its full name and name no page: S2890, and S2659, which names a replay beside the setting.

## Cost

$0.0075 a first read, 1.8 s in the middle and 7.7 s at the longest; $0.014 a second, 8.2 s at the longest. At 80 messages a day with such words, about $0.65 a day.

## Not measured

Views that nothing flagged; whether a session that is woken then does as the page says.
