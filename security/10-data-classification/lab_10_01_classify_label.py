"""Lab 10-01 — Classify data labels

**WHY:** Classification drives encryption, access, retention.
**WORKED EXAMPLE:** SSN → restricted; marketing blurb → public.
**HARD MODE:** Rebuild classifier rules.
"""
from __future__ import annotations
from enum import Enum

class Classification(str, Enum):
    PUBLIC = "public"
    INTERNAL = "internal"
    CONFIDENTIAL = "confidential"
    RESTRICTED = "restricted"

FIELD_RULES = {
    "ssn": Classification.RESTRICTED,
    "email": Classification.CONFIDENTIAL,
    "user_id": Classification.INTERNAL,
    "headline": Classification.PUBLIC,
}

def classify_field(name: str) -> Classification:
    return FIELD_RULES.get(name.lower(), Classification.INTERNAL)

def highest(labels: list[Classification]) -> Classification:
    order = [Classification.PUBLIC, Classification.INTERNAL, Classification.CONFIDENTIAL, Classification.RESTRICTED]
    return max(labels, key=lambda c: order.index(c)) if labels else Classification.INTERNAL
