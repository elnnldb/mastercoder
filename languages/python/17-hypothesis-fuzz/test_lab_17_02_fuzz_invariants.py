import pytest
from lab_17_01_property_helpers import forall, integers, lists
from lab_17_02_fuzz_invariants import (
    encode_kv,
    is_sorted,
    parse_kv,
    same_multiset,
    stable_sort,
)


def test_sort_invariants():
    def prop(xs: list[int]) -> bool:
        ys = stable_sort(xs)
        return is_sorted(ys) and same_multiset(xs, ys)

    forall(lists(integers(-5, 5), max_size=7), prop)


def test_kv_roundtrip():
    pairs = [("a", "1"), ("b", "two")]
    assert parse_kv(encode_kv(pairs)) == pairs
    assert parse_kv("") == []


def test_kv_rejects_malformed():
    with pytest.raises(ValueError):
        parse_kv("=x")
    with pytest.raises(ValueError):
        parse_kv("a=1=2")
    with pytest.raises(ValueError):
        encode_kv([("a=b", "1")])
