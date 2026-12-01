"""Lab 04-01 — Ring time-series buffer

**WHY:** Fixed rings keep recent samples without unbounded growth — OT telemetry staple.

**WORKED EXAMPLE:** capacity 3; 4th overwrites oldest.

**HARD MODE:** Wipe; add time index; teach aliasing.
"""
from __future__ import annotations

from collections import deque
from typing import Deque, Tuple


class RingTs:
    def __init__(self, capacity: int) -> None:
        self._q: Deque[Tuple[int, float]] = deque(maxlen=capacity)

    def add(self, ts: int, value: float) -> None:
        self._q.append((ts, value))

    def values(self) -> list[float]:
        return [v for _, v in self._q]

    def __len__(self) -> int:
        return len(self._q)
