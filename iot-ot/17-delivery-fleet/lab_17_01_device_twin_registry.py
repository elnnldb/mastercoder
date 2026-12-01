"""Lab 17-01 — Device twin registry

**WHY:** Fleet ops need a registry of twins — inventory is delivery infrastructure.

**WORKED EXAMPLE:** register/get/list by tenant.

**HARD MODE:** Wipe; add tags/search; teach soft-delete.
"""
from __future__ import annotations

from lab_13_01_twin_state import Twin


class TwinRegistry:
    def __init__(self) -> None:
        self._by_id: dict[str, Twin] = {}
        self._tenant: dict[str, str] = {}

    def register(self, device_id: str, tenant: str) -> Twin:
        twin = Twin(device_id)
        self._by_id[device_id] = twin
        self._tenant[device_id] = tenant
        return twin

    def get(self, device_id: str) -> Twin | None:
        return self._by_id.get(device_id)

    def list_tenant(self, tenant: str) -> list[str]:
        return [d for d, t in self._tenant.items() if t == tenant]
