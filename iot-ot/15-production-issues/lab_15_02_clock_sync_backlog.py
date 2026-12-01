"""Lab 15-02 — Clock skew + backlog

**WHY:** Unsynced clocks disorder events; backlogs amplify staleness.

**WORKED EXAMPLE:** detect skew > threshold; backlog depth from queued count.

**HARD MODE:** Wipe; use monotonic for intervals; teach NTP/PTP roles.
"""
from __future__ import annotations

def skew_too_high(device_ts: int, gateway_ts: int, max_skew_s: int) -> bool:
    return abs(device_ts - gateway_ts) > max_skew_s


def backlog_depth(queued: int, capacity: int) -> float:
    if capacity <= 0:
        raise ValueError("capacity")
    return queued / capacity
