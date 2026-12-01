# Data Systems — hardcore MasterCoder track

Become dangerous with **async messaging, queues, caching, vector search, HA, sagas, SLOs, production failures — in-process fakes only.**

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)

## How to use this (learn the hard way)

Labs ship as **complete examples with explanations** — study them, blank them, re-type them blind.

```bash
cd mastercoder/data-systems
python3 -m venv .venv && source .venv/bin/activate
pip install pytest pytest-asyncio
make test
make lab 00
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [data intensive mindset](./00-data-intensive-mindset/) | see LESSON.md |
| 01 | [async messaging](./01-async-messaging/) | see LESSON.md |
| 02 | [queues semantics](./02-queues-semantics/) | see LESSON.md |
| 03 | [pubsub topics](./03-pubsub-topics/) | see LESSON.md |
| 04 | [backpressure flow control](./04-backpressure-flow-control/) | see LESSON.md |
| 05 | [caching strategies](./05-caching-strategies/) | see LESSON.md |
| 06 | [cache consistency](./06-cache-consistency/) | see LESSON.md |
| 07 | [indexing search basics](./07-indexing-search-basics/) | see LESSON.md |
| 08 | [vector db sketch](./08-vector-db-sketch/) | see LESSON.md |
| 09 | [ann hnsw sketch](./09-ann-hnsw-sketch/) | see LESSON.md |
| 10 | [batch vs stream](./10-batch-vs-stream/) | see LESSON.md |
| 11 | [replication ha](./11-replication-ha/) | see LESSON.md |
| 12 | [partitioning sharding](./12-partitioning-sharding/) | see LESSON.md |
| 13 | [transactions sagas](./13-transactions-sagas/) | see LESSON.md |
| 14 | [observability slos](./14-observability-slos/) | see LESSON.md |
| 15 | [xp testing load sketch](./15-xp-testing-load-sketch/) | see LESSON.md |
| 16 | [production failures](./16-production-failures/) | see LESSON.md |
| 17 | [delivery ops](./17-delivery-ops/) | see LESSON.md |

## Capstones

See [`projects/`](./projects/).

## Rules

- Why > trivia. Fakes teach mental models — not production Redis/Kafka/PLC vendors.
- Delivery guarantees and safety defaults are deliberate choices, not defaults you inherit.
- Defensive / educational only for OT protocol labs.
