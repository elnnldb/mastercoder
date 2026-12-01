"""Lab 03-01 — SRP order service

WHY: God services mix pricing, persistence, and email. Split by reason-to-change.

WORKED EXAMPLE: OrderPricing vs OrderRepository vs OrderNotifier.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass
class OrderLine:
    sku: str
    qty: int
    unit_cents: int


class OrderPricing:
    def total_cents(self, lines: list[OrderLine]) -> int:
        return sum(l.qty * l.unit_cents for l in lines)


class OrderRepository:
    def __init__(self) -> None:
        self._store: dict[str, list[OrderLine]] = {}

    def save(self, order_id: str, lines: list[OrderLine]) -> None:
        self._store[order_id] = list(lines)

    def get(self, order_id: str) -> list[OrderLine] | None:
        return self._store.get(order_id)


class OrderService:
    """Orchestrates; does not own pricing math or storage details."""

    def __init__(self, pricing: OrderPricing, repo: OrderRepository) -> None:
        self.pricing = pricing
        self.repo = repo

    def place(self, order_id: str, lines: list[OrderLine]) -> int:
        total = self.pricing.total_cents(lines)
        self.repo.save(order_id, lines)
        return total
