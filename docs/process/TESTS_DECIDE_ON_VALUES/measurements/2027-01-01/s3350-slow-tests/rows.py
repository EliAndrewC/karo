# joins the 79 rows S3322 left to what make test-times and instructions.py say of each: rows.py <folder of the saved outputs>
import glob, os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
old = os.path.join(here, "../../2026-12-31/s3322-slow-tests/tests.tsv")
took = {}
for side in ("before", "final"):
    for f in glob.glob(f"{sys.argv[1]}/standalone-s3350-{side}-*.log"):
        s = open(f).read()
        m = re.search(r"test-times: (rust/\S+): \d+ over the bar", s)
        if m:
            took[side, m[1]] = dict((t, v) for v, t in re.findall(r"(\d\.\d{3}) s  (\S+) \(load", s))
count = {}
for f in ("i-task_add", "i-rest", "i-after"):
    for l in open(f"{sys.argv[1]}/standalone-s3350-{f}.tsv"):
        c, t, n, *ok = l.rstrip("\n").split("\t")
        if ok == ["ok"]: count[c, t] = n
split = {
    "plan::rule_first::alone::mended::tests::a_plan_review_is_settled_too": "split in two",
    "dispatch::run::tests::dry::a_pass_ranks_once_and_names_the_tasks_an_overlap_holds_back": "over, then split in three: 0.038, 0.061 and under 0.010",
}
print("crate\ttest\tlisted_s\tlisted_fate\tcalm_s\tmillion_instructions\tnow")
for l in open(old):
    c, t, s, _, fate = l.rstrip("\n").split("\t")[:5]
    if fate not in ("left", "under"): continue
    runs = took.get(("final", c), took.get(("before", c)))
    calm = "not timed" if runs is None else runs.get(t, "under")
    now = split[t] if t in split else "over" if calm[0] in "0123456789" and float(calm) >= .1 else "not timed" if runs is None else "under"
    print(c, t, s, fate, calm, count.get((c, t), "not counted"), now, sep="\t")
