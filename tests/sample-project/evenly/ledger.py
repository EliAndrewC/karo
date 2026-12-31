"""Reads the file of expenses. Amounts are held in cents, so that nothing is lost in rounding."""

import csv
import re
from collections.abc import Iterable
from dataclasses import dataclass

AMOUNT = re.compile(r"[0-9]+(\.[0-9]{2})?")


class BadLedger(Exception):
    """A line that cannot be read; the message names it."""


@dataclass(frozen=True)
class Expense:
    payer: str
    cents: int
    sharers: tuple[str, ...]


def cents(text: str) -> int:
    """`12` or `12.50` in cents."""
    if not AMOUNT.fullmatch(text):
        raise ValueError(f"`{text}` is no amount such as 12 or 12.50")
    whole, _, part = text.partition(".")
    return int(whole) * 100 + int(part or 0)


def read(lines: Iterable[str]) -> list[Expense]:
    """The expenses in `lines`, a CSV with the columns payer, amount and for."""
    rows = csv.DictReader(lines)
    missing = {"payer", "amount", "for"} - set(rows.fieldnames or [])
    if missing:
        raise BadLedger(f"no column {', '.join(sorted(missing))}")
    found = []
    for row in rows:
        payer, sharers = (row["payer"] or "").strip(), tuple((row["for"] or "").split())
        if not payer or not sharers:
            raise BadLedger(f"line {rows.line_num}: a payer and a name in `for` are needed")
        if len(set(sharers)) != len(sharers):
            raise BadLedger(f"line {rows.line_num}: a name stands twice in `for`")
        try:
            amount = cents((row["amount"] or "").strip())
        except ValueError as why:
            raise BadLedger(f"line {rows.line_num}: {why}") from why
        found.append(Expense(payer, amount, sharers))
    return found
