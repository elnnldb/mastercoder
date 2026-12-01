"""Lab 06-01 — Write-through cache

**WHY:** Write-through keeps cache and store aligned on every write — latency cost, consistency win.

**WORKED EXAMPLE:** put updates both; get hits cache after write.

**HARD MODE:** Wipe; contrast write-behind; name durability tradeoffs.
"""
from __future__ import annotations

from typing import Generic, Hashable, TypeVar

K = TypeVar("K", bound=Hashable)
V = TypeVar("V")


class WriteThrough(Generic[K, V]):
    def __init__(self) -> None:
        self.store: dict[K, V] = {}
        self.cache: dict[K, V] = {}

    def put(self, key: K, value: V) -> None:
        self.store[key] = value
        self.cache[key] = value

    def get(self, key: K) -> V | None:
        if key in self.cache:
            return self.cache[key]
        if key in self.store:
            self.cache[key] = self.store[key]
            return self.store[key]
        return None
