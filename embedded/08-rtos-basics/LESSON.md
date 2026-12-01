# 08 — RTOS basics

Even without FreeRTOS, you need a task model: cooperative round-robin or preemptive sketch,
plus mutex discipline (and awareness of priority inversion).

## Labs

- `08-01` — Cooperative tasks
- `08-02` — Mutex sketch + priority inversion note

```bash
make lab ID=08-01
```

## Standards

- **PRIMARY:** FreeRTOS/Zephyr (industry); POSIX.1 threads when hosted
- See also track [REFERENCES.md](../REFERENCES.md)
