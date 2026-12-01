# CMake layout sketch

```bash
cmake -S . -B build
cmake --build build
ctest --test-dir build
```

Optional — not required for `make test` in the curriculum root.
The runnable lab `15-02` encodes the same library/app split without needing cmake installed.
