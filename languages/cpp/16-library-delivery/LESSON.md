# 16 — Library Delivery (expert floor)

Minimal public surface + semver discipline are part of the product.

## Mental model

```
mc::csv public → detail::join private
major bump on break; minor on additive; patch on fix
ABI: layout/calling convention — version shared libs deliberately
```


## Diagram

```text
src ──▶ build ──▶ package ──▶ registry
                 │         │
              version    API surface
              semver     (public vs internal)
```

## Labs

- `16-01` — Minimal public surface
- `16-02` — Semver / ABI notes

```bash
make lab LAB=16-01
```

## Checkpoint

1. What belongs in `detail::` vs the public namespace?
2. Is adding an overload a minor or major for C++ API users?
3. Why can a “private” inline in a public header still be ABI-visible?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
