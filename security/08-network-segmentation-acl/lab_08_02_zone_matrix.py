"""Lab 08-02 — Zone communication matrix

**WHY:** Segmentation encodes who may talk to whom.
**WORKED EXAMPLE:** web→app allow; internet→data deny.
**HARD MODE:** Rebuild matrix lookup.
"""
from __future__ import annotations

ZONES = ("internet", "web", "app", "data")

# rows=src, cols=dst
MATRIX = {
    ("internet", "web"): True,
    ("web", "app"): True,
    ("app", "data"): True,
    ("app", "app"): True,
}

def allowed(src: str, dst: str) -> bool:
    if src not in ZONES or dst not in ZONES:
        return False
    if src == dst and src != "internet":
        return MATRIX.get((src, dst), True)
    return MATRIX.get((src, dst), False)
