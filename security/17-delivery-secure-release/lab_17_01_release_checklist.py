"""Lab 17-01 — Secure release checklist

**WHY:** Releases need security sign-off items checked.
**WORKED EXAMPLE:** missing SBOM → cannot ship.
**HARD MODE:** Rebuild checklist evaluator.
"""
from __future__ import annotations
from dataclasses import dataclass

@dataclass
class ReleaseCandidate:
    has_sbom: bool
    has_changelog: bool
    secrets_scanned: bool
    critical_cves: int
    signed: bool

def blockers(rc: ReleaseCandidate) -> list[str]:
    b = []
    if not rc.has_sbom:
        b.append("sbom")
    if not rc.has_changelog:
        b.append("changelog")
    if not rc.secrets_scanned:
        b.append("secrets_scan")
    if rc.critical_cves > 0:
        b.append("critical_cves")
    if not rc.signed:
        b.append("signature")
    return b

def can_ship(rc: ReleaseCandidate) -> bool:
    return not blockers(rc)
