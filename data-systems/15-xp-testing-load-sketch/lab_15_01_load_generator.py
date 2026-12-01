"""Lab 15-01 — Simple load generator

**WHY:** Load tests are experiments — fixed N calls with timing beats vibes.

**WORKED EXAMPLE:** N=10 handler calls; returns latencies list length 10.

**HARD MODE:** Wipe; add concurrency; teach closed vs open model.
"""
from __future__ import annotations

import time
from typing import Callable


def run_load(n: int, handler: Callable[[], None], clock: Callable[[], float] | None = None) -> list[float]:
    clock = clock or time.perf_counter
    latencies: list[float] = []
    for _ in range(n):
        t0 = clock()
        handler()
        latencies.append(clock() - t0)
    return latencies
