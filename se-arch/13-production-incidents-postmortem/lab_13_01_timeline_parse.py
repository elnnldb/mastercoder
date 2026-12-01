"""Lab 13-01 — Incident timeline parse

WHY: Postmortems need ordered facts. Parse timestamped events into a timeline.

WORKED EXAMPLE: detect detection→mitigation→resolve durations.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass
from datetime import datetime, timezone


@dataclass(frozen=True)
class Event:
    ts: datetime
    kind: str
    note: str


def parse_line(line: str) -> Event:
    # format: ISO8601|kind|note
    ts_s, kind, note = line.split("|", 2)
    ts = datetime.fromisoformat(ts_s.replace("Z", "+00:00"))
    if ts.tzinfo is None:
        ts = ts.replace(tzinfo=timezone.utc)
    return Event(ts, kind.strip(), note.strip())


def duration_seconds(events: list[Event], start_kind: str, end_kind: str) -> float | None:
    start = next((e for e in events if e.kind == start_kind), None)
    end = next((e for e in events if e.kind == end_kind), None)
    if not start or not end:
        return None
    return (end.ts - start.ts).total_seconds()
