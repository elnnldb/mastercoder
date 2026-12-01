"""Lab 10-02 — Error budget

WHY: Burn rate drives freeze vs ship. Budget = 1 - SLO.

WORKED EXAMPLE: 99.9% SLO → 0.1% budget; consume and check remaining.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations


def error_budget(slo_target: float) -> float:
    if not 0 < slo_target <= 1:
        raise ValueError("slo")
    return 1.0 - slo_target


def remaining_budget(slo_target: float, fail_ratio: float) -> float:
    budget = error_budget(slo_target)
    return budget - fail_ratio


def freeze_releases(slo_target: float, fail_ratio: float) -> bool:
    return remaining_budget(slo_target, fail_ratio) <= 0
