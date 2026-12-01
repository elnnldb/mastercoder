"""Lab 14-02 — Story estimate

WHY: Planning poker aggregates. Use median to resist anchors/outliers.

WORKED EXAMPLE: votes [1,2,2,8] → median 2; flag disagreement if IQR wide.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from statistics import median


def estimate(votes: list[int]) -> int:
    if not votes:
        raise ValueError("empty")
    return int(median(sorted(votes)))


def high_disagreement(votes: list[int], *, max_span: int = 3) -> bool:
    if len(votes) < 2:
        return False
    xs = sorted(votes)
    return (xs[-1] - xs[0]) > max_span
