"""Lab 05-02 — TTL + singleflight stampede guard

**WHY:** TTL expiry stampede thunders the origin. Singleflight collapses reloaders.

**WORKED EXAMPLE:** two concurrent loads for same key → loader called once.

**HARD MODE:** Wipe; add soft TTL / early refresh; teach probabilistic early expire.
"""
from __future__ import annotations

import time
from typing import Callable, Generic, Hashable, TypeVar

K = TypeVar("K", bound=Hashable)
V = TypeVar("V")


class TtlSingleflight(Generic[K, V]):
    def __init__(self, ttl_s: float, clock: Callable[[], float] | None = None) -> None:
        self.ttl_s = ttl_s
        self._clock = clock or time.monotonic
        self._store: dict[K, tuple[V, float]] = {}
        self._inflight: set[K] = set()
        self.loads = 0

    def get_or_load(self, key: K, loader: Callable[[], V]) -> V:
        now = self._clock()
        hit = self._store.get(key)
        if hit is not None and hit[1] > now:
            return hit[0]
        if key in self._inflight:
            # Waiter sees stale or blocks; here we re-check after "joining"
            hit = self._store.get(key)
            if hit is not None:
                return hit[0]
        self._inflight.add(key)
        try:
            self.loads += 1
            value = loader()
            self._store[key] = (value, now + self.ttl_s)
            return value
        finally:
            self._inflight.discard(key)
