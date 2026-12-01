# 20 — Graceful Shutdown

Killing a process mid-request loses work and corrupts connections.
Hardcore services **signal cancel**, then **drain** in-flight work before exit.

## Mental model

```
signal → CancelToken.cancel()
workers poll is_cancelled() / wait on notified
Shutdown.drain() joins remaining work (with deadline mindset)
```

## Rules

- Cancel is cooperative: poll the token; do not force-kill mid-critical section.
- Drain waits for in-flight jobs; new accept stops after cancel.
- Child tokens cancel when the parent cancels (cancel trees).
- Tests inject signals — never rely on real SIGTERM in unit tests.


## Diagram

```text
signal/ctrl_c ──▶ CancellationToken / watch
  stop accept ──▶ drain ──▶ drop resources
```

## Labs

- `20-01` — CancelToken (parent/child + wait)
- `20-02` — Drain in-flight work after cancel

## Checkpoint

1. What happens if you exit before drain finishes?
2. Why must accept loops check cancel between accepts?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
