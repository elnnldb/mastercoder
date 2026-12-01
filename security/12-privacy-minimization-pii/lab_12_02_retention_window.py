"""Lab 12-02 — Retention window gate

**WHY:** Delete or anonymize when retention expires.
**WORKED EXAMPLE:** created+365d < now → expired.
**HARD MODE:** Rebuild retention checker.
"""
from __future__ import annotations
from dataclasses import dataclass

@dataclass(frozen=True)
class Record:
    created_ts: float
    retention_days: int

def expired(rec: Record, now: float) -> bool:
    return now >= rec.created_ts + rec.retention_days * 86400

def action_for(rec: Record, now: float) -> str:
    return "delete_or_anonymize" if expired(rec, now) else "retain"
