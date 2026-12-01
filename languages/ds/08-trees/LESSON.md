# 08 — Trees & BST

Binary trees: recursive structure + stack/queue traversals. BST: inorder is sorted. Hierarchy bugs (permissions, org charts, UI trees) and interview BST validation both fail when you only check local parent–child order instead of global bounds.

## Core

- Pre/in/post + level order
- Validate BST (bounds, not only local)
- Lowest common ancestor
- Height / balanced check
- Serialize / deserialize

Rust: `Option<Box<TreeNode>>` or arena `Vec` with indices for graphs of trees.

## Diagram

```text
        4
       / \
      2   6
     / \ / \
    1  3 5  7

Traversals:
  pre : 4 2 1 3 6 5 7
  in  : 1 2 3 4 5 6 7   ← BST sorted
  post: 1 3 2 5 7 6 4
  BFS : 4 | 2 6 | 1 3 5 7

BST validate (bounds):
  node in (lo, hi); left ⊂ (lo, node); right ⊂ (node, hi)

LCA(p,q): first node with p,q in different subtrees (or self)
```

## Labs

- `lab_08_01_traversals` — pre/in/post + level order
- `lab_08_02_bst` — validate & insert
- `lab_08_03_lca` — LCA without assuming BST

```bash
cargo lab 08-01
```

## Checkpoint

1. Why is local “left < node < right” insufficient to validate a BST?
2. Which traversal yields sorted keys on a BST?
3. How does recursive LCA return when only one of p/q is found below?
4. Arena indices vs `Box` — when does each win in Rust?
5. Level-order with null placeholders: what does it enable?

## Standards

**PRIMARY:** CLRS (*Introduction to Algorithms*) + [IEEE 754](https://standards.ieee.org/ieee/754/6210/) for numeric/FP labs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
