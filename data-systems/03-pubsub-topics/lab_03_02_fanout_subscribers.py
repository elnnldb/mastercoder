"""Lab 03-02 — Fan-out isolation

**WHY:** One slow/broken subscriber must not poison the bus for others.

**WORKED EXAMPLE:** handler A raises; handler B still receives.

**HARD MODE:** Wipe; add per-sub queue; teach isolation vs shared thread.
"""
from __future__ import annotations

from typing import Callable


class Fanout:
    def __init__(self) -> None:
        self._handlers: list[Callable[[object], None]] = []
        self.errors = 0

    def subscribe(self, handler: Callable[[object], None]) -> None:
        self._handlers.append(handler)

    def publish(self, payload: object) -> None:
        for h in self._handlers:
            try:
                h(payload)
            except Exception:
                self.errors += 1
