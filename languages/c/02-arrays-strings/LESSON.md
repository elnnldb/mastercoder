# 02 — Arrays & Strings

Arrays are contiguous objects; in most expressions they **decay** to a pointer to
the first element. C strings are arrays of `char` ended by `\0`.

## Mental model

```
char buf[8] = "hi";   // 3 bytes used: 'h','i','\0' + 5 unused
strlen  → length excluding NUL
sizeof  → whole array size when buf is not decayed
```

## Rules that matter

1. `sizeof(array)` ≠ `sizeof(pointer)` after decay / as a function parameter.
2. Always track **length** and **capacity** for mutable buffers.
3. Prefer bounded APIs (`memcpy` with known n) over unbounded `strcpy`.


## Diagram

```text
array[N]: contiguous slots
  [0][1][2]...[N-1]   name decays → &a[0]
string: char s[] = "hi\0"
  'h' 'i' '\0'   strlen stops at NUL
```

## Labs

- `02-01` — Arrays & decay
- `02-02` — C strings & buffers

## Checkpoint

1. Why is `sizeof(a)` wrong inside `void f(int a[10])`?
2. What is the difference between `char *s` and `char s[]` as a parameter?
3. When is `strlen` unsafe on untrusted input?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
