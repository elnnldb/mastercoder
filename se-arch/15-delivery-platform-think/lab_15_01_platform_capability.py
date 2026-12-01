"""Lab 15-01 — Platform capability

WHY: Platforms productize paved roads. Capabilities have SLAs and owners.

WORKED EXAMPLE: catalog deploy/CI/secrets with maturity levels.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass
from enum import Enum


class Maturity(str, Enum):
    EXPERIMENTAL = "experimental"
    BETA = "beta"
    GA = "ga"


@dataclass(frozen=True)
class Capability:
    name: str
    owner: str
    maturity: Maturity
    slo: str


def ga_ready(caps: list[Capability]) -> list[Capability]:
    return [c for c in caps if c.maturity == Maturity.GA]


def by_owner(caps: list[Capability], owner: str) -> list[str]:
    return sorted(c.name for c in caps if c.owner == owner)
