"""Lab 01-01 — Requirement parse

WHY: Vague reqs become thrash. Parse SHALL/SHOULD/MAY into structured items.

WORKED EXAMPLE: "The system SHALL reject unsigned payloads." → MUST.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass
from enum import Enum
import re


class Priority(str, Enum):
    MUST = "MUST"
    SHOULD = "SHOULD"
    MAY = "MAY"


@dataclass(frozen=True)
class Requirement:
    text: str
    priority: Priority


_PAT = re.compile(r"\b(SHALL|MUST|SHOULD|MAY)\b", re.I)
_MAP = {"shall": Priority.MUST, "must": Priority.MUST, "should": Priority.SHOULD, "may": Priority.MAY}


def parse_requirement(line: str) -> Requirement:
    m = _PAT.search(line)
    if not m:
        raise ValueError("no priority keyword")
    return Requirement(text=line.strip(), priority=_MAP[m.group(1).lower()])


def must_requirements(lines: list[str]) -> list[Requirement]:
    out = []
    for line in lines:
        try:
            r = parse_requirement(line)
        except ValueError:
            continue
        if r.priority == Priority.MUST:
            out.append(r)
    return out
