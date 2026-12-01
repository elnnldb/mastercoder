"""Lab 08-01 — Contract schema

WHY: Consumer-driven contracts catch breaking producers before deploy.

WORKED EXAMPLE: validate payload against required/types schema.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from typing import Any


def validate(payload: dict[str, Any], schema: dict[str, type]) -> list[str]:
    errors = []
    for key, typ in schema.items():
        if key not in payload:
            errors.append(f"missing:{key}")
        elif not isinstance(payload[key], typ):
            errors.append(f"type:{key}")
    return errors


def contract_ok(payload: dict[str, Any], schema: dict[str, type]) -> bool:
    return not validate(payload, schema)
