# 05 — Recursion & Backtracking

Explore → choose → recurse → undo. Prune early. Watch stack depth. Constraint search without pruning melts CPUs (schedulers, N-Queens-scale config); interviews expect you to name the state and the undo.

## Templates

- Subsets / combinations
- Permutations
- N-Queens / sudoku-style constraints
- Maze pathfinding DFS

## Diagram

```text
Subsets of [1,2,3] (decision tree):
              []
        /include 1\ skip
      [1]          []
     / \          / \
  [1,2] [1]    [2]  []
   … prune by index i; never revisit < i

Backtrack frame:
  choose x → path.push(x)
  recurse(i+1)
  path.pop()          ← undo

N-Queens prune:
  cols[c], diag1[r-c], diag2[r+c] occupied?
```

## Labs

- `lab_05_01_subsets` — power set via choose/skip
- `lab_05_02_permutations` — swap / used[] orderings
- `lab_05_03_n_queens` — count solutions with pruning

```bash
cargo lab 05-01
```

## Rust notes

- Prefer iterative when depth ≈ n large (stack overflow)
- Clone carefully; undo mutations instead of cloning trees of state

## Checkpoint

1. What must you undo after each recursive call returns?
2. Subsets vs permutations: how does the decision set differ?
3. Which N-Queens checks prune before placing a queen?
4. When is iterative DFS safer than recursion in Rust?
5. Why does pruning change asymptotics in practice even if worst-case stays exponential?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
