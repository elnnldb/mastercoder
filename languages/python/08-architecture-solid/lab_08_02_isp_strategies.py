"""Lab 08-02 — ISP + strategy registry

**WHY:** Fat interfaces force dummy methods. Narrow strategies + registry
keep OCP without god objects.

**WORKED EXAMPLE:** PricingStrategy registry: flat / percent.

**HARD MODE:** Add composed strategy; refuse god interface.
"""
from __future__ import annotations
from typing import Protocol, ClassVar


class PricingStrategy(Protocol):
    def price(self, base_cents: int) -> int: ...


class FlatFee:
    def __init__(self, fee: int) -> None:
        self.fee = fee

    def price(self, base_cents: int) -> int:
        return base_cents + self.fee


class PercentFee:
    def __init__(self, bps: int) -> None:
        self.bps = bps

    def price(self, base_cents: int) -> int:
        return base_cents + (base_cents * self.bps) // 10_000


class PricingRegistry:
    _strategies: ClassVar[dict[str, PricingStrategy]] = {}

    @classmethod
    def register(cls, name: str, strategy: PricingStrategy) -> None:
        cls._strategies[name] = strategy

    @classmethod
    def price(cls, name: str, base_cents: int) -> int:
        return cls._strategies[name].price(base_cents)
