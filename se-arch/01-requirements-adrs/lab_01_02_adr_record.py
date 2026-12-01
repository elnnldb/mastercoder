"""Lab 01-02 — ADR record

WHY: Decisions without context rot. ADRs capture status, context, consequences.

WORKED EXAMPLE: Accept PostgreSQL; supersede SQLite sketch.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from enum import Enum
from typing import Optional


class AdrStatus(str, Enum):
    PROPOSED = "proposed"
    ACCEPTED = "accepted"
    SUPERSEDED = "superseded"
    DEPRECATED = "deprecated"


@dataclass
class ADR:
    number: int
    title: str
    status: AdrStatus
    context: str
    decision: str
    consequences: list[str] = field(default_factory=list)
    supersedes: Optional[int] = None


def accept(adr: ADR) -> ADR:
    adr.status = AdrStatus.ACCEPTED
    return adr


def supersede(old: ADR, new: ADR) -> tuple[ADR, ADR]:
    old.status = AdrStatus.SUPERSEDED
    new.supersedes = old.number
    new.status = AdrStatus.ACCEPTED
    return old, new


def is_active(adr: ADR) -> bool:
    return adr.status == AdrStatus.ACCEPTED
