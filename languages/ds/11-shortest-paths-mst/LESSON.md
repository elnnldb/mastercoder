# 11 — Shortest Paths & MST

Pick the wrong shortest-path algo (Dijkstra on negative edges; Bellman–Ford when BFS would do) and you either loop forever, miss cheaper routes, or waste O(VE). MST mistakes show up in network design interviews and cluster wiring costs.

| Algo | Weights | Neg cycles | Complexity |
|------|---------|------------|------------|
| BFS | uniform | n/a | O(V+E) |
| Dijkstra | non-neg | no | O((V+E) log V) |
| Bellman-Ford | any | detects | O(VE) |
| Kruskal+UF | MST | — | O(E log E) |

Union-Find: path compression + union by rank → almost O(1) per op.

## Diagram

```text
Dijkstra (non-neg):
  dist[] = ∞; dist[s]=0
  pq: (0,s)
  pop u; for each (u,v,w):
    if dist[u]+w < dist[v]: relax, push

Bellman–Ford:
  |V|-1 rounds of relax-all-edges
  one more success ⇒ negative cycle

Kruskal + UF:
  sort edges by weight
  for e=(u,v): if find(u)!=find(v): union; take e
  forest → tree when |V|-1 edges

UF: parent[] with path compression
  a → b → c → c   after find(a)
```

## Labs

- `lab_11_01_dijkstra` — non-negative shortest paths
- `lab_11_02_bellman_ford` — negatives + cycle detect
- `lab_11_03_union_find_mst` — Kruskal-style MST

```bash
cargo lab 11-01
```

## Checkpoint

1. Why does Dijkstra fail with negative edge weights?
2. How does an extra Bellman–Ford round detect a negative cycle?
3. Kruskal: what UF query decides whether an edge is safe?
4. When is Prim preferable to Kruskal?
5. Path compression vs union-by-rank — what does each optimize?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
