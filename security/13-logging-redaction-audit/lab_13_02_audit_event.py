"""Lab 13-02 — Immutable audit event

**WHY:** Audit trails record who/what/when for forensics & compliance.
**WORKED EXAMPLE:** append-only list; events frozen.
**HARD MODE:** Rebuild audit log append API.
"""
from __future__ import annotations
from dataclasses import dataclass
from typing import Any

@dataclass(frozen=True)
class AuditEvent:
    ts: float
    actor: str
    action: str
    resource: str
    detail: dict[str, Any]

class AuditLog:
    def __init__(self) -> None:
        self._events: list[AuditEvent] = []

    def append(self, event: AuditEvent) -> None:
        self._events.append(event)

    def events(self) -> tuple[AuditEvent, ...]:
        return tuple(self._events)
