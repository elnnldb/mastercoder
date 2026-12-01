"""Lab 00-01 — Definition of Done

WHY: "Done" without quality gates ships bugs. Codify DoD as checkable criteria.

WORKED EXAMPLE: unit tests, review, docs, observability — all must pass.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class DodCriterion:
    name: str
    required: bool


DEFAULT_DOD = [
    DodCriterion("unit_tests_green", True),
    DodCriterion("peer_review", True),
    DodCriterion("docs_updated", True),
    DodCriterion("metrics_or_logs", True),
    DodCriterion("changelog", False),
]


def is_done(satisfied: set[str], criteria: list[DodCriterion] | None = None) -> bool:
    criteria = criteria or DEFAULT_DOD
    return all(c.name in satisfied for c in criteria if c.required)


def missing(satisfied: set[str], criteria: list[DodCriterion] | None = None) -> list[str]:
    criteria = criteria or DEFAULT_DOD
    return [c.name for c in criteria if c.required and c.name not in satisfied]
