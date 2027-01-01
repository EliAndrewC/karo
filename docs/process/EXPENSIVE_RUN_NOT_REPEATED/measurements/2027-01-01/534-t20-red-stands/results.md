# Reds answered from a kept one, before the change (534 T20, 2027-01-01)

`make look-script SCRIPT=docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2027-01-01/534-t20-red-stands/count.py`, over karo's own lane log and attempt logs:

`STOOD 0, FLIPPED 0`

No red was kept before this change, so STOOD reads 0. What a second run cost then: 1,046 s of lint and 239 s of coverage over unchanged
crates (`specs/open/features/534-validation-back-on/measurements/2026-12-31/t04-practice-run/results.md`).
