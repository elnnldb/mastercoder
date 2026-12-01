"""Lab 09-02 — Block / grid mapping

WHY: global_id = block_id * block_dim + thread_id. Cover N elements.

WORKED EXAMPLE: N=1000, block=256 → 4 blocks.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

import math


def blocks_needed(n: int, block_dim: int) -> int:
    if block_dim <= 0:
        raise ValueError("block_dim")
    return math.ceil(n / block_dim)


def global_id(block_id: int, thread_id: int, block_dim: int) -> int:
    return block_id * block_dim + thread_id


def in_range(gid: int, n: int) -> bool:
    return 0 <= gid < n
