# Java — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| 00 JVM basics | [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html) Java Virtual Machine Specification | Class file, verification, runtime data areas |
| 00–08 Language | [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) Java Language Specification | Definitive language rules (SE 17/21 aligned) |
| 02 Generics | JLS § Types, Values, and Variables; type erasure notes in JLS/JVMS | Reification limits |
| 03 Collections | [Java SE API](https://docs.oracle.com/en/java/javase/21/docs/api/); JSR 166 history for concurrent collections | Complexity contracts in docs |
| 05 Concurrency | JLS memory model; `java.util.concurrent`; [JSR 133](https://www.jcp.org/en/jsr/detail?id=133) (historical) | Happens-before |
| 06 Memory / GC | JVMS; HotSpot GC docs (implementation) | Spec vs collector behavior |
| 08 NIO | `java.nio` API; [JSR 51](https://jcp.org/en/jsr/detail?id=51) (historical) | Channels/buffers |
| 13 Build | [Maven POM](https://maven.apache.org/pom.html); [Gradle User Manual](https://docs.gradle.org/) | De-facto packaging |
| 14 Security | [Java SE Security](https://docs.oracle.com/en/java/javase/21/security/index.html); [OWASP](https://owasp.org/) | Manager legacy vs modern hardening |
| 15 Delivery | [JPMS](https://openjdk.org/projects/jigsaw/) / JLS modules; Semantic Versioning conventions | `module-info` when used |
| Process | [JEP Index](https://openjdk.org/jeps/0); [JSR / JCP](https://jcp.org/) | Feature evolution |

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html) (SE 21).
