"""Lab 01-01 — Security gate checklist

**WHY:** SDL gates stop insecure changes before merge/release.
**WORKED EXAMPLE:** Missing threat model → gate fails.
**HARD MODE:** Rebuild gate evaluator from policies.
"""
from __future__ import annotations
from dataclasses import dataclass, field

REQUIRED = ("threat_model", "dependency_scan", "secret_scan", "security_tests")

@dataclass
class ChangeSet:
    has_threat_model: bool = False
    has_dependency_scan: bool = False
    has_secret_scan: bool = False
    has_security_tests: bool = False
    notes: list[str] = field(default_factory=list)

def missing_gates(cs: ChangeSet) -> list[str]:
    missing = []
    if not cs.has_threat_model:
        missing.append("threat_model")
    if not cs.has_dependency_scan:
        missing.append("dependency_scan")
    if not cs.has_secret_scan:
        missing.append("secret_scan")
    if not cs.has_security_tests:
        missing.append("security_tests")
    return missing

def gate_pass(cs: ChangeSet) -> bool:
    return not missing_gates(cs)
