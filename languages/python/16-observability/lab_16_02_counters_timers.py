"""Lab 16-02 — counters / timers façade

**WHY:** Ad-hoc `count += 1` globals cannot be scraped or labeled.
A tiny metrics façade (counter + timer histogram buckets) is enough to teach
production instrumentation without pulling Prometheus/OpenTelemetry.

**WORKED EXAMPLE:** counter.inc(labels); timer.observe(ms); snapshot() returns
stable labeled series.

**HARD MODE:** Add gauge + rate() over a sliding window.
"""
from __future__ import annotations
from dataclasses import dataclass, field
from typing import Mapping


def _label_key(labels: Mapping[str, str] | None) -> tuple[tuple[str, str], ...]:
    if not labels:
        return ()
    return tuple(sorted((str(k), str(v)) for k, v in labels.items()))


@dataclass
class Counter:
    name: str
    _values: dict[tuple[tuple[str, str], ...], float] = field(default_factory=dict)

    def inc(self, amount: float = 1.0, *, labels: Mapping[str, str] | None = None) -> None:
        if amount < 0:
            raise ValueError("counter cannot decrease")
        key = _label_key(labels)
        self._values[key] = self._values.get(key, 0.0) + amount

    def get(self, *, labels: Mapping[str, str] | None = None) -> float:
        return self._values.get(_label_key(labels), 0.0)


@dataclass
class Timer:
    """Accumulate observations; report count + sum (ms)."""

    name: str
    _count: dict[tuple[tuple[str, str], ...], int] = field(default_factory=dict)
    _sum_ms: dict[tuple[tuple[str, str], ...], float] = field(default_factory=dict)

    def observe(self, ms: float, *, labels: Mapping[str, str] | None = None) -> None:
        if ms < 0:
            raise ValueError("duration must be >= 0")
        key = _label_key(labels)
        self._count[key] = self._count.get(key, 0) + 1
        self._sum_ms[key] = self._sum_ms.get(key, 0.0) + ms

    def count(self, *, labels: Mapping[str, str] | None = None) -> int:
        return self._count.get(_label_key(labels), 0)

    def sum_ms(self, *, labels: Mapping[str, str] | None = None) -> float:
        return self._sum_ms.get(_label_key(labels), 0.0)


@dataclass
class Metrics:
    """Named registry of counters and timers."""

    _counters: dict[str, Counter] = field(default_factory=dict)
    _timers: dict[str, Timer] = field(default_factory=dict)

    def counter(self, name: str) -> Counter:
        if name not in self._counters:
            self._counters[name] = Counter(name)
        return self._counters[name]

    def timer(self, name: str) -> Timer:
        if name not in self._timers:
            self._timers[name] = Timer(name)
        return self._timers[name]

    def snapshot(self) -> dict[str, list[dict]]:
        """Structlog-friendly series list per metric name."""
        out: dict[str, list[dict]] = {}
        for name, c in sorted(self._counters.items()):
            series = []
            for labels, value in sorted(c._values.items()):
                series.append({"labels": dict(labels), "value": value})
            out[name] = series
        for name, t in sorted(self._timers.items()):
            series = []
            keys = set(t._count) | set(t._sum_ms)
            for labels in sorted(keys):
                series.append(
                    {
                        "labels": dict(labels),
                        "count": t._count.get(labels, 0),
                        "sum_ms": t._sum_ms.get(labels, 0.0),
                    }
                )
            out[name] = series
        return out
