"""Lab 13-02 — Desired vs reported convergence

**WHY:** Desired/reported shadows drive convergence — delta is the control loop.

**WORKED EXAMPLE:** desired rpm 1000; reported 800 → pending delta.

**HARD MODE:** Wipe; add version conflict; teach eventual convergence.
"""
from __future__ import annotations

class Shadow:
    def __init__(self) -> None:
        self.desired: dict[str, object] = {}
        self.reported: dict[str, object] = {}

    def set_desired(self, **kw: object) -> None:
        self.desired.update(kw)

    def set_reported(self, **kw: object) -> None:
        self.reported.update(kw)

    def pending(self) -> dict[str, object]:
        return {k: v for k, v in self.desired.items() if self.reported.get(k) != v}
