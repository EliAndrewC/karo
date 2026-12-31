from evenly.__main__ import main


def test_who_pays_whom_is_printed(tmp_path, capsys):
    trip = tmp_path / "trip.csv"
    trip.write_text("payer,amount,for\nAna,30.00,Ana Ben Cy\nBen,12.00,Ben Cy\n")
    assert main([str(trip)]) == 0
    assert capsys.readouterr().out == "Cy pays Ana 16.00\nBen pays Ana 4.00\n"


def test_a_settled_file_says_so(tmp_path, capsys):
    trip = tmp_path / "trip.csv"
    trip.write_text("payer,amount,for\n")
    assert main([str(trip)]) == 0
    assert capsys.readouterr().out == "nobody owes anything\n"


def test_a_file_that_cannot_be_read_is_an_error(tmp_path, capsys):
    assert main([]) == 2
    assert main([str(tmp_path / "none.csv")]) == 1
    bad = tmp_path / "bad.csv"
    bad.write_text("payer\n")
    assert main([str(bad)]) == 1
    assert "evenly: no column" in capsys.readouterr().err
