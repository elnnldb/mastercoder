"""Lab 01-02 — Finding severity score

**WHY:** Triage needs consistent severity from impact × likelihood.
**WORKED EXAMPLE:** high impact + high likelihood → critical.
**HARD MODE:** Rebuild scoring matrix blind.
"""
from __future__ import annotations
from enum import IntEnum

class Level(IntEnum):
    LOW = 1
    MEDIUM = 2
    HIGH = 3
    CRITICAL = 4

def severity(impact: Level, likelihood: Level) -> Level:
    if impact >= Level.HIGH and likelihood >= Level.HIGH:
        return Level.CRITICAL
    if Level.CRITICAL in (impact, likelihood) and min(impact, likelihood) >= Level.MEDIUM:
        return Level.CRITICAL
    score = int(impact) * int(likelihood)
    if score >= 6:
        return Level.HIGH
    if score >= 2:
        return Level.MEDIUM
    return Level.LOW

def blocks_release(sev: Level) -> bool:
    return sev >= Level.HIGH
