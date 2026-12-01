# Zig — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| 00–05 Language | [Zig Language Reference](https://ziglang.org/documentation/master/) | Living language spec for the pinned toolchain version |
| 00 Comptime | Language Reference — compile-time execution / `comptime` | Distinctive Zig semantics |
| 01 Allocators | Language Reference + std `mem.Allocator` docs | Explicit allocation culture |
| 02 Error unions | Language Reference — error sets / `try` / `catch` | |
| 06 Build | [Zig build system](https://ziglang.org/learn/build-system/) (`build.zig`) | Official build model |
| 11 Security | Language safety goals in docs; undefined behavior rules in Language Reference | Prefer Debug/ReleaseSafe while learning |
| 12 Delivery | [zig package documentation](https://github.com/ziglang/zig/wiki/Package-Management) (evolving); SemVer conventions | Package story still maturing — pin versions |
| C interop | Language Reference — C ABI / `@cImport` | Matches platform C ABI |
| Track-wide | Match docs to **exact** `zig version` used in labs | Master branch docs may ahead of release |
| Numeric | [IEEE 754](https://standards.ieee.org/ieee/754/6210/) | Float formats |

**PRIMARY:** [Zig Language Reference](https://ziglang.org/documentation/master/) (version-pin to your toolchain).
