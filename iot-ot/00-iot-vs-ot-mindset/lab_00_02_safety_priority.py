"""Lab 00-02 — Safety priority ordering

**WHY:** In OT, safety > availability > integrity > confidentiality (classic CIA inverted for plants).

**WORKED EXAMPLE:** rank incidents; e-stop outranks telemetry loss.

**HARD MODE:** Wipe; add SIL note; teach fail-safe vs fail-secure.
"""
from __future__ import annotations

from enum import IntEnum


class Priority(IntEnum):
    CONFIDENTIALITY = 1
    INTEGRITY = 2
    AVAILABILITY = 3
    SAFETY = 4


INCIDENT_PRIORITY = {
    "telemetry_gap": Priority.AVAILABILITY,
    "bad_setpoint": Priority.INTEGRITY,
    "credential_leak": Priority.CONFIDENTIALITY,
    "estop_fault": Priority.SAFETY,
}


def worse(a: str, b: str) -> str:
    return a if INCIDENT_PRIORITY[a] >= INCIDENT_PRIORITY[b] else b
