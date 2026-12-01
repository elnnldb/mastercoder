"""Lab 10-02 — Cross-zone policy

**WHY:** Only adjacent (or mediated) zone hops should be allowed — data model of air-gapping.

**WORKED EXAMPLE:** plc→hmi ok; plc→cloud denied without broker.

**HARD MODE:** Wipe; require broker asset; teach unidirectional gateways.
"""
from __future__ import annotations

from lab_10_01_zone_model import level_of


def allowed(src: str, dst: str, *, via_broker: bool = False) -> bool:
    a, b = level_of(src), level_of(dst)
    if abs(a - b) <= 1:
        return True
    return via_broker and min(a, b) <= 3.5 <= max(a, b)
