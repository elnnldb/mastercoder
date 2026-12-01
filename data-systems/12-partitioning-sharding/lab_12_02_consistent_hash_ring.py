"""Lab 12-02 — Consistent hash ring

**WHY:** Consistent hashing moves only a slice of keys when nodes join/leave.

**WORKED EXAMPLE:** add nodes; key owner stable until ring changes near it.

**HARD MODE:** Wipe; add virtual nodes; teach load balance.
"""
from __future__ import annotations

import hashlib


def _h(s: str) -> int:
    return int(hashlib.md5(s.encode()).hexdigest(), 16)


class HashRing:
    def __init__(self) -> None:
        self._ring: dict[int, str] = {}

    def add_node(self, node: str) -> None:
        self._ring[_h(node)] = node

    def remove_node(self, node: str) -> None:
        self._ring.pop(_h(node), None)

    def owner(self, key: str) -> str:
        if not self._ring:
            raise RuntimeError("empty ring")
        hk = _h(key)
        for point in sorted(self._ring):
            if hk <= point:
                return self._ring[point]
        return self._ring[min(self._ring)]
