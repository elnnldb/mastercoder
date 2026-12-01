"""Lab 02-02 — Cycle detect

WHY: Cyclic deps freeze refactoring. DFS detects strongly coupled modules.

WORKED EXAMPLE: a→b→c→a is a cycle; a→b→c is DAG.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from collections import defaultdict


def has_cycle(edges: dict[str, list[str]]) -> bool:
    graph: dict[str, list[str]] = defaultdict(list)
    nodes: set[str] = set(edges.keys())
    for s, ds in edges.items():
        for d in ds:
            graph[s].append(d)
            nodes.add(d)

    WHITE, GRAY, BLACK = 0, 1, 2
    color = {n: WHITE for n in nodes}

    def dfs(u: str) -> bool:
        color[u] = GRAY
        for v in graph[u]:
            if color[v] == GRAY:
                return True
            if color[v] == WHITE and dfs(v):
                return True
        color[u] = BLACK
        return False

    return any(color[n] == WHITE and dfs(n) for n in nodes)


def topological_hint(edges: dict[str, list[str]]) -> list[str] | None:
    if has_cycle(edges):
        return None
    graph: dict[str, list[str]] = defaultdict(list)
    indeg: dict[str, int] = defaultdict(int)
    nodes: set[str] = set()
    for s, ds in edges.items():
        nodes.add(s)
        for d in ds:
            graph[s].append(d)
            indeg[d] += 1
            nodes.add(d)
    for n in nodes:
        indeg.setdefault(n, 0)
    q = sorted(n for n in nodes if indeg[n] == 0)
    out: list[str] = []
    while q:
        u = q.pop(0)
        out.append(u)
        for v in graph[u]:
            indeg[v] -= 1
            if indeg[v] == 0:
                q.append(v)
                q.sort()
    return out
