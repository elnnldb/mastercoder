"""Lab 10-01 — Micro-batch window

**WHY:** Micro-batches trade latency for throughput — windows group events.

**WORKED EXAMPLE:** events at t=0,1,2 with size 2 → batches [[e0,e1],[e2]].

**HARD MODE:** Wipe; add time windows; teach watermarking.
"""
from __future__ import annotations

from typing import Generic, TypeVar

T = TypeVar("T")


def microbatch(events: list[T], size: int) -> list[list[T]]:
    if size < 1:
        raise ValueError("size")
    return [events[i : i + size] for i in range(0, len(events), size)]
