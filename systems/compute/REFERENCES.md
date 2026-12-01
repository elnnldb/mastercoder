# Standards & RFC references

Cite primary standards so parsers, framing, and interoperability claims can be checked against **authoritative** text—not blog folklore. Labs are educational sketches; when behavior must match the real world, the RFC/ISO/OASIS/IEEE document wins.

Links prefer public landing pages ([IETF Datatracker](https://datatracker.ietf.org/), OASIS, ISO catalog, Bluetooth SIG, IEEE) where available. Paywalled ISO/IEEE docs are still cited by number.


## Compute / performance

| Module | Standard / RFC | Notes |
|--------|----------------|-------|
| `00-latency-hierarchy` | Industry practice; vendor optimization manuals (Intel/AMD/ARM) | Latency numbers are microarch-specific |
| `01-virtual-memory-pages` | CPU arch manuals (x86 paging / ARM VMSA); OS VM docs | Page tables / TLB |
| `02-cache-lines-false-sharing` | Industry practice; MESI-family coherence (arch manuals) | Cache line size assumptions |
| `03-allocation-arenas` | Industry practice (arenas/regions) | Not a single RFC |
| `04-io-blocking-vs-async` | POSIX.1 I/O; Linux aio/io_uring docs | Blocking vs readiness |
| `05-io-throughput-batching` | Industry practice; POSIX `readv`/`writev` | Amortize syscall cost |
| `06-cpu-pipelines-branch` | Vendor arch manuals (pipelines, predictors) | Branch costs |
| `07-simd-mental-model` | Intel intrinsics / ARM NEON / SVE docs | Vector lanes |
| `08-concurrency-cpu` | C11/C++11 memory model; POSIX threads | False sharing / atomics |
| `09-gpu-execution-model` | [Vulkan](https://www.khronos.org/vulkan/) / [OpenCL](https://www.khronos.org/opencl/) (Khronos); CUDA (NVIDIA) | SIMT execution |
| `10-gpu-memory-coalesce-sketch` | Vendor GPU programming guides (CUDA/HIP/Metal) | Coalescing patterns |
| `11-cpu-gpu-transfer-cost` | Industry practice; PCIe specs (PCI-SIG) for transfer bounds | Host↔device copies |
| `12-profiling-counters-sketch` | Hardware PMU docs; Linux `perf_event` | Counters / sampling |
| `13-xp-bench-harness` | Industry practice (benchmark harness discipline) | Avoid misleading microbench |
| `14-production-contention` | Industry practice (lock profiles, queueing) | Live contention |
| `15-delivery-perf-budgets` | Industry practice (SLOs / perf budgets) | Ship with budgets |

When a row says **industry practice**, there is no single IETF/ISO document that fully specifies the lab—use the closest normative source and document assumptions.
