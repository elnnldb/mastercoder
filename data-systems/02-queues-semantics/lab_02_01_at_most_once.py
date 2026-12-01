"""Lab 02-01 — At-most-once delivery

**WHY:** Fire-and-forget drops on failure — never duplicates, may lose.

**WORKED EXAMPLE:** failing consumer → message lost, not retried.

**HARD MODE:** Wipe; contrast with at-least-once; when is loss acceptable?
"""
from __future__ import annotations

from typing import Callable, TypeVar

T = TypeVar("T")


class AtMostOnceQueue:
    def __init__(self) -> None:
        self._buf: list[T] = []
        self.lost = 0

    def publish(self, msg: T) -> None:
        self._buf.append(msg)

    def deliver_once(self, consumer: Callable[[T], None]) -> None:
        if not self._buf:
            return
        msg = self._buf.pop(0)
        try:
            consumer(msg)
        except Exception:
            self.lost += 1  # no retry — at most once
