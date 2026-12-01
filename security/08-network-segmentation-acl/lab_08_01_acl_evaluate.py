"""Lab 08-01 — ACL allow/deny evaluate

**WHY:** Default deny; first matching rule wins with explicit precedence.
**WORKED EXAMPLE:** deny 10.0.0.5 then allow 10.0.0.0/24.
**HARD MODE:** Rebuild evaluator with default-deny.
"""
from __future__ import annotations
from dataclasses import dataclass
from ipaddress import ip_address, ip_network

@dataclass(frozen=True)
class Rule:
    action: str  # allow|deny
    cidr: str
    port: int | None = None  # None = any

def evaluate(rules: list[Rule], ip: str, port: int) -> str:
    addr = ip_address(ip)
    for r in rules:
        if addr in ip_network(r.cidr, strict=False):
            if r.port is None or r.port == port:
                return r.action
    return "deny"
