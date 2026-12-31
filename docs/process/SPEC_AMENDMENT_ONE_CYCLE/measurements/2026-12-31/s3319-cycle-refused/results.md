# The cycles the runner started, before the refusal was mended (S3319)

`make look-script SCRIPT=docs/process/SPEC_AMENDMENT_ONE_CYCLE/measurements/2026-12-31/s3319-cycle-refused/cycles.py
ARGS=2026-12-28T00:00:00Z`, on 2026-12-31, reads the moves `spec-cycle-started` and `spec-cycle-ended` of the lane's log. Since S2616 landed
the program: 2 cycles started (535 and 536), 2 ended with no line of report, 0 started beside one of the same feature. Each had run
7 seconds, and its `.err` file holds `REFUSED: karo-gate lane spec-cycle was not run through make`.
