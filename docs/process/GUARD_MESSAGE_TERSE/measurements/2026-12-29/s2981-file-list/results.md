# What a refusal of the read bar is made of, and what its file list costs (2026-12-29)

Load this file when: you are judging S2981, or the length of the read bar's refusal.

| window (UTC) | refusals | median characters | the file list | the rest | naming one file |
|---|---|---|---|---|---|
| 2026-12-24 to 12-27 | 4,387 | 547 | 188 | 354 | 48% |
| 12-28T18:43 to 12-29T23:30 | 423 | 561 | 274 | 286 | 25% |

- S140 did shorten the words, by 68 characters at the median. The list took back 86: since S2211 and S2538 raised the bar from 8,000 bytes to 16,000 and
  24,000, a refused call reads more files, and the message named up to five by their full paths.
- The later window's refusals worded as S2981 words them, two files by their paths in the tree: 459 characters at the median. Of the 318 that
  name two files or more: 621 before, 469 after. Of the 423, none was sent again unchanged.
- To run again: `python3 list.py <from> <until>` in this folder. The first row's own script was the same count without the
  last figure.
