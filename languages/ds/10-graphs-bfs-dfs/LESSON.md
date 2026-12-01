# 10 — Graphs BFS/DFS

Model first: directed? weighted? implicit grid? Wrong model (treating directed as undirected, or DFS for unweighted shortest path) ships incorrect routing / dependency order; interviews start with “how do you represent it?”

## Toolkit

- Adj list `Vec<Vec<usize>>`
- BFS shortest unweighted path
- DFS components / cycle detect
- Kahn topological sort
- Bipartite coloring

Complexity: O(V+E) for both traversals.

## Diagram

```text
Adj list:
  0: 1, 2
  1: 2
  2: 3
  3: —

BFS layers (unweighted dist):
  0 → {1,2} → {3}
  dist: 0=0, 1=1, 2=1, 3=2

Topo (Kahn):
  indegree[]; queue zeros; emit; decrement neighbors
  leftover indegree > 0 ⇒ cycle

Bipartite:
  color 0/1; conflict on same-color edge ⇒ not bipartite
```

## Labs

- `lab_10_01_components` — connected components
- `lab_10_02_topo` — Kahn topological order
- `lab_10_03_bipartite` — 2-coloring check

```bash
cargo lab 10-01
```

## Checkpoint

1. When is BFS the right shortest-path algorithm?
2. How does Kahn detect a cycle in a digraph?
3. Directed vs undirected: what changes in “components”?
4. Bipartite: why does a conflict edge prove odd cycle?
5. Adj matrix vs adj list — when does each win?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
