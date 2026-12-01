"""Lab 05-01 — Money value object

WHY: Floats for money are bugs. Immutable VO with currency + integer cents.

WORKED EXAMPLE: 10.00 USD + 2.50 USD = 12.50; currency mismatch raises.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class Money:
    cents: int
    currency: str

    def __post_init__(self) -> None:
        if self.cents < 0:
            raise ValueError("negative")
        if len(self.currency) != 3:
            raise ValueError("currency")

    def add(self, other: "Money") -> "Money":
        if self.currency != other.currency:
            raise ValueError("currency mismatch")
        return Money(self.cents + other.cents, self.currency)

    def format(self) -> str:
        return f"{self.cents / 100:.2f} {self.currency}"
