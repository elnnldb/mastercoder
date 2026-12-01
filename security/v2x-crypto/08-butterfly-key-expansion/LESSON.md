# 08 — SCMS butterfly key expansion

```
  caterpillar / linkage seed
           |
        HKDF-expand(i)  --->  [k0, k1, ..., kn]  (batch)
```

Expand opaque seeds into a pseudonym batch. **No** linkage attack labs.
