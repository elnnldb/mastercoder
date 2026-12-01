"""Lab 12-01 — Hash partitioning

**WHY:** Hash keys to shards for even load — resharding is the pain.

**WORKED EXAMPLE:** key maps stably to shard index.

**HARD MODE:** Wipe; show hot keys; teach composite partition keys.
"""
from __future__ import annotations

def shard_for(key: str, n_shards: int) -> int:
    if n_shards < 1:
        raise ValueError("n_shards")
    return hash(key) % n_shards


class HashPartitioner:
    def __init__(self, n_shards: int) -> None:
        self.n_shards = n_shards
        self.shards: list[dict[str, str]] = [{} for _ in range(n_shards)]

    def put(self, key: str, value: str) -> int:
        i = shard_for(key, self.n_shards)
        self.shards[i][key] = value
        return i

    def get(self, key: str) -> str | None:
        return self.shards[shard_for(key, self.n_shards)].get(key)
