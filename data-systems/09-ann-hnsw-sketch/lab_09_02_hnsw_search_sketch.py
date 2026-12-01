"""Lab 09-02 — Greedy graph search sketch

**WHY:** HNSW search is multi-layer greedy walk — this is the 1-layer teaching core.

**WORKED EXAMPLE:** start at far node; walk to nearer neighbors until local optimum.

**HARD MODE:** Wipe; add beam search (ef); teach approx recall tradeoffs.
"""
from __future__ import annotations

from lab_09_01_graph_neighbors import KnnGraph, dist


def greedy_search(graph: KnnGraph, query: list[float], entry: str) -> str:
    current = entry
    while True:
        best = current
        best_d = dist(query, graph.points[current])
        for nid in graph.neighbors.get(current, []):
            d = dist(query, graph.points[nid])
            if d < best_d:
                best, best_d = nid, d
        if best == current:
            return current
        current = best
