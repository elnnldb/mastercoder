"""Lab 06-01 — Typed data descriptor

**WHY:** Descriptors power @property, ORM columns, and validated fields.
Getting __set_name__/data vs non-data wrong causes subtle bugs.

**WORKED EXAMPLE:** PositiveInt rejects negatives; stores per-instance.

**HARD MODE:** Implement lazy CachedProperty descriptor.
"""
from __future__ import annotations


class PositiveInt:
    def __set_name__(self, owner: type, name: str) -> None:
        self.public_name = name
        self.private_name = f"_{name}"

    def __get__(self, obj, objtype=None):
        if obj is None:
            return self
        return getattr(obj, self.private_name)

    def __set__(self, obj, value: int) -> None:
        if not isinstance(value, int) or isinstance(value, bool):
            raise TypeError(f"{self.public_name} must be int")
        if value < 0:
            raise ValueError(f"{self.public_name} must be >= 0")
        setattr(obj, self.private_name, value)


class Product:
    qty = PositiveInt()
    price_cents = PositiveInt()

    def __init__(self, qty: int, price_cents: int) -> None:
        self.qty = qty
        self.price_cents = price_cents

    def total_cents(self) -> int:
        return self.qty * self.price_cents
