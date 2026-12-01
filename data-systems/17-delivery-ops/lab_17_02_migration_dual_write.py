"""Lab 17-02 — Dual-write migration sketch

**WHY:** Migrations often dual-write old+new until cutover — consistency is the hard part.

**WORKED EXAMPLE:** write hits both stores; flag switches read source.

**HARD MODE:** Wipe; add shadow reads; teach expand/contract pattern.
"""
from __future__ import annotations

class DualWriteStore:
    def __init__(self) -> None:
        self.old: dict[str, str] = {}
        self.new: dict[str, str] = {}
        self.read_new = False

    def write(self, key: str, value: str) -> None:
        self.old[key] = value
        self.new[key] = value

    def read(self, key: str) -> str | None:
        src = self.new if self.read_new else self.old
        return src.get(key)
