"""Lab 04-02 — Use-case flow

WHY: Use cases orchestrate ports; they do not embed SQL or HTTP.

WORKED EXAMPLE: PlaceOrder → inventory reserve → persist → emit event stub.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass, field


@dataclass
class InventoryPort:
    stock: dict[str, int] = field(default_factory=dict)

    def reserve(self, sku: str, qty: int) -> bool:
        if self.stock.get(sku, 0) < qty:
            return False
        self.stock[sku] -= qty
        return True


@dataclass
class OrderStore:
    rows: dict[str, dict] = field(default_factory=dict)

    def save(self, order_id: str, sku: str, qty: int) -> None:
        self.rows[order_id] = {"sku": sku, "qty": qty}


@dataclass
class EventLog:
    events: list[str] = field(default_factory=list)

    def emit(self, name: str) -> None:
        self.events.append(name)


class PlaceOrder:
    def __init__(self, inv: InventoryPort, store: OrderStore, events: EventLog) -> None:
        self.inv = inv
        self.store = store
        self.events = events

    def run(self, order_id: str, sku: str, qty: int) -> bool:
        if not self.inv.reserve(sku, qty):
            return False
        self.store.save(order_id, sku, qty)
        self.events.emit("OrderPlaced")
        return True
