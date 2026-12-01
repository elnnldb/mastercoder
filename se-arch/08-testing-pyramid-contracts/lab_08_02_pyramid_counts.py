"""Lab 08-02 — Testing pyramid counts

WHY: Too many E2E tests = slow red CI. Keep unit-heavy ratios.

WORKED EXAMPLE: score suite balance; flag inverted pyramids.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class SuiteCounts:
    unit: int
    integration: int
    e2e: int

    @property
    def total(self) -> int:
        return self.unit + self.integration + self.e2e


def unit_ratio(s: SuiteCounts) -> float:
    return 0.0 if s.total == 0 else s.unit / s.total


def is_healthy(s: SuiteCounts, *, min_unit_ratio: float = 0.7, max_e2e_ratio: float = 0.1) -> bool:
    if s.total == 0:
        return False
    return unit_ratio(s) >= min_unit_ratio and (s.e2e / s.total) <= max_e2e_ratio
