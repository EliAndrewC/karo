import pytest

from evenly.ledger import BadLedger, Expense, cents, read


def test_a_file_is_read_in_cents():
    lines = ["payer,amount,for", "Ana, 30.05 ,Ana Ben", "Ben,7,Ana"]
    assert read(lines) == [Expense("Ana", 3005, ("Ana", "Ben")), Expense("Ben", 700, ("Ana",))]


def test_an_amount_of_another_form_is_refused():
    for text in ["", "1.5", "-3", "1,50", "\u0663"]:
        with pytest.raises(ValueError, match="is no amount"):
            cents(text)


def test_a_bad_line_is_named():
    for line, why in [
        ("Ana,x,Ben", "line 3: `x` is no amount"),
        (",5,Ben", "line 3: a payer"),
        ("Ana,5,", "line 3: a payer"),
        ("Ana,5", "line 3: a payer"),
        ("Ana,5,Ben Ben", "line 3: a name stands twice"),
    ]:
        with pytest.raises(BadLedger, match=why):
            read(["payer,amount,for", "Ana,5,Ben", line])


def test_a_missing_column_is_named():
    with pytest.raises(BadLedger, match="no column amount, for"):
        read(["payer", "Ana"])
    with pytest.raises(BadLedger, match="no column amount, for, payer"):
        read([])
