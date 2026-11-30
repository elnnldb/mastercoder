"""Lab 02-01 — Generics, bounds, TypeVar

**WHY:** Unbounded Any erases safety. Bounds + TypeVar keep APIs
generic without becoming untyped.

**WORKED EXAMPLE:** Stack[int]; first_nonzero on Sequence[SupportsFloat].

**HARD MODE:** Add covariant Box[T]; explain variance aloud.
"""
from __future__ import annotations
from typing import Generic, Sequence, TypeVar

T = TypeVar("T")
N = TypeVar("N", int, float)


class Stack(Generic[T]):
    def __init__(self) -> None:
        self._items: list[T] = []

    def push(self, item: T) -> None:
        self._items.append(item)

    def pop(self) -> T:
        if not self._items:
            raise IndexError("empty stack")
        return self._items.pop()

    def peek(self) -> T:
        if not self._items:
            raise IndexError("empty stack")
        return self._items[-1]

    def __len__(self) -> int:
        return len(self._items)


def first_nonzero(values: Sequence[N]) -> N:
    for v in values:
        if v != 0:
            return v
    raise ValueError("no nonzero value")
