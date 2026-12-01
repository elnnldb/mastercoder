# C++ — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| 00–08 Language | [ISO/IEC 14882](https://isocpp.org/std/the-standard) (C++20 working draft mirrors: [N4868](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2020/n4868.pdf)) | Prefer C++20 for this track; check compiler `-std=` |
| Track-wide style | [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines) | ES, R, CP, E, I rules — not ISO but authoritative guidance |
| 01 RAII / ownership | Core Guidelines R.* / I.*; ISO lifetime rules | Prefer `unique_ptr`/`shared_ptr` over raw owning pointers |
| 03 Templates | ISO § templates; [cppreference](https://en.cppreference.com/) as digest | Instantiation / SFINAE / concepts (C++20) |
| 04 STL / 11 ranges | ISO library clauses; [Ranges (C++20)](https://en.cppreference.com/w/cpp/ranges) | Complexity guarantees are normative |
| 06 Exceptions | ISO exception handling; Core Guidelines E.* | Exception safety levels |
| 07 Concurrency | ISO thread support library; [C++ memory model](https://en.cppreference.com/w/cpp/atomic/memory_order) | Happens-before, atomics |
| 08 Move | ISO value categories / special members | Rule of zero/five |
| 14 CMake | [CMake docs](https://cmake.org/documentation/) | Build system |
| 15 Security | [CERT C++](https://wiki.sei.cmu.edu/confluence/pages/viewpage.action?pageId=88046682); Core Guidelines | Lifetime, bounds, type safety |
| 17 stop_token | C++20 `<stop_token>` | Cooperative cancellation |
| Evolution | [ISO C++ papers / WG21](https://isocpp.org/std/status) | How features enter the standard |
| Numeric | [IEEE 754](https://standards.ieee.org/ieee/754/6210/) | Floating types |

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
