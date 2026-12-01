"""Lab 10-02 — Handling rules by class

**WHY:** Each class maps to concrete handling controls.
**WORKED EXAMPLE:** restricted → encrypt + need-to-know + no-export.
**HARD MODE:** Rebuild rule table.
"""
from __future__ import annotations
from lab_10_01_classify_label import Classification

HANDLING = {
    Classification.PUBLIC: frozenset({"integrity_protect"}),
    Classification.INTERNAL: frozenset({"authn", "integrity_protect"}),
    Classification.CONFIDENTIAL: frozenset({"authn", "authz", "encrypt_transit", "audit"}),
    Classification.RESTRICTED: frozenset({"authn", "authz", "encrypt_transit", "encrypt_rest", "audit", "no_export"}),
}

def controls_for(c: Classification) -> frozenset[str]:
    return HANDLING[c]

def allows_export(c: Classification) -> bool:
    return "no_export" not in controls_for(c)
