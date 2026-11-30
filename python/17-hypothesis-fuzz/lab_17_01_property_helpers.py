"""Lab 17-01 — Hypothesis-style property helpers

**WHY:** Example tests miss laws. A tiny strategy + forall engine teaches
property-based thinking without requiring the hypothesis package.

**WORKED EXAMPLE:** ints/lists strategies; forall finds a counterexample
and shrinks toward simpler values.

**HARD MODE:** Add one_of / composite strategies; integrate real hypothesis.
"""
from __future__ import annotations
from dataclasses import dataclass
from typing import Any, Callable, Generic, Iterator, TypeVar

T = TypeVar("T")


@dataclass(frozen=True)
class Strategy(Generic[T]):
    """Minimal strategy: generate + shrink."""

    name: str
    generate: Callable[[int], T]
    shrink: Callable[[T], Iterator[T]]


def integers(min_value: int = -50, max_value: int = 50) -> Strategy[int]:
    def gen(seed: int) -> int:
        span = max_value - min_value + 1
        return min_value + (abs(seed) % span)

    def shr(n: int) -> Iterator[int]:
        seen: set[int] = set()
        for cand in (0, 1, -1, n // 2, n - 1 if n > 0 else n + 1):
            if min_value <= cand <= max_value and cand != n and cand not in seen:
                seen.add(cand)
                yield cand

    return Strategy("integers", gen, shr)


def lists(elem: Strategy[T], *, min_size: int = 0, max_size: int = 8) -> Strategy[list[T]]:
    def gen(seed: int) -> list[T]:
        size = min_size + (abs(seed) % (max_size - min_size + 1))
        return [elem.generate(seed * 31 + i * 17) for i in range(size)]

    def shr(xs: list[T]) -> Iterator[list[T]]:
        if not xs:
            return
        yield xs[:-1]
        if len(xs) > 1:
            yield xs[1:]
        for i, x in enumerate(xs):
            for sx in elem.shrink(x):
                yield xs[:i] + [sx] + xs[i + 1 :]

    return Strategy("lists", gen, shr)


class FalsifyingExample(AssertionError):
    def __init__(self, value: Any, cause: BaseException):
        super().__init__(f"falsifying example: {value!r} ({cause})")
        self.value = value
        self.__cause__ = cause


def forall(
    strategy: Strategy[T],
    predicate: Callable[[T], bool],
    *,
    examples: int = 40,
    seed: int = 1,
) -> None:
    """Run predicate on generated values; shrink on failure."""
    for i in range(examples):
        value = strategy.generate(seed + i * 997)
        try:
            ok = predicate(value)
        except Exception as exc:  # noqa: BLE001 — property boundary
            value = _shrink_until(strategy, value, predicate, exc)
            raise FalsifyingExample(value, exc) from exc
        if not ok:
            exc = AssertionError("predicate returned False")
            value = _shrink_until(strategy, value, predicate, exc)
            raise FalsifyingExample(value, exc)


def _shrink_until(
    strategy: Strategy[T],
    value: T,
    predicate: Callable[[T], bool],
    original: BaseException,
) -> T:
    """Greedy shrink: keep replacing with a simpler failing value."""
    current = value
    changed = True
    while changed:
        changed = False
        for candidate in strategy.shrink(current):
            try:
                ok = predicate(candidate)
            except Exception:  # noqa: BLE001
                current = candidate
                changed = True
                break
            if not ok:
                current = candidate
                changed = True
                break
    _ = original  # retained for traceback cause in caller
    return current
