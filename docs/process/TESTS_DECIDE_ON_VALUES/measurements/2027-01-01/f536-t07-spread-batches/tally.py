# Compares ways of taking 200 loops, by the single loops each.rs timed: in one stretch, in batches of 50 and in batches of 10 or 5 spread over the whole time. tally.py <file>
# For each way, over 20,000 draws: the median least in ms, and how often it is within 1.1 times the least loop of them all.
import random
import statistics
import sys

random.seed(7)
lines = [[float(x) for x in line.split()[2:]] for line in open(sys.argv[1])]
best = min(min(line) for line in lines)
n = len(lines)
print(f"{n} lines of 10 loops, {10 * n} loops: least {best:.2f} ms, median {statistics.median(x for line in lines for x in line):.2f}")


def stretch(loops):
    at = random.randrange(n - loops // 10 + 1)
    return min(min(line) for line in lines[at:at + loops // 10])


WAYS = {
    "200 in one stretch": lambda: stretch(200),
    "4 batches of 50, at random moments": lambda: min(stretch(50) for _ in range(4)),
    "20 batches of 10, at random moments": lambda: min(min(random.choice(lines)) for _ in range(20)),
    "40 batches of 5, at random moments": lambda: min(min(random.choice(lines)[:5]) for _ in range(40)),
    "1 batch of 50": lambda: stretch(50),
    "1 batch of 10": lambda: min(random.choice(lines)),
}
for name, way in WAYS.items():
    got = [way() for _ in range(20_000)]
    near = sum(x <= 1.1 * best for x in got) / len(got)
    print(f"{name}: median least {statistics.median(got):.2f} ms, within 1.1 times the best {100 * near:.0f}%")
