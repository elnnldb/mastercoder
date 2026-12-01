# Start here

Goal: **hardcore mastery** of **standard health checks and monitoring** —
probes, dependency health, metrics exposition, SLI/SLO/error budgets, and
alert routing — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable** with fixtures. Kubernetes, Prometheus,
OpenMetrics, and the Google SRE workbook are **industry vocabulary** —
labs never require a live cluster or TSDB.

## Session 1

```bash
cd mastercoder/engineering/health-monitoring
make lab 00-01
# or: cargo test -p m00_health_monitoring_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-health-monitoring-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–03   mindset → liveness → readiness → startup
04–07   deps → health JSON → metric IR → Prom text
08–12   SLI → SLO → burn → alert for → routing
13–16   heartbeat → cardinality → staleness → delivery gate
projects/  proof
```

## Next action

Open `00-health-monitoring-mindset/src/lab_00_01_health_vs_metrics_vs_logs.rs`,
run `make lab 00-01`, blank and rebuild.
