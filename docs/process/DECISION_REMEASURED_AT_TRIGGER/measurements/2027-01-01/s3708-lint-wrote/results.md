# The lint lines that say the bytes they wrote, before S3708 (2027-01-01)

`told.py 2026-12-30T00:00:00Z`: no line of the step `lint` in any event log says its processor seconds yet, as no validation has run with S3670, so
none could say its bytes either (0 lines, WITHOUT 0, ALONE 0, SAID 0).

**The fault was seen in a test.** On the code before the change, `a_lint_s_line_has_the_seconds_and_bytes_of_all_its_passes` read no `wrote` on a
line whose two passes wrote 200 and 300 bytes. Every lint line with a pass in it went that way, so the share without is 100 per cent by the code.

**After**: none read from a real validation yet; the trigger's look reads it.
