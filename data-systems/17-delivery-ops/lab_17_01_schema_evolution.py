"""Lab 17-01 — Schema evolution compatibility

**WHY:** Additive optional fields are forward-safe; removing required fields breaks readers.

**WORKED EXAMPLE:** v1→v2 add optional ok; remove required not compatible.

**HARD MODE:** Wipe; model avro-style rules; teach consumer-first deploy.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class Field:
    name: str
    required: bool


@dataclass(frozen=True)
class Schema:
    fields: tuple[Field, ...]

    def names(self) -> set[str]:
        return {f.name for f in self.fields}

    def required_names(self) -> set[str]:
        return {f.name for f in self.fields if f.required}


def compatible(reader: Schema, writer: Schema) -> bool:
    """Reader can read writer data if all reader-required fields exist in writer."""
    return reader.required_names() <= writer.names()
