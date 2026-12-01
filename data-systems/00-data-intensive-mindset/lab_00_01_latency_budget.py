"""Lab 00-01 — Latency budget & percentiles

**WHY:** p50 looks fine while p99 burns the SLO. Percentiles beat averages.

**WORKED EXAMPLE:** samples [10,20,30,40,100] → p50=30, p99≈100; budget check fails when p99 > budget.

**HARD MODE:** Wipe; rebuild percentile estimator; teach why average hides tail latency.
"""
from __future__ import annotations

from typing import Sequence


def percentile(samples: Sequence[float], p: float) -> float:
    """Nearest-rank percentile (ceil). p in [0, 100]."""
    import math

    if not samples:
        raise ValueError("empty samples")
    if not 0.0 <= p <= 100.0:
        raise ValueError("p out of range")
    xs = sorted(float(x) for x in samples)
    if p == 0:
        return xs[0]
    k = max(1, min(len(xs), math.ceil(p / 100.0 * len(xs))))
    return xs[k - 1]


def within_slo(samples: Sequence[float], *, p99_budget_ms: float) -> bool:
    return percentile(samples, 99) <= p99_budget_ms
