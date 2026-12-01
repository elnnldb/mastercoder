"""Lab 06-02 — Cache-aside + invalidate

**WHY:** Cache-aside reads populate lazily; writes must invalidate or serve ghosts.

**WORKED EXAMPLE:** stale cache cleared on write; next read reloads store.

**HARD MODE:** Wipe; race invalidate vs fill; teach stampede after invalidation.
"""
from __future__ import annotations

from typing import Generic, Hashable, TypeVar

K = TypeVar("K", bound=Hashable)
V = TypeVar("V")


class CacheAside(Generic[K, V]):
    def __init__(self) -> None:
        self.store: dict[K, V] = {}
        self.cache: dict[K, V] = {}
        self.loads = 0

    def get(self, key: K) -> V | None:
        if key in self.cache:
            return self.cache[key]
        if key not in self.store:
            return None
        self.loads += 1
        self.cache[key] = self.store[key]
        return self.cache[key]

    def write(self, key: K, value: V) -> None:
        self.store[key] = value
        self.cache.pop(key, None)
