# Kotlin — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| 00–05 Language | [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) | Formal semantics (nullability, types, overload resolution) |
| Track-wide evolution | [KEEP](https://github.com/Kotlin/KEEP) (Kotlin Evolution and Enhancement Process) | Design docs / proposals |
| 02 Coroutines | [KEEP-0004 coroutines](https://github.com/Kotlin/KEEP/blob/master/proposals/coroutines.md); [kotlinx.coroutines guide](https://kotlinlang.org/docs/coroutines-guide.html) | Suspending functions, structured concurrency |
| 04 Variance | Kotlin spec — type system / variance | `in`/`out` / declaration-site variance |
| 05 DSL / inline | Kotlin spec — inline functions; [Kotlin coding conventions](https://kotlinlang.org/docs/coding-conventions.html) | Reified type parameters |
| 06 Multiplatform | [KMP docs](https://kotlinlang.org/docs/multiplatform.html) | expect/actual — platform overlays |
| 12 Gradle | [Gradle User Manual](https://docs.gradle.org/); Kotlin Gradle Plugin docs | Toolchain for real projects |
| 13 Security | OWASP mobile/web as applicable; Kotlin null-safety as baseline | Language helps; not a substitute for threat modeling |
| 14 Delivery | [Maven Central publishing](https://central.sonatype.org/); SemVer conventions | Library ABI / binary compatibility tools |
| 15 Flow | kotlinx.coroutines Flow API; Reactive Streams concepts ([Reactive Streams](https://www.reactive-streams.org/)) | Backpressure models |
| Interop | [Kotlin–Java interop](https://kotlinlang.org/docs/java-interop.html); JLS when calling Java | Platform types |

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
