"""Lab 06-01 — SBOM component parse

**WHY:** Know what you ship — parse component name/version/purl.
**WORKED EXAMPLE:** pkg:pypi/requests@2.31.0
**HARD MODE:** Rebuild parser from cyclonedx-like dicts.
"""
from __future__ import annotations
from dataclasses import dataclass

@dataclass(frozen=True)
class Component:
    name: str
    version: str
    purl: str

def parse_component(entry: dict) -> Component:
    name = str(entry["name"])
    version = str(entry.get("version", ""))
    purl = str(entry.get("purl") or f"pkg:generic/{name}@{version}")
    return Component(name, version, purl)

def parse_sbom(doc: dict) -> list[Component]:
    comps = doc.get("components") or []
    return [parse_component(c) for c in comps]
