"""Lab 00-02 — Quality gates checklist

WHY: Gates fail closed. Rank severity so CI can block merge correctly.

WORKED EXAMPLE: lint/tests/security as blocking; style hint as advisory.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from enum import Enum


class Severity(str, Enum):
    BLOCKING = "blocking"
    ADVISORY = "advisory"


GATES = {
    "unit_tests": Severity.BLOCKING,
    "lint": Severity.BLOCKING,
    "security_scan": Severity.BLOCKING,
    "style_hint": Severity.ADVISORY,
}


def should_block(failed: set[str]) -> bool:
    return any(GATES.get(g) == Severity.BLOCKING for g in failed)


def gate_report(failed: set[str]) -> dict[str, list[str]]:
    blocking, advisory = [], []
    for g in sorted(failed):
        sev = GATES.get(g, Severity.BLOCKING)
        (blocking if sev == Severity.BLOCKING else advisory).append(g)
    return {"blocking": blocking, "advisory": advisory}
