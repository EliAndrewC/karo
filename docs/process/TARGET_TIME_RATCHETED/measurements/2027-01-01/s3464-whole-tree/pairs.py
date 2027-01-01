"""Processor seconds (own and children's) of `check process-idents` over this tree by two builds run by turns, each run printed with its
exit code and last line.

    python3 -I pairs.py <old build> <new build> <pairs>
"""
import resource, subprocess, sys
from statistics import median

took = {sys.argv[1]: [], sys.argv[2]: []}
said = {}
for _ in range(int(sys.argv[3])):
    for build in took:
        a = resource.getrusage(resource.RUSAGE_CHILDREN)
        done = subprocess.run([build, "check", "process-idents", "."], capture_output=True, text=True)
        b = resource.getrusage(resource.RUSAGE_CHILDREN)
        took[build].append(b.ru_utime + b.ru_stime - a.ru_utime - a.ru_stime)
        said[build] = (done.returncode, sorted((done.stdout + done.stderr).splitlines()))
for build, times in took.items():
    print(build, f"median {median(times):.2f}", " ".join(f"{t:.2f}" for t in times), "exit", said[build][0])
    print("  " + "\n  ".join(said[build][1]))
print("same output" if len({str(v) for v in said.values()}) == 1 else "output differs")
