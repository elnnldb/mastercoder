"""Lab 16-02 — Compliance gap report

**WHY:** Show which required evidence is missing.
**WORKED EXAMPLE:** need audit_log but absent → gap.
**HARD MODE:** Rebuild gap reporter.
"""
from __future__ import annotations
from lab_16_01_control_map import CONTROLS

def gaps(present_evidence: set[str], controls: list[str] | None = None) -> dict[str, list[str]]:
    targets = controls or list(CONTROLS)
    out: dict[str, list[str]] = {}
    for c in targets:
        missing = sorted(CONTROLS[c] - present_evidence)
        if missing:
            out[c] = missing
    return out

def compliant(present_evidence: set[str]) -> bool:
    return not gaps(present_evidence)
