# What is written under the old layout, and what clone-sync refuses (S1512, 2027-01-02)

`look.py`, beside this page, counts the files under the main checkout's old directory of trees and reads the guard log for clone-sync's
firings on a session's own edits, those of a test's world left out.
Again: `make look-script SCRIPT=docs/process/SESSION_WRITES_IN_OWN_TREE/measurements/2027-01-02/s1512-old-layout/look.py ARGS=2026-12-05T00:00:00Z`.

| from | what it printed |
|---|---|
| 2026-12-05T00:00Z, when the new layout had just begun | files under the old layout 0, other edits refused 1, edits refused under the old layout 0, firings read 98 |

The bound: an edit that is let through with nothing to say is in no log, so the firings are fewer than the edits.
