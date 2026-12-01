# 14 — CMake & Toolchain (expert floor)

Know your standard, feature-test macros, and warning hygiene.

## Mental model

```
-std=c++20 → __cplusplus / __cpp_lib_*
[[nodiscard]] + static_assert → catch misuse early
CMake: cxx_std_20, -Wall -Wextra, optional sanitizers
```


## Diagram

```text
CMakeLists ──▶ configure ──▶ generate ──▶ build
  toolchain file · presets · sanitizers · install
```

## Labs

- `14-01` — Feature detection helpers
- `14-02` — Warning / assert hygiene

```bash
make lab LAB=14-01
# cmake -S . -B build && cmake --build build && ctest --test-dir build
```

## Checkpoint

1. What does `__cplusplus >= 202002L` mean on your compiler?
2. Why `[[nodiscard]]` on parse helpers?
3. Which sanitizers would you enable in CI (ASan/UBSan/TSan)?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
