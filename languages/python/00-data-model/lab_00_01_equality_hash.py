"""Lab 00-01 — Equality, hashing, and identity

**WHY:** Broken __eq__/__hash__ contracts cause silent set/dict bugs and
identity-vs-equality confusion in caches and dedup pipelines.

**WORKED EXAMPLE:** Point(1,2) == Point(1,2); hash equal when equal;
mutable Money is unhashable; IdentityKey uses identity only.

**HARD MODE:** Wipe bodies; rebuild blind in 48h. Teach why mutable+hash is poison.
"""
from __future__ import annotations


class Point:
    """Immutable value type: equal by coordinates, hashable."""

    __slots__ = ("x", "y")

    def __init__(self, x: float, y: float) -> None:
        self.x = x
        self.y = y

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Point):
            return NotImplemented
        return self.x == other.x and self.y == other.y

    def __hash__(self) -> int:
        return hash((self.x, self.y))

    def __repr__(self) -> str:
        return f"Point({self.x!r}, {self.y!r})"


class Money:
    """Mutable money: equal by amount+currency, intentionally unhashable."""

    def __init__(self, amount: float, currency: str) -> None:
        self.amount = amount
        self.currency = currency

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Money):
            return NotImplemented
        return self.amount == other.amount and self.currency == other.currency

    __hash__ = None  # type: ignore[assignment]


class IdentityKey:
    """Wrapper that compares/hashes by identity (id), not value."""

    def __init__(self, payload: object) -> None:
        self.payload = payload

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, IdentityKey):
            return NotImplemented
        return self.payload is other.payload

    def __hash__(self) -> int:
        return id(self.payload)
