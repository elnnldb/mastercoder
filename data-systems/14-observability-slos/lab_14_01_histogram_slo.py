"""Lab 14-01 — Latency histogram for SLO

**WHY:** SLOs need distributions — counters alone cannot prove latency budgets.

**WORKED EXAMPLE:** observe samples; estimate p99 against budget.

**HARD MODE:** Wipe; use HDR histogram idea; teach bucket choice.
"""
from __future__ import annotations

from lab_00_01_latency_budget import percentile


class LatencyHistogram:
    def __init__(self) -> None:
        self.samples: list[float] = []

    def observe(self, ms: float) -> None:
        self.samples.append(ms)

    def p99(self) -> float:
        return percentile(self.samples, 99)

    def meets_slo(self, budget_ms: float) -> bool:
        return self.p99() <= budget_ms
