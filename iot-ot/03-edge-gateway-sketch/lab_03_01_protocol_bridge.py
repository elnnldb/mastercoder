"""Lab 03-01 — Protocol bridge

**WHY:** Gateways translate southbound device frames to northbound cloud topics.

**WORKED EXAMPLE:** modbus-like dict → mqtt topic payload.

**HARD MODE:** Wipe; add batching; teach protocol impedance.
"""
from __future__ import annotations

def bridge_south_to_mqtt(register_map: dict[str, float], site: str) -> list[tuple[str, dict]]:
    return [(f"{site}/metrics/{name}", {"value": value}) for name, value in sorted(register_map.items())]
