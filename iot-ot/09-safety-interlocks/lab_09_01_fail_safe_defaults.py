"""Lab 09-01 — Fail-safe defaults

**WHY:** On fault, actuators go to safe state — usually OFF / de-energize-to-trip.

**WORKED EXAMPLE:** healthy passes command; fault forces safe default False.

**HARD MODE:** Wipe; contrast fail-secure door locks; teach energize-to-trip hazards.
"""
from __future__ import annotations

class FailSafeOutput:
    def __init__(self, safe_default: bool = False) -> None:
        self.safe_default = safe_default
        self.fault = False

    def apply(self, command: bool) -> bool:
        if self.fault:
            return self.safe_default
        return command
