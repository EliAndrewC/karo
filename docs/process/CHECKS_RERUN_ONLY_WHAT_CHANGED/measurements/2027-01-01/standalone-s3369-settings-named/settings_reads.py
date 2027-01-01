# Counts, since <UTC time>: the crates that declare the whole settings folder read, the reds of the tests that read a settings file in the
# crates `pace` and `trials`, and the commits on develop that moved settings files neither crate reads.
import glob, json, re, subprocess, sys

since = sys.argv[1]
whole = []
for name in glob.glob("rust/**/Cargo.toml", recursive=True):
    reads = re.search(r"^reads = \[(.*?)\]", open(name).read(), re.M | re.S)
    if reads and re.search(r'"\.settings/?"', reads[1]):
        whole.append(name)
READERS = (
    "the_limits_are_the_settings_and_a_row_cut_short_is_refused",
    "the_figures_are_split_by_the_power_cap_the_tasks_were_built_under",
    "every_sheet_kept_can_be_read_by_the_tool",
    "a_sheet_gives_all_four_lines_of_the_next_value_or_none",
    "every_answer_kept_can_be_read_and_names_figures_there_are",
)
common = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], capture_output=True, text=True, check=True).stdout.strip()
red = []
for line in open(f"{common}/karo-lane/lane.jsonl", errors="ignore"):
    if '"event":"failed"' in line and any(r in line for r in READERS):
        row = json.loads(line)
        if row["utc"] >= since:
            red.append(row["id"])
log = ["git", "log", "develop", f"--since={since}", "--no-merges", "--format=%x00%h", "--name-only", "--", ".settings/"]
READ = (".settings/pace.json", ".settings/results.json", ".settings/sheets/", ".settings/project/names.toml")
spared = 0
for commit in subprocess.run(log, capture_output=True, text=True, check=True).stdout.split("\0")[1:]:
    spared += not any(f.startswith(READ) for f in commit.split()[1:])
print(f"crates that declare the whole settings folder: {len(whole)}", *whole)
print(f"reds of the tests that read a settings file: {len(red)}", *red)
print(f"commits of settings neither crate reads: {spared}")
