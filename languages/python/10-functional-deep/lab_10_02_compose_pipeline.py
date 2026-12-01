"""Lab 10-02 — Pure compose pipelines

**WHY:** Pure cores are trivially testable; impurity stays at edges.

**WORKED EXAMPLE:** compose(f,g)(x) == f(g(x)); pipe numbers.

**HARD MODE:** Add partial application helper; keep referential transparency.
"""
from __future__ import annotations
from typing import Callable, TypeVar

A = TypeVar("A")
B = TypeVar("B")
C = TypeVar("C")


def compose(f: Callable[[B], C], g: Callable[[A], B]) -> Callable[[A], C]:
    return lambda x: f(g(x))


def pipe(value, *fns: Callable):
    for fn in fns:
        value = fn(value)
    return value


def clamp(lo: int, hi: int) -> Callable[[int], int]:
    def inner(n: int) -> int:
        return max(lo, min(hi, n))
    return inner
