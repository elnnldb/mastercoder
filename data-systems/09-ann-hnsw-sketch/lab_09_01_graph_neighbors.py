"""Lab 09-01 — K-NN graph sketch

**WHY:** Graph ANN stores neighbor links — search walks edges instead of all points.

**WORKED EXAMPLE:** build graph of 3 points; neighbors of origin include closest.

**HARD MODE:** Wipe; vary M; teach connectivity vs memory.
"""
from __future__ import annotations

import math
from typing import Sequence


def dist(a: Sequence[float], b: Sequence[float]) -> float:
    return math.sqrt(sum((x - y) ** 2 for x, y in zip(a, b)))


class KnnGraph:
    def __init__(self, m: int = 2) -> None:
        self.m = m
        self.points: dict[str, list[float]] = {}
        self.neighbors: dict[str, list[str]] = {}

    def add(self, doc_id: str, vec: Sequence[float]) -> None:
        self.points[doc_id] = list(vec)
        # rebuild naive edges for teaching clarity
        for pid in self.points:
            others = [oid for oid in self.points if oid != pid]
            others.sort(key=lambda oid: dist(self.points[pid], self.points[oid]))
            self.neighbors[pid] = others[: self.m]
