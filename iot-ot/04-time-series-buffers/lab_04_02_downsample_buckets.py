"""Lab 04-02 — Downsample into buckets

**WHY:** Downsampling trades resolution for retention — avg/min/max per bucket.

**WORKED EXAMPLE:** points in 10s buckets → one avg each.

**HARD MODE:** Wipe; add max/min; teach antifragile retention tiers.
"""
from __future__ import annotations

from collections import defaultdict


def downsample_avg(points: list[tuple[int, float]], bucket_s: int) -> list[tuple[int, float]]:
    buckets: dict[int, list[float]] = defaultdict(list)
    for ts, v in points:
        buckets[(ts // bucket_s) * bucket_s].append(v)
    return [(b, sum(vs) / len(vs)) for b, vs in sorted(buckets.items())]
