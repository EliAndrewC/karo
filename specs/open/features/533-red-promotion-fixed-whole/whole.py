#!/usr/bin/env python3
"""Minutes from a promotion's first red run to the time develop held its whole batch (533 T05, SC-002).

Read-only: the lane's log, its repairs, the builder pool's log and git. Both paths are read: today's (a change ejected, its
repair built and promoted) and 533's (a repair entry with why `promotion`). Usage:
  python3 -I whole.py [--since UTC] [--until UTC] [--first N] [--show check-N ...]
"""
import argparse, bisect, collections, datetime as dt, json, subprocess

GIT = "/karo"
LANE = "/karo/.git/karo-lane/lane.jsonl"
REPAIRS = "/karo/.git/karo-lane/repairs.jsonl"
POOLS = ("/diagram/.git/builder-pool.log", "/karo/.git/builder-pool.log")


def stamp(s):
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def clock(t):
    return dt.datetime.fromtimestamp(t, dt.timezone.utc).strftime("%m-%d %H:%M")


def lines(path):
    try:
        for line in open(path, errors="replace"):
            try:
                yield json.loads(line)
            except ValueError:
                pass
    except OSError:
        return


def git(*args):
    return subprocess.run(["git", "-C", GIT, *args], capture_output=True, text=True)


def arrivals(tips):
    """{commit: index of the first observation of develop that holds it}, by one walk of the commit graph."""
    parents = {}
    for row in git("rev-list", "--parents", "--all", "--reflog").stdout.splitlines():
        sha, *up = row.split()
        parents[sha] = up
    first = {}
    for i, (_, tip) in enumerate(tips):
        stack = [tip]
        while stack:
            c = stack.pop()
            if c not in first and c in parents:
                first[c] = i
                stack.extend(parents[c])
    return first


def first_tip(tips, first, commit, after):
    """The first observation of develop at or after `after` that holds `commit`; develop only gains commits."""
    if commit not in first:
        return None
    i = max(first[commit], bisect.bisect_left(tips, (after, "")))
    return tips[i][0] if i < len(tips) else None


def quantile(values, p):
    v = sorted(values)
    return round(v[min(len(v) - 1, int(len(v) * p))], 1) if v else None


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--since", default="2026-12-16T00:00:00Z")
    a.add_argument("--until", default="2100-01-01T00:00:00Z")
    a.add_argument("--first", type=int, help="only the first N red promotions of each path")
    a.add_argument("--show", nargs="*", default=[])
    args = a.parse_args()
    since, until = stamp(args.since), stamp(args.until)

    events = [e for e in lines(LANE) if e.get("utc") and stamp(e["utc"]) <= until]
    checks = collections.OrderedDict()
    ejects, waits, tips, seen = collections.defaultdict(list), [], [], set()
    for e in events:
        t = stamp(e["utc"])
        kind, ident = e.get("event"), str(e.get("id") or "")
        if t < since:
            continue
        if ident.startswith("check-") and kind in ("snapshot", "run"):
            checks.setdefault(ident, []).append(e)
        if kind == "eject":
            ejects[e["change"]].append(e)
            seen.add(e.get("batch"))
        if kind == "waits":
            waits.append(e)
        tip = e.get("to") if kind == "develop-fix" else e.get("develop") if kind in ("promoted", "kept", "direct", "snapshot") else None
        if tip:
            tips.append((t, tip))
    # The reflog has every move of develop, but only since 2026-12-29 here (the clone's first day).
    for row in git("reflog", "show", "develop", "--date=unix", "--format=%H %gd").stdout.splitlines():
        sha, sel = row.split(" ", 1)
        t = float(sel.split("{")[1].rstrip("}"))
        if since <= t <= until:
            tips.append((t, sha))
    tips.sort()
    first = arrivals(tips)

    done, moot = collections.defaultdict(list), {}
    for path in POOLS:
        for e in lines(path):
            if not e.get("repair_of") or stamp(e["utc"]) > until:
                continue
            for r in str(e["repair_of"]).split():
                if e.get("event") == "done" and e.get("commit") and (stamp(e["utc"]), e["commit"]) not in done[r]:
                    done[r].append((stamp(e["utc"]), e["commit"]))
                if e.get("event") == "moot":
                    moot.setdefault(r, stamp(e["utc"]))
    new_path = {e["batch"]: e["repair"] for e in lines(REPAIRS) if e.get("why") == "promotion" and stamp(e["utc"]) <= until}

    def repaired(repair, after, trail):
        """(when develop held this repair, how); None while it does not."""
        if repair in trail:
            return None, "loop"
        best = None
        for t, commit in sorted(done.get(repair, [])):
            again = [x for x in ejects.get(commit, []) if x.get("repair")]
            if again:
                got = repaired(again[-1]["repair"], after, trail | {repair})
            else:
                got = (first_tip(tips, first, commit, after), "handed in")
            if got[0] is not None and (best is None or got[0] < best[0]):
                best = got
        if best:
            return best
        if repair in moot:
            # Closed as already mended: the mend is not named, so the first develop after the closing is taken.
            return next((t for t, _ in tips if t >= max(after, moot[repair])), None), "moot"
        return None, "no hand-in on develop" if repair in done else "not handed in"

    rows = []
    for ident, es in checks.items():
        snap = next((e for e in es if e["event"] == "snapshot"), None)
        red = next((e for e in es if e["event"] == "run" and e.get("code") != 0), None)
        runs = [e for e in es if e["event"] == "run"]
        if not snap or not red or runs[0] is not red:
            continue
        t0 = stamp(red["utc"])
        changes = snap["changes"]
        owed = {}
        for change in changes:
            for x in ejects.get(change, []):
                if x.get("batch") == ident and x.get("repair"):
                    owed[x["repair"]] = "ejected"
            for w in waits:
                if w.get("change") == change and w.get("repair") and stamp(w["utc"]) >= t0 and ident in seen:
                    owed.setdefault(w["repair"], "waited")
        if ident in new_path:
            owed = {new_path[ident]: "promotion repair"}
        parts = [(c[:10], first_tip(tips, first, c, t0), "change") for c in changes]
        parts += [(r, *repaired(r, t0, frozenset())) for r in owed]
        missing = [(name, how) for name, t, how in parts if t is None]
        end = None if missing else max(t for _, t, _ in parts)
        rows.append(dict(id=ident, t0=t0, n=len(changes), path="new" if ident in new_path else "old", ejected=len(owed) if ident not in new_path else 0,
                         moot=any(how == "moot" for _, _, how in parts), minutes=None if end is None else (end - t0) / 60, parts=parts, missing=missing))

    for ident in args.show:
        for r in rows:
            if r["id"] == ident:
                print(ident, "red", clock(r["t0"]), "changes", r["n"], "whole after", None if r["minutes"] is None else round(r["minutes"], 1), "min")
                last = max((p for p in r["parts"] if p[1] is not None), key=lambda p: p[1], default=None)
                for name, t, how in r["parts"]:
                    if how != "change" or (last and name == last[0]):
                        print("   ", name, how, "on develop", None if t is None else clock(t))

    for path in ("old", "new"):
        g = [r for r in rows if r["path"] == path]
        if args.first:
            g = g[: args.first]
        if not g:
            print(path, "path: no red promotion")
            continue
        report(path + " path, all red", g)
        if path == "old":
            report("  nothing ejected", [r for r in g if not r["ejected"]])
            report("  something ejected", [r for r in g if r["ejected"]])
            # Reds that began while no earlier red was still short of develop: one episode each.
            fresh, busy = [], 0.0
            for r in g:
                if r["t0"] >= busy:
                    fresh.append(r)
                if r["minutes"] is not None:
                    busy = max(busy, r["t0"] + r["minutes"] * 60)
            report("  first of its episode", fresh)


def report(label, g):
    w = [r["minutes"] for r in g if r["minutes"] is not None]
    open_ = [r for r in g if r["minutes"] is None]
    print(f"{label}: {len(g)} | whole {len(w)}: median {quantile(w, .5)} min, p90 {quantile(w, .9)} min | not whole {len(open_)} "
          f"| moot-dated {sum(r['moot'] for r in g)}, median without them {quantile([r['minutes'] for r in g if r['minutes'] is not None and not r['moot']], .5)}")
    if open_ and label.endswith("all red"):
        for r in open_:
            print("    not whole:", r["id"], clock(r["t0"]), r["missing"][:3])


if __name__ == "__main__":
    main()
