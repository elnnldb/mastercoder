"""Lab 01-02 — Provisioning claim token

**WHY:** Claim tokens bind a device to a tenant once — replay must fail.

**WORKED EXAMPLE:** claim once succeeds; second claim rejected.

**HARD MODE:** Wipe; add expiry; teach factory vs field provisioning.
"""
from __future__ import annotations

class Provisioner:
    def __init__(self) -> None:
        self._claimed: set[str] = set()
        self.registry: dict[str, str] = {}

    def claim(self, device_serial: str, token: str, tenant: str) -> bool:
        if not token.startswith("claim:"):
            return False
        if device_serial in self._claimed:
            return False
        self._claimed.add(device_serial)
        self.registry[device_serial] = tenant
        return True
