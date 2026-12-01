"""Lab 12-01 — Threshold alarm with hysteresis

**WHY:** Raw thresholds chatter — hysteresis prevents alarm flapping.

**WORKED EXAMPLE:** high 80 / clear 70; crosses up alarms; must drop below 70 to clear.

**HARD MODE:** Wipe; add deadband time; teach nuisance alarm fatigue.
"""
from __future__ import annotations

class HysteresisAlarm:
    def __init__(self, high: float, clear: float) -> None:
        self.high = high
        self.clear = clear
        self.active = False

    def update(self, value: float) -> bool:
        if not self.active and value >= self.high:
            self.active = True
        elif self.active and value <= self.clear:
            self.active = False
        return self.active
