"""Lab 05-02 — Order aggregate

WHY: Aggregates enforce invariants. Lines mutate only through the root.

WORKED EXAMPLE: Order.add_line; cannot add after submit.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from enum import Enum

from lab_05_01_money_vo import Money


class OrderStatus(str, Enum):
    DRAFT = "draft"
    SUBMITTED = "submitted"


@dataclass
class Line:
    sku: str
    qty: int
    unit: Money


@dataclass
class Order:
    order_id: str
    status: OrderStatus = OrderStatus.DRAFT
    lines: list[Line] = field(default_factory=list)

    def add_line(self, sku: str, qty: int, unit: Money) -> None:
        if self.status != OrderStatus.DRAFT:
            raise RuntimeError("immutable after submit")
        if qty <= 0:
            raise ValueError("qty")
        self.lines.append(Line(sku, qty, unit))

    def total(self) -> Money:
        if not self.lines:
            return Money(0, "USD")
        cur = self.lines[0].unit.currency
        total = Money(0, cur)
        for ln in self.lines:
            total = total.add(Money(ln.unit.cents * ln.qty, ln.unit.currency))
        return total

    def submit(self) -> None:
        if not self.lines:
            raise RuntimeError("empty")
        self.status = OrderStatus.SUBMITTED
