"""`python -m evenly <file>`: prints who pays whom."""

import sys
from pathlib import Path

from evenly.ledger import BadLedger, read
from evenly.settle import balances, settle


def main(args: list[str]) -> int:
    if len(args) != 1:
        print("usage: python -m evenly <file of expenses>", file=sys.stderr)
        return 2
    try:
        expenses = read(Path(args[0]).read_text(encoding="utf-8").splitlines())
    except (OSError, BadLedger) as why:
        print(f"evenly: {why}", file=sys.stderr)
        return 1
    payments = settle(balances(expenses))
    for pay in payments:
        print(f"{pay.debtor} pays {pay.creditor} {pay.cents // 100}.{pay.cents % 100:02}")
    if not payments:
        print("nobody owes anything")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
