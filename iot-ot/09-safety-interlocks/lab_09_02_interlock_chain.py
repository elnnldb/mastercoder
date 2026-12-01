"""Lab 09-02 — Interlock chain

**WHY:** Interlocks are AND chains — any open link drops the permit.

**WORKED EXAMPLE:** guards [True,True,False] → permit False.

**HARD MODE:** Wipe; add bypass with audit; teach why silent bypass is forbidden.
"""
from __future__ import annotations

def permit(run_request: bool, guards: list[bool]) -> bool:
    return bool(run_request) and all(guards)
