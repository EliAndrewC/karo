# evenly

Says who owes whom after a trip or in a shared house: given a file of what each paid, it prints payments that settle everything, always fewer
than there are names.

    $ cat trip.csv
    payer,amount,for
    Ana,30.00,Ana Ben Cy
    Ben,12.00,Ben Cy

    $ uv run python -m evenly trip.csv
    Cy pays Ana 16.00
    Ben pays Ana 4.00

`amount` is split evenly among the names in `for`; a cent that does not divide goes to the first of them.

- `evenly/` - the program: `ledger.py` reads the file, `settle.py` finds the payments, `__main__.py` is the command.
- `tests/` - its tests, and those of the checks.
- `scripts/check.py` - runs one check: `uv run python scripts/check.py test .`, or `lint`, `format`, `coverage`. uv fetches pytest and ruff,
  at the versions in `uv.lock`.
- `.settings/project/` - what karo is told of this project: `build.toml` how it is tested and linted, `names.toml` its names. Its commands
  are typed here as `make <target>`, though there is no Makefile. `.claude/settings.json` starts its hooks.

`make project-sample` in karo's repository made this one, from `tests/sample-project/` there. A change made here stays here.
