"""Lab 07-01 — Semver compatibility

WHY: Breaking changes need major bumps. Detect additive vs breaking field sets.

WORKED EXAMPLE: add optional field = compatible; remove/rename = breaking.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class Schema:
    required: frozenset[str]
    optional: frozenset[str]

    def fields(self) -> frozenset[str]:
        return self.required | self.optional


def is_backward_compatible(old: Schema, new: Schema) -> bool:
    # Compatible if all old required still required/present, and no old field removed.
    if not old.required <= new.fields():
        return False
    if not old.fields() <= new.fields():
        return False
    # New required fields that weren't in old break old clients.
    if not new.required <= old.fields():
        return False
    return True


def bump_kind(old: Schema, new: Schema) -> str:
    if is_backward_compatible(old, new):
        if new.fields() - old.fields():
            return "minor"
        return "patch"
    return "major"
