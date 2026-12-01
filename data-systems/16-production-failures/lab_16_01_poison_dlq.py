"""Lab 16-01 — Poison message → DLQ

**WHY:** Poison messages loop forever without a DLQ and max-attempts policy.

**WORKED EXAMPLE:** bad msg fails 3× → DLQ; good msg commits.

**HARD MODE:** Wipe; add quarantine metrics; teach schema vs logic poison.
"""
from __future__ import annotations

from typing import Callable, Generic, TypeVar

T = TypeVar("T")


class DlqWorker(Generic[T]):
    def __init__(self, max_attempts: int = 3) -> None:
        self.max_attempts = max_attempts
        self.dlq: list[T] = []
        self.ok: list[T] = []
        self._attempts: dict[int, int] = {}

    def handle(self, msg_id: int, msg: T, fn: Callable[[T], None]) -> None:
        try:
            fn(msg)
            self.ok.append(msg)
            self._attempts.pop(msg_id, None)
        except Exception:
            n = self._attempts.get(msg_id, 0) + 1
            self._attempts[msg_id] = n
            if n >= self.max_attempts:
                self.dlq.append(msg)
                self._attempts.pop(msg_id, None)
