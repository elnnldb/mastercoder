"""Lab 00-02 — Throughput & Little's law sketch

**WHY:** Capacity planning fails when concurrency and latency are ignored. L ≈ λ · W.

**WORKED EXAMPLE:** λ=100 rps, W=0.05s → L≈5; capacity ok if L ≤ concurrency budget.

**HARD MODE:** Wipe; derive L from measured rate and latency; explain saturation.
"""
from __future__ import annotations

def littles_law(arrival_rate: float, avg_latency_s: float) -> float:
    """In-system concurrency L ≈ λ · W."""
    if arrival_rate < 0 or avg_latency_s < 0:
        raise ValueError("negative inputs")
    return arrival_rate * avg_latency_s


def fits_capacity(*, arrival_rate: float, avg_latency_s: float, max_inflight: int) -> bool:
    return littles_law(arrival_rate, avg_latency_s) <= max_inflight
