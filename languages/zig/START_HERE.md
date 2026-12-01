# Start here

Goal: **hardcore mastery** of Zig — comptime, allocators, error unions, generics, threads, architecture, security, delivery.

Learn-The-Hard-Way: filled labs → green tests → wipe → rebuild blind.

Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1

```bash
cd zig
# if zig is installed:
make test
make lab 00
# or per file:
zig test 00-basics-comptime/lab_00_01_comptime_fib.zig
```

Protocol: READ → RUN green → STUDY → WIPE → REIMPLEMENT → 48h HARD MODE.

## Path

```
00–06   language / allocators / errors / generics / pointers / threads / build
07–09   SOLID / patterns / XP
10–12   production / security / library delivery
13–14   evented shutdown / resilience (breaker, token bucket)
```

Requires Zig **0.17+** (`brew install zig`).
