# 08 — RTOS basics

Even without FreeRTOS, you need a task model: cooperative round-robin or
preemptive sketch, plus mutex discipline (and awareness of priority inversion).
In the field, a low-priority task holding a lock while a high-priority task
blocks forever looks like a “random hang” — classic priority inversion under load.

## Mental model

Cooperative: tasks yield explicitly; starvation is a logic bug.
Preemptive: scheduler preempts on tick/events; shared data needs locks or queues.
Mutexes serialize; priority inheritance (or avoidance) is how you keep deadlines.

## Diagram

```text
  Cooperative round-robin
  taskA() → yield → taskB() → yield → taskA() …

  Preemptive sketch (priorities H > M > L):
  H runs until block; M runs; L runs — until H ready again

  Priority inversion:
    L holds mutex M
    H needs M → blocks
    M (medium) runs forever → H starves
    Fix sketch: priority inheritance on M, or avoid locks (ISR queues)

  Mutex critical section:
    lock → short mutate → unlock   (never block/IO while holding)
```

## Labs

- `08-01` — Cooperative tasks (`lab_08_01_coop_tasks.c`)
- `08-02` — Mutex sketch + priority inversion note (`lab_08_02_mutex_prio_note.c`)

```bash
make lab ID=08-01
```

## Checkpoint

1. What must a cooperative task do to avoid starving siblings?
2. Why can `volatile` shared flags still be wrong under a preemptive RTOS?
3. Describe priority inversion with three tasks and one mutex.
4. What is one mitigation for priority inversion (inheritance or design)?
5. Why avoid blocking I/O or long work while holding a mutex?

## Standards

- **PRIMARY:** FreeRTOS/Zephyr (industry); POSIX.1 threads when hosted
- See also track [REFERENCES.md](../REFERENCES.md)
