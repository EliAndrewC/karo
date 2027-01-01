# S3696: standstill alarms said over a check in test

`count.py`, run 2027-01-01 by `make look-script` from 2026-12-25T00:00:00Z over `lane.jsonl` and `watchdog.jsonl`: 34 alarms said, 1 of them
over a check in test that began within the 30 minutes, had no red and ran green; 3 red standstills over 90 minutes had no alarm.

The one case read by hand: check-5137 began 01:32:47Z, 31 s after `develop` took check-5136, and passed 02:22:17Z with no red (49.6 minutes);
the alarm was said about 02:07Z and started a desk helper.
