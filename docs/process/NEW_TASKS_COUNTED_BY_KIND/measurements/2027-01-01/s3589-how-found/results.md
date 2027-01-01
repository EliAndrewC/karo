# Who met a bug: does its task tell, and where it was filed from? (S3589, 2027-01-01)

<!-- PROCESS: NEW_TASKS_COUNTED_BY_KIND.kinds_apart -->
40 bugs drawn by chance from the 211 filed from 2026-12-29 to 2027-01-01 (`commands.txt`). I read each task's own words, one reader, once.

| who met it | bugs | which |
|---|---|---|
| the GM | 14 | S3008 S3018 S3059 S3071 S3083 S3099 S3102 S3106 S3125 S3139 S3222 S3234 S3235 S3249 |
| a check or a test | 8 | S2819 S2880 S2949 S3068 S3078 S3131 S3245 S3315 |
| a program of the lane, its looks and the watchdog among them | 7 | S3081 S3128 S3155 S3214 S3276 S3299 S3303 |
| someone reading records or using a tool, mostly the session | 4 | S3170 S3194 S3207 S3306 |
| a builder at work | 3 | S2915 S3178 S3294 |
| its words do not tell | 4 | S2934 S3118 S3135 S3319 |

- **The task's words tell it for 36 of 40.** The filer writes what was seen, by which command, or the GM's words with their time.
- **Where it was filed from does not.** 36 of the 40 came in a commit from the coordinator's tree, and those hold all five kinds. Three came in a
  builder's hand-in, and one of those three (S2949) was a check's. One came by `file-staged`, which names no filer.
- **What our checks missed**: of the 36, the GM or a reader met 18. Eight were met by a check.
- **Not sure**: the line between the GM and the session is thin where the session noticed a thing and the GM then asked for the task (S3059, S3099,
  S3125, S3249). With 40 read, a share can be off by 15 in 100 either way.
