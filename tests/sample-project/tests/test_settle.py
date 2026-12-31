from evenly.ledger import Expense
from evenly.settle import Payment, balances, settle, shares


def test_a_cent_that_does_not_divide_goes_to_the_first():
    assert shares(1000, 3) == [334, 333, 333]
    assert shares(2, 3) == [1, 1, 0]


def test_balances_add_up_to_zero():
    owed = balances([Expense("Ana", 1000, ("Ana", "Ben", "Cy")), Expense("Ben", 1, ("Cy", "Ana"))])
    assert owed == {"Ana": 666, "Ben": -332, "Cy": -334}


def test_the_payments_settle_every_balance():
    assert settle({"Ana": 700, "Ben": -400, "Cy": -400, "Di": 100, "Eve": 0}) == [
        Payment("Ben", "Ana", 400),
        Payment("Cy", "Ana", 300),
        Payment("Cy", "Di", 100),
    ]


def test_nothing_owed_needs_no_payment():
    assert settle({"Ana": 0}) == []
