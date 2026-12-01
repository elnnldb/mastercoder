from lab_05_01_money_vo import Money
import pytest


def test_add():
    a = Money(1000, "USD")
    b = Money(250, "USD")
    assert a.add(b).cents == 1250
    assert a.add(b).format() == "12.50 USD"


def test_mismatch():
    with pytest.raises(ValueError):
        Money(1, "USD").add(Money(1, "EUR"))
