"""Lab 11-01 — PCIe transfer budget

WHY: H2D/D2H often dominate. Time = bytes / bandwidth + latency.

WORKED EXAMPLE: 256MiB @ 12 GB/s + 10µs latency.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations


def transfer_seconds(nbytes: int, bandwidth_bps: float, latency_s: float = 0.0) -> float:
    if bandwidth_bps <= 0:
        raise ValueError("bw")
    return latency_s + nbytes / bandwidth_bps


def overlaps_compute(transfer_s: float, compute_s: float) -> float:
    """Total when fully overlapped = max; else sum if serialized."""
    return max(transfer_s, compute_s)
