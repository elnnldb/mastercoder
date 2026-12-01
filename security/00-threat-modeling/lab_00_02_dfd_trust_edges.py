"""Lab 00-02 — DFD trust-boundary edges

**WHY:** Trust boundaries show where validation and auth must happen.
**WORKED EXAMPLE:** browser→api crosses Internet; api→db is internal.
**HARD MODE:** Rebuild edge classifier without looking.
"""
from __future__ import annotations
from dataclasses import dataclass
from enum import Enum

class Zone(str, Enum):
    INTERNET = "internet"
    DMZ = "dmz"
    APP = "app"
    DATA = "data"

@dataclass(frozen=True)
class Edge:
    src: Zone
    dst: Zone
    label: str

def crosses_trust_boundary(edge: Edge) -> bool:
    return edge.src != edge.dst

def required_controls(edge: Edge) -> set[str]:
    ctrls: set[str] = set()
    if crosses_trust_boundary(edge):
        ctrls.add("authn")
        ctrls.add("input_validation")
        if edge.src == Zone.INTERNET or edge.dst == Zone.INTERNET:
            ctrls.add("tls")
            ctrls.add("rate_limit")
        if edge.dst == Zone.DATA:
            ctrls.add("least_privilege_db")
    return ctrls

def sample_edges() -> list[Edge]:
    return [
        Edge(Zone.INTERNET, Zone.DMZ, "browser_to_edge"),
        Edge(Zone.DMZ, Zone.APP, "edge_to_api"),
        Edge(Zone.APP, Zone.DATA, "api_to_db"),
        Edge(Zone.APP, Zone.APP, "svc_to_svc"),
    ]
