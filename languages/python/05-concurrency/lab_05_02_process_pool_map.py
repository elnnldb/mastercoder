"""Lab 05-02 — ProcessPoolExecutor patterns

**WHY:** CPU-bound work must leave the GIL. Picklability and chunksize
decide whether pools help or thrash.

**WORKED EXAMPLE:** parallel_square([1,2,3]) → [1,4,9].

**HARD MODE:** Add timeout + cancel futures; explain pickle failures.
"""
from __future__ import annotations
from concurrent.futures import ProcessPoolExecutor
from typing import Iterable


def _square(n: int) -> int:
    return n * n


def parallel_square(nums: Iterable[int], workers: int = 2) -> list[int]:
    items = list(nums)
    if not items:
        return []
    with ProcessPoolExecutor(max_workers=workers) as pool:
        return list(pool.map(_square, items))
