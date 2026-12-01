"""Lab 10-01 — SLI / SLO

WHY: SLOs need measurable SLIs. Success-rate over a window.

WORKED EXAMPLE: 995/1000 successes → 99.5% vs 99.9% SLO fails.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class SLI:
    successes: int
    total: int

    @property
    def ratio(self) -> float:
        if self.total <= 0:
            raise ValueError("total")
        return self.successes / self.total


@dataclass(frozen=True)
class SLO:
    target: float  # e.g. 0.999

    def met(self, sli: SLI) -> bool:
        return sli.ratio >= self.target
