"""Lab 09-02 — Coverage threshold

WHY: Coverage is a floor, not a goal. Gate merges below threshold.

WORKED EXAMPLE: 82% vs 80% floor passes; 79% fails.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations


def coverage_pct(covered: int, total: int) -> float:
    if total <= 0:
        raise ValueError("total")
    return 100.0 * covered / total


def meets_threshold(covered: int, total: int, floor: float = 80.0) -> bool:
    return coverage_pct(covered, total) >= floor
