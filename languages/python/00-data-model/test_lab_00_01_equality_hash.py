import pytest
from lab_00_01_equality_hash import Point, Money, IdentityKey

def test_point_equality_and_hash():
    a, b = Point(1, 2), Point(1, 2)
    assert a == b
    assert hash(a) == hash(b)
    assert len({a, b}) == 1

def test_money_unhashable_but_equal():
    assert Money(10, "USD") == Money(10, "USD")
    with pytest.raises(TypeError):
        hash(Money(10, "USD"))

def test_identity_key():
    payload = ["x"]
    assert IdentityKey(payload) == IdentityKey(payload)
    assert IdentityKey(payload) != IdentityKey(["x"])
