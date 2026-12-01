"""Lab 04-01 — Ports & adapters

WHY: Domain stays pure. Ports are interfaces; adapters talk to the world.

WORKED EXAMPLE: OrderPort + InMemoryAdapter + HttpishAdapter facade.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from typing import Protocol


class OrderPort(Protocol):
    def create(self, sku: str, qty: int) -> str: ...
    def get_qty(self, order_id: str) -> int | None: ...


class InMemoryOrderAdapter:
    def __init__(self) -> None:
        self._data: dict[str, tuple[str, int]] = {}
        self._n = 0

    def create(self, sku: str, qty: int) -> str:
        self._n += 1
        oid = f"ord-{self._n}"
        self._data[oid] = (sku, qty)
        return oid

    def get_qty(self, order_id: str) -> int | None:
        row = self._data.get(order_id)
        return None if row is None else row[1]


class CreateOrderUseCase:
    def __init__(self, port: OrderPort) -> None:
        self.port = port

    def execute(self, sku: str, qty: int) -> str:
        if qty <= 0:
            raise ValueError("qty")
        return self.port.create(sku, qty)
