"""Lab 11-02 — Pinned vs pageable sketch

WHY: Pageable needs an extra staging copy; pinned can DMA directly.

WORKED EXAMPLE: effective_bw_pageable < pinned by staging factor.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations


def effective_bandwidth(peak_bps: float, *, pinned: bool, staging_factor: float = 0.5) -> float:
    if peak_bps <= 0:
        raise ValueError("peak")
    return peak_bps if pinned else peak_bps * staging_factor


def faster_choice(nbytes: int, peak: float) -> str:
    t_pin = nbytes / effective_bandwidth(peak, pinned=True)
    t_page = nbytes / effective_bandwidth(peak, pinned=False)
    return "pinned" if t_pin <= t_page else "pageable"
