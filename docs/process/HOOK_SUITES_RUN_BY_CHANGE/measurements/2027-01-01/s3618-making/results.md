# The making of a scratch repository of 20 files, timed (S3618)

**Command**: `bash making.sh` in this folder, three times, 2027-01-01T16:06Z; output in `making.txt`. Processor seconds, the least and the middle of 7 rounds of 10.

**Result**: least 0.0281, 0.0275 and 0.0390 s; middle 0.0291, 0.0388 and 0.0447 s. The load rose from 41 to 69 on 22 cores over the runs; the cap was 25 W (`intel-rapl-mmio` constraint 0, read after them). The third run, at the highest load, is the high one.

**Conclusion**: a making takes 0.028 s, 3.9 times the 0.0071 of a copy (`../s3610-rates/results.md`). The table gets its own kind `repo` at 0.028, and `copy` no longer names the making. The 0.035 s of `../s3610-rates/read-by-another.md` lies between the runs here. A rate read high loosens a bar, so the lower load's figure is taken.

**Against a copy timed in the same minute**: `bash look.sh`, five times, output in `look.txt`; a making and a copy in turn, the middle of 9 rounds. A making took 3.41 to 4.08 copies, where the two rates say 4.00. In that minute the making alone read 0.0799 s, 2.8 times the rate: the power cap was then 17.5 W and the speed 0.64 GHz (`make sampler-report`, `read-by-another.md`), and the copy slowed with it. So seconds are compared with the rate only under the conditions of `making.txt`, and the look compares the two with each other.
The same seconds over the rate, in two trials of an earlier `look.sh` the same day whose output was not kept: 1.47 and 2.64.
