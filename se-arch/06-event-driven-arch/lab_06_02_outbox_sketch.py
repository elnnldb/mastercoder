"""Lab 06-02 — Outbox sketch

WHY: Dual-write races lose events. Outbox records then drains atomically-ish.

WORKED EXAMPLE: save entity + outbox row; drain publishes and marks sent.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass, field


@dataclass
class OutboxRow:
    id: int
    topic: str
    payload: dict
    sent: bool = False


@dataclass
class Outbox:
    rows: list[OutboxRow] = field(default_factory=list)
    _n: int = 0

    def enqueue(self, topic: str, payload: dict) -> int:
        self._n += 1
        self.rows.append(OutboxRow(self._n, topic, payload))
        return self._n

    def pending(self) -> list[OutboxRow]:
        return [r for r in self.rows if not r.sent]

    def drain(self, publish) -> int:
        count = 0
        for r in self.pending():
            publish(r.topic, r.payload)
            r.sent = True
            count += 1
        return count
