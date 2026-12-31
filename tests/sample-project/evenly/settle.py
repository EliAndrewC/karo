"""Turns expenses into the payments that settle them."""

from collections import defaultdict
from collections.abc import Iterable
from dataclasses import dataclass

from evenly.ledger import Expense


@dataclass(frozen=True)
class Payment:
    debtor: str
    creditor: str
    cents: int


def shares(cents: int, count: int) -> list[int]:
    """`cents` in `count` parts that differ by a cent at most, the larger ones first."""
    each, left = divmod(cents, count)
    return [each + (n < left) for n in range(count)]


def balances(expenses: Iterable[Expense]) -> dict[str, int]:
    """What each is owed in cents, below zero where they owe. All of them add up to zero."""
    owed: defaultdict[str, int] = defaultdict(int)
    for expense in expenses:
        owed[expense.payer] += expense.cents
        parts = shares(expense.cents, len(expense.sharers))
        for sharer, part in zip(expense.sharers, parts, strict=True):
            owed[sharer] -= part
    return dict(owed)


def settle(owed: dict[str, int]) -> list[Payment]:
    """The largest debt paid to the one owed most, again and again until nobody owes anything.

    Each payment clears one of the two, so there are always fewer payments than names.
    """
    left = {name: cents for name, cents in owed.items() if cents}
    payments = []
    while left:
        # ties go by name, so that the same file always gives the same answer
        debtor = min(left, key=lambda name: (left[name], name))
        creditor = min(left, key=lambda name: (-left[name], name))
        cents = min(-left[debtor], left[creditor])
        payments.append(Payment(debtor, creditor, cents))
        left[debtor] += cents
        left[creditor] -= cents
        left = {name: cents for name, cents in left.items() if cents}
    return payments
