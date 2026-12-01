"""Lab 05-01 — LRU cache

**WHY:** Hot keys stay; cold keys evacuate. Capacity without policy is a leak.

**WORKED EXAMPLE:** cap 2: a,b,c → a evicted; get(b) refreshes.

**HARD MODE:** Wipe; implement with OrderedDict; teach O(1) move-to-end.
"""
from __future__ import annotations

from collections import OrderedDict
from typing import Generic, Hashable, TypeVar

K = TypeVar("K", bound=Hashable)
V = TypeVar("V")


class LRUCache(Generic[K, V]):
    def __init__(self, capacity: int) -> None:
        self.capacity = capacity
        self._data: OrderedDict[K, V] = OrderedDict()

    def get(self, key: K) -> V | None:
        if key not in self._data:
            return None
        self._data.move_to_end(key)
        return self._data[key]

    def put(self, key: K, value: V) -> None:
        if key in self._data:
            self._data.move_to_end(key)
        self._data[key] = value
        if len(self._data) > self.capacity:
            self._data.popitem(last=False)
