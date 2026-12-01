"""Lab 10-01 — Coalesced access sketch

WHY: Warp loads coalesce when threads hit consecutive addresses.

WORKED EXAMPLE: stride-1 → 1 transaction; stride-32 → many.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

WARP = 32
SEGMENT = 128  # bytes teaching segment


def transactions_for_warp(base: int, stride: int, elem_size: int = 4) -> int:
    """Count unique SEGMENT-aligned segments touched by a warp."""
    segs: set[int] = set()
    for lane in range(WARP):
        addr = base + lane * stride * elem_size
        segs.add(addr // SEGMENT)
    return len(segs)
