# 05 — Collections & Iterators

`Vec` / `HashMap` are the default tools. Iterators are the default **pipelines**.

## Mental model

```
IntoIterator → Iterator → adapters (lazy) → consumer (collect / fold / sum)
```

Adapters don’t allocate until consumed. `collect` is the usual sink; pick the target type (`Vec`, `BTreeSet`, `Result<Vec<_>, _>`).

## Expert habits

- Prefer `entry` API over get/insert races on HashMap.
- Implement `Iterator` for custom sequences; implement `IntoIterator` for owning containers.
- Know `size_hint` matters for `collect` capacity.


## Diagram

```text
Vec/HashMap/... ──▶ .iter()/.into_iter()
  Adapter: map/filter/flat_map
  Consumer: collect/fold/for_each
```

## Labs

- `05-01` — frequencies + capacity
- `05-02` — adapter pipelines
- `05-03` — custom `Countdown` iterator
- `05-04` — `FromIterator` / join

## Checkpoint

1. Why is `filter().map().collect()` often better than a manual loop for clarity?
2. When should you **not** use iterators (hot SIMD / index math)?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
