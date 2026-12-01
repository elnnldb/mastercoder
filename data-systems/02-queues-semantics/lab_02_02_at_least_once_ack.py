"""Lab 02-02 — At-least-once with ack

**WHY:** Retry until ack — may duplicate; consumer must be prepared.

**WORKED EXAMPLE:** fail then succeed → same message delivered twice until ack.

**HARD MODE:** Wipe; add visibility timeout; teach idempotent consumers.
"""
from __future__ import annotations

from typing import Callable, Generic, TypeVar

T = TypeVar("T")


class AtLeastOnceQueue(Generic[T]):
    def __init__(self) -> None:
        self._pending: list[T] = []
        self._inflight: T | None = None
        self.deliveries = 0

    def publish(self, msg: T) -> None:
        self._pending.append(msg)

    def deliver(self, consumer: Callable[[T], None]) -> bool:
        """Return True if acked. On failure, message returns to pending."""
        if self._inflight is None:
            if not self._pending:
                return False
            self._inflight = self._pending.pop(0)
        msg = self._inflight
        self.deliveries += 1
        try:
            consumer(msg)
        except Exception:
            return False
        self._inflight = None
        return True
