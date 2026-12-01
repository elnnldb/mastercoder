"""Lab 09-01 — Warp execution sim

WHY: GPUs schedule warps (e.g. 32 threads). Divergence serializes lanes.

WORKED EXAMPLE: half of warp diverges → 2 lockstep passes.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

WARP = 32
FULL = (1 << WARP) - 1


def active_lanes(mask: int) -> int:
    return bin(mask & FULL).count("1")


def divergent_passes(then_mask: int) -> int:
    then_mask &= FULL
    else_mask = FULL ^ then_mask
    passes = 0
    if then_mask:
        passes += 1
    if else_mask:
        passes += 1
    return passes
