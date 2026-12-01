"""Lab 00-01 — STRIDE asset inventory

**WHY:** Threat modeling starts with assets + STRIDE categories, not tools.
**WORKED EXAMPLE:** session_token → Spoofing + Information Disclosure.
**HARD MODE:** Wipe; rebuild STRIDE mapper from threats only.
"""
from __future__ import annotations
from dataclasses import dataclass
from enum import Enum

class Stride(str, Enum):
    SPOOFING = "S"
    TAMPERING = "T"
    REPUDIATION = "R"
    INFORMATION_DISCLOSURE = "I"
    DENIAL_OF_SERVICE = "D"
    ELEVATION_OF_PRIVILEGE = "E"

@dataclass(frozen=True)
class Asset:
    name: str
    confidentiality: bool
    integrity: bool
    availability: bool

def threats_for(asset: Asset) -> set[Stride]:
    out: set[Stride] = set()
    if asset.confidentiality:
        out.add(Stride.INFORMATION_DISCLOSURE)
        out.add(Stride.SPOOFING)
    if asset.integrity:
        out.add(Stride.TAMPERING)
        out.add(Stride.REPUDIATION)
    if asset.availability:
        out.add(Stride.DENIAL_OF_SERVICE)
    out.add(Stride.ELEVATION_OF_PRIVILEGE)
    return out

def inventory() -> list[Asset]:
    return [
        Asset("session_token", True, True, True),
        Asset("public_marketing_copy", False, True, True),
        Asset("password_verifier", True, True, True),
    ]
