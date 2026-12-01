"""Lab 03-02 — Generator pipelines & send/throw

**WHY:** Lazy pipelines + coroutine-style send/throw underpin streaming
ETL without loading the world into memory.

**WORKED EXAMPLE:** pipeline numbers → filter even → square;
averager() coroutine via send.

**HARD MODE:** Add throw(GeneratorExit) handling; explain close() protocol.
"""
from __future__ import annotations
from typing import Generator, Iterable, Iterator


def evens(xs: Iterable[int]) -> Iterator[int]:
    for x in xs:
        if x % 2 == 0:
            yield x


def squares(xs: Iterable[int]) -> Iterator[int]:
    for x in xs:
        yield x * x


def pipeline(xs: Iterable[int]) -> list[int]:
    return list(squares(evens(xs)))


def averager() -> Generator[float | None, float, float]:
    """Coroutine: send values; yield running average; return final on close."""
    total = 0.0
    count = 0
    average: float | None = None
    try:
        while True:
            value = yield average
            total += value
            count += 1
            average = total / count
    except GeneratorExit:
        pass
    return total / count if count else 0.0
