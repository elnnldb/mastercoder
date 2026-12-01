"""Lab 11-01 — Authn capability tags

**WHY:** Devices present capability tags — authorize actions by tag set, not IP trust.

**WORKED EXAMPLE:** missing 'write' tag denies setpoint.

**HARD MODE:** Wipe; add expiry; teach least privilege for devices.
"""
from __future__ import annotations

class DeviceSession:
    def __init__(self, tags: set[str]) -> None:
        self.tags = set(tags)

    def authorize(self, action: str) -> bool:
        need = {"read": "read", "write_setpoint": "write", "firmware": "ota"}
        return need[action] in self.tags
