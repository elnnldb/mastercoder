"""Lab 14-02 — Error budget burn

**WHY:** Error budgets turn reliability into a spendable resource — freeze changes when burned.

**WORKED EXAMPLE:** SLO 99%; 1000 requests 20 errors → budget burned.

**HARD MODE:** Wipe; add burn-rate alerts; teach multi-window burn.
"""
from __future__ import annotations

class ErrorBudget:
    def __init__(self, slo: float) -> None:
        if not 0 < slo <= 1:
            raise ValueError("slo")
        self.slo = slo
        self.total = 0
        self.errors = 0

    def record(self, ok: bool) -> None:
        self.total += 1
        if not ok:
            self.errors += 1

    @property
    def availability(self) -> float:
        return 1.0 if self.total == 0 else (self.total - self.errors) / self.total

    @property
    def budget_remaining(self) -> float:
        allowed = (1 - self.slo) * self.total
        return max(0.0, allowed - self.errors)

    def burned(self) -> bool:
        return self.budget_remaining <= 0 and self.total > 0
