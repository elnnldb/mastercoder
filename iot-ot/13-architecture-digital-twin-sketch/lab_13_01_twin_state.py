"""Lab 13-01 — Digital twin state

**WHY:** A twin mirrors device reported state for apps that cannot talk to the wire.

**WORKED EXAMPLE:** update reported fields; snapshot returns copy.

**HARD MODE:** Wipe; add schema version; teach twin vs shadow naming.
"""
from __future__ import annotations

class Twin:
    def __init__(self, device_id: str) -> None:
        self.device_id = device_id
        self.reported: dict[str, object] = {}

    def update_reported(self, **fields: object) -> None:
        self.reported.update(fields)

    def snapshot(self) -> dict[str, object]:
        return dict(self.reported)
