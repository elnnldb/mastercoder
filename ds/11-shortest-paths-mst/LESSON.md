# 11 — Shortest Paths & MST

| Algo | Weights | Neg cycles | Complexity |
|------|---------|------------|------------|
| BFS | uniform | n/a | O(V+E) |
| Dijkstra | non-neg | no | O((V+E) log V) |
| Bellman-Ford | any | detects | O(VE) |
| Kruskal+UF | MST | — | O(E log E) |

Union-Find: path compression + union by rank → almost O(1) per op.

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
