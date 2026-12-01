"""Lab 15-02 — Containment step order

**WHY:** Contain before eradicate before recover — wrong order worsens blast.
**WORKED EXAMPLE:** isolate → revoke → preserve evidence → eradicate → recover.
**HARD MODE:** Rebuild ordering validator.
"""
from __future__ import annotations

CANONICAL = (
    "isolate",
    "revoke_credentials",
    "preserve_evidence",
    "eradicate",
    "recover",
    "lessons_learned",
)

def is_valid_order(steps: list[str]) -> bool:
    try:
        idxs = [CANONICAL.index(s) for s in steps]
    except ValueError:
        return False
    return idxs == sorted(idxs) and len(idxs) == len(set(idxs))

def next_step(done: set[str]) -> str | None:
    for s in CANONICAL:
        if s not in done:
            return s
    return None
