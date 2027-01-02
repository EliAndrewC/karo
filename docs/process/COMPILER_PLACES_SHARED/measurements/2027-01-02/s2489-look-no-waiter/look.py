# Counts, in promotion's logs since a time, the tests of the line for a compiler place that failed and passed again, and the promotions
# red in a suite of the shell's half of that line.
import datetime as D
import glob
import os
import re
import sys

GIT = "/karo/.git"


def secs(v):
    return v if isinstance(v, (int, float)) else D.datetime.fromisoformat(v.replace("Z", "+00:00")).timestamp()


since = secs(sys.argv[1])
again = tested = red = 0
for f in glob.glob(GIT + "/karo-lane/attempts/check-*.log"):
    if os.path.getmtime(f) < since or f.endswith("-rust-changed.log"):
        continue
    text = open(f, errors="replace").read()
    tested += bool(re.search(r"rust-checks: test on rust/gate/crates/rustc: ", text))
    again += len(re.findall(r"rust-checks: PASSED AGAIN on rust/gate/crates/rustc: [^\n]*::ticket::", text))
    red += bool(re.search(r"HOOK TESTS FAILED:[^\n]*karo-gate(\.sh)?\.(18|25)\b", text))
print("ticket tests that failed and passed again:", again)
print("promotions red in a suite of the places:", red)
print("promotions that tested the crate:", tested)
