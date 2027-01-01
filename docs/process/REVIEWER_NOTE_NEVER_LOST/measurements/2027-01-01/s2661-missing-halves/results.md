# S2661: why marks and pointers came apart, read on 2027-01-01 (develop at 92b6f34ec4)

**The state.** `make note-marks` listed 43 lines under "marks and pointers with one half missing"; 0 on 2026-12-27. By cause:

| cause | lines | who could have been told |
|---|---|---|
| a rule, a list or a file that a mark rests on was taken away | 17 | the builder who took it away |
| a page answers a note, and the note's mark does not name it | 22 | whoever set the mark, or took away the rule it named |
| a mark names a page that does not point back | 4 | whoever set the mark |

The second row is a later mark that left out what the one before it named (RN-012 and RN-134 on 2026-12-28, RN-052, RN-179, RN-181, RN-234
and RN-264 on 2027-01-01), or a page whose own rule had gone. For RN-030, RN-034 and RN-066 S2197 had already written the new pointer,
and nobody had set the mark.

**The replay.** `replay.py 2026-12-25` goes through the first-parent commits of `develop` since that day and asks of each, with the marks as they stood
at its time, whether it took away a rule or a file that a note marked as answered rested on. Of 9,361 commits 1,726 took a file away or changed a
card. 7 of them took away what a note rested on, 29 times in all (`told.txt`): all 17 lines of the first row, and 12 whose notes were marked
again since. The other 1,719 would have been told nothing. It does not run the command itself; it follows the same rule.

**After.** 24 notes marked again and six pages given the pointer they lacked: 0 lines.

**Not read here.** Whether each new mark speaks to its note: that is the `note-mark-check` agent's, filed as S3537.
