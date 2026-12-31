"""Runs one check of this project and ends with its answer in karo's form.

    python scripts/check.py <step> [<package>...] [--again <test>,<test>]

karo reads the lines that open with `answer: ` (rust/guard/shared/project/src/answer.rs in its
repository). The project is one package, `.`, so whatever is named, the whole of it is checked.
"""

import subprocess
import sys

import pytest

PACKAGE = "."
RUFF = {
    "format": [["format", "--check", "."]],
    "lint": [["check", "."]],
    # what it leaves behind passes both of the above, or the step is red
    "lint-fix": [["check", "--fix", "."], ["format", "."]],
}
STEPS = [*RUFF, "test", "coverage"]


class Seen:
    """What pytest ran: the tests it holds, and those that failed."""

    def __init__(self) -> None:
        self.held: list[str] = []
        self.failed: list[str] = []

    def pytest_collection_modifyitems(self, items: list[pytest.Item]) -> None:
        self.held = [item.nodeid for item in items]

    def pytest_runtest_logreport(self, report: pytest.TestReport) -> None:
        # once, though both the test and what clears up after it fail
        if report.failed and report.nodeid not in self.failed:
            self.failed.append(report.nodeid)


def answer(step: str, *ends: tuple[str, list[str]]) -> str:
    """The answer of `step`: a line for each of `ends`, a word and its tests, then the last line."""
    lines = ["\t".join([f"answer: {step} {word}", PACKAGE, *tests]) for word, tests in ends]
    return "\n".join([*lines, f"answer: {step} done {len(ends)}"])


def ran(words: list[str], passed: str) -> tuple[int, tuple[str, list[str]]]:
    """pytest told `words`: the exit, and how it ended, `passed` where nothing failed."""
    seen = Seen()
    code = int(pytest.main(words, plugins=[seen]))
    if code == 0:
        return 0, (passed, [])
    # its failed tests are not all known: a file that does not load, no test, too little covered
    if code != 1 or not seen.failed:
        return 1, ("broke", [])
    return 1, ("failed", seen.failed)


def again(names: list[str]) -> tuple[int, str]:
    """The tests in `names` run alone; one the project does not hold is no failure."""
    look = Seen()
    if pytest.main(["--collect-only", "-qq"], plugins=[look]) != 0:
        return 1, answer("test", ("broke", []))
    held = [name for name in names if name in look.held]
    gone = [name for name in names if name not in look.held]
    ends = [("lacks", gone)] if gone else []
    code = 0
    if held:
        code, end = ran(held, "part")
        ends.append(end)
    return code, answer("test", *ends)


def ruff(step: str) -> tuple[int, str]:
    done = [subprocess.run([sys.executable, "-m", "ruff", *words]) for words in RUFF[step]]
    red = any(run.returncode for run in done)
    return int(red), answer(step, ("broke" if red else "passed", []))


def main(args: list[str]) -> int:
    step, *rest = args or [""]
    names = rest[rest.index("--again") + 1 :][:1] if "--again" in rest else None
    if step not in STEPS or names == [] or (names and step != "test"):
        print(f"usage: check.py <{'|'.join(STEPS)}> [<package>...] [--again <test>,<test>]")
        return 2
    if names:
        code, said = again(names[0].split(","))
    elif step in RUFF:
        code, said = ruff(step)
    else:
        code, end = ran(["--cov"] if step == "coverage" else [], "passed")
        said = answer(step, end)
    print(said)
    return code


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
