"""Lab 02-03 — Exactly-once via idempotency key

**WHY:** True EOS is rare; effect-once via idempotency keys is the practical sketch.

**WORKED EXAMPLE:** same key processed twice → side effect once.

**HARD MODE:** Wipe; combine with at-least-once; explain end-to-end EOS myths.
"""
from __future__ import annotations

from typing import Callable, Generic, Hashable, TypeVar

T = TypeVar("T")
K = TypeVar("K", bound=Hashable)


class IdempotentProcessor(Generic[K, T]):
    def __init__(self) -> None:
        self._seen: set[K] = set()
        self.effects = 0

    def process(self, key: K, payload: T, effect: Callable[[T], None]) -> bool:
        """Return True if effect ran (first time for key)."""
        if key in self._seen:
            return False
        effect(payload)
        self._seen.add(key)
        self.effects += 1
        return True
