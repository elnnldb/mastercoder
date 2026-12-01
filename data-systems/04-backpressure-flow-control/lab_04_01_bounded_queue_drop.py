"""Lab 04-01 — Bounded queue with drop-oldest

**WHY:** Unbounded buffers turn latency spikes into OOM. Bound + policy.

**WORKED EXAMPLE:** capacity 2; push 3 → drop oldest; len==2.

**HARD MODE:** Wipe; implement drop-newest; when is each policy right?
"""
from __future__ import annotations

from collections import deque
from typing import Generic, TypeVar

T = TypeVar("T")


class BoundedDropOldest(Generic[T]):
    def __init__(self, capacity: int) -> None:
        if capacity < 1:
            raise ValueError("capacity")
        self._q: deque[T] = deque()
        self.capacity = capacity
        self.dropped = 0

    def push(self, item: T) -> None:
        if len(self._q) >= self.capacity:
            self._q.popleft()
            self.dropped += 1
        self._q.append(item)

    def pop(self) -> T:
        return self._q.popleft()

    def __len__(self) -> int:
        return len(self._q)
