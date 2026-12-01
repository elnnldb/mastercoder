"""Lab 00-01 — IT/OT boundary classification

**WHY:** IT optimizes confidentiality/agility; OT prioritizes safety and availability. Misclassification kills.

**WORKED EXAMPLE:** PLC scan = OT; CRM API = IT; historian bridge = boundary.

**HARD MODE:** Wipe; map Purdue levels; teach why IT patches cannot freeze a plant.
"""
from __future__ import annotations

from enum import Enum


class Domain(Enum):
    IT = "it"
    OT = "ot"
    BOUNDARY = "boundary"


def classify(asset: str) -> Domain:
    ot = {"plc", "rtu", "safety_relay", "io_module", "hmi_local"}
    boundary = {"historian", "edge_gateway", "opc_connector", "dmz_broker"}
    a = asset.lower()
    if a in ot:
        return Domain.OT
    if a in boundary:
        return Domain.BOUNDARY
    return Domain.IT
