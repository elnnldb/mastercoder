# 17 — stop_token Shutdown (expert floor)

C++20 `std::jthread` + `std::stop_token` cooperate on cancellation. Blocking
waits still need an explicit wakeup (condition_variable / stop_callback) —
otherwise `request_stop` alone leaves a thread asleep forever.

## Mental model

```
jthread owns join on destruction
stop_token → cooperative cancel
CV wait must also observe stop (predicate or stop_callback → notify)
```


## Diagram

```text
stop_source ──▶ stop_token ──▶ workers poll / callback
       │
  request_stop() ──▶ cooperative cancel ──▶ join
```

## Labs

- `17-01` — jthread + stop_token cooperative cancel
- `17-02` — CV wakeup on shutdown

```bash
make lab LAB=17-01
```

## Checkpoint

1. What does `jthread` do that `thread` does not on destruction?
2. Why is checking `stop_requested` insufficient inside `cv.wait` without a notify?
3. When would you prefer `stop_callback` over polling the token?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
