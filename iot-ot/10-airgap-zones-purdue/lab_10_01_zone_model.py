"""Lab 10-01 — Purdue zone model

**WHY:** Zones segment OT — Level 0–5 as data clarifies allowed conversations.

**WORKED EXAMPLE:** PLC=1, enterprise=5; compare levels.

**HARD MODE:** Wipe; add conduits; teach IEC 62443 zones/conduits.
"""
from __future__ import annotations

LEVELS = {
    "sensor": 0,
    "plc": 1,
    "hmi": 2,
    "historian": 3,
    "dmz_site": 3.5,
    "corp_app": 4,
    "cloud": 5,
}


def level_of(asset: str) -> float:
    return LEVELS[asset]
