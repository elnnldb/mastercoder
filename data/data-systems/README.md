# Data Systems — hardcore MasterCoder track

Become dangerous with **async messaging, queues, caching, vector search, HA, sagas, SLOs, production failures — in-process fakes only.**

Language: **Rust** (cargo workspace).

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

## How to use this (learn the hard way)

Labs ship as **complete examples with explanations** — study them, blank them, re-type them blind.

```bash
cd mastercoder/data-systems
cargo test --workspace --lib
make test
make lab 00
./scripts/run-lab.sh 00-01
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [data intensive mindset](./00-data-intensive-mindset/) | latency budget + Little's law |
| 01 | [async messaging](./01-async-messaging/) | futures + queue worker |
| 02 | [queues semantics](./02-queues-semantics/) | at-most / at-least / idempotent |
| 03 | [pubsub topics](./03-pubsub-topics/) | topic router + fanout isolation |
| 04 | [backpressure flow control](./04-backpressure-flow-control/) | bounded drop + credits |
| 05 | [caching strategies](./05-caching-strategies/) | LRU + TTL singleflight |
| 06 | [cache consistency](./06-cache-consistency/) | write-through + cache-aside |
| 07 | [indexing search basics](./07-indexing-search-basics/) | inverted index + trie |
| 08 | [vector db sketch](./08-vector-db-sketch/) | embedding store + cosine top-k |
| 09 | [ann hnsw sketch](./09-ann-hnsw-sketch/) | k-NN graph + greedy search |
| 10 | [batch vs stream](./10-batch-vs-stream/) | microbatch + streaming avg |
| 11 | [replication ha](./11-replication-ha/) | leader/follower + quorum |
| 12 | [partitioning sharding](./12-partitioning-sharding/) | hash partition + consistent hash |
| 13 | [transactions sagas](./13-transactions-sagas/) | local txn + saga compensate |
| 14 | [observability slos](./14-observability-slos/) | histogram SLO + error budget |
| 15 | [xp testing load sketch](./15-xp-testing-load-sketch/) | load gen + latency regression |
| 16 | [production failures](./16-production-failures/) | poison DLQ + degrade |
| 17 | [delivery ops](./17-delivery-ops/) | schema evolution + dual-write |

## Capstones

See [`projects/`](./projects/).

## Rules

- Why > trivia. Fakes teach mental models — not production Redis/Kafka.
- Delivery guarantees are deliberate choices, not defaults you inherit.
