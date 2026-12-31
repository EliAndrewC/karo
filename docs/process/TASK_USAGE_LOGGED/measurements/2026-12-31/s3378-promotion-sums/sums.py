# finds out whether the newest page of make promotion-report made since a time adds up: each level of its bullets and each column of its tables
import glob, os, re, subprocess, sys, time
from datetime import datetime
from html.parser import HTMLParser


def seconds(text):
    """The seconds of a time as the page writes it, and how far its rounding can be off."""
    m = re.match(r"\s*(?:(\d+) h (\d+) min|(\d+) min (\d+) s|([\d.]+) s)", text)
    if not m:
        return None
    h, hm, mi, s, t = m.groups()
    if h:
        return int(h) * 3600 + int(hm) * 60, 60
    return (int(mi) * 60 + int(s), 0.5) if mi else (float(t), 0.05)


class Page(HTMLParser):
    """The bullets as a tree of [text, bullets below], and the rows of the tables whose head is `each promotion`."""

    def __init__(self):
        super().__init__()
        self.at, self.top, self.rows, self.cell = [], [], [], None

    def handle_starttag(self, tag, attrs):
        if tag == "li":
            one = ["", []]
            (self.at[-1][1] if self.at else self.top).append(one)
            self.at.append(one)
        elif tag == "tr":
            self.rows.append([])
        elif tag in ("td", "th"):
            self.cell = ""

    def handle_endtag(self, tag):
        if tag == "li":
            self.at.pop()
        elif tag in ("td", "th"):
            self.rows[-1].append(self.cell)
            self.cell = None

    def handle_data(self, data):
        if self.cell is not None:
            self.cell += data
        elif self.at:
            self.at[-1][0] += data


def levels(bullet, out):
    text, under = bullet
    each = [seconds(u[0]) for u in under]
    own = seconds(text)
    head = text.split("\n")[0]
    # a crate's, a test's or an untimed line under a step is what the step was about, no part of its time
    parts = "at the same time" not in head and "side by side" not in head and "crates compiled" not in head
    if own and under and parts and all(each[:-1]) and each[0]:
        each = [e for e in each if e]
        off = abs(sum(e[0] for e in each) - own[0])
        out.append((off <= own[1] + sum(e[1] for e in each) + 0.01, head.strip()[:100], own[0], sum(e[0] for e in each)))
    for u in under:
        levels(u, out)


def main(since):
    common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
    from_ = datetime.fromisoformat(since.replace("Z", "+00:00")).timestamp() if not os.path.exists(since) else 0
    pages = [since] if os.path.exists(since) else glob.glob(f"{common}/karo-ttt-pages/promotion-report.*.html")
    pages = [p for p in pages if os.path.getmtime(p) >= from_]
    if not pages:
        print("levels and columns that do not add up: 0, no page made since")
        return
    page = Page()
    page.feed(open(max(pages, key=os.path.getmtime)).read())
    out = []
    # the bullets before the promotions told are the list of what stands out
    for bullet in page.top:
        if seconds(bullet[0]):
            levels(bullet, out)
    table = []
    for row in page.rows + [["each promotion"]]:
        if row and row[0] in ("each promotion", "part of a promotion"):
            if table and table[0][0] == "each promotion":
                for n in range(1, len(table[0])):
                    if table[0][n] == "promotions that had it":
                        continue
                    each = [seconds(r[n]) or (0, 0) for r in table[1:]]
                    total = sum(e[0] for e in each[1:])
                    close = abs(total - each[0][0]) <= sum(e[1] for e in each) + 0.01
                    out.append((close, "column " + table[0][n], each[0][0], total))
            table = []
        table.append(row)
    bad = [o for o in out if not o[0]]
    print(f"levels and columns that do not add up: {len(bad)}, of {len(out)}")
    for _, what, own, total in bad[:20]:
        print(f"  {own:.1f} s against {total:.1f} s: {what}")


main(sys.argv[1])
