# The builders whose API key ran out, and how long each stood idle before it was resumed (2027-01-01, S3756)

`make look-script SCRIPT=docs/process/BUILDER_ACCOUNT_BY_KNOB/measurements/2027-01-01/s3756-refused-idle/idle.py ARGS=2026-12-01T00:00:00Z`, before the
change landed. It reads the launches, their error output and the builders' transcripts, and writes nothing.

```
  2027-01-01T19:20:00Z run-standalone-S3682 resumed 7 s after its refusal
  2027-01-01T19:20:01Z run-standalone-S3688 resumed 8 s after its refusal
  2027-01-01T19:20:01Z run-standalone-S3247 resumed 6 s after its refusal
  2027-01-01T19:20:02Z run-standalone-S2467 resumed 5 s after its refusal
  2027-01-01T19:20:09Z run-536-T03 resumed 10 s after its refusal
  2027-01-01T19:20:10Z run-standalone-S3689 resumed 8 s after its refusal
  2027-01-01T19:20:54Z run-standalone-S3300 resumed 7 s after its refusal
  2027-01-01T19:30:20Z run-standalone-S3677 resumed 612 s after its refusal
  2027-01-02T00:21:06Z run-standalone-S3661 resumed 2 s after its refusal
  2027-01-02T00:21:13Z run-standalone-S3119 resumed 6 s after its refusal
  2027-01-02T00:21:52Z run-538-T03 resumed 4 s after its refusal
  2027-01-02T00:33:53Z run-536-T11 resumed 619 s after its refusal
idle over two minutes 2
session not taken up 4
resumed 12
```

Ten builders ended by themselves and were resumed 2 to 10 s after the refusal. The two others, S3677 and 536 T11, were held open by a
background run of their own for over ten minutes. The four whose session was not taken up are all those that went from a key to the login;
the eight that went from one key to the other were taken up.

Bounds: a refused builder that was never resumed is not counted.
