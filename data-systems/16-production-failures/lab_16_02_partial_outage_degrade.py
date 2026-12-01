"""Lab 16-02 — Partial outage degrade

**WHY:** Partial outages need degrade paths — fail open/closed deliberately.

**WORKED EXAMPLE:** primary fails → fallback value; metric records degrade.

**HARD MODE:** Wipe; add circuit breaker; teach fail-open vs fail-closed.
"""
from __future__ import annotations

from typing import Callable, Generic, TypeVar

T = TypeVar("T")


class DegradingClient(Generic[T]):
    def __init__(self) -> None:
        self.degrades = 0

    def call(self, primary: Callable[[], T], fallback: Callable[[], T]) -> T:
        try:
            return primary()
        except Exception:
            self.degrades += 1
            return fallback()
