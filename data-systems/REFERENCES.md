# Data Systems — standards, protocols & foundational papers

No single RFC covers “data systems.” Cite wire protocols, observability specs, and foundational papers. Labs use **in-process fakes** — these references are the real systems’ contracts.

Primary portals: [Redis protocol](https://redis.io/docs/latest/develop/reference/protocol-spec/), [Kafka protocol](https://kafka.apache.org/protocol), [OpenTelemetry](https://opentelemetry.io/docs/specs/), [OpenMetrics](https://openmetrics.io/), [IETF Datatracker](https://datatracker.ietf.org/).

## Module map

| Module | Standard | Notes |
|--------|----------|-------|
| 00-data-intensive-mindset | CAP theorem ([Brewer](https://www.cs.berkeley.edu/~brewer/cs262b-2004/PODC-keynote.pdf) / [Gilbert & Lynch, ACM SIGACT 2002](https://dl.acm.org/doi/10.1145/564585.564601)); *Designing Data-Intensive Applications* (Kleppmann, industry) | Consistency/availability/partition tradeoffs; latency vs throughput framing |
| 01-async-messaging | [AMQP 1.0](https://docs.oasis-open.org/amqp/core/v1.0/os/amqp-core-complete-v1.0-os.html) (OASIS); [Apache Kafka Protocol](https://kafka.apache.org/protocol) | Broker messaging contracts (industry wire protocols) |
| 02-queues-semantics | [Apache Kafka Protocol](https://kafka.apache.org/protocol); JMS API (Jakarta Messaging, industry) | At-most / at-least / idempotent delivery semantics |
| 03-pubsub-topics | [Apache Kafka Protocol](https://kafka.apache.org/protocol); [MQTT 5.0](https://docs.oasis-open.org/mqtt/mqtt/v5.0/mqtt-v5.0.html) (OASIS, light) | Topic fanout / pub-sub models |
| 04-backpressure-flow-control | [Reactive Streams](https://www.reactive-streams.org/) (industry); [RFC 9113](https://datatracker.ietf.org/doc/html/rfc9113) HTTP/2 flow control | Demand-driven streams; windowed flow control analogy |
| 05-caching-strategies | [Redis Serialization Protocol (RESP)](https://redis.io/docs/latest/develop/reference/protocol-spec/); [RFC 9111](https://datatracker.ietf.org/doc/html/rfc9111) | Cache store protocol; HTTP caching semantics where relevant |
| 06-cache-consistency | [RFC 9111](https://datatracker.ietf.org/doc/html/rfc9111); [Redis RESP](https://redis.io/docs/latest/develop/reference/protocol-spec/) | Freshness, invalidation, write-through vs cache-aside |
| 07-indexing-search-basics | Inverted-index practice (Lucene/Elasticsearch, industry) | Term → posting lists; no single IETF RFC |
| 08-vector-db-sketch | Faiss / vector DB APIs (Meta Faiss, industry); embedding cosine similarity (linear algebra) | Approximate nearest neighbor stores (sketch) |
| 09-ann-hnsw-sketch | HNSW ([Malkov & Yashunin, IEEE TPAMI 2018](https://doi.org/10.1109/TPAMI.2018.2889473)) | Hierarchical Navigable Small World graphs |
| 10-batch-vs-stream | MapReduce ([Dean & Ghemawat, OSDI 2004](https://research.google/pubs/pub62/)); Kafka Streams / stream processing (industry) | Batch vs continuous aggregation mental models |
| 11-replication-ha | Raft ([Ongaro & Ousterhout, USENIX ATC 2014](https://raft.github.io/raft.pdf)); CAP papers (see 00) | Leader election, quorum, consensus sketches |
| 12-partitioning-sharding | Consistent hashing ([Karger et al., STOC 1997](https://doi.org/10.1145/258533.258660)); Dynamo ([DeCandia et al., SOSP 2007](https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf)) | Hash rings, partition ownership |
| 13-transactions-sagas | Saga pattern ([Garcia-Molina & Salem, SIGMOD 1987](https://dl.acm.org/doi/10.1145/38713.38742)); ACID (industry / SQL standards) | Local txn + compensating workflows |
| 14-observability-slos | [OpenTelemetry Specification](https://opentelemetry.io/docs/specs/otel/); [OpenMetrics](https://github.com/prometheus/OpenMetrics/blob/main/specification/OpenMetrics.md); SRE (Google, industry) | Traces/metrics/logs; SLO / error budget |
| 15-xp-testing-load-sketch | Load-testing practice (industry); [OpenMetrics](https://github.com/prometheus/OpenMetrics/blob/main/specification/OpenMetrics.md) | Latency histograms / regression oracles |
| 16-production-failures | Kafka DLQ / poison-pill patterns (industry); [OpenTelemetry Spec](https://opentelemetry.io/docs/specs/otel/) | Partial outage, degrade, dead-letter |
| 17-delivery-ops | [Apache Avro](https://avro.apache.org/docs/current/specification/) / [Protocol Buffers](https://protobuf.dev/) schema evolution (industry); Kafka Schema Registry practice | Compatible schema migration / dual-write |

## Cross-cutting

| Topic | Standard | Notes |
|-------|----------|-------|
| Cache / KV wire format | [Redis RESP](https://redis.io/docs/latest/develop/reference/protocol-spec/) | Industry de facto for many cache labs |
| Log / stream wire protocol | [Apache Kafka Protocol](https://kafka.apache.org/protocol) | Produce/fetch/consumer group semantics |
| HTTP caching | [RFC 9111](https://datatracker.ietf.org/doc/html/rfc9111) | Cache-Control, freshness, validation |
| Metrics exposition | [OpenMetrics](https://openmetrics.io/) | Prometheus-compatible metric format |
| Telemetry | [OpenTelemetry Specification](https://opentelemetry.io/docs/specs/otel/) | Cross-language observability APIs/SDK/protocol |
| Distributed tradeoffs | CAP theorem papers | Foundational impossibility result (not an RFC) |
