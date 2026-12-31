# counts.py: how many tests of lane_tier outside e2e make a world on the real git, and how many call a rule of the tier with values given.
import pathlib, re, subprocess
top = pathlib.Path(subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip())
files = [p for p in (top / "rust/gate/crates/lane_tier/src").rglob("*.rs") if "e2e" not in p.parts and p.name != "e2e.rs"]
texts = {p: p.read_text() for p in files}
print("REAL GIT WORLDS", sum(t.count("World::real(") for t in texts.values()))
tests = [t for p, t in texts.items() if "tests" in p.parts or p.name == "tests.rs"]
print("RULES GIVEN VALUES", sum(len(re.findall(r"direct::vouched\(|= judged\(", t)) for t in tests))
