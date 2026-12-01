"""Lab 12-02 — Decision score record

WHY: Record *why* you picked option A — not just the winner.

WORKED EXAMPLE: DecisionRecord with rejected alternatives + risks.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass, field


@dataclass
class DecisionRecord:
    title: str
    chosen: str
    score: float
    rejected: list[str] = field(default_factory=list)
    risks: list[str] = field(default_factory=list)
    revisit_when: str = ""

    def summary(self) -> str:
        rej = ", ".join(self.rejected) or "none"
        return f"{self.title}: chose {self.chosen} (score={self.score:.1f}); rejected {rej}"
