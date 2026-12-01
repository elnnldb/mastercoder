from lab_05_01_money_vo import Money
from lab_05_02_order_aggregate import Order, OrderStatus
import pytest


def test_aggregate():
    o = Order("o1")
    o.add_line("a", 2, Money(100, "USD"))
    o.add_line("b", 1, Money(50, "USD"))
    assert o.total().cents == 250
    o.submit()
    assert o.status == OrderStatus.SUBMITTED
    with pytest.raises(RuntimeError):
        o.add_line("c", 1, Money(1, "USD"))
