#!/usr/bin/env python3
# Writes the replay's pages: python3 -I pages.py OUT. Each holds a third of the 65 follow-ups, in an order that says nothing, with the four questions
# as the looks' page asks them. The lines that S3241's sorting put into a task, and every word on what became of it since, are left out.
import hashlib, pathlib, re, sys

HERE = pathlib.Path(__file__).resolve()
ROOT = HERE.parents[6]
HELD = "S2152 S2401 S2432 S2468 S2469 S2515 S2526 S2547 S2563 S2634 S2741 S2774 S2777 S2794 S2808 S2827 S2846 S2847 S2853 S2959 S3001 S3034 S3045 S3046 S3049 S3164 S3165".split()
KEPT = "S2752 S3237 S2575 S2433 S3028 S2364 S2765 S2798 S3023 S2728 S3041 S2608 S2805 S3025 S2444 S2996 S2997 S2985 S2993 S3020 S2661 S3036 S2790 S2572 S2694 S2549 S2831 S2384 S2339 S3138 S2500 S2579".split()
SINCE = "S3242 S3288 S3289 S3302 S3308 S3332".split()

def questions():
    src = (ROOT / "rust/gate/crates/process_checks/src/checks/process_idents/looks/asking/by_hand/worth.rs").read_text()
    text = src.split('pub fn questions', 1)[1].split('format!("', 1)[1].split('\n")', 1)[0]
    return text.replace("{TIMES}", "3").replace("{dollars}", "2.20").replace("{minutes}", "8")

def body(t):
    text = next(ROOT.glob(f"specs/*/standalone-tasks/{t}.md")).read_text()
    head = re.search(r"^rule: .*$", text, re.M).group(0)
    said = text.split("\n---\n", 1)[1]
    said = re.split(rf"^### {t} (Questions|Approach)|^- \*\*Approach", said, maxsplit=1, flags=re.M)[0]
    lines = [l for l in said.splitlines() if "S3241" not in l and l.strip() and not l.startswith("### ") and "A further attempt at" not in l]
    return head + "\n\n" + "\n".join(lines)

if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    every = sorted(HELD + KEPT + SINCE, key=lambda t: hashlib.sha256(t.encode()).hexdigest())
    for n in range(3):
        page = f"""# Is each of these misses worth a task?

Each below is a figure of a change to how this project works that a look found past its line. Take the miss as true. Write, build and change
nothing. The repository is {ROOT}; its git common directory, with the lane's logs in karo-lane/, is /karo/.git. Look at the logs, records and
code as they are now where a question turns on them, for 2 or 3 minutes each at the most.
Judge each from the evidence alone. The sorting that this is compared with stands in the s3241 and s3341 folders of measurements, in
pool-hold.json and in pool-priority.json; say beside the answers whether whoever gives them had read it.

{questions()}

## Your reply

Your last message is one line of JSON for each and nothing else:

{{"task": "S1", "stands": "missed", "worth": {{"always": "<...>", "still": "<...>", "cost": "<...>", "line": "<...>"}}}}

`stands` is `missed` (worth a task) or `small` (not worth one); with `small` for a line too strict, `line_to` stands in `worth` too.

## The misses
"""
        for t in every[n::3]:
            page += f"\n### {t}\n\n{body(t)}\n"
        (out / f"page-{n + 1}.md").write_text(page)
