"""Lab 03-01 — Custom iterator protocol

**WHY:** __iter__/__next__ power for-loops, unpacking, and streaming APIs.
One-shot vs reusable iterators are a classic footgun.

**WORKED EXAMPLE:** Countdown(3) yields 3,2,1; RangePair pairs indices.

**HARD MODE:** Make Countdown reusable via __iter__ returning fresh state.
"""
from __future__ import annotations
from typing import Iterator


class Countdown:
    def __init__(self, start: int) -> None:
        if start < 0:
            raise ValueError("start must be >= 0")
        self.start = start

    def __iter__(self) -> Iterator[int]:
        # Fresh iterator each time — reusable iterable.
        n = self.start
        while n > 0:
            yield n
            n -= 1


class RangePair:
    """Yield (i, i+1) pairs for i in [0, n)."""

    def __init__(self, n: int) -> None:
        self.n = n
        self._i = 0

    def __iter__(self) -> RangePair:
        return self

    def __next__(self) -> tuple[int, int]:
        if self._i >= self.n:
            raise StopIteration
        pair = (self._i, self._i + 1)
        self._i += 1
        return pair
