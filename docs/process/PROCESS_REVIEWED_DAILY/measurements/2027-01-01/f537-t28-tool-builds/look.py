#!/usr/bin/env python3
# How many of the slow runs that the kept days name, of the builds of our tools, the joined lint and the lane's compile check, lie within their estimate by the crates their own line tells.
# look.py [since, UTC] [step-times.jsonl]: run in the repository; the days after that of <since> are read, all of them without it
# PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
import fnmatch, glob, json, re, subprocess, sys

since = sys.argv[1][:10] if len(sys.argv) > 1 else ""
git = lambda *w: subprocess.run(["git", "rev-parse", "--path-format=absolute", *w], capture_output=True, text=True).stdout.strip()
common = git("--git-common-dir")
kept = sys.argv[2] if len(sys.argv) > 2 else common + "/karo-lane/step-times.jsonl"
settings = git("--show-toplevel") + "/.settings/"
limits = json.load(open(settings + "step-times.json"))
tops = dict(limits["sizes"])
steps = [f"{m}:tool-build" for m in ("rust", "guard-messages", "hooks-test", "pace", "rust-test")] + ["rust-compiles:check", "lint-fix:lint-joined"]
holds = lambda per: 3 if "family" in per else 1
top = {r["step"]: (tops[r["size"]], holds(r["per"])) for r in json.load(open(settings + "step-estimates.json")) if r["step"] in steps}
rows = [r for r in map(json.loads, open(kept)) if r["day"] > since and r["step"] in steps]
named = [(r["step"], *re.match(r"([\d.]+) s to (\S+)", s).groups()) for r in rows for s in r.get("slowest", [])]
days = "|".join(sorted({to[:10] for _, _, to in named}))
found = subprocess.run(["grep", "-hE", f'"ev":"Phase".*"step":"(tool-build|check|lint-joined)".*"t1":"({days})', *glob.glob(common + "/karo-events/*.jsonl")], capture_output=True, text=True).stdout if named else ""
lines = {}
for l in found.splitlines():
    try:
        r = json.loads(l)
    except ValueError:
        continue
    lines.setdefault(((r.get("make") or r["src"]) + ":" + r["step"], r["t1"][:19]), []).append(r)
# written out here and not read from the settings, so that a fault of those shows
ONLY = ("dep *", "none: same", "UnitDependencyInfoChanged")


def crates(r):
    if "crates" in r:
        return len(r["crates"])
    return len({u["crate"] for u in r.get("units", []) if "why" in u and not any(fnmatch.fnmatchcase(u["why"], f) for f in ONLY)})


counted = [(step, float(s), n) for step, s, to in named if (n := max(map(crates, lines.get((step, to[:19]), [])), default=0))]
# a time is named to a tenth of a second
within = [(step, s, n) for step, s, n in counted if s < top[step][0] * max(n / top[step][1], 1) ** limits["grows"]["crates"] - 0.05]
print("slow runs named:", len(named), "- with their crates known:", len(counted), "- of more than one:", sum(n > 1 for _, _, n in counted))
print("of them within their estimate:", len(within), *within[:6])
print("runs of these steps:", sum(r["runs"] for r in rows))
