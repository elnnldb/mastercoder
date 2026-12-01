import pytest
from lab_17_01_property_helpers import FalsifyingExample, forall, integers, lists


def test_integers_idempotent_abs():
    forall(integers(-20, 20), lambda n: abs(abs(n)) == abs(n))


def test_lists_reverse_twice():
    forall(lists(integers(0, 9), max_size=6), lambda xs: list(reversed(list(reversed(xs)))) == xs)


def test_finds_and_shrinks_counterexample():
    with pytest.raises(FalsifyingExample) as ei:
        forall(integers(0, 30), lambda n: n < 10, examples=50, seed=3)
    assert ei.value.value < 15  # shrunk toward smaller failing ints
