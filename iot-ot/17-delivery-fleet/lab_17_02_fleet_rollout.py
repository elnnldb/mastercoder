"""Lab 17-02 — Fleet rollout waves

**WHY:** Roll out firmware in waves — canaries before the herd.

**WORKED EXAMPLE:** 10 devices, 20% wave → 2 devices; advance expands.

**HARD MODE:** Wipe; add health abort; teach ring deployments.
"""
from __future__ import annotations

class FleetRollout:
    def __init__(self, device_ids: list[str]) -> None:
        self.device_ids = list(device_ids)
        self.updated: set[str] = set()
        self.wave = 0

    def next_wave(self, fraction: float) -> list[str]:
        remaining = [d for d in self.device_ids if d not in self.updated]
        n = max(1, int(len(self.device_ids) * fraction)) if remaining else 0
        batch = remaining[:n]
        self.updated.update(batch)
        self.wave += 1
        return batch
