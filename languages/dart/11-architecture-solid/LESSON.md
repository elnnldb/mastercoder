# 11 — Architecture & SOLID (expert floor)

SOLID in Dart = ports as abstract classes / typedefs, strategies as replaceable implementations.

## Mental model

```
DIP → depend on UserRepository, not InMemoryUserRepository
OCP → add strategies without editing Cart
ISP → Reader vs Writer, not GodStore
```

## Do This

1. Read labs `11-01` … `11-03` headers (WHY / WORKED EXAMPLE).
2. Run `./scripts/run-lab.sh 11-01` (then `11-02`, `11-03`) — green reference.
3. Sketch: Greeter → UserRepository ← InMemory; Cart → PricingStrategy; shout → Reader.
4. HARD MODE: wipe `greet` / `BulkDiscount.priceCents` / `shout`; rebuild blind.

## What You Should See

```
All tests passed!
```

`11-01`: Hello Ada / stranger. `11-02`: flat 300, bulk 500 / 900. `11-03`: `ADA`.

## Explanation (hardcore depth)

**DIP (11-01):** `Greeter` takes `UserRepository`. The in-memory map is an adapter.
Production swaps Postgres/HTTP adapters without touching greet logic. Tests inject
fakes — no mock frameworks required for a one-method port.

**OCP (11-02):** `Cart` is closed; new pricing = new `PricingStrategy`. Editing
`Cart.total` with type switches is how pricing bugs proliferate across releases.
`BulkDiscount` encodes the threshold (`>= 10` → 10% off) inside the strategy.

**ISP (11-03):** `shout` takes `Reader` only. If it took `MemoryStore` or a fat
`Repository`, every fake would implement unused write/delete. Segregated ports
make fakes trivial and document real dependencies.

Keep pure domain free of `dart:io`. One adapter per effect (DB, HTTP, clock).

## Common Mistakes

- Injecting concrete `InMemoryUserRepository` into production constructors.
- Growing `Cart` with `if (promoCode)` instead of a new strategy.
- One mega-`Repository` interface that every client must fake entirely.
- Putting HTTP status codes inside domain greeters (boundary leak).

## Extra Credit / Hard Mode

- Add a `LoggingUserRepository` decorator that wraps a port — no Greeter change.
- Implement a third pricing strategy without touching `Cart`.
- 48h wipe: rebuild all three labs from signatures + tests only.

## Checkpoint (answer aloud)

1. How does DIP enable testing without a database?
2. Give an ISP violation in a "Repository" interface.
3. Why is editing `Cart` for every discount an OCP smell?


## Diagram

```text
Client ──▶ Port/Interface
              │
     ┌────────┼────────┐
     ▼        ▼        ▼
  Impl A   Impl B   Mock
  (SRP: one reason to change; DIP: depend on abstractions)
```

## Labs

- `11-01` — SRP + DIP ports
- `11-02` — OCP strategy
- `11-03` — ISP

```bash
./scripts/run-lab.sh 11-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
