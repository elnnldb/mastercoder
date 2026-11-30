"""Lab 12-02 — Partial failure settle

**WHY:** Batch jobs must settle per-item: one poison pill shouldn't
erase successful siblings without a policy.

**WORKED EXAMPLE:** settle returns oks + errors separately.

**HARD MODE:** Add fail-fast policy vs best-effort policy switch.
"""
from __future__ import annotations
from dataclasses import dataclass
from typing import Callable, Generic, TypeVar

T = TypeVar("T")
R = TypeVar("R")


@dataclass
class Settled(Generic[R]):
    ok: list[R]
    errors: list[tuple[int, Exception]]


def settle(items: list[T], fn: Callable[[T], R]) -> Settled[R]:
    ok: list[R] = []
    errors: list[tuple[int, Exception]] = []
    for i, item in enumerate(items):
        try:
            ok.append(fn(item))
        except Exception as exc:  # noqa: BLE001 — settle boundary
            errors.append((i, exc))
    return Settled(ok=ok, errors=errors)
