"""Lab 10-02 — Streaming aggregator

**WHY:** Streaming updates running state per event — no full recompute.

**WORKED EXAMPLE:** sum/count/avg after sequence; reset clears.

**HARD MODE:** Wipe; add tumbling window emit; teach exactly-once state.
"""
from __future__ import annotations

class StreamingAvg:
    def __init__(self) -> None:
        self.count = 0
        self.total = 0.0

    def add(self, x: float) -> float:
        self.count += 1
        self.total += x
        return self.avg

    @property
    def avg(self) -> float:
        return self.total / self.count if self.count else 0.0

    def reset(self) -> None:
        self.count = 0
        self.total = 0.0
