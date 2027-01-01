# counts the patterns that task_add, plan and called_out.rs build only for a text that could hold a match: the count of S3350's `looks` trigger
import pathlib
root = pathlib.Path(__file__).resolve().parents[6]
at = ["rust/gate/crates/task_add/src", "rust/gate/crates/plan/src", "rust/guard/shared/queue/src/builder_queue/called_out.rs"]
files = [f for a in at for f in ([root / a] if a.endswith(".rs") else (root / a).rglob("*.rs"))]
print("GATED PATTERNS", sum(f.read_text().count("Lazy = Lazy::new(") for f in files) + sum(f.read_text().count("Lazy =\n    Lazy::new(") for f in files))
