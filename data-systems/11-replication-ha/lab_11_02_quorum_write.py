"""Lab 11-02 — Quorum write sketch

**WHY:** Quorum: succeed when W nodes ack — tunable durability vs availability.

**WORKED EXAMPLE:** 3 nodes W=2; one down still commits; two down fails.

**HARD MODE:** Wipe; add R+W>N read repair; teach CAP tradeoffs.
"""
from __future__ import annotations

class QuorumCluster:
    def __init__(self, n: int, w: int) -> None:
        self.nodes: list[dict[str, str] | None] = [{} for _ in range(n)]
        self.w = w

    def kill(self, i: int) -> None:
        self.nodes[i] = None

    def write(self, key: str, value: str) -> bool:
        acks = 0
        for node in self.nodes:
            if node is not None:
                node[key] = value
                acks += 1
        return acks >= self.w
