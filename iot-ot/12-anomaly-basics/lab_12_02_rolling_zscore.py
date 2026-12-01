"""Lab 12-02 — Rolling z-score anomaly

**WHY:** Z-scores flag deviations vs recent baseline — simple OT anomaly detector.

**WORKED EXAMPLE:** stable series then spike → |z| high.

**HARD MODE:** Wipe; add EWMA; teach seasonality limits.
"""
from __future__ import annotations

import math
from collections import deque


class RollingZ:
    def __init__(self, window: int) -> None:
        self.window = window
        self._vals: deque[float] = deque(maxlen=window)

    def update(self, x: float) -> float:
        if len(self._vals) < 2:
            self._vals.append(x)
            return 0.0
        mean = sum(self._vals) / len(self._vals)
        var = sum((v - mean) ** 2 for v in self._vals) / len(self._vals)
        std = math.sqrt(var) or 1e-9
        z = (x - mean) / std
        self._vals.append(x)
        return z
