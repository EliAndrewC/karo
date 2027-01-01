# Prints S3565's three figures from `make guard-log` since a time: refusals over a review that no session of that name had dispatched,
# reviews dispatched over a day ago that nothing followed, and firings of the escalation guard read.
import datetime
import subprocess
import sys


def main():
    start = sys.argv[1][:19]
    day_ago = datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(days=1)
    day_ago = day_ago.strftime("%Y-%m-%dT%H:%M:%S")
    # from a week before, so that a review dispatched before the start is known
    since = datetime.datetime.fromisoformat(start) - datetime.timedelta(days=7)
    log = subprocess.run(
        ["make", "-s", "guard-log", "GUARD=escalation", f"SINCE={since:%Y-%m-%d}"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    rows = []
    for line in log.splitlines():
        words = line.split()
        if len(words) > 3 and words[2] == "escalation" and "/" in words[3]:
            rows.append((words[0], words[1], words[3].split("/", 1)[1]))
    after = {"findings-unfiltered", "findings-disposed", "filter-ran", "escalation-ok"}
    unrun = lost = read = 0
    for n, (at, name, rule) in enumerate(rows):
        if at < start:
            continue
        read += 1
        if rule == "findings-unfiltered":
            unrun += not any(s == name and r == "review-dispatched" for _, s, r in rows[:n])
        elif rule == "review-dispatched" and at < day_ago:
            lost += not any(s == name and r in after for _, s, r in rows[n + 1 :])
    print(f"refused over no review {unrun}")
    print(f"reviews nothing followed {lost}")
    print(f"firings read {read}")


main()
