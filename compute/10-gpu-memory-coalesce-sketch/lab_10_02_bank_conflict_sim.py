"""Lab 10-02 — Shared-memory bank conflict sim

WHY: Same bank + different addresses ⇒ serialized shared loads.

WORKED EXAMPLE: 32 banks; conflict degree = max lanes per bank.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from collections import Counter

BANKS = 32


def bank_of(index: int) -> int:
    return index % BANKS


def conflict_degree(indices: list[int]) -> int:
    counts = Counter(bank_of(i) for i in indices)
    return max(counts.values()) if counts else 0
