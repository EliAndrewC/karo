"""The checks' own answers: `check.py` run by itself in a small project, as karo runs it."""

import subprocess
import sys

import check
import pytest

GOOD = "def test_good():\n    assert True\n\n\n"
BAD = "def test_bad():\n    assert False\n"


@pytest.fixture
def project(tmp_path, monkeypatch):
    (tmp_path / "tests").mkdir()
    (tmp_path / "pyproject.toml").write_text('[tool.pytest.ini_options]\ntestpaths = ["tests"]\n')
    monkeypatch.chdir(tmp_path)
    return tmp_path


def run(*args):
    """The exit of `check.py <args>` and the lines of its answer, without `answer: `."""
    done = subprocess.run([sys.executable, check.__file__, *args], capture_output=True, text=True)
    lines = done.stdout.splitlines()
    return done.returncode, [x.removeprefix("answer: ") for x in lines if x.startswith("answer: ")]


def test_a_run_names_the_tests_that_failed(project):
    (project / "tests" / "test_a.py").write_text(GOOD)
    assert run("test", ".") == (0, ["test passed\t.", "test done 1"])
    (project / "tests" / "test_b.py").write_text(GOOD + BAD)
    failed = "test failed\t.\ttests/test_b.py::test_bad"
    assert run("test") == (1, [failed, "test done 1"])


def test_a_run_that_did_not_get_to_its_tests_is_broken(project):
    broke = (1, ["test broke\t.", "test done 1"])
    assert run("test", ".") == broke
    (project / "tests" / "test_a.py").write_text("import nowhere\n")
    assert run("test", ".") == broke
    assert run("test", ".", "--again", "tests/test_a.py::test_good") == broke


def test_tests_are_run_again_by_name(project):
    (project / "tests" / "test_a.py").write_text(GOOD + BAD)
    good, bad, gone = (f"tests/test_a.py::test_{name}" for name in ["good", "bad", "gone"])
    assert run("test", ".", "--again", good) == (0, ["test part\t.", "test done 1"])
    lacks = f"test lacks\t.\t{gone}"
    assert run("test", ".", "--again", gone) == (0, [lacks, "test done 1"])
    both = [lacks, f"test failed\t.\t{bad}", "test done 2"]
    assert run("test", ".", "--again", f"{good},{bad},{gone}") == (1, both)


def test_code_that_no_test_reaches_is_no_green(project):
    (project / "shop.py").write_text("def sold():\n    return 1\n")
    (project / "tests" / "test_a.py").write_text(GOOD)
    settings = project / "pyproject.toml"
    report = '[tool.coverage.run]\nsource = ["."]\n[tool.coverage.report]\nfail_under = '
    settings.write_text(f"{settings.read_text()}{report}100\n")
    assert run("coverage", ".") == (1, ["coverage broke\t.", "coverage done 1"])
    settings.write_text(settings.read_text().replace("100", "10"))
    assert run("coverage", ".") == (0, ["coverage passed\t.", "coverage done 1"])


def test_lint_and_format_are_checked_and_mended(project):
    code = project / "shop.py"
    code.write_text("import os\nx  =  1\n")
    assert run("lint", ".") == (1, ["lint broke\t.", "lint done 1"])
    assert run("format", ".") == (1, ["format broke\t.", "format done 1"])
    assert run("lint-fix", ".") == (0, ["lint-fix passed\t.", "lint-fix done 1"])
    assert code.read_text() == "x = 1\n"
    assert run("lint", ".")[0] == run("format", ".")[0] == 0


def test_an_unknown_step_is_refused(capsys):
    for args in [[], ["build"], ["test", "--again"], ["lint", "--again", "a"]]:
        assert check.main(args) == 2
    assert capsys.readouterr().out.count("usage: ") == 4
