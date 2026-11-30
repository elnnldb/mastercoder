"""Lab 10-01 — Option / Result ADTs

**WHY:** None and bare exceptions blur absence vs failure. Small ADTs
make pipelines explicit at boundaries.

**WORKED EXAMPLE:** parse_int("x") Err; map/and_then chain.

**HARD MODE:** Implement traverse for list[Result].
"""
from __future__ import annotations
from dataclasses import dataclass
from typing import Callable, Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")
E = TypeVar("E")


@dataclass(frozen=True)
class Ok(Generic[T]):
    value: T

    def map(self, fn: Callable[[T], U]) -> "Ok[U]":
        return Ok(fn(self.value))

    def and_then(self, fn: Callable[[T], "Result[U, E]"]) -> "Result[U, E]":
        return fn(self.value)


@dataclass(frozen=True)
class Err(Generic[E]):
    error: E

    def map(self, fn: Callable) -> "Err[E]":
        return self

    def and_then(self, fn: Callable) -> "Err[E]":
        return self


Result = Ok[T] | Err[E]


def parse_int(text: str) -> Ok[int] | Err[str]:
    try:
        return Ok(int(text))
    except ValueError:
        return Err(f"not an int: {text!r}")


def double_positive(n: int) -> Ok[int] | Err[str]:
    if n <= 0:
        return Err("must be positive")
    return Ok(n * 2)
