"""Lab 06-02 — License + CVE gate

**WHY:** Block release on forbidden licenses or known critical CVEs.
**WORKED EXAMPLE:** GPL-3.0 forbidden; CVE critical fails gate.
**HARD MODE:** Rebuild policy evaluator.
"""
from __future__ import annotations
from dataclasses import dataclass

FORBIDDEN_LICENSES = frozenset({"GPL-3.0", "AGPL-3.0"})

@dataclass(frozen=True)
class Finding:
    component: str
    license: str
    cve_severity: str | None = None  # none|low|medium|high|critical

def gate_failures(findings: list[Finding]) -> list[str]:
    fails = []
    for f in findings:
        if f.license in FORBIDDEN_LICENSES:
            fails.append(f"license:{f.component}:{f.license}")
        if f.cve_severity in {"high", "critical"}:
            fails.append(f"cve:{f.component}:{f.cve_severity}")
    return fails

def may_release(findings: list[Finding]) -> bool:
    return not gate_failures(findings)
