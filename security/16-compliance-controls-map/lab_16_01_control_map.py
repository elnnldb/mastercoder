"""Lab 16-01 — Control → evidence map

**WHY:** Compliance needs mapped evidence, not vibes.
**WORKED EXAMPLE:** access_control → RBAC tests + access reviews.
**HARD MODE:** Rebuild control catalog.
"""
from __future__ import annotations

CONTROLS: dict[str, frozenset[str]] = {
    "access_control": frozenset({"rbac_tests", "access_review"}),
    "encryption": frozenset({"tls_policy", "at_rest_config"}),
    "logging": frozenset({"audit_log", "redaction_tests"}),
    "sdlc": frozenset({"security_gates", "dependency_scan"}),
}

def evidence_for(control: str) -> frozenset[str]:
    return CONTROLS[control]

def controls_covering(evidence: str) -> set[str]:
    return {c for c, ev in CONTROLS.items() if evidence in ev}
