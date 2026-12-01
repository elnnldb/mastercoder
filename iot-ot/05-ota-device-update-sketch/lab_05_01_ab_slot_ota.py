"""Lab 05-01 — A/B slot OTA

**WHY:** A/B slots let devices boot previous firmware if update fails — fleet survival skill.

**WORKED EXAMPLE:** active A; write B; switch; rollback restores A.

**HARD MODE:** Wipe; add health gate; teach staged rollout.
"""
from __future__ import annotations

class AbOta:
    def __init__(self) -> None:
        self.slots = {"A": "1.0.0", "B": None}
        self.active = "A"

    def write_inactive(self, version: str) -> str:
        inactive = "B" if self.active == "A" else "A"
        self.slots[inactive] = version
        return inactive

    def switch(self) -> None:
        self.active = "B" if self.active == "A" else "A"

    def rollback(self) -> None:
        self.switch()

    @property
    def running(self) -> str | None:
        return self.slots[self.active]
