"""Lab 13-02 — Saga with compensation

**WHY:** Sagas chain local txns with compensations — forward progress or undo.

**WORKED EXAMPLE:** step2 fails → compensate step1.

**HARD MODE:** Wipe; add timeout/retry; teach orchestration vs choreography.
"""
from __future__ import annotations

from typing import Callable


class Saga:
    def __init__(self) -> None:
        self.log: list[str] = []
        self._undos: list[Callable[[], None]] = []

    def run_step(self, name: str, action: Callable[[], None], compensate: Callable[[], None]) -> None:
        action()
        self.log.append(f"do:{name}")
        self._undos.append(lambda n=name, c=compensate: (c(), self.log.append(f"undo:{n}")))

    def compensate_all(self) -> None:
        while self._undos:
            undo = self._undos.pop()
            undo()
