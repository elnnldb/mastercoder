"""Lab 15-02 — Latency regression gate

**WHY:** CI can gate on latency regressions — catch death-by-a-thousand-cuts.

**WORKED EXAMPLE:** baseline p99=10; candidate 30 with 2x threshold → fail.

**HARD MODE:** Wipe; use absolute + relative thresholds; teach flaky perf tests.
"""
from __future__ import annotations

from lab_00_01_latency_budget import percentile


def regression(baseline: list[float], candidate: list[float], *, max_factor: float = 2.0) -> bool:
    """True if candidate regresses beyond max_factor on p99."""
    return percentile(candidate, 99) > percentile(baseline, 99) * max_factor
