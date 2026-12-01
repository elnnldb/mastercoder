"""Lab 16-01 — Audit trail append

**WHY:** OT changes need who/what/when — append-only audit beats mutable logs.

**WORKED EXAMPLE:** append events; list returns in order; no update API.

**HARD MODE:** Wipe; add actor roles; teach retention.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class AuditEvent:
    ts: int
    actor: str
    action: str
    detail: str


class AuditTrail:
    def __init__(self) -> None:
        self._events: list[AuditEvent] = []

    def append(self, event: AuditEvent) -> None:
        self._events.append(event)

    def list(self) -> list[AuditEvent]:
        return list(self._events)
