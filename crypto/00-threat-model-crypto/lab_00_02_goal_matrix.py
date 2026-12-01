"""Lab 00-02 — crypto goal matrix

WHY: Confidentiality ≠ authenticity. Pick primitives that match the goal.

WORKED EXAMPLE: map goals to primitive families (hash/MAC/AEAD/sign/KDF).

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from enum import Enum


class Goal(str, Enum):
    CONFIDENTIALITY = "confidentiality"
    INTEGRITY = "integrity"
    AUTHENTICITY = "authenticity"
    FRESHNESS = "freshness"
    KEY_STRETCHING = "key_stretching"


class PrimitiveFamily(str, Enum):
    HASH = "hash"
    MAC = "mac"
    AEAD = "aead"
    SIGNATURE = "signature"
    KDF = "kdf"
    RNG = "rng"


def primitives_for(goal: Goal) -> set[PrimitiveFamily]:
    return {
        Goal.CONFIDENTIALITY: {PrimitiveFamily.AEAD},
        Goal.INTEGRITY: {PrimitiveFamily.HASH, PrimitiveFamily.MAC, PrimitiveFamily.AEAD, PrimitiveFamily.SIGNATURE},
        Goal.AUTHENTICITY: {PrimitiveFamily.MAC, PrimitiveFamily.AEAD, PrimitiveFamily.SIGNATURE},
        Goal.FRESHNESS: {PrimitiveFamily.AEAD, PrimitiveFamily.MAC},  # with nonce/timestamp binding
        Goal.KEY_STRETCHING: {PrimitiveFamily.KDF},
    }[goal]


def recommend(goal: Goal) -> PrimitiveFamily:
    """Single preferred family for teaching defaults."""
    prefs = {
        Goal.CONFIDENTIALITY: PrimitiveFamily.AEAD,
        Goal.INTEGRITY: PrimitiveFamily.MAC,
        Goal.AUTHENTICITY: PrimitiveFamily.MAC,
        Goal.FRESHNESS: PrimitiveFamily.AEAD,
        Goal.KEY_STRETCHING: PrimitiveFamily.KDF,
    }
    return prefs[goal]
